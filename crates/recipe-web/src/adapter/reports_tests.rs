//! Tests of `POST /adapter/v1/reports` (task 7.6 of `machine-link`, design D4 and D5,
//! ADR-0227 (q) to (u), `api.md` sections 7.7 and 10.4).
//!
//! The data comes from `seed_plant`: the live machine `M7` with the recipe `R-100` and its
//! approved version 2, and the archived machine `M12`. The adapter account is `plc-m12`, an
//! `ExportClient`. The person account `user1` is an Administrator.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use jsonschema::Validator;
use recipe_app::identity::{
    Argon2Hasher, Argon2Params, HashGate, IdentityContext, IdentitySettings,
};
use recipe_app::ports::LoadRequestRow;
use recipe_domain::audit::SecurityEventKind;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::{KeyRing, Role, UserId};
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeVersionId;
use recipe_domain::timestamp::Timestamp;
use serde_json::{Value, json};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::WebSettings;
use crate::pages::test_helpers::payloads;
use crate::routes::{assemble, table};
use crate::state::WebState;
use crate::test_support::plant::{APPROVED_ID, M7_ID};
use crate::test_support::{Fixture, PEER, Reply, call, request};

/// The path of the report route.
const REPORTS: &str = "/adapter/v1/reports";
/// The password of the adapter account.
const PASSWORD: &str = "adapt3r-s3cret";
/// The number of the adapter account `plc-m12`.
const ADAPTER_NUMBER: u8 = 9;
/// The run of the adapter.
const RUN_ID: &str = "0193a1f0-5b2c-7d4e-8a61-3c9d2e1f4b70";
/// The hash of the seeded approved version 2 of `R-100` (the memory seed gives the zero hash).
const ZERO_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";
/// The clock of the fixture starts at this Unix second (`test_support.rs`).
const NOW_SECONDS: i64 = 1_000_000;
/// The value of `machine_link.report_max_machines` (`reliability.md` section 7.11).
const REPORT_MAX_MACHINES: usize = 32;
/// The key of the login HMAC, as in `test_support.rs`.
const LOGIN_KEY: &str = "0101010101010101010101010101010101010101010101010101010101010101";
/// The key of the pre-session CSRF cookie.
const CSRF_KEY: &str = "0202020202020202020202020202020202020202020202020202020202020202";
/// The path of the schema of the report answer.
const ANSWER_SCHEMA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/adapter-v1-report-answer.schema.json"
);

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

/// The router over the real table and a state that holds the store of the fixture.
fn router_of(fixture: &Fixture) -> Router {
    router_with(fixture, with_store(fixture.state.clone(), fixture))
}

fn with_store(state: WebState, fixture: &Fixture) -> WebState {
    state.with_machine_link_store(Arc::new(fixture.store.clone()))
}

fn router_with(_fixture: &Fixture, state: WebState) -> Router {
    assemble(state, table(), Router::new()).layer(MockConnectInfo(PEER))
}

fn authorization(login: &str) -> String {
    format!("Basic {}", STANDARD.encode(format!("{login}:{PASSWORD}")))
}

/// Send `POST /adapter/v1/reports` with the JSON `body` and the extra `headers`.
async fn send(router: &Router, headers: &[(&str, &str)], body: &Value) -> Reply {
    send_text(router, headers, body.to_string()).await
}

async fn send_text(router: &Router, headers: &[(&str, &str)], body: String) -> Reply {
    let mut builder = request(Method::POST, REPORTS).header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    call(router, builder.body(Body::from(body)).unwrap()).await
}

/// Send the body as the adapter account.
async fn as_adapter(router: &Router, body: &Value) -> Reply {
    let header = authorization("plc-m12");
    send(router, &[("authorization", &header)], body).await
}

fn entry(code: &str) -> Value {
    json!({ "code": code, "state": "running", "loaded": null, "claim": null })
}

fn report(seq: i64, machines: Vec<Value>) -> Value {
    json!({ "run_id": RUN_ID, "seq": seq, "machines": machines })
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
        content_sha256: recipe_domain::export::Sha256::from([0_u8; 32]),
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

/// The request of `M7` that the adapter account `plc-m12` claimed.
fn claimed_request(number: u128) -> LoadRequestRow {
    LoadRequestRow {
        claimed_by: Some(UserId::from(Uuid::from_u128(u128::from(ADAPTER_NUMBER)))),
        claimed_at: Some(at(-50)),
        result_deadline: Some(at(300)),
        ..load_request(number, LoadRequestState::Claimed)
    }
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
async fn adapter_reports_without_authorization_gives_401_with_the_adapter_challenge() {
    let fixture = fixture();
    let router = router_of(&fixture);

    let reply = send(&router, &[], &report(1, vec![entry("M7")])).await;

    assert_json_error(&reply, StatusCode::UNAUTHORIZED, ErrorCode::WEB_012);
    assert_eq!(
        reply.header("www-authenticate"),
        "RecipeAdapter realm=\"adapter\""
    );
}

#[tokio::test]
async fn adapter_reports_cross_site_request_gives_403_before_the_basic_check() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let header = authorization("plc-m12");
    for credentials in [None, Some(header.as_str())] {
        let attempts = fixture.store.state().login_attempt_count();
        let events = fixture.sink.events().len();
        let mut headers = vec![("sec-fetch-site", "cross-site")];
        if let Some(value) = credentials {
            headers.push(("authorization", value));
        }

        let reply = send(&router, &headers, &report(1, vec![entry("M7")])).await;

        assert_json_error(&reply, StatusCode::FORBIDDEN, ErrorCode::WEB_007);
        assert_eq!(fixture.store.state().login_attempt_count(), attempts);
        let all = fixture.sink.events();
        assert_eq!(all.len(), events + 1);
        assert_eq!(all.last().unwrap().kind(), SecurityEventKind::CsrfRejected);
    }
}

#[tokio::test]
async fn adapter_reports_htmx_request_with_the_panel_target_gives_403() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let header = authorization("plc-m12");
    let headers = [
        ("authorization", header.as_str()),
        ("hx-request", "true"),
        ("hx-target", "machine-link-panel"),
    ];

    let reply = send(&router, &headers, &report(1, vec![entry("M7")])).await;

    assert_json_error(&reply, StatusCode::FORBIDDEN, ErrorCode::WEB_007);
    assert_eq!(fixture.store.state().login_attempt_count(), 0);
    assert_eq!(fixture.sink.events().len(), 1);
}

#[tokio::test]
async fn adapter_reports_person_account_gives_401_e_idn_003() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let header = authorization("user1");

    let reply = send(
        &router,
        &[("authorization", &header)],
        &report(1, vec![entry("M7")]),
    )
    .await;

    assert_json_error(&reply, StatusCode::UNAUTHORIZED, ErrorCode::IDN_003);
    assert_eq!(
        reply.header("www-authenticate"),
        "RecipeAdapter realm=\"adapter\""
    );
}

#[tokio::test]
async fn adapter_reports_valid_report_of_two_machines_with_one_hash_applies_both() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let machines = vec![
        json!({
            "code": "M7",
            "state": "ready_for_changeover",
            "loaded": { "reference_number": "r-100", "version": 2, "content_sha256": ZERO_HASH },
            "claim": null
        }),
        entry("M12"),
    ];

    let reply = as_adapter(&router, &report(1, machines)).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(reply.header("content-type").starts_with("application/json"));
    assert!(
        reply
            .headers
            .keys()
            .all(|name| !name.as_str().starts_with("hx-"))
    );
    let answer = parsed(&reply);
    assert_matches_answer_schema(&answer);
    let results = answer["machines"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0]["machine_code"], "M7");
    assert_eq!(results[0]["entry_result"], Value::Null);
    assert_eq!(results[0]["pending"], Value::Null);
    assert_eq!(results[0]["claimed"], Value::Null);
    assert_eq!(results[0]["claim_lost"], Value::Null);
    // The archived machine M12 is not live (`E-PLT-010`).
    assert_eq!(results[1]["entry_result"], ErrorCode::PLT_010.as_str());
    // One Basic check ran for the two machines: one login attempt.
    assert_eq!(fixture.store.state().login_attempt_count(), 1);
}

#[tokio::test]
async fn adapter_reports_answer_with_a_pending_request_passes_the_answer_schema() {
    let fixture = fixture();
    fixture
        .store
        .seed_load_request(&load_request(5, LoadRequestState::Pending));
    let router = router_of(&fixture);

    let reply = as_adapter(&router, &report(1, vec![entry("M7")])).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let answer = parsed(&reply);
    assert_matches_answer_schema(&answer);
    let pending = &answer["machines"][0]["pending"];
    assert_eq!(pending["request_id"], Uuid::from_u128(5).to_string());
    assert_eq!(pending["machine_code"], "M7");
    assert_eq!(pending["reference_number"], "R-100");
    assert_eq!(pending["version"], 2);
    assert_eq!(pending["content_sha256"], ZERO_HASH);
    assert_eq!(
        pending["document"],
        "/export/v1/machines/M7/recipes/R-100/approved"
    );
    assert!(pending.get("result_deadline").is_none(), "{pending}");
    assert_eq!(answer["machines"][0]["claimed"], Value::Null);
}

#[tokio::test]
async fn adapter_reports_answer_with_a_claimed_request_passes_the_answer_schema() {
    let fixture = fixture();
    fixture.store.seed_load_request(&claimed_request(6));
    let router = router_of(&fixture);
    let mut own = entry("M7");
    own["claim"] = json!(Uuid::from_u128(6).to_string());

    let reply = as_adapter(&router, &report(1, vec![own])).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let answer = parsed(&reply);
    assert_matches_answer_schema(&answer);
    let claimed = &answer["machines"][0]["claimed"];
    assert_eq!(claimed["request_id"], Uuid::from_u128(6).to_string());
    assert_eq!(answer["machines"][0]["claim_lost"], Value::Null);
}

#[tokio::test]
async fn adapter_reports_resent_seq_and_unknown_machine_give_their_entry_results() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let first = as_adapter(&router, &report(4, vec![entry("M7")])).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    let lost = Uuid::from_u128(77).to_string();
    let mut again = entry("M7");
    again["claim"] = json!(lost);

    let reply = as_adapter(&router, &report(4, vec![again, entry("M99")])).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let answer = parsed(&reply);
    assert_matches_answer_schema(&answer);
    let results = answer["machines"].as_array().unwrap();
    assert_eq!(results[0]["entry_result"], ErrorCode::LNK_012.as_str());
    assert_eq!(results[0]["claim_lost"], lost);
    assert!(results[0].get("pending").is_none(), "{}", results[0]);
    assert_eq!(results[1]["entry_result"], ErrorCode::PLT_019.as_str());
    assert_eq!(results[1].as_object().unwrap().len(), 2, "{}", results[1]);
}

#[tokio::test]
async fn adapter_reports_bad_entry_lists_give_422_e_lnk_010_and_store_nothing() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let too_long: Vec<Value> = (0..=REPORT_MAX_MACHINES)
        .map(|n| entry(&format!("M{}", n.checked_add(1).unwrap())))
        .collect();
    let cases = [
        ("empty", vec![]),
        ("repeated", vec![entry("M7"), entry("M7")]),
        ("too long", too_long),
    ];
    for (name, machines) in cases {
        let reply = as_adapter(&router, &report(5, machines)).await;
        assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_010);
        assert!(
            parsed(&reply).get("path").is_none(),
            "{name}: {}",
            reply.body
        );
    }

    // The same `seq` still applies, so none of the three reports stored a row.
    let reply = as_adapter(&router, &report(5, vec![entry("M7")])).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(parsed(&reply)["machines"][0]["entry_result"], Value::Null);
}

#[tokio::test]
async fn adapter_reports_list_of_the_maximum_length_passes_the_check() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let machines: Vec<Value> = (0..REPORT_MAX_MACHINES)
        .map(|n| entry(&format!("M{}", n.checked_add(1).unwrap())))
        .collect();

    let reply = as_adapter(&router, &report(1, machines)).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        parsed(&reply)["machines"].as_array().unwrap().len(),
        REPORT_MAX_MACHINES
    );
}

#[tokio::test]
async fn adapter_reports_bad_bodies_give_422_e_lnk_009_with_the_path_of_the_fault() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let mut no_claim = report(1, vec![entry("M7")]);
    no_claim["machines"][0]
        .as_object_mut()
        .unwrap()
        .remove("claim");
    let mut no_loaded = report(1, vec![entry("M7")]);
    no_loaded["machines"][0]
        .as_object_mut()
        .unwrap()
        .remove("loaded");
    let mut bad_state = report(1, vec![entry("M7")]);
    bad_state["machines"][0]["state"] = json!("sleeping");
    let mut bad_code = report(1, vec![entry("M7")]);
    bad_code["machines"][0]["code"] = json!("M0");
    let mut bad_run = report(1, vec![entry("M7")]);
    bad_run["run_id"] = json!("not-a-uuid");
    let bad_seq = report(-1, vec![entry("M7")]);
    let mut bad_version = report(1, vec![entry("M7")]);
    bad_version["machines"][0]["loaded"] =
        json!({ "reference_number": "R-100", "version": 0, "content_sha256": ZERO_HASH });
    let mut big_version = report(1, vec![entry("M7")]);
    big_version["machines"][0]["loaded"] = json!({ "reference_number": "R-100", "version": 2_147_483_648_u64, "content_sha256": ZERO_HASH });
    let mut bad_hash = report(1, vec![entry("M7")]);
    bad_hash["machines"][0]["loaded"] =
        json!({ "reference_number": "R-100", "version": 1, "content_sha256": "AB" });
    let mut bad_claim = report(1, vec![entry("M7")]);
    bad_claim["machines"][0]["claim"] = json!("x");
    let mut unknown = report(1, vec![entry("M7")]);
    unknown["machines"][0]["extra"] = json!(1);
    let cases = [
        (no_claim, "$.machines[0].claim"),
        (no_loaded, "$.machines[0].loaded"),
        (bad_state, "$.machines[0].state"),
        (bad_code, "$.machines[0].code"),
        (bad_run, "$.run_id"),
        (bad_seq, "$.seq"),
        (bad_version, "$.machines[0].loaded.version"),
        (big_version, "$.machines[0].loaded.version"),
        (bad_hash, "$.machines[0].loaded.content_sha256"),
        (bad_claim, "$.machines[0].claim"),
        (unknown, "$.machines[0]"),
    ];
    for (body, path) in cases {
        let reply = as_adapter(&router, &body).await;
        assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_009);
        assert_eq!(parsed(&reply)["path"], path, "{body}");
    }
}

#[tokio::test]
async fn adapter_reports_an_integer_with_a_zero_fraction_or_an_exponent_gives_422_with_its_path() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let header = authorization("plc-m12");
    let loaded = |version: &str| {
        format!(
            r#"{{"run_id":"{RUN_ID}","seq":1,"machines":[{{"code":"M7","state":"running","loaded":{{"reference_number":"R-100","version":{version},"content_sha256":"{ZERO_HASH}"}},"claim":null}}]}}"#
        )
    };
    let seq = |seq: &str| format!(r#"{{"run_id":"{RUN_ID}","seq":{seq},"machines":[]}}"#);
    // The schema counts these numbers as integers. The server refuses them (`api.md` section 10.3).
    let cases = [
        (seq("1042.0"), "$.seq"),
        (seq("1.042e3"), "$.seq"),
        (loaded("3.0"), "$.machines[0].loaded.version"),
        (loaded("3e0"), "$.machines[0].loaded.version"),
    ];
    for (body, path) in cases {
        let reply = send_text(&router, &[("authorization", &header)], body.clone()).await;
        assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_009);
        assert_eq!(parsed(&reply)["path"], path, "{body}");
    }
}

#[tokio::test]
async fn adapter_reports_entry_or_loaded_sent_as_an_array_gives_422_with_the_path_of_the_array() {
    let fixture = fixture();
    let router = router_of(&fixture);
    // A derived struct would also read an array as the list of its fields in declaration order.
    let mut entry_array = report(1, vec![]);
    entry_array["machines"] = json!([["M7", "running", null, null]]);
    let mut loaded_array = report(1, vec![entry("M7")]);
    loaded_array["machines"][0]["loaded"] = json!(["R-100", 3, ZERO_HASH]);
    let mut entry_array_with_bad_field = report(1, vec![]);
    entry_array_with_bad_field["machines"] = json!([["M7", 7, null, null]]);
    let mut second_entry_array = report(1, vec![entry("M7")]);
    second_entry_array["machines"] = json!([entry("M7"), ["M8", "running", null, null]]);
    let cases = [
        (entry_array, "$.machines[0]"),
        (loaded_array, "$.machines[0].loaded"),
        (entry_array_with_bad_field, "$.machines[0]"),
        (second_entry_array, "$.machines[1]"),
    ];
    for (body, path) in cases {
        let reply = as_adapter(&router, &body).await;
        assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_009);
        assert_eq!(parsed(&reply)["path"], path, "{body}");
    }
}

#[tokio::test]
async fn adapter_reports_body_that_is_not_json_gives_422_with_the_root_path() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let header = authorization("plc-m12");

    let reply = send_text(&router, &[("authorization", &header)], "{".to_owned()).await;

    assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_009);
    assert_eq!(parsed(&reply)["path"], "$");
}

#[tokio::test]
async fn adapter_reports_a_wrong_password_with_a_bad_body_gives_401() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let header = format!("Basic {}", STANDARD.encode("plc-m12:wr0ng-s3cret"));

    let reply = send_text(&router, &[("authorization", &header)], "{".to_owned()).await;

    assert_json_error(&reply, StatusCode::UNAUTHORIZED, ErrorCode::IDN_003);
}

#[tokio::test]
async fn adapter_reports_a_state_without_the_store_gives_500_e_web_010() {
    let fixture = fixture();
    let router = router_with(&fixture, fixture.state.clone());

    let reply = as_adapter(&router, &report(1, vec![entry("M7")])).await;

    assert_json_error(
        &reply,
        StatusCode::INTERNAL_SERVER_ERROR,
        ErrorCode::WEB_010,
    );
}

#[tokio::test]
async fn adapter_reports_export_client_export_still_works() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let header = authorization("plc-m12");

    let reply = call(
        &router,
        request(Method::GET, "/export/v1/machines/M7/recipes")
            .header("authorization", &header)
            .body(Body::empty())
            .unwrap(),
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
}

/// A state whose export Basic gate has no free permit: an export check times out at once.
fn state_with_held_export_permits(fixture: &Fixture) -> WebState {
    let settings = IdentitySettings {
        export_basic_permits: 0,
        argon2_acquire_timeout: Duration::from_millis(100),
        ..IdentitySettings::default()
    };
    let params = Argon2Params {
        m_cost_kib: 8,
        t_cost: 1,
        p_cost: 1,
    };
    let gate = HashGate::new(
        settings.argon2_permits,
        settings.argon2_acquire_timeout,
        Arc::new(Argon2Hasher::new(params).unwrap()),
    );
    let identity = IdentityContext::new(
        fixture.state.identity().app().clone(),
        Arc::new(fixture.store.clone()),
        Arc::new(fixture.store.clone()),
        gate,
        KeyRing::parse(LOGIN_KEY).unwrap(),
        settings,
    );
    let state = WebState::new(
        identity,
        WebSettings::default(),
        KeyRing::parse(CSRF_KEY).unwrap(),
    )
    .unwrap();
    with_store(state, fixture)
}

#[tokio::test]
async fn adapter_reports_report_applies_while_the_export_permits_are_held() {
    let fixture = fixture();
    let router = router_with(&fixture, state_with_held_export_permits(&fixture));
    let header = authorization("plc-m12");

    let export = call(
        &router,
        request(Method::GET, "/export/v1/machines/M7/recipes")
            .header("authorization", &header)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    let reply = as_adapter(&router, &report(1, vec![entry("M7")])).await;

    assert_eq!(
        export.status,
        StatusCode::SERVICE_UNAVAILABLE,
        "{}",
        export.body
    );
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(parsed(&reply)["machines"][0]["entry_result"], Value::Null);
}

/// Each field of the report body: its wire name, its JSON pointer, and the path of its fault.
const REPORT_FIELDS: [(&str, &str, &str); 10] = [
    ("run_id", "/run_id", "$.run_id"),
    ("seq", "/seq", "$.seq"),
    ("machines", "/machines", "$.machines"),
    ("code", "/machines/0/code", "$.machines[0].code"),
    ("state", "/machines/0/state", "$.machines[0].state"),
    ("loaded", "/machines/0/loaded", "$.machines[0].loaded"),
    ("claim", "/machines/0/claim", "$.machines[0].claim"),
    (
        "reference_number",
        "/machines/0/loaded/reference_number",
        "$.machines[0].loaded.reference_number",
    ),
    (
        "version",
        "/machines/0/loaded/version",
        "$.machines[0].loaded.version",
    ),
    (
        "content_sha256",
        "/machines/0/loaded/content_sha256",
        "$.machines[0].loaded.content_sha256",
    ),
];

#[tokio::test]
async fn adapter_reports_xss_corpus_in_each_field_gives_422_without_echo() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let mut valid = report(1, vec![entry("M7")]);
    valid["machines"][0]["loaded"] =
        json!({ "reference_number": "R-100", "version": 2, "content_sha256": ZERO_HASH });
    for payload in payloads() {
        for (name, pointer, path) in REPORT_FIELDS {
            let mut body = valid.clone();
            *body.pointer_mut(pointer).unwrap() = json!(payload);

            let reply = as_adapter(&router, &body).await;

            let what = format!("{name}: {payload:?}");
            assert_json_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::LNK_009);
            assert_eq!(parsed(&reply)["path"], path, "{what}");
            assert!(!reply.body.contains(&payload), "{what}: {}", reply.body);
        }
    }
}
