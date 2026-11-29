//! Tests of the read-only rules of the machine link in the gate layer (task 7.9 of
//! `machine-link`, design D9 and decision 15, Assumption A24, ADR-0154, ADR-0227).
//!
//! The claim and the three person commands give `503 E-WEB-006`. The report with its lease and the
//! result apply. The claim must not reach the Basic check, so it writes no login attempt. Each
//! Basic check writes one login attempt in its first transaction after the hash, so the count of
//! attempts is the hash counter of these tests (the same counter as in the tests of tasks 7.6 to
//! 7.8).
//!
//! The data comes from `seed_plant`: the live machine `M7` with the approved version 2 of `R-100`.
//! The adapter account is `plc-m12`, an `ExportClient`. The person account is an Administrator.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use axum::routing::post;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use recipe_app::auth::Operation;
use recipe_app::ports::LoadRequestRow;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::{Role, UserId};
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeVersionId;
use recipe_domain::timestamp::Timestamp;
use serde_json::{Value, json};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::routes::{Access, RouteEntry, assemble, table};
use crate::test_support::plant::{APPROVED_ID, M7_ID};
use crate::test_support::{Fixture, PEER, REACHED, Reply, call, post_fields, request};

/// The password of the adapter account.
const PASSWORD: &str = "adapt3r-s3cret";
/// The number of the adapter account `plc-m12`.
const ADAPTER_NUMBER: u8 = 9;
/// The number of the person account that holds the session.
const PERSON_NUMBER: u8 = 1;
/// The run of the report.
const RUN_ID: &str = "0193a1f0-5b2c-7d4e-8a61-3c9d2e1f4b70";
/// The hash of the seeded approved version 2 of `R-100` (the memory seed gives the zero hash).
const ZERO_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";
/// The clock of the fixture starts at this Unix second (`test_support.rs`).
const NOW_SECONDS: i64 = 1_000_000;
/// The id of the request of the claim and result tests.
const REQUEST: u128 = 5;
/// The three person commands of the link, each with the path of its probe route.
const PERSON_COMMANDS: [(&str, Operation); 3] = [
    ("/test/link/request", Operation::RequestRecipeLoad),
    ("/test/link/cancel", Operation::CancelRecipeLoad),
    ("/test/link/release", Operation::ReleaseRecipeLoad),
];

/// A fixture with the plant data, the adapter account, and the person account.
fn fixture() -> Fixture {
    let fixture = Fixture::new();
    fixture.seed_plant();
    fixture.seed_account_as(
        "plc-m12",
        ADAPTER_NUMBER,
        (Role::ExportClient, PASSWORD),
        false,
    );
    fixture
}

/// The fixture in read-only mode.
fn read_only_fixture() -> Fixture {
    let fixture = fixture();
    fixture.state.read_only().set(true);
    fixture
}

/// The router over the real table. The report needs the store of the link state.
fn router_of(fixture: &Fixture) -> Router {
    let state = fixture
        .state
        .clone()
        .with_machine_link_store(Arc::new(fixture.store.clone()));
    assemble(state, table(), Router::new()).layer(MockConnectInfo(PEER))
}

/// The router with the real table and one probe row for each person command.
///
/// The table holds no route of these commands before task 7.11, so the probes stand in. A probe
/// that the gate lets pass answers `REACHED`.
fn router_with_person_probes(fixture: &Fixture) -> Router {
    let mut rows = table();
    rows.extend(PERSON_COMMANDS.iter().map(|(path, operation)| RouteEntry {
        method: Method::POST,
        path,
        access: Access::Operation(*operation),
        handler: post(async || REACHED),
    }));
    assemble(fixture.state.clone(), rows, Router::new()).layer(MockConnectInfo(PEER))
}

fn authorization(login: &str) -> String {
    format!("Basic {}", STANDARD.encode(format!("{login}:{PASSWORD}")))
}

fn claim_path() -> String {
    format!(
        "/adapter/v1/load-requests/{}/claim",
        Uuid::from_u128(REQUEST)
    )
}

fn result_path() -> String {
    format!(
        "/adapter/v1/load-requests/{}/result",
        Uuid::from_u128(REQUEST)
    )
}

/// Send `POST` to `path` as the account `login` with the JSON text `body`.
async fn send_as(router: &Router, login: &str, path: &str, body: &str) -> Reply {
    let header = authorization(login);
    let builder = request(Method::POST, path)
        .header("content-type", "application/json")
        .header("authorization", header);
    call(router, builder.body(Body::from(body.to_owned())).unwrap()).await
}

fn parsed(reply: &Reply) -> Value {
    serde_json::from_str(&reply.body).expect("the body is JSON")
}

fn at(seconds: i64) -> Timestamp {
    let instant = NOW_SECONDS.checked_add(seconds).unwrap();
    Timestamp::from(OffsetDateTime::from_unix_timestamp(instant).unwrap())
}

/// A request of `M7` that the adapter account `plc-m12` claimed.
fn claimed_request() -> LoadRequestRow {
    LoadRequestRow {
        id: LoadRequestId::from(Uuid::from_u128(REQUEST)),
        machine: MachineId::from(M7_ID),
        version: RecipeVersionId::from(APPROVED_ID),
        content_sha256: Sha256::from([0_u8; 32]),
        requested_by: UserId::from(Uuid::from_u128(u128::from(PERSON_NUMBER))),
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

/// A request of `M7` in the state `pending`.
fn pending_request() -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Pending,
        claimed_by: None,
        claimed_at: None,
        result_deadline: None,
        ..claimed_request()
    }
}

/// Assert `503 E-WEB-006` as JSON with no `HX-*` header and no Basic challenge.
fn assert_read_only_json(reply: &Reply) {
    assert_eq!(
        reply.status,
        StatusCode::SERVICE_UNAVAILABLE,
        "{}",
        reply.body
    );
    assert_eq!(
        parsed(reply)["code"],
        ErrorCode::WEB_006.as_str(),
        "{}",
        reply.body
    );
    assert!(reply.header("content-type").starts_with("application/json"));
    assert!(reply.headers.get("www-authenticate").is_none());
    assert!(
        reply
            .headers
            .keys()
            .all(|name| !name.as_str().starts_with("hx-")),
        "{:?}",
        reply.headers
    );
}

#[tokio::test]
async fn gates_claim_in_read_only_mode_gives_503_json_and_runs_no_basic_check() {
    let fixture = read_only_fixture();
    fixture.store.seed_load_request(&pending_request());
    let router = router_of(&fixture);

    let reply = send_as(&router, "plc-m12", &claim_path(), "{}").await;

    assert_read_only_json(&reply);
    assert_eq!(fixture.store.state().login_attempt_count(), 0);
    assert!(fixture.sink.events().is_empty());
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn gates_claim_in_read_only_mode_refuses_before_any_password_is_checked() {
    let fixture = read_only_fixture();
    let router = router_of(&fixture);
    let wrong = format!("Basic {}", STANDARD.encode("plc-m12:wrong-password"));
    let unknown = format!("Basic {}", STANDARD.encode("nobody:wrong-password"));
    let cases = [
        ("wrong password", Some(wrong)),
        ("unknown account", Some(unknown)),
        ("no header", None),
    ];

    for (name, header) in cases {
        let mut builder =
            request(Method::POST, &claim_path()).header("content-type", "application/json");
        if let Some(value) = header {
            builder = builder.header("authorization", value);
        }
        let reply = call(&router, builder.body(Body::from("{}")).unwrap()).await;

        assert_read_only_json(&reply);
        assert_eq!(fixture.store.state().login_attempt_count(), 0, "{name}");
    }
}

#[tokio::test]
async fn gates_claim_outside_read_only_mode_runs_one_basic_check() {
    let fixture = fixture();
    fixture.store.seed_load_request(&pending_request());
    let router = router_of(&fixture);

    let reply = send_as(&router, "plc-m12", &claim_path(), "{}").await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(fixture.store.state().login_attempt_count(), 1);
}

#[tokio::test]
async fn gates_person_commands_in_read_only_mode_give_503_and_do_not_reach_the_handler() {
    for (path, operation) in PERSON_COMMANDS {
        let fixture = read_only_fixture();
        fixture.seed_account(PERSON_NUMBER, Role::Administrator, PASSWORD, false);
        let session = fixture.session_of(PERSON_NUMBER);
        let router = router_with_person_probes(&fixture);

        let reply = post_fields(&router, path, Some(&session), &[], "a=b").await;

        assert_eq!(
            reply.status,
            StatusCode::SERVICE_UNAVAILABLE,
            "{operation}: {}",
            reply.body
        );
        assert!(reply.body.contains("E-WEB-006"), "{operation}");
        assert!(!reply.body.contains(REACHED), "{operation}");
    }
}

#[tokio::test]
async fn gates_person_commands_outside_read_only_mode_reach_the_handler() {
    for (path, operation) in PERSON_COMMANDS {
        let fixture = fixture();
        fixture.seed_account(PERSON_NUMBER, Role::Administrator, PASSWORD, false);
        let session = fixture.session_of(PERSON_NUMBER);
        let router = router_with_person_probes(&fixture);

        let reply = post_fields(&router, path, Some(&session), &[], "a=b").await;

        assert_eq!(reply.status, StatusCode::OK, "{operation}: {}", reply.body);
        assert_eq!(reply.body, REACHED, "{operation}");
    }
}

#[tokio::test]
async fn gates_report_in_read_only_mode_applies_with_its_lease() {
    let fixture = read_only_fixture();
    let router = router_of(&fixture);
    let body = json!({
        "run_id": RUN_ID,
        "seq": 1,
        "machines": [{
            "code": "M7",
            "state": "ready_for_changeover",
            "loaded": { "reference_number": "r-100", "version": 2, "content_sha256": ZERO_HASH },
            "claim": null
        }]
    })
    .to_string();

    let reply = send_as(&router, "plc-m12", "/adapter/v1/reports", &body).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let answer = parsed(&reply);
    assert_eq!(answer["machines"][0]["machine_code"], "M7");
    assert_eq!(answer["machines"][0]["entry_result"], Value::Null);
    assert_eq!(fixture.store.state().login_attempt_count(), 1);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn gates_result_in_read_only_mode_applies_and_writes_its_audit_entry() {
    let fixture = read_only_fixture();
    fixture.store.seed_load_request(&claimed_request());
    let router = router_of(&fixture);
    let body = json!({ "outcome": "succeeded", "content_sha256": ZERO_HASH }).to_string();

    let reply = send_as(&router, "plc-m12", &result_path(), &body).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(parsed(&reply), json!({ "outcome": "succeeded" }));
    assert_eq!(fixture.store.audit_entries().len(), 1);
    assert_eq!(fixture.store.state().login_attempt_count(), 1);
}
