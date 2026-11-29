//! Tests of `POST /adapter/v1/load-requests/{request_id}/result` (task 7.8 of `machine-link`,
//! design D4, D7, D8, and D12, ADR-0227, `api.md` sections 10.2, 10.3, and 10.7).
//!
//! The data comes from `seed_plant`: the live machine `M7` with the approved version 2 of `R-100`
//! and the archived machine `M12`. The adapter account is `plc-m12`, an `ExportClient`, with the
//! user number 9. The person account `user1` is an Administrator.

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use jsonschema::Validator;
use recipe_app::ports::{
    Isolation, LoadRequestRow, LoadResultBody, StoredOutcome, Transaction as _,
};
use recipe_domain::audit::SecurityEventKind;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::{Role, UserId};
use recipe_domain::machine_link::{
    LoadFailureReason, LoadRequestId, LoadRequestState, VendorCode, WrittenExtent,
};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeVersionId;
use recipe_domain::timestamp::Timestamp;
use serde_json::{Value, json};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::pages::test_helpers::payloads;
use crate::routes::{assemble, table};
use crate::test_support::plant::{APPROVED_ID, M7_ID, M12_ID};
use crate::test_support::{Fixture, PEER, Reply, call, capture_logs, request};

/// The password of the adapter account.
const PASSWORD: &str = "adapt3r-s3cret";
/// The number of the adapter account `plc-m12`.
const ADAPTER_NUMBER: u8 = 9;
/// The hash of the seeded approved version 2 of `R-100` (the memory seed gives the zero hash).
const ZERO_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";
/// Another hash of 64 digits.
const OTHER_HASH: &str = "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf";
/// The clock of the fixture starts at this Unix second (`test_support.rs`).
const NOW_SECONDS: i64 = 1_000_000;
/// The path of the schema of the result answer.
const ANSWER_SCHEMA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/adapter-v1-result-answer.schema.json"
);
/// The path of the schema of the result request.
const REQUEST_SCHEMA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/adapter-v1-result-request.schema.json"
);
/// The id of the request that most tests use.
const REQUEST: u128 = 5;
/// A synthetic secret in an extra field. No answer and no log line can hold it.
const SECRET: &str = "s3cr3t-t0ken-for-the-result-test";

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

/// The router over the real table. The result needs no store of the link state.
fn router_of(fixture: &Fixture) -> Router {
    assemble(fixture.state.clone(), table(), Router::new()).layer(MockConnectInfo(PEER))
}

fn authorization(login: &str) -> String {
    format!("Basic {}", STANDARD.encode(format!("{login}:{PASSWORD}")))
}

fn result_path(id: &str) -> String {
    format!("/adapter/v1/load-requests/{id}/result")
}

fn path_of(number: u128) -> String {
    result_path(&Uuid::from_u128(number).to_string())
}

/// Send `POST` to `path` with the extra `headers` and the text `body`.
async fn send_text(router: &Router, path: &str, headers: &[(&str, &str)], body: &str) -> Reply {
    let mut builder = request(Method::POST, path).header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    call(router, builder.body(Body::from(body.to_owned())).unwrap()).await
}

/// Send the text `body` as the adapter account.
async fn as_adapter(router: &Router, path: &str, body: &str) -> Reply {
    let header = authorization("plc-m12");
    send_text(router, path, &[("authorization", &header)], body).await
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

/// The request that this adapter account claimed.
fn own_claim(number: u128) -> LoadRequestRow {
    claimed_request(number, u128::from(ADAPTER_NUMBER))
}

fn seed(fixture: &Fixture, row: &LoadRequestRow) {
    fixture.store.seed_load_request(row);
}

fn audit_count(fixture: &Fixture) -> usize {
    fixture.store.audit_entries().len()
}

fn validator_of(path: &str) -> Validator {
    let text = std::fs::read_to_string(path).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    jsonschema::draft202012::options()
        .should_validate_formats(true)
        .build(&schema)
        .unwrap()
}

fn schema_failures(path: &str, value: &Value) -> Vec<String> {
    validator_of(path)
        .iter_errors(value)
        .map(|error| format!("{} {}", error.instance_path(), error.kind().keyword()))
        .collect()
}

fn assert_matches_answer_schema(answer: &Value) {
    let failures = schema_failures(ANSWER_SCHEMA, answer);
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

fn succeeded_body(hash: &str) -> String {
    json!({ "outcome": "succeeded", "content_sha256": hash }).to_string()
}

fn failed_body() -> String {
    json!({
        "outcome": "failed",
        "reason": "interlock_refused",
        "written": "none",
        "vendor_code": 1793
    })
    .to_string()
}

#[tokio::test]
async fn adapter_result_guard_and_basic_check_refuse_before_the_handler() {
    let body = succeeded_body(ZERO_HASH);
    let person = authorization("user1");
    let adapter = authorization("plc-m12");
    let cases = [
        (
            "no header",
            vec![],
            StatusCode::UNAUTHORIZED,
            ErrorCode::WEB_012,
        ),
        (
            "cross-site",
            vec![
                ("sec-fetch-site", "cross-site"),
                ("authorization", &adapter),
            ],
            StatusCode::FORBIDDEN,
            ErrorCode::WEB_007,
        ),
        (
            "htmx panel target",
            vec![
                ("authorization", &adapter),
                ("hx-request", "true"),
                ("hx-target", "machine-link-panel"),
            ],
            StatusCode::FORBIDDEN,
            ErrorCode::WEB_007,
        ),
        (
            "person account",
            vec![("authorization", &person)],
            StatusCode::UNAUTHORIZED,
            ErrorCode::IDN_003,
        ),
    ];
    for (name, headers, status, code) in cases {
        let fixture = fixture();
        seed(&fixture, &own_claim(REQUEST));
        let router = router_of(&fixture);

        let reply = send_text(&router, &path_of(REQUEST), &headers, &body).await;

        assert_json_error(&reply, status, code);
        assert_eq!(audit_count(&fixture), 0, "{name}");
    }
}

#[tokio::test]
async fn adapter_result_succeeded_with_the_request_hash_gives_the_stored_success() {
    let fixture = fixture();
    seed(&fixture, &own_claim(REQUEST));
    let router = router_of(&fixture);
    let body = succeeded_body(ZERO_HASH);
    assert!(schema_failures(REQUEST_SCHEMA, &serde_json::from_str(&body).unwrap()).is_empty());

    let reply = as_adapter(&router, &path_of(REQUEST), &body).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(reply.header("content-type").starts_with("application/json"));
    assert_eq!(reply.header("cache-control"), "no-store");
    let answer = parsed(&reply);
    assert_matches_answer_schema(&answer);
    assert_eq!(answer, json!({ "outcome": "succeeded" }));
    assert_eq!(audit_count(&fixture), 1);
    assert_eq!(fixture.store.state().login_attempt_count(), 1);
}

#[tokio::test]
async fn adapter_result_failed_gives_reason_and_written_and_no_vendor_code() {
    let fixture = fixture();
    seed(&fixture, &own_claim(REQUEST));
    let router = router_of(&fixture);
    let body = failed_body();
    assert!(schema_failures(REQUEST_SCHEMA, &serde_json::from_str(&body).unwrap()).is_empty());

    let reply = as_adapter(&router, &path_of(REQUEST), &body).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let answer = parsed(&reply);
    assert_matches_answer_schema(&answer);
    assert_eq!(
        answer,
        json!({ "outcome": "failed", "reason": "interlock_refused", "written": "none" })
    );
    assert_eq!(audit_count(&fixture), 1);
}

#[tokio::test]
async fn adapter_result_succeeded_with_another_hash_gives_failed_hash_mismatch() {
    let fixture = fixture();
    seed(&fixture, &own_claim(REQUEST));
    let router = router_of(&fixture);

    let reply = as_adapter(&router, &path_of(REQUEST), &succeeded_body(OTHER_HASH)).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let answer = parsed(&reply);
    assert_matches_answer_schema(&answer);
    assert_eq!(
        answer,
        json!({ "outcome": "failed", "reason": "hash_mismatch", "written": "all" })
    );
}

/// The claimed request of this account with an `ended_at` that no claimed request has.
///
/// The use case builds a stored outcome that fits its body, so no body gives `E-LNK-035`. A row
/// that breaks the rule of the trigger `load_request_transition` makes the memory trigger refuse
/// the write, like the contract case of `recipe-db` (`load_request_result`).
fn claim_with_end_time(number: u128) -> LoadRequestRow {
    LoadRequestRow {
        ended_at: Some(at(-10)),
        ..own_claim(number)
    }
}

/// Read the stored request `number` through the port, like the contract cases of `recipe-db`.
async fn stored_request(fixture: &Fixture, number: u128) -> Option<LoadRequestRow> {
    let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();
    tx.machine_link_reads()
        .load_request(LoadRequestId::from(Uuid::from_u128(number)))
        .await
        .unwrap()
}

#[tokio::test]
async fn adapter_result_a_row_that_breaks_the_result_rule_gives_422_e_lnk_035_and_writes_nothing() {
    let fixture = fixture();
    let row = claim_with_end_time(REQUEST);
    seed(&fixture, &row);
    let router = router_of(&fixture);

    let reply = as_adapter(&router, &path_of(REQUEST), &succeeded_body(ZERO_HASH)).await;

    assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_035);
    let body = parsed(&reply);
    assert!(body.get("path").is_none(), "{}", reply.body);
    assert_eq!(
        body["message"], "Wynik lub czas zakończenia żądania wgrania nie pasuje do jego stanu.",
        "{}",
        reply.body
    );
    assert_eq!(stored_request(&fixture, REQUEST).await, Some(row));
    assert_eq!(audit_count(&fixture), 0);
}

#[tokio::test]
async fn adapter_result_after_the_deadline_and_after_a_release_still_applies() {
    let overdue = LoadRequestRow {
        result_deadline: Some(at(-1)),
        ..own_claim(REQUEST)
    };
    let released = LoadRequestRow {
        released_by: Some(UserId::from(Uuid::from_u128(1))),
        released_at: Some(at(-10)),
        state: LoadRequestState::Released,
        ..own_claim(REQUEST)
    };
    for (name, row) in [("overdue", overdue), ("released", released)] {
        let fixture = fixture();
        seed(&fixture, &row);
        let router = router_of(&fixture);

        let reply = as_adapter(&router, &path_of(REQUEST), &succeeded_body(ZERO_HASH)).await;

        assert_eq!(reply.status, StatusCode::OK, "{name}: {}", reply.body);
        assert_eq!(parsed(&reply), json!({ "outcome": "succeeded" }), "{name}");
        assert_eq!(audit_count(&fixture), 1, "{name}");
    }
}

#[tokio::test]
async fn adapter_result_an_equal_body_again_gives_the_stored_outcome_and_writes_nothing() {
    let fixture = fixture();
    seed(&fixture, &own_claim(REQUEST));
    let router = router_of(&fixture);
    // The stored outcome of this body is `hash_mismatch`, so the repeat compares the received body.
    let body = succeeded_body(OTHER_HASH);
    let first = as_adapter(&router, &path_of(REQUEST), &body).await;

    let second = as_adapter(&router, &path_of(REQUEST), &body).await;

    assert_eq!(second.status, StatusCode::OK, "{}", second.body);
    assert_eq!(parsed(&second), parsed(&first));
    assert_eq!(audit_count(&fixture), 1);
}

#[tokio::test]
async fn adapter_result_a_second_body_that_differs_gives_409_e_lnk_007() {
    let fixture = fixture();
    seed(&fixture, &own_claim(REQUEST));
    let router = router_of(&fixture);
    let first = as_adapter(&router, &path_of(REQUEST), &succeeded_body(ZERO_HASH)).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);

    let second = as_adapter(&router, &path_of(REQUEST), &failed_body()).await;

    assert_json_error(&second, StatusCode::CONFLICT, ErrorCode::LNK_007);
    assert!(parsed(&second).get("path").is_none(), "{}", second.body);
    assert_eq!(audit_count(&fixture), 1);
}

#[tokio::test]
async fn adapter_result_gives_the_status_of_each_rule_as_json() {
    let stored = LoadRequestRow {
        state: LoadRequestState::Succeeded,
        reported_at: Some(at(-5)),
        received: Some(LoadResultBody::Failed {
            reason: LoadFailureReason::Other,
            written: WrittenExtent::Unknown,
            vendor_code: VendorCode::parse(7).ok(),
        }),
        outcome: Some(StoredOutcome::Succeeded),
        ..own_claim(REQUEST)
    };
    let cases = [
        (
            "pending",
            load_request(REQUEST, LoadRequestState::Pending),
            StatusCode::CONFLICT,
            ErrorCode::LNK_008,
        ),
        (
            "cancelled",
            load_request(REQUEST, LoadRequestState::Cancelled),
            StatusCode::CONFLICT,
            ErrorCode::LNK_008,
        ),
        (
            "expired",
            load_request(REQUEST, LoadRequestState::Expired),
            StatusCode::CONFLICT,
            ErrorCode::LNK_008,
        ),
        (
            "claimed by another account",
            claimed_request(REQUEST, 1),
            StatusCode::CONFLICT,
            ErrorCode::LNK_013,
        ),
        (
            "other result stored",
            stored,
            StatusCode::CONFLICT,
            ErrorCode::LNK_007,
        ),
    ];
    for (name, row, status, code) in cases {
        let fixture = fixture();
        seed(&fixture, &row);
        let router = router_of(&fixture);
        let audits = audit_count(&fixture);

        let reply = as_adapter(&router, &path_of(REQUEST), &succeeded_body(ZERO_HASH)).await;

        assert_json_error(&reply, status, code);
        assert!(
            parsed(&reply).get("path").is_none(),
            "{name}: {}",
            reply.body
        );
        assert_eq!(audit_count(&fixture), audits, "{name}: nothing changes");
    }
}

#[tokio::test]
async fn adapter_result_a_request_of_an_archived_machine_still_gets_its_result() {
    let fixture = fixture();
    seed(
        &fixture,
        &LoadRequestRow {
            machine: MachineId::from(M12_ID),
            ..own_claim(REQUEST)
        },
    );
    let router = router_of(&fixture);

    let reply = as_adapter(&router, &path_of(REQUEST), &succeeded_body(ZERO_HASH)).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
}

#[tokio::test]
async fn adapter_result_a_malformed_and_an_unknown_request_id_give_404_e_lnk_004() {
    let fixture = fixture();
    // The id holds hexadecimal letters, so its upper-case text differs from its canonical text.
    let lettered = 0xab_u128;
    seed(&fixture, &own_claim(lettered));
    let router = router_of(&fixture);
    let upper = Uuid::from_u128(lettered).to_string().to_uppercase();
    let simple = Uuid::from_u128(lettered).simple().to_string();
    let paths = [
        result_path("not-a-uuid"),
        result_path("5"),
        result_path(&upper),
        result_path(&simple),
        result_path("%ff"),
        path_of(77),
    ];
    for path in paths {
        let reply = as_adapter(&router, &path, &succeeded_body(ZERO_HASH)).await;

        assert_json_error(&reply, StatusCode::NOT_FOUND, ErrorCode::LNK_004);
        assert!(
            parsed(&reply).get("path").is_none(),
            "{path}: {}",
            reply.body
        );
    }
    // The canonical text of the same id takes the result.
    let reply = as_adapter(&router, &path_of(lettered), &succeeded_body(ZERO_HASH)).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(audit_count(&fixture), 1);
}

/// The sha256 text with one digit replaced.
fn hash_with(position: usize, digit: char) -> String {
    let mut text = ZERO_HASH.to_owned();
    text.replace_range(position..=position, &digit.to_string());
    text
}

#[tokio::test]
async fn adapter_result_a_bad_body_gives_422_with_the_path_and_stores_nothing() {
    let sha63 = &ZERO_HASH[1..];
    let sha65 = format!("{ZERO_HASH}0");
    let cases: Vec<(&str, String, &str)> = vec![
        ("empty object", "{}".to_owned(), "$.outcome"),
        ("array", "[]".to_owned(), "$"),
        ("syntax", "{".to_owned(), "$"),
        ("empty text", String::new(), "$"),
        (
            "unknown outcome",
            json!({ "outcome": "done" }).to_string(),
            "$.outcome",
        ),
        (
            "outcome is no text",
            json!({ "outcome": 1 }).to_string(),
            "$.outcome",
        ),
        (
            "succeeded without hash",
            json!({ "outcome": "succeeded" }).to_string(),
            "$.content_sha256",
        ),
        (
            "hash of 63 digits",
            succeeded_body(sha63),
            "$.content_sha256",
        ),
        ("hash of 65 digits", succeeded_body(&sha65), "$.content_sha256"),
        (
            "hash with G",
            succeeded_body(&hash_with(10, 'G')),
            "$.content_sha256",
        ),
        (
            "hash in upper case",
            succeeded_body(&hash_with(10, 'A')),
            "$.content_sha256",
        ),
        (
            "hash is no text",
            json!({ "outcome": "succeeded", "content_sha256": 1 }).to_string(),
            "$.content_sha256",
        ),
        (
            "succeeded with a reason",
            json!({ "outcome": "succeeded", "content_sha256": ZERO_HASH, "reason": "other" })
                .to_string(),
            "$",
        ),
        (
            "succeeded with a vendor code",
            json!({ "outcome": "succeeded", "content_sha256": ZERO_HASH, "vendor_code": 1 })
                .to_string(),
            "$",
        ),
        (
            "failed with a hash",
            json!({
                "outcome": "failed", "reason": "other", "written": "none",
                "content_sha256": ZERO_HASH
            })
            .to_string(),
            "$",
        ),
        (
            "failed without reason",
            json!({ "outcome": "failed", "written": "none" }).to_string(),
            "$.reason",
        ),
        (
            "failed without written",
            json!({ "outcome": "failed", "reason": "other" }).to_string(),
            "$.written",
        ),
        (
            "reason set only by the editor",
            json!({ "outcome": "failed", "reason": "hash_mismatch", "written": "all" })
                .to_string(),
            "$.reason",
        ),
        (
            "unknown written",
            json!({ "outcome": "failed", "reason": "other", "written": "some" }).to_string(),
            "$.written",
        ),
        (
            "negative vendor code",
            r#"{"outcome":"failed","reason":"other","written":"none","vendor_code":-1}"#.to_owned(),
            "$.vendor_code",
        ),
        (
            "vendor code above u32",
            r#"{"outcome":"failed","reason":"other","written":"none","vendor_code":4294967296}"#
                .to_owned(),
            "$.vendor_code",
        ),
        (
            "vendor code with a fraction",
            r#"{"outcome":"failed","reason":"other","written":"none","vendor_code":1.5}"#
                .to_owned(),
            "$.vendor_code",
        ),
        (
            "vendor code with a zero fraction",
            r#"{"outcome":"failed","reason":"other","written":"none","vendor_code":1793.0}"#
                .to_owned(),
            "$.vendor_code",
        ),
        (
            "vendor code with an exponent",
            r#"{"outcome":"failed","reason":"other","written":"none","vendor_code":1.793e3}"#
                .to_owned(),
            "$.vendor_code",
        ),
        (
            "vendor code as text",
            json!({ "outcome": "failed", "reason": "other", "written": "none", "vendor_code": "1" })
                .to_string(),
            "$.vendor_code",
        ),
        (
            "vendor code null",
            r#"{"outcome":"failed","reason":"other","written":"none","vendor_code":null}"#
                .to_owned(),
            "$.vendor_code",
        ),
        (
            "repeated outcome",
            format!(r#"{{"outcome":"succeeded","outcome":"succeeded","content_sha256":"{ZERO_HASH}"}}"#),
            "$",
        ),
    ];
    let fixture = fixture();
    seed(&fixture, &own_claim(REQUEST));
    let router = router_of(&fixture);
    for (name, body, path) in &cases {
        let reply = as_adapter(&router, &path_of(REQUEST), body).await;

        assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_009);
        assert_eq!(parsed(&reply)["path"], *path, "{name}: {body}");
    }
    assert_eq!(audit_count(&fixture), 0, "nothing is stored");
    // The request still takes its first result.
    let reply = as_adapter(&router, &path_of(REQUEST), &succeeded_body(ZERO_HASH)).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
}

#[tokio::test]
async fn adapter_result_the_bounds_of_the_vendor_code_apply() {
    for code in ["0", "4294967295"] {
        let fixture = fixture();
        seed(&fixture, &own_claim(REQUEST));
        let router = router_of(&fixture);
        let body = format!(
            r#"{{"outcome":"failed","reason":"write_failed","written":"partial","vendor_code":{code}}}"#
        );

        let reply = as_adapter(&router, &path_of(REQUEST), &body).await;

        assert_eq!(reply.status, StatusCode::OK, "{code}: {}", reply.body);
        assert_matches_answer_schema(&parsed(&reply));
        // The same body again compares equal with the stored body, so the vendor code was kept.
        let again = as_adapter(&router, &path_of(REQUEST), &body).await;
        assert_eq!(again.status, StatusCode::OK, "{code}: {}", again.body);
        assert_eq!(audit_count(&fixture), 1, "{code}");
        let other = body.replace(&format!("\"vendor_code\":{code}"), "\"vendor_code\":5");
        let differs = as_adapter(&router, &path_of(REQUEST), &other).await;
        assert_json_error(&differs, StatusCode::CONFLICT, ErrorCode::LNK_007);
    }
}

#[tokio::test]
async fn adapter_result_xss_corpus_and_a_secret_in_an_extra_field_give_422_without_echo() {
    let fixture = fixture();
    seed(&fixture, &own_claim(REQUEST));
    let router = router_of(&fixture);
    let (logs, _guard) = capture_logs();
    let mut texts: Vec<(String, String)> = Vec::new();
    for payload in payloads() {
        let extra =
            json!({ "outcome": "succeeded", "content_sha256": ZERO_HASH, "extra": payload });
        texts.push((payload.clone(), extra.to_string()));
        texts.push((
            payload.clone(),
            json!({ "outcome": "succeeded", "content_sha256": ZERO_HASH, payload.clone(): 1 })
                .to_string(),
        ));
        texts.push((payload.clone(), succeeded_body(&payload)));
        texts.push((
            payload.clone(),
            json!({ "outcome": "failed", "reason": payload, "written": "none" }).to_string(),
        ));
        texts.push((payload.clone(), json!({ "outcome": payload }).to_string()));
        texts.push((
            payload.clone(),
            json!({ "outcome": "failed", "reason": "other", "written": payload }).to_string(),
        ));
        texts.push((
            payload.clone(),
            json!({
                "outcome": "failed", "reason": "other", "written": "none", "vendor_code": payload
            })
            .to_string(),
        ));
    }
    texts.push((
        SECRET.to_owned(),
        json!({ "outcome": "succeeded", "content_sha256": ZERO_HASH, "extra": SECRET }).to_string(),
    ));
    texts.push((
        SECRET.to_owned(),
        json!({ "outcome": "succeeded", "content_sha256": ZERO_HASH, SECRET: SECRET }).to_string(),
    ));

    for (sent, text) in &texts {
        let reply = as_adapter(&router, &path_of(REQUEST), text).await;

        assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_009);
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

#[tokio::test]
async fn adapter_result_cross_site_event_is_recorded_once() {
    let fixture = fixture();
    seed(&fixture, &own_claim(REQUEST));
    let router = router_of(&fixture);
    let header = authorization("plc-m12");

    let reply = send_text(
        &router,
        &path_of(REQUEST),
        &[("sec-fetch-site", "cross-site"), ("authorization", &header)],
        &succeeded_body(ZERO_HASH),
    )
    .await;

    assert_json_error(&reply, StatusCode::FORBIDDEN, ErrorCode::WEB_007);
    assert_eq!(fixture.store.state().login_attempt_count(), 0);
    let events = fixture.sink.events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind(), SecurityEventKind::CsrfRejected);
}
