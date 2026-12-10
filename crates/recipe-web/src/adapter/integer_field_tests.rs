//! Tests of the integer fields of the adapter bodies (task 2.3 of `fix-review-lows-2026-12-08`,
//! W-11, design D3).
//!
//! The fields are `seq` and `loaded.version` of `POST /adapter/v1/reports` and `vendor_code` of
//! `POST /adapter/v1/load-requests/{request_id}/result`. A refusal gives `422 E-LNK-009` with the
//! path of the field. It changes no link state, no load request, and no audit entry.
//!
//! The data comes from `seed_plant`: the live machine `M7` with the approved version 2 of
//! `R-100`. The adapter account is `plc-m12`, an `ExportClient`, with the user number 9.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use recipe_app::ports::{Isolation, LinkStateRow, LoadRequestRow, Transaction};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::{Role, UserId};
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeVersionId;
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::routes::{assemble, table};
use crate::test_support::plant::{APPROVED_ID, M7_ID};
use crate::test_support::{Fixture, PEER, Reply, call, request};

/// The password of the adapter account.
const PASSWORD: &str = "adapt3r-s3cret";
/// The number of the adapter account `plc-m12`.
const ADAPTER_NUMBER: u8 = 9;
/// The run of the adapter.
const RUN_ID: &str = "0193a1f0-5b2c-7d4e-8a61-3c9d2e1f4b70";
/// The hash of the seeded approved version 2 of `R-100`.
const ZERO_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";
/// The clock of the fixture starts at this Unix second (`test_support.rs`).
const NOW_SECONDS: i64 = 1_000_000;
/// The load request that the account `plc-m12` claimed.
const REQUEST: u128 = 5;
/// The path of the report route.
const REPORTS: &str = "/adapter/v1/reports";

/// The object that a client can send to imitate the private token of a number.
const NUMBER_TOKEN: &str = r#"{"$serde_json::private::Number": "7"}"#;
/// The object that a client can send to imitate the private token of a raw value.
const RAW_VALUE_TOKEN: &str = r#"{"$serde_json::private::RawValue": "7"}"#;

/// The integer fields of the two adapter routes.
#[derive(Clone, Copy)]
enum Field {
    Seq,
    LoadedVersion,
    VendorCode,
}

impl Field {
    const ALL: [Self; 3] = [Self::Seq, Self::LoadedVersion, Self::VendorCode];

    /// The path that a refusal of the field names.
    const fn path(self) -> &'static str {
        match self {
            Self::Seq => "$.seq",
            Self::LoadedVersion => "$.machines[0].loaded.version",
            Self::VendorCode => "$.vendor_code",
        }
    }

    /// The values outside the range of the field. The text is a valid JSON number.
    const fn out_of_range(self) -> [&'static str; 3] {
        match self {
            Self::Seq => [
                "-1",
                "9223372036854775808",
                "340282366920938463463374607431768211456",
            ],
            Self::LoadedVersion => ["0", "2147483648", "-1"],
            Self::VendorCode => [
                "-1",
                "4294967296",
                "340282366920938463463374607431768211456",
            ],
        }
    }

    /// The body that holds `value` in this field. All other fields are valid.
    fn body(self, value: &str) -> String {
        match self {
            Self::Seq => format!(
                r#"{{"run_id":"{RUN_ID}","seq":{value},"machines":[{{"code":"M7","state":"running","loaded":null,"claim":null}}]}}"#
            ),
            Self::LoadedVersion => format!(
                r#"{{"run_id":"{RUN_ID}","seq":1,"machines":[{{"code":"M7","state":"running","loaded":{{"reference_number":"R-100","version":{value},"content_sha256":"{ZERO_HASH}"}},"claim":null}}]}}"#
            ),
            Self::VendorCode => format!(
                r#"{{"outcome":"failed","reason":"other","written":"none","vendor_code":{value}}}"#
            ),
        }
    }

    /// The path of the route of the field.
    fn route(self) -> String {
        match self {
            Self::Seq | Self::LoadedVersion => REPORTS.to_owned(),
            Self::VendorCode => format!(
                "/adapter/v1/load-requests/{}/result",
                Uuid::from_u128(REQUEST)
            ),
        }
    }
}

/// A fixture with the plant data, the adapter account, and a load request that the account claimed.
fn fixture() -> Fixture {
    let fixture = Fixture::new();
    fixture.seed_plant();
    fixture.seed_account_as(
        "plc-m12",
        ADAPTER_NUMBER,
        (Role::ExportClient, PASSWORD),
        false,
    );
    fixture.store.seed_load_request(&own_claim());
    fixture
}

fn at(seconds: i64) -> Timestamp {
    let instant = NOW_SECONDS.checked_add(seconds).unwrap();
    Timestamp::from(OffsetDateTime::from_unix_timestamp(instant).unwrap())
}

/// The request of `M7` that the account `plc-m12` claimed.
fn own_claim() -> LoadRequestRow {
    LoadRequestRow {
        id: LoadRequestId::from(Uuid::from_u128(REQUEST)),
        machine: MachineId::from(M7_ID),
        version: RecipeVersionId::from(APPROVED_ID),
        content_sha256: Sha256::from([0_u8; 32]),
        requested_by: UserId::from(Uuid::from_u128(1)),
        requested_at: at(-100),
        claim_deadline: at(600),
        state: LoadRequestState::Claimed,
        claimed_by: Some(UserId::from(Uuid::from_u128(u128::from(ADAPTER_NUMBER)))),
        claimed_at: Some(at(-50)),
        result_deadline: Some(at(300)),
        ended_at: None,
        released_by: None,
        released_at: None,
        reported_at: None,
        received: None,
        outcome: None,
    }
}

/// The router over the real table and a state that holds the store of the fixture.
fn router_of(fixture: &Fixture) -> Router {
    let state = fixture
        .state
        .clone()
        .with_machine_link_store(Arc::new(fixture.store.clone()));
    assemble(state, table(), Router::new()).layer(MockConnectInfo(PEER))
}

/// Send the text `body` to the route of `field` as the adapter account.
async fn send(router: &Router, field: Field, body: String) -> Reply {
    let header = format!("Basic {}", STANDARD.encode(format!("plc-m12:{PASSWORD}")));
    let builder = request(Method::POST, &field.route())
        .header("content-type", "application/json")
        .header("authorization", header);
    call(router, builder.body(Body::from(body)).unwrap()).await
}

fn parsed(reply: &Reply) -> Value {
    serde_json::from_str(&reply.body).expect("the body is JSON")
}

/// The stored state that a refused body must leave alone.
#[derive(Debug, PartialEq, Eq)]
struct StoredState {
    link: Option<LinkStateRow>,
    request: Option<LoadRequestRow>,
    audit_entries: usize,
}

/// Read the machine-link state, the claimed load request, and the audit count of the store.
/// The transaction drops without a commit, so the read changes nothing.
async fn stored_state(fixture: &Fixture) -> StoredState {
    let mut tx = fixture
        .store
        .begin_memory(Isolation::ReadCommitted)
        .expect("the memory store begins");
    let link = tx
        .load_requests()
        .link_state(MachineId::from(M7_ID))
        .await
        .expect("the link state reads");
    let request = tx
        .load_requests()
        .lock_request(LoadRequestId::from(Uuid::from_u128(REQUEST)))
        .await
        .expect("the request reads")
        .map(|locked| locked.state);
    StoredState {
        link,
        request,
        audit_entries: fixture.store.audit_entries().len(),
    }
}

/// Check that a refusal left the stored state as `before` and that a fresh body of `field` still
/// applies. The state holds the link state, the lease deadline and state of the load request, and
/// the audit count.
async fn assert_stored_nothing(
    fixture: &Fixture,
    router: &Router,
    field: Field,
    before: &StoredState,
) {
    assert_eq!(
        &stored_state(fixture).await,
        before,
        "a refusal changed stored state"
    );
    let fresh = match field {
        Field::Seq | Field::LoadedVersion => {
            format!(
                r#"{{"run_id":"{RUN_ID}","seq":1,"machines":[{{"code":"M7","state":"running","loaded":null,"claim":null}}]}}"#
            )
        }
        Field::VendorCode => {
            format!(r#"{{"outcome":"succeeded","content_sha256":"{ZERO_HASH}"}}"#)
        }
    };
    let reply = send(router, field, fresh).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    if matches!(field, Field::Seq | Field::LoadedVersion) {
        // A stored `seq` 1 would give `E-LNK-012` here.
        assert_eq!(parsed(&reply)["machines"][0]["entry_result"], Value::Null);
    }
}

/// Send each of `values` in `field`. Each must give `422 E-LNK-009` with the path of the field
/// and `path_suffix`.
async fn assert_every_value_is_refused(field: Field, values: &[&str], path_suffix: &str) {
    let fixture = fixture();
    let router = router_of(&fixture);
    let before = stored_state(&fixture).await;
    for value in values {
        let reply = send(&router, field, field.body(value)).await;

        assert_eq!(
            reply.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{value}: {}",
            reply.body
        );
        let body = parsed(&reply);
        assert_eq!(body["code"], ErrorCode::LNK_009.as_str(), "{value}");
        assert_eq!(
            body["path"],
            format!("{}{path_suffix}", field.path()),
            "{value}"
        );
    }
    assert_stored_nothing(&fixture, &router, field, &before).await;
}

#[tokio::test]
async fn adapter_integer_seq_sent_as_the_private_number_object_gives_422_with_its_path() {
    assert_every_value_is_refused(Field::Seq, &[NUMBER_TOKEN], "").await;
}

#[tokio::test]
async fn adapter_integer_loaded_version_sent_as_the_private_number_object_gives_422_with_its_path()
{
    assert_every_value_is_refused(Field::LoadedVersion, &[NUMBER_TOKEN], "").await;
}

#[tokio::test]
async fn adapter_integer_vendor_code_sent_as_the_private_number_object_gives_422_with_its_path() {
    assert_every_value_is_refused(Field::VendorCode, &[NUMBER_TOKEN], "").await;
}

#[tokio::test]
async fn adapter_integer_seq_sent_as_the_private_raw_value_object_gives_422_with_its_path() {
    assert_every_value_is_refused(Field::Seq, &[RAW_VALUE_TOKEN], "").await;
}

#[tokio::test]
async fn adapter_integer_loaded_version_sent_as_the_private_raw_value_object_gives_422_with_its_path()
 {
    assert_every_value_is_refused(Field::LoadedVersion, &[RAW_VALUE_TOKEN], "").await;
}

#[tokio::test]
async fn adapter_integer_vendor_code_sent_as_the_private_raw_value_object_gives_422_with_its_path()
{
    assert_every_value_is_refused(Field::VendorCode, &[RAW_VALUE_TOKEN], "").await;
}

#[tokio::test]
async fn adapter_integer_field_sent_as_text_fraction_exponent_or_other_json_gives_422_with_its_path()
 {
    let values = [
        r#""7""#, "1042.5", "7.0", "1e3", "1E3", "null", "true", "[7]",
    ];
    for field in Field::ALL {
        assert_every_value_is_refused(field, &values, "").await;
    }
}

#[tokio::test]
async fn adapter_integer_field_outside_its_range_gives_422_with_its_path() {
    for field in Field::ALL {
        assert_every_value_is_refused(field, &field.out_of_range(), "").await;
    }
}
