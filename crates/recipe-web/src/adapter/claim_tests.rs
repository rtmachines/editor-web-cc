//! Tests of `POST /adapter/v1/load-requests/{request_id}/claim` (task 7.7 of `machine-link`,
//! design D4 and D7, ADR-0227, `api.md` sections 7.7, 10.2, 10.5, and 10.6).
//!
//! The data comes from `seed_plant`: the live machine `M7` with the recipe `R-100`, its approved
//! version 2 and its draft version 3, and the archived machine `M12`. The adapter account is
//! `plc-m12`, an `ExportClient`. The person account `user1` is an Administrator.

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use jsonschema::Validator;
use recipe_app::ports::LoadRequestRow;
use recipe_domain::audit::SecurityEventKind;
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

use crate::pages::test_helpers::payloads;
use crate::routes::{assemble, table};
use crate::test_support::plant::{APPROVED_ID, DRAFT_ID, M7_ID, M12_ID};
use crate::test_support::{Fixture, PEER, Reply, call, capture_logs, request};

/// The password of the adapter account.
const PASSWORD: &str = "adapt3r-s3cret";
/// The number of the adapter account `plc-m12`.
const ADAPTER_NUMBER: u8 = 9;
/// The hash of the seeded approved version 2 of `R-100` (the memory seed gives the zero hash).
const ZERO_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";
/// The clock of the fixture starts at this Unix second (`test_support.rs`).
const NOW_SECONDS: i64 = 1_000_000;
/// The path of the schema of the claim answer.
const ANSWER_SCHEMA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/adapter-v1-claim-answer.schema.json"
);
/// The id of the request that most tests use.
const REQUEST: u128 = 5;
/// A synthetic secret in an extra field. No answer and no log line can hold it.
const SECRET: &str = "s3cr3t-t0ken-for-the-claim-test";

/// A fixture with the plant data, the adapter account, and the person account `user1`.
fn fixture() -> Fixture {
    let fixture = Fixture::new();
    fixture.seed_plant();
    fixture.seed_account_as(
        "plc-m12",
        ADAPTER_NUMBER,
        (Role::ExportClient, PASSWORD),
        false,
    );
    fixture.seed_account(1, Role::Administrator, PASSWORD, false);
    fixture
}

/// The router over the real table. The claim needs no store of the link state.
fn router_of(fixture: &Fixture) -> Router {
    assemble(fixture.state.clone(), table(), Router::new()).layer(MockConnectInfo(PEER))
}

fn authorization(login: &str) -> String {
    format!("Basic {}", STANDARD.encode(format!("{login}:{PASSWORD}")))
}

fn claim_path(id: &str) -> String {
    format!("/adapter/v1/load-requests/{id}/claim")
}

fn path_of(number: u128) -> String {
    claim_path(&Uuid::from_u128(number).to_string())
}

/// Send `POST` to `path` with the extra `headers` and the text `body`.
async fn send_text(router: &Router, path: &str, headers: &[(&str, &str)], body: &str) -> Reply {
    let mut builder = request(Method::POST, path).header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    call(router, builder.body(Body::from(body.to_owned())).unwrap()).await
}

/// Send the empty object as the adapter account.
async fn as_adapter(router: &Router, path: &str) -> Reply {
    let header = authorization("plc-m12");
    send_text(router, path, &[("authorization", &header)], "{}").await
}

fn parsed(reply: &Reply) -> Value {
    serde_json::from_str(&reply.body).expect("the body is JSON")
}

fn code_of(reply: &Reply) -> String {
    parsed(reply)["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn at(seconds: i64) -> Timestamp {
    let instant = NOW_SECONDS.checked_add(seconds).unwrap();
    Timestamp::from(OffsetDateTime::from_unix_timestamp(instant).unwrap())
}

/// A request of `M7` for the approved version 2 of `R-100` in the stored state `state`.
fn load_request(number: u128, state: LoadRequestState) -> LoadRequestRow {
    LoadRequestRow {
        id: LoadRequestId::from(Uuid::from_u128(number)),
        machine: MachineId::from(M7_ID),
        version: RecipeVersionId::from(APPROVED_ID),
        content_sha256: Sha256::from([0_u8; 32]),
        requested_by: UserId::from(Uuid::from_u128(1)),
        requested_at: at(-100),
        claim_deadline: at(600),
        state,
        claimed_by: None,
        claimed_at: None,
        result_deadline: None,
        ended_at: None,
        released_by: None,
        released_at: None,
        reported_at: None,
        received: None,
        outcome: None,
    }
}

/// The request that the account with the number `by` claimed.
fn claimed_request(number: u128, by: u128) -> LoadRequestRow {
    LoadRequestRow {
        claimed_by: Some(UserId::from(Uuid::from_u128(by))),
        claimed_at: Some(at(-50)),
        result_deadline: Some(at(300)),
        ..load_request(number, LoadRequestState::Claimed)
    }
}

fn seed(fixture: &Fixture, row: &LoadRequestRow) {
    fixture.store.seed_load_request(row);
}

fn assert_matches_answer_schema(answer: &Value) {
    let text = std::fs::read_to_string(ANSWER_SCHEMA).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let validator: Validator = jsonschema::draft202012::options()
        .should_validate_formats(true)
        .build(&schema)
        .unwrap();
    let failures: Vec<String> = validator
        .iter_errors(answer)
        .map(|error| format!("{} {}", error.instance_path(), error.kind().keyword()))
        .collect();
    assert!(failures.is_empty(), "{answer}: {failures:?}");
}

fn assert_json_error(reply: &Reply, status: StatusCode, code: ErrorCode) {
    assert_eq!(reply.status, status, "{}", reply.body);
    assert_eq!(code_of(reply), code.as_str(), "{}", reply.body);
    assert!(
        reply.header("content-type").starts_with("application/json"),
        "{}",
        reply.header("content-type")
    );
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
async fn adapter_claim_without_authorization_gives_401_with_the_adapter_challenge() {
    let fixture = fixture();
    seed(&fixture, &load_request(REQUEST, LoadRequestState::Pending));
    let router = router_of(&fixture);

    let reply = send_text(&router, &path_of(REQUEST), &[], "{}").await;

    assert_json_error(&reply, StatusCode::UNAUTHORIZED, ErrorCode::WEB_012);
    assert_eq!(
        reply.header("www-authenticate"),
        "RecipeAdapter realm=\"adapter\""
    );
}

#[tokio::test]
async fn adapter_claim_cross_site_request_gives_403_before_the_basic_check() {
    let fixture = fixture();
    seed(&fixture, &load_request(REQUEST, LoadRequestState::Pending));
    let router = router_of(&fixture);
    let header = authorization("plc-m12");

    let reply = send_text(
        &router,
        &path_of(REQUEST),
        &[("sec-fetch-site", "cross-site"), ("authorization", &header)],
        "{}",
    )
    .await;

    assert_json_error(&reply, StatusCode::FORBIDDEN, ErrorCode::WEB_007);
    assert_eq!(fixture.store.state().login_attempt_count(), 0);
    let events = fixture.sink.events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind(), SecurityEventKind::CsrfRejected);
    assert_eq!(audit_count(&fixture), 0);
}

#[tokio::test]
async fn adapter_claim_htmx_request_with_the_panel_target_gives_403() {
    let fixture = fixture();
    seed(&fixture, &load_request(REQUEST, LoadRequestState::Pending));
    let router = router_of(&fixture);
    let header = authorization("plc-m12");
    let headers = [
        ("authorization", header.as_str()),
        ("hx-request", "true"),
        ("hx-target", "machine-link-panel"),
    ];

    let reply = send_text(&router, &path_of(REQUEST), &headers, "{}").await;

    assert_json_error(&reply, StatusCode::FORBIDDEN, ErrorCode::WEB_007);
    assert_eq!(audit_count(&fixture), 0);
}

#[tokio::test]
async fn adapter_claim_person_account_gives_401_e_idn_003() {
    let fixture = fixture();
    seed(&fixture, &load_request(REQUEST, LoadRequestState::Pending));
    let router = router_of(&fixture);
    let header = authorization("user1");

    let reply = send_text(
        &router,
        &path_of(REQUEST),
        &[("authorization", &header)],
        "{}",
    )
    .await;

    assert_json_error(&reply, StatusCode::UNAUTHORIZED, ErrorCode::IDN_003);
    assert_eq!(audit_count(&fixture), 0);
}

fn audit_count(fixture: &Fixture) -> usize {
    fixture.store.audit_entries().len()
}

#[tokio::test]
async fn adapter_claim_of_a_pending_request_gives_200_with_the_request_and_its_deadline() {
    let fixture = fixture();
    seed(&fixture, &load_request(REQUEST, LoadRequestState::Pending));
    let router = router_of(&fixture);

    let reply = as_adapter(&router, &path_of(REQUEST)).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(reply.header("content-type").starts_with("application/json"));
    assert_eq!(reply.header("cache-control"), "no-store");
    assert!(
        reply
            .headers
            .keys()
            .all(|name| !name.as_str().starts_with("hx-"))
    );
    let answer = parsed(&reply);
    assert_matches_answer_schema(&answer);
    assert_eq!(answer["request_id"], Uuid::from_u128(REQUEST).to_string());
    assert_eq!(answer["machine_code"], "M7");
    assert_eq!(answer["reference_number"], "R-100");
    assert_eq!(answer["version"], 2);
    assert_eq!(answer["content_sha256"], ZERO_HASH);
    assert_eq!(
        answer["document"],
        "/export/v1/machines/M7/recipes/R-100/approved"
    );
    // 1_000_120 seconds after the epoch, whole seconds, suffix Z.
    assert_eq!(answer["result_deadline"], "1970-01-12T13:48:40Z");
    assert_eq!(answer.as_object().unwrap().len(), 7, "{answer}");
    assert_eq!(audit_count(&fixture), 1);
    // One Basic check ran.
    assert_eq!(fixture.store.state().login_attempt_count(), 1);
}

#[tokio::test]
async fn adapter_claim_repeated_by_the_same_account_gives_the_same_answer() {
    let fixture = fixture();
    seed(&fixture, &load_request(REQUEST, LoadRequestState::Pending));
    let router = router_of(&fixture);
    let first = as_adapter(&router, &path_of(REQUEST)).await;

    let second = as_adapter(&router, &path_of(REQUEST)).await;

    assert_eq!(second.status, StatusCode::OK, "{}", second.body);
    assert_eq!(parsed(&second), parsed(&first));
    assert_eq!(audit_count(&fixture), 1);
}

#[tokio::test]
async fn adapter_claim_of_a_request_that_this_account_holds_gives_its_stored_deadline() {
    let fixture = fixture();
    seed(
        &fixture,
        &claimed_request(REQUEST, u128::from(ADAPTER_NUMBER)),
    );
    let router = router_of(&fixture);

    let reply = as_adapter(&router, &path_of(REQUEST)).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let answer = parsed(&reply);
    assert_matches_answer_schema(&answer);
    // 1_000_300 seconds after the epoch.
    assert_eq!(answer["result_deadline"], "1970-01-12T13:51:40Z");
}

#[tokio::test]
async fn adapter_claim_gives_the_status_of_each_rule_as_json() {
    let archived = LoadRequestRow {
        machine: MachineId::from(M12_ID),
        ..load_request(REQUEST, LoadRequestState::Pending)
    };
    let not_approved = LoadRequestRow {
        version: RecipeVersionId::from(DRAFT_ID),
        ..load_request(REQUEST, LoadRequestState::Pending)
    };
    let overdue = LoadRequestRow {
        claim_deadline: at(-1),
        ..load_request(REQUEST, LoadRequestState::Pending)
    };
    let cases = [
        (
            "claimed by another account",
            claimed_request(REQUEST, 1),
            StatusCode::CONFLICT,
            ErrorCode::LNK_006,
        ),
        (
            "cancelled",
            load_request(REQUEST, LoadRequestState::Cancelled),
            StatusCode::CONFLICT,
            ErrorCode::LNK_006,
        ),
        (
            "past the claim deadline",
            overdue,
            StatusCode::CONFLICT,
            ErrorCode::LNK_005,
        ),
        (
            "archived machine",
            archived,
            StatusCode::CONFLICT,
            ErrorCode::PLT_010,
        ),
        (
            "version not approved",
            not_approved,
            StatusCode::CONFLICT,
            ErrorCode::LNK_014,
        ),
    ];
    for (name, row, status, code) in cases {
        let fixture = fixture();
        seed(&fixture, &row);
        let router = router_of(&fixture);

        let reply = as_adapter(&router, &path_of(REQUEST)).await;

        assert_json_error(&reply, status, code);
        assert!(
            parsed(&reply).get("path").is_none(),
            "{name}: {}",
            reply.body
        );
        assert_eq!(audit_count(&fixture), 0, "{name}: nothing changes");
    }
}

#[tokio::test]
async fn adapter_claim_a_malformed_and_an_unknown_request_id_give_404_e_lnk_004() {
    let fixture = fixture();
    // The id holds hexadecimal letters, so its upper-case text differs from its canonical text.
    let lettered = 0xab_u128;
    seed(&fixture, &load_request(lettered, LoadRequestState::Pending));
    let router = router_of(&fixture);
    let upper = Uuid::from_u128(lettered).to_string().to_uppercase();
    let simple = Uuid::from_u128(lettered).simple().to_string();
    let unknown = path_of(77);
    let paths = [
        claim_path("not-a-uuid"),
        claim_path("5"),
        claim_path(&upper),
        claim_path(&simple),
        claim_path("%ff"),
        unknown,
    ];
    for path in paths {
        let reply = as_adapter(&router, &path).await;

        assert_json_error(&reply, StatusCode::NOT_FOUND, ErrorCode::LNK_004);
        assert!(
            parsed(&reply).get("path").is_none(),
            "{path}: {}",
            reply.body
        );
    }
    // The canonical text of the same id claims.
    let reply = as_adapter(&router, &path_of(lettered)).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(audit_count(&fixture), 1);
}

#[tokio::test]
async fn adapter_claim_body_other_than_the_empty_object_gives_422_with_the_root_path() {
    let fixture = fixture();
    seed(&fixture, &load_request(REQUEST, LoadRequestState::Pending));
    let router = router_of(&fixture);
    let header = authorization("plc-m12");

    for text in [r#"{"a":1}"#, "[]", "{", ""] {
        let reply = send_text(
            &router,
            &path_of(REQUEST),
            &[("authorization", &header)],
            text,
        )
        .await;

        assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_009);
        assert_eq!(parsed(&reply)["path"], "$", "{text}");
    }
    assert_eq!(audit_count(&fixture), 0);
}

#[tokio::test]
async fn adapter_claim_xss_corpus_and_a_secret_in_an_extra_field_give_422_without_echo() {
    let fixture = fixture();
    seed(&fixture, &load_request(REQUEST, LoadRequestState::Pending));
    let router = router_of(&fixture);
    let header = authorization("plc-m12");
    let (logs, _guard) = capture_logs();
    let mut texts: Vec<(String, String)> = Vec::new();
    for payload in payloads() {
        texts.push((payload.clone(), json!({ "extra": payload }).to_string()));
        texts.push((payload.clone(), json!({ payload.clone(): 1 }).to_string()));
    }
    texts.push((SECRET.to_owned(), json!({ "extra": SECRET }).to_string()));
    texts.push((SECRET.to_owned(), json!({ SECRET: SECRET }).to_string()));

    for (sent, text) in &texts {
        let reply = send_text(
            &router,
            &path_of(REQUEST),
            &[("authorization", &header)],
            text,
        )
        .await;

        assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_009);
        assert_eq!(parsed(&reply)["path"], "$", "{text}");
        assert!(
            !reply.body.contains(sent.as_str()),
            "{sent:?}: {}",
            reply.body
        );
    }

    assert_eq!(audit_count(&fixture), 0);
    let log = logs.text();
    assert!(!log.contains(SECRET), "{log}");
    for payload in payloads() {
        assert!(!log.contains(payload.as_str()), "{payload:?}: {log}");
    }
}
