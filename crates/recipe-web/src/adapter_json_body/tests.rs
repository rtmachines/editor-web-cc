//! Tests of the JSON extractor and the body limit of the adapter routes (task 7.3, design D4,
//! ADR-0227 (l) and (p), `api.md` sections 7.6 and 10).
//!
//! The table holds no adapter row yet, because tasks 7.6 to 7.8 write the handlers. The tests
//! therefore add probe rows. Each probe reads its body with `AdapterJson` and answers a fixed text.

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use axum::routing::post;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use recipe_app::auth::Operation;
use recipe_domain::identity::Role;
use serde::Deserialize;

use super::AdapterJson;
use crate::routes::{Access, RouteEntry, assemble, table};
use crate::settings::WebSettings;
use crate::test_support::{CSRF_KEY_NEW, Fixture, PEER, Reply, call, request};

/// The password of the adapter account.
const PASSWORD: &str = "adapt3r-s3cret";
/// The login of the adapter account.
const ACCOUNT: &str = "plc-m10";
/// The path of the probe that stands for the report route.
const REPORTS: &str = "/adapter/v1/reports";
/// The path of the probe that stands for the claim route.
const CLAIM: &str = "/adapter/v1/load-requests/0b8f7c52-4d1e-4a6b-9d3c-2f1e8a7b6c5d/claim";
/// The pattern of the claim probe.
const CLAIM_PATTERN: &str = "/adapter/v1/load-requests/{request_id}/claim";
/// The media type of a good request.
const JSON: &str = "application/json";
/// Bytes in one KiB.
const KIB: usize = 1024;

/// One entry of the probe report.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    code: String,
    state: String,
}

/// The probe report.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    machines: Vec<Entry>,
}

/// The probe claim body: the empty object.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Claim {}

async fn report_probe(AdapterJson(report): AdapterJson<Report>) -> String {
    let named = report
        .machines
        .iter()
        .filter(|entry| !entry.code.is_empty() && !entry.state.is_empty())
        .count();
    format!("reached {named}")
}

async fn claim_probe(AdapterJson(_claim): AdapterJson<Claim>) -> &'static str {
    "reached claim"
}

fn rows() -> Vec<RouteEntry> {
    // The real rows have the same paths as their probes, so the probes replace them (tasks 7.6
    // and 7.7).
    let mut rows: Vec<RouteEntry> = table()
        .into_iter()
        .filter(|row| row.path != REPORTS && row.path != CLAIM_PATTERN)
        .collect();
    rows.push(RouteEntry {
        method: Method::POST,
        path: REPORTS,
        access: Access::Adapter(Operation::ReportMachineState),
        handler: post(report_probe),
    });
    rows.push(RouteEntry {
        method: Method::POST,
        path: CLAIM_PATTERN,
        access: Access::Adapter(Operation::ClaimLoadRequest),
        handler: post(claim_probe),
    });
    rows
}

fn router_of(fixture: &Fixture) -> Router {
    assemble(fixture.state.clone(), rows(), Router::new()).layer(MockConnectInfo(PEER))
}

fn fixture_with(settings: WebSettings) -> Fixture {
    let fixture = Fixture::with_settings(settings, CSRF_KEY_NEW);
    fixture.seed_account_as(ACCOUNT, 9, (Role::ExportClient, PASSWORD), false);
    fixture
}

fn fixture() -> Fixture {
    fixture_with(WebSettings::default())
}

fn authorization(password: &str) -> String {
    format!("Basic {}", STANDARD.encode(format!("{ACCOUNT}:{password}")))
}

/// What a test sends: the media type (`None` sends no `Content-Type`), the password of the Basic
/// header, and the body.
struct Send<'a> {
    media: Option<&'a str>,
    password: &'a str,
    body: Body,
}

impl<'a> Send<'a> {
    fn json(body: impl Into<Body>) -> Self {
        Self {
            media: Some(JSON),
            password: PASSWORD,
            body: body.into(),
        }
    }

    fn media(self, media: &'a str) -> Self {
        Self {
            media: Some(media),
            ..self
        }
    }

    fn no_media(self) -> Self {
        Self {
            media: None,
            ..self
        }
    }

    fn password(self, password: &'a str) -> Self {
        Self { password, ..self }
    }
}

async fn send(router: &Router, path: &str, sent: Send<'_>) -> Reply {
    let mut builder =
        request(Method::POST, path).header("authorization", authorization(sent.password));
    if let Some(media) = sent.media {
        builder = builder.header("content-type", media);
    }
    call(router, builder.body(sent.body).unwrap()).await
}

/// A body of `length` bytes that the request does not announce.
fn chunked(bytes: Vec<u8>) -> Body {
    Body::from_stream(Body::from(bytes).into_data_stream())
}

/// A valid report of `entries` entries, padded with spaces to `length` bytes.
fn report_of(entries: usize, length: usize) -> Vec<u8> {
    let list: Vec<String> = (0..entries)
        .map(|n| format!(r#"{{"code":"M{n}","state":"idle"}}"#))
        .collect();
    let mut text = format!(r#"{{"machines":[{}]}}"#, list.join(",")).into_bytes();
    assert!(text.len() <= length, "{} > {length}", text.len());
    text.resize(length, b' ');
    text
}

fn json_of(reply: &Reply) -> serde_json::Value {
    serde_json::from_str(&reply.body).unwrap()
}

/// Assert `422 E-LNK-009` with the JSON error body and the path `path`.
fn assert_bad_body(reply: &Reply, path: &str, what: &str) {
    assert_eq!(
        reply.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{what}: {}",
        reply.body
    );
    assert_eq!(reply.header("content-type"), JSON, "{what}");
    let body = json_of(reply);
    assert_eq!(body["code"], "E-LNK-009", "{what}: {}", reply.body);
    let message = body["message"].as_str().unwrap_or_default();
    assert!(!message.is_empty(), "{what}: {}", reply.body);
    assert_eq!(body["path"], path, "{what}: {}", reply.body);
    assert!(body["request_id"].is_string(), "{what}");
}

/// Assert `413 E-WEB-003` with the JSON error body and no handler answer.
fn assert_too_large(reply: &Reply, what: &str) {
    assert_eq!(
        reply.status,
        StatusCode::PAYLOAD_TOO_LARGE,
        "{what}: {}",
        reply.body
    );
    assert_eq!(reply.header("content-type"), JSON, "{what}");
    let body = json_of(reply);
    assert_eq!(body["code"], "E-WEB-003", "{what}: {}", reply.body);
    assert!(body.get("path").is_none(), "{what}");
}

fn assert_reached(reply: &Reply, text: &str, what: &str) {
    assert_eq!(reply.status, StatusCode::OK, "{what}: {}", reply.body);
    assert_eq!(reply.body, text, "{what}");
}

// --- The size of the body --------------------------------------------------------------------------

#[tokio::test]
async fn adapter_body_announced_size_above_the_limit_gives_413_before_any_hash() {
    let fixture = fixture();
    let router = router_of(&fixture);

    // The password is wrong. A `401` would show that the Basic check ran before the limit.
    let sent = Send::json(report_of(1, 64 * KIB + 1)).password("wrong-password");
    let reply = send(&router, REPORTS, sent).await;

    assert_too_large(&reply, "announced, wrong password");
}

#[tokio::test]
async fn adapter_body_chunked_size_above_the_limit_gives_413_in_the_extractor() {
    let fixture = fixture();
    let router = router_of(&fixture);

    let sent = Send::json(chunked(report_of(1, 64 * KIB + 1)));
    let reply = send(&router, REPORTS, sent).await;

    assert_too_large(&reply, "chunked");
}

#[tokio::test]
async fn adapter_body_chunked_size_above_the_limit_with_a_wrong_password_gives_401() {
    let fixture = fixture();
    let router = router_of(&fixture);

    // A chunked body announces no size. The Basic check runs before the extractor reads it.
    let sent = Send::json(chunked(report_of(1, 64 * KIB + 1))).password("wrong-password");
    let reply = send(&router, REPORTS, sent).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{}", reply.body);
}

#[tokio::test]
async fn adapter_body_report_of_100_kib_gives_413_and_not_the_form_limit() {
    let fixture = fixture();
    let router = router_of(&fixture);

    // 100 KiB is below the form limit of 256 KiB, so only the adapter limit refuses it.
    for body in [
        Body::from(report_of(2, 100 * KIB)),
        chunked(report_of(2, 100 * KIB)),
    ] {
        let reply = send(&router, REPORTS, Send::json(body)).await;
        assert_too_large(&reply, "100 KiB");
        assert!(reply.body.contains("64 KiB"), "{}", reply.body);
    }
}

#[tokio::test]
async fn adapter_body_valid_report_of_32_entries_below_the_limit_is_read() {
    let fixture = fixture();
    let router = router_of(&fixture);

    let reply = send(&router, REPORTS, Send::json(report_of(32, 8 * KIB))).await;

    assert_reached(&reply, "reached 32", "32 entries");
}

#[tokio::test]
async fn adapter_body_exactly_64_kib_is_read_in_both_forms() {
    let fixture = fixture();
    let router = router_of(&fixture);

    for body in [
        Body::from(report_of(32, 64 * KIB)),
        chunked(report_of(32, 64 * KIB)),
    ] {
        let reply = send(&router, REPORTS, Send::json(body)).await;
        assert_reached(&reply, "reached 32", "64 KiB");
    }
}

#[tokio::test]
async fn adapter_body_limit_follows_the_setting() {
    let web = WebSettings {
        body_limit_adapter: 100,
        ..WebSettings::default()
    };
    let fixture = fixture_with(web);
    let router = router_of(&fixture);

    let fits = send(&router, REPORTS, Send::json(report_of(1, 100))).await;
    let announced = send(&router, REPORTS, Send::json(report_of(1, 101))).await;
    let streamed = send(&router, REPORTS, Send::json(chunked(report_of(1, 101)))).await;

    assert_reached(&fits, "reached 1", "100 bytes");
    assert_too_large(&announced, "101 bytes announced");
    assert_too_large(&streamed, "101 bytes chunked");
}

// --- The media type --------------------------------------------------------------------------------

#[tokio::test]
async fn adapter_body_media_type_json_with_no_parameter_or_with_utf8_charset_is_read() {
    let fixture = fixture();
    let router = router_of(&fixture);

    for media in [
        "application/json",
        "application/json; charset=utf-8",
        "application/json;charset=utf-8",
        "application/json; charset=UTF-8",
        "Application/JSON",
    ] {
        let sent = Send::json(report_of(1, 64)).media(media);
        let reply = send(&router, REPORTS, sent).await;
        assert_reached(&reply, "reached 1", media);
    }
}

#[tokio::test]
async fn adapter_body_other_media_type_gives_422_with_the_path_root() {
    let fixture = fixture();
    let router = router_of(&fixture);

    for media in [
        "application/x-www-form-urlencoded",
        "text/plain",
        "text/json",
        "application/json-patch+json",
        "application/json; charset=latin1",
        "application/json; charset=utf-8; boundary=x",
        "application/json; version=1",
        "",
    ] {
        let sent = Send::json(report_of(1, 64)).media(media);
        let reply = send(&router, REPORTS, sent).await;
        assert_bad_body(&reply, "$", media);
    }
}

#[tokio::test]
async fn adapter_body_form_body_gives_422_with_the_path_root() {
    let fixture = fixture();
    let router = router_of(&fixture);

    let sent = Send::json("machines=1").media("application/x-www-form-urlencoded");
    let reply = send(&router, REPORTS, sent).await;

    assert_bad_body(&reply, "$", "form body");
}

#[tokio::test]
async fn adapter_body_missing_media_type_gives_422_with_the_path_root() {
    let fixture = fixture();
    let router = router_of(&fixture);

    let reply = send(&router, REPORTS, Send::json(report_of(1, 64)).no_media()).await;

    assert_bad_body(&reply, "$", "no content type");
}

// --- The syntax and the shape of the body -------------------------------------------------------------

#[tokio::test]
async fn adapter_body_syntax_error_gives_422_with_the_path_root() {
    let fixture = fixture();
    let router = router_of(&fixture);

    for text in [
        "",
        "   ",
        "{",
        r#"{"machines":[}"#,
        r#"{"machines":[]"#,
        r#"{"machines":[]} trailing"#,
        r#"{"machines":[]}{"machines":[]}"#,
        "not json",
    ] {
        let reply = send(&router, REPORTS, Send::json(text)).await;
        assert_bad_body(&reply, "$", text);
    }
}

#[tokio::test]
async fn adapter_body_invalid_utf8_gives_422_with_the_path_root() {
    let fixture = fixture();
    let router = router_of(&fixture);

    let bytes = b"{\"machines\":[{\"code\":\"M\xff\",\"state\":\"idle\"}]}".to_vec();
    let reply = send(&router, REPORTS, Send::json(bytes)).await;

    assert_bad_body(&reply, "$", "invalid UTF-8");
}

#[tokio::test]
async fn adapter_body_root_that_is_no_object_gives_422_with_the_path_root() {
    let fixture = fixture();
    let router = router_of(&fixture);

    // A struct would also read a JSON array as a list of its fields.
    for text in ["[]", r#"["M10","idle"]"#, "null", "1", r#""x""#, "true"] {
        for path in [REPORTS, CLAIM] {
            let reply = send(&router, path, Send::json(text)).await;
            assert_bad_body(&reply, "$", &format!("{path} {text}"));
        }
    }
}

#[tokio::test]
async fn adapter_body_unknown_field_gives_422_with_the_path_of_its_parent() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let cases = [
        (r#"{"machines":[],"bogus-field-name":1}"#, "$"),
        (
            r#"{"machines":[{"code":"M10","state":"idle","bogus-field-name":1}]}"#,
            "$.machines[0]",
        ),
        (
            r#"{"machines":[{"code":"M10","state":"idle"},{"code":"M11","state":"idle","bogus-field-name":{}}]}"#,
            "$.machines[1]",
        ),
    ];

    for (text, path) in cases {
        let reply = send(&router, REPORTS, Send::json(text)).await;
        assert_bad_body(&reply, path, text);
        // The path names only places of the schema, never a name that the client sent.
        assert!(!reply.body.contains("bogus"), "{}", reply.body);
    }
}

#[tokio::test]
async fn adapter_body_missing_field_and_bad_value_give_422_with_the_path_of_the_field() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let cases = [
        (r"{}", "$.machines"),
        (r#"{"machines":[{"code":"M10"}]}"#, "$.machines[0].state"),
        (
            r#"{"machines":[{"code":"M10","state":"idle"},{"state":"idle"}]}"#,
            "$.machines[1].code",
        ),
        (
            r#"{"machines":[{"code":"M10","state":5}]}"#,
            "$.machines[0].state",
        ),
        (r#"{"machines":{"code":"M10"}}"#, "$.machines"),
        (r#"{"machines":[null]}"#, "$.machines[0]"),
    ];

    for (text, path) in cases {
        let reply = send(&router, REPORTS, Send::json(text)).await;
        assert_bad_body(&reply, path, text);
    }
}

// --- The claim body --------------------------------------------------------------------------------

#[tokio::test]
async fn adapter_body_claim_body_is_the_empty_object() {
    let fixture = fixture();
    let router = router_of(&fixture);

    for text in ["{}", " { } ", "{\n}"] {
        let reply = send(&router, CLAIM, Send::json(text)).await;
        assert_reached(&reply, "reached claim", text);
    }
}

#[tokio::test]
async fn adapter_body_claim_body_other_than_the_empty_object_gives_422() {
    let fixture = fixture();
    let router = router_of(&fixture);

    for text in [r#"{"bogus-field-name":1}"#, r#"{"a":{}}"#, "", "{,}"] {
        let reply = send(&router, CLAIM, Send::json(text)).await;
        assert_bad_body(&reply, "$", text);
        assert!(!reply.body.contains("bogus"), "{}", reply.body);
    }
}

// --- The order of the checks ---------------------------------------------------------------------------

#[tokio::test]
async fn adapter_body_wrong_password_with_a_syntax_error_gives_401() {
    let fixture = fixture();
    let router = router_of(&fixture);

    for sent in [
        Send::json("{").password("wrong-password"),
        Send::json("machines=1")
            .media("application/x-www-form-urlencoded")
            .password("wrong-password"),
        Send::json("{").no_media().password("wrong-password"),
    ] {
        let reply = send(&router, REPORTS, sent).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{}", reply.body);
        assert_eq!(json_of(&reply)["code"], "E-IDN-003");
        assert_eq!(
            reply.header("www-authenticate"),
            "RecipeAdapter realm=\"adapter\""
        );
    }
}
