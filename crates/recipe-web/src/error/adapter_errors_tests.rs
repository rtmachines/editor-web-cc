//! Tests of the JSON error answers of the route class `Access::Adapter` (design D4, ADR-0227,
//! `api.md` section 10.2).
//!
//! The table holds no adapter row yet, because tasks 7.6 to 7.8 write the handlers. The tests
//! therefore add probe rows. One probe raises the error of a case. Other probes panic, outlast the
//! request timeout, or only answer. The answer class follows the class of the route and never the
//! text of its path, so two probes prove that from both sides.

use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::Path;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use axum::routing::{MethodRouter, get, post};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use recipe_app::auth::Operation;
use recipe_app::error::{AppError, StorageError};
use recipe_domain::audit::RequestId;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::{IdentityError, Role};
use recipe_domain::machine_link::LinkError;
use uuid::Uuid;

use super::WebError;
use crate::routes::{Access, RouteEntry, assemble};
use crate::settings::WebSettings;
use crate::state::WebState;
use crate::test_support::{
    CSRF_KEY_NEW, Fixture, PEER, REACHED, Reply, call, capture_logs, request,
};

/// The password of the adapter account.
const PASSWORD: &str = "adapt3r-s3cret";
/// The login of the adapter account.
const ACCOUNT: &str = "plc-m10";
/// The cookie of the UI language `en`. An adapter route reads no cookie.
const ENGLISH: (&str, &str) = ("cookie", "recipe_lang=en");
/// The header of an HTMX request.
const HTMX: (&str, &str) = ("hx-request", "true");
/// The challenge of an adapter `401` (ADR-0227, `api.md` section 10.2).
const CHALLENGE: &str = "RecipeAdapter realm=\"adapter\"";
/// The text of a source error that no answer may show.
const SECRET: &str = "secret internal text";
/// The message of the test panic. No answer may hold it.
const PANIC_TEXT: &str = "the test value is missing";
/// The request timeout of the slow test, in milliseconds. The probe outlasts it.
const SHORT_TIMEOUT_MS: u64 = 1_000;
/// The path of the probe that raises the error of a case.
const RAISE: &str = "/adapter/v1/raise/";
/// The polish sentence of `E-WEB-009`.
const TIMEOUT_PL: &str = "Żądanie trwało zbyt długo i zostało przerwane. Spróbuj ponownie.";
/// The polish sentence of `E-DB-004`.
const POOL_PL: &str = "Brak wolnego połączenia z bazą danych. Spróbuj ponownie.";
/// The polish sentence of `E-DB-008`.
const OTHER_PL: &str = "Wystąpił nieoczekiwany błąd bazy danych. Skontaktuj się z administratorem.";
/// The polish sentence of `E-WEB-010`.
const INTERNAL_PL: &str = "Wystąpił błąd wewnętrzny. Skontaktuj się z administratorem.";
/// The polish sentence of `E-LNK-009` (`api.md` section 10.2).
const BAD_BODY_PL: &str = "Treść żądania jest nieprawidłowa.";
/// The polish sentence of `E-LNK-035`.
const RESULT_SHAPE_PL: &str =
    "Wynik lub czas zakończenia żądania wgrania nie pasuje do jego stanu.";
/// The polish sentence of `E-IDN-005` with the delay of the case `throttled`.
const THROTTLED_PL: &str =
    "Zbyt wiele nieudanych prób logowania z tego adresu. Spróbuj ponownie za 12 s.";

/// Return the error of `case`.
fn error_for(case: &str) -> WebError {
    match case {
        "timeout" => WebError::App(AppError::Timeout {
            stage: recipe_app::error::TimeoutStage::Request,
        }),
        "throttled" => WebError::App(IdentityError::LoginThrottled { retry_after: 12 }.into()),
        "pool" => WebError::App(StorageError::PoolTimeout.into()),
        "storage-other" => WebError::App(
            StorageError::Other {
                sqlstate: Some("XX000".to_owned()),
                source: Box::new(std::io::Error::other(SECRET)),
            }
            .into(),
        ),
        "csrf" => WebError::CsrfRejected,
        "read-only" => WebError::ReadOnlyMode,
        "bad-body-root" => WebError::App(LinkError::BadBody { path: "$".into() }.into()),
        "bad-body-field" => WebError::App(
            LinkError::BadBody {
                path: "$.machines[0].state".into(),
            }
            .into(),
        ),
        "result-shape" => WebError::App(
            StorageError::Constraint {
                code: ErrorCode::LNK_035,
                message: "The result does not fit the state of the load request.".to_owned(),
            }
            .into(),
        ),
        "bad-entry-list" => WebError::App(LinkError::BadEntryList.into()),
        _internal => WebError::Internal {
            request_id: RequestId::from(Uuid::nil()),
        },
    }
}

async fn raise(Path(case): Path<String>) -> Result<&'static str, WebError> {
    Err(error_for(&case))
}

async fn reached() -> &'static str {
    REACHED
}

/// A handler that panics. Only test code may call `expect` (`reliability.md` section 2.3).
async fn explode() -> &'static str {
    std::hint::black_box(None::<&'static str>).expect(PANIC_TEXT)
}

/// A handler that outlasts the request timeout of `slow_fixture`.
async fn outlast_the_timeout() -> &'static str {
    tokio::time::sleep(Duration::from_secs(60)).await;
    REACHED
}

fn adapter_row(
    path: &'static str,
    operation: Operation,
    handler: MethodRouter<WebState>,
) -> RouteEntry {
    RouteEntry {
        method: Method::POST,
        path,
        access: Access::Adapter(operation),
        handler,
    }
}

/// The probes of the tests.
fn rows() -> Vec<RouteEntry> {
    vec![
        adapter_row(
            "/adapter/v1/raise/{case}",
            Operation::ReportMachineState,
            post(raise),
        ),
        adapter_row(
            "/adapter/v1/panic",
            Operation::ReportMachineState,
            post(explode),
        ),
        adapter_row(
            "/adapter/v1/slow",
            Operation::ReportMachineState,
            post(outlast_the_timeout),
        ),
        adapter_row(
            "/adapter/v1/claim",
            Operation::ClaimLoadRequest,
            post(reached),
        ),
        // `assemble` puts the guard of ADR-0055 on each adapter row (task 7.6). It runs outside
        // the Basic check, so an HTMX request never reaches the check or the handler.
        adapter_row(
            "/adapter/v1/guarded",
            Operation::ReportMachineState,
            post(reached),
        ),
        // An adapter route outside the path prefix. The class decides the answer.
        adapter_row(
            "/probe/adapter-class/{case}",
            Operation::ReportMachineState,
            post(raise),
        ),
        // A person route with a path that begins like an adapter path.
        RouteEntry {
            method: Method::GET,
            path: "/adapter/v1x/raise/{case}",
            access: Access::Static,
            handler: get(raise),
        },
    ]
}

fn router_of(fixture: &Fixture) -> Router {
    assemble(fixture.state.clone(), rows(), Router::new()).layer(MockConnectInfo(PEER))
}

fn fixture() -> Fixture {
    let fixture = Fixture::new();
    fixture.seed_account_as(ACCOUNT, 9, (Role::ExportClient, PASSWORD), false);
    fixture
}

fn authorization(password: &str) -> String {
    format!("Basic {}", STANDARD.encode(format!("{ACCOUNT}:{password}")))
}

/// A request with the Basic header of the adapter account, plus `headers`.
fn authorized(method: Method, path: &str, headers: &[(&str, &str)]) -> axum::http::Request<Body> {
    let mut builder = request(method, path)
        .header("content-type", "application/json")
        .header("authorization", authorization(PASSWORD));
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    builder.body(Body::from("{}")).unwrap()
}

/// A request with no Basic header.
fn anonymous(path: &str, headers: &[(&str, &str)]) -> axum::http::Request<Body> {
    let mut builder = request(Method::POST, path).header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    builder.body(Body::from("{}")).unwrap()
}

async fn raised(fixture: &Fixture, case: &str, headers: &[(&str, &str)]) -> Reply {
    let path = format!("{RAISE}{case}");
    call(
        &router_of(fixture),
        authorized(Method::POST, &path, headers),
    )
    .await
}

/// Check that the answer has no `HX-*` header.
fn assert_no_htmx_header(reply: &Reply, case: &str) {
    let names: Vec<&str> = reply.headers.keys().map(|name| name.as_str()).collect();
    assert!(
        names.iter().all(|name| !name.starts_with("hx-")),
        "{case}: {names:?}"
    );
}

/// Check one JSON error answer and return its body as a value.
fn assert_json(reply: &Reply, status: StatusCode, code: &str, case: &str) -> serde_json::Value {
    assert_eq!(reply.status, status, "{case}: {}", reply.body);
    assert_eq!(reply.header("content-type"), "application/json", "{case}");
    assert_no_htmx_header(reply, case);
    assert!(reply.headers.get("set-cookie").is_none(), "{case}");
    let prefix = format!("{{\"code\":\"{code}\",\"message\":\"");
    assert!(reply.body.starts_with(&prefix), "{case}: {}", reply.body);
    let value: serde_json::Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(
        value["request_id"].as_str().unwrap(),
        reply.header("x-request-id"),
        "{case}"
    );
    assert!(!value["message"].as_str().unwrap().is_empty(), "{case}");
    value
}

#[tokio::test]
async fn adapter_errors_the_handler_answers_json_also_for_an_htmx_request() {
    let fixture = fixture();

    let plain = raised(&fixture, "pool", &[]).await;
    let htmx = raised(&fixture, "pool", &[HTMX]).await;

    assert_json(&plain, StatusCode::SERVICE_UNAVAILABLE, "E-DB-004", "pool");
    // The guard of ADR-0055 refuses the HTMX request before the handler (task 7.6).
    assert_json(&htmx, StatusCode::FORBIDDEN, "E-WEB-007", "pool htmx");
}

#[tokio::test]
async fn adapter_errors_the_basic_check_answers_json_with_the_adapter_challenge() {
    let fixture = fixture();
    let router = router_of(&fixture);
    let wrong = request(Method::POST, "/adapter/v1/claim")
        .header("authorization", authorization("wr0ng-s3cret"))
        .body(Body::empty())
        .unwrap();

    let missing = call(&router, anonymous("/adapter/v1/claim", &[])).await;
    let wrong = call(&router, wrong).await;

    for (reply, code) in [(&missing, "E-WEB-012"), (&wrong, "E-IDN-003")] {
        assert_json(reply, StatusCode::UNAUTHORIZED, code, code);
        let challenges: Vec<_> = reply.headers.get_all("www-authenticate").iter().collect();
        assert_eq!(challenges.len(), 1, "{code}: {challenges:?}");
        assert_eq!(challenges.first().unwrap().to_str().unwrap(), CHALLENGE);
    }
}

#[tokio::test]
async fn adapter_errors_the_guard_answers_json_and_writes_one_event() {
    let fixture = fixture();
    let router = router_of(&fixture);

    let htmx = call(
        &router,
        authorized(Method::POST, "/adapter/v1/guarded", &[HTMX]),
    )
    .await;
    let cross_site = call(
        &router,
        authorized(
            Method::POST,
            "/adapter/v1/guarded",
            &[("sec-fetch-site", "cross-site")],
        ),
    )
    .await;

    for reply in [&htmx, &cross_site] {
        assert_json(reply, StatusCode::FORBIDDEN, "E-WEB-007", "guard");
    }
    assert_eq!(fixture.sink.events().len(), 2);
}

#[tokio::test]
async fn adapter_errors_the_read_only_gate_answers_json_for_the_claim() {
    let fixture = fixture();
    fixture.state.read_only().set(true);
    let router = router_of(&fixture);

    let reply = call(
        &router,
        authorized(Method::POST, "/adapter/v1/claim", &[HTMX]),
    )
    .await;

    let body = assert_json(
        &reply,
        StatusCode::SERVICE_UNAVAILABLE,
        "E-WEB-006",
        "read-only",
    );
    assert!(body.get("path").is_none());
    assert!(reply.headers.get("retry-after").is_some());
}

#[tokio::test]
async fn adapter_errors_the_request_timeout_answers_json_with_retry_after() {
    let web = WebSettings {
        request_timeout: Duration::from_millis(SHORT_TIMEOUT_MS),
        ..WebSettings::default()
    };
    let fixture = Fixture::with_settings(web, CSRF_KEY_NEW);
    fixture.seed_account_as(ACCOUNT, 9, (Role::ExportClient, PASSWORD), false);
    let retry_after = fixture.state.settings().retry_after.as_secs().to_string();

    let reply = call(
        &router_of(&fixture),
        authorized(Method::POST, "/adapter/v1/slow", &[]),
    )
    .await;

    let body = assert_json(
        &reply,
        StatusCode::SERVICE_UNAVAILABLE,
        "E-WEB-009",
        "timeout",
    );
    assert_eq!(body["message"], TIMEOUT_PL);
    assert_eq!(reply.header("retry-after"), retry_after);
}

#[tokio::test]
async fn adapter_errors_a_panic_in_the_handler_answers_json_without_detail() {
    let fixture = fixture();

    let reply = call(
        &router_of(&fixture),
        authorized(Method::POST, "/adapter/v1/panic", &[ENGLISH]),
    )
    .await;

    let body = assert_json(
        &reply,
        StatusCode::INTERNAL_SERVER_ERROR,
        "E-WEB-010",
        "panic",
    );
    assert_eq!(body["message"], INTERNAL_PL);
    assert!(!reply.body.contains(PANIC_TEXT), "{}", reply.body);
}

#[tokio::test]
async fn adapter_errors_path_is_present_only_with_e_lnk_009() {
    let fixture = fixture();

    let root = raised(&fixture, "bad-body-root", &[]).await;
    let field = raised(&fixture, "bad-body-field", &[]).await;
    let root_body = assert_json(&root, StatusCode::UNPROCESSABLE_ENTITY, "E-LNK-009", "root");
    let field_body = assert_json(
        &field,
        StatusCode::UNPROCESSABLE_ENTITY,
        "E-LNK-009",
        "field",
    );

    assert_eq!(root_body["path"], "$");
    assert_eq!(field_body["path"], "$.machines[0].state");
    assert!(root.body.ends_with("\",\"path\":\"$\"}"), "{}", root.body);
    for case in [
        "bad-entry-list",
        "pool",
        "timeout",
        "throttled",
        "storage-other",
        "csrf",
        "internal",
    ] {
        let reply = raised(&fixture, case, &[]).await;
        let body: serde_json::Value = serde_json::from_str(&reply.body).unwrap();
        let keys: Vec<&String> = body.as_object().unwrap().keys().collect();
        assert_eq!(keys.len(), 3, "{case}: {}", reply.body);
        assert!(body.get("path").is_none(), "{case}: {}", reply.body);
    }
}

#[tokio::test]
async fn adapter_errors_message_is_polish_also_with_the_english_cookie() {
    let fixture = fixture();
    let cases = [
        (
            "timeout",
            StatusCode::SERVICE_UNAVAILABLE,
            "E-WEB-009",
            TIMEOUT_PL,
        ),
        ("pool", StatusCode::SERVICE_UNAVAILABLE, "E-DB-004", POOL_PL),
        (
            "storage-other",
            StatusCode::INTERNAL_SERVER_ERROR,
            "E-DB-008",
            OTHER_PL,
        ),
        (
            "throttled",
            StatusCode::TOO_MANY_REQUESTS,
            "E-IDN-005",
            THROTTLED_PL,
        ),
    ];

    for (case, status, code, sentence) in cases {
        for headers in [&[][..], &[ENGLISH][..]] {
            let reply = raised(&fixture, case, headers).await;
            let body = assert_json(&reply, status, code, case);
            assert_eq!(body["message"], sentence, "{case}");
        }
    }
}

#[tokio::test]
async fn adapter_errors_e_lnk_009_has_the_polish_text_of_the_api_also_with_the_english_cookie() {
    let fixture = fixture();

    for case in ["bad-body-root", "bad-body-field"] {
        for headers in [&[][..], &[ENGLISH][..]] {
            let reply = raised(&fixture, case, headers).await;
            let body = assert_json(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-LNK-009", case);
            assert_eq!(body["message"], BAD_BODY_PL, "{case}");
        }
    }
}

#[tokio::test]
async fn adapter_errors_a_trigger_code_of_a_result_has_a_polish_text() {
    let fixture = fixture();

    let reply = raised(&fixture, "result-shape", &[ENGLISH]).await;

    let body = assert_json(
        &reply,
        StatusCode::UNPROCESSABLE_ENTITY,
        "E-LNK-035",
        "result-shape",
    );
    assert_eq!(body["message"], RESULT_SHAPE_PL);
}

#[tokio::test]
async fn adapter_errors_retry_after_is_on_a_429_and_on_every_503_only() {
    let fixture = fixture();
    let retry_after = fixture.state.settings().retry_after.as_secs().to_string();

    let throttled = raised(&fixture, "throttled", &[]).await;
    assert_eq!(throttled.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(throttled.header("retry-after"), "12");
    for case in ["pool", "timeout", "read-only"] {
        let reply = raised(&fixture, case, &[]).await;
        assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE, "{case}");
        assert_eq!(reply.header("retry-after"), retry_after, "{case}");
    }
    for case in ["storage-other", "csrf", "bad-body-root"] {
        let reply = raised(&fixture, case, &[]).await;
        assert!(reply.headers.get("retry-after").is_none(), "{case}");
    }
}

#[tokio::test]
async fn adapter_errors_only_a_401_has_a_challenge() {
    let fixture = fixture();

    for case in [
        "pool",
        "throttled",
        "csrf",
        "bad-body-root",
        "storage-other",
    ] {
        let reply = raised(&fixture, case, &[]).await;
        assert!(reply.headers.get("www-authenticate").is_none(), "{case}");
    }
}

#[tokio::test]
async fn adapter_errors_pool_exhaustion_is_503_and_an_unexpected_sqlstate_is_500() {
    let fixture = fixture();
    let (logs, _guard) = capture_logs();

    let pool = raised(&fixture, "pool", &[]).await;
    let other = raised(&fixture, "storage-other", &[]).await;

    assert_json(&pool, StatusCode::SERVICE_UNAVAILABLE, "E-DB-004", "pool");
    assert_json(
        &other,
        StatusCode::INTERNAL_SERVER_ERROR,
        "E-DB-008",
        "storage-other",
    );
    for reply in [&pool, &other] {
        assert!(!reply.body.contains(SECRET), "{}", reply.body);
        assert!(!reply.body.contains("XX000"), "{}", reply.body);
    }
    let lines = logs
        .text()
        .lines()
        .filter(|line| line.contains("request failed"))
        .count();
    assert_eq!(lines, 2, "one log line for each error");
}

#[tokio::test]
async fn adapter_errors_the_class_of_the_route_decides_and_not_the_text_of_the_path() {
    let fixture = fixture();
    let router = router_of(&fixture);

    // An adapter route outside `/adapter/v1/` answers JSON.
    let adapter = call(
        &router,
        authorized(Method::POST, "/probe/adapter-class/pool", &[]),
    )
    .await;
    assert_json(
        &adapter,
        StatusCode::SERVICE_UNAVAILABLE,
        "E-DB-004",
        "class",
    );
    // A person route that begins like an adapter path answers the page of the person.
    let person = call(
        &router,
        request(Method::GET, "/adapter/v1x/raise/pool")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(person.status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(
        person.header("content-type").starts_with("text/html"),
        "{}",
        person.header("content-type")
    );
    assert!(!person.body.starts_with('{'), "{}", person.body);
}

#[tokio::test]
async fn adapter_errors_the_backstop_panic_layer_keeps_its_plain_text() {
    let fixture = fixture();
    let inner = Router::new()
        .route("/adapter/v1/boom", post(reached))
        .layer(axum::middleware::from_fn(explode_in_layer));
    let router = crate::pipeline::wrap(inner, fixture.state.settings());

    let reply = call(&router, anonymous("/adapter/v1/boom", &[HTMX])).await;

    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(reply.header("content-type"), "text/plain; charset=utf-8");
    assert!(reply.body.starts_with("E-WEB-010 "), "{}", reply.body);
    assert_no_htmx_header(&reply, "backstop");
    assert!(!reply.body.contains(PANIC_TEXT), "{}", reply.body);
}

/// A layer that panics, so no `render_errors` sits around it.
async fn explode_in_layer(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    if request.uri().path() == "/adapter/v1/boom" {
        return std::hint::black_box(None::<axum::response::Response>).expect(PANIC_TEXT);
    }
    next.run(request).await
}

#[tokio::test]
async fn adapter_errors_trigger_e_lnk_035_of_a_result_gives_422_without_path() {
    let fixture = fixture();

    let reply = raised(&fixture, "result-shape", &[]).await;

    let body = assert_json(
        &reply,
        StatusCode::UNPROCESSABLE_ENTITY,
        "E-LNK-035",
        "result-shape",
    );
    assert!(body.get("path").is_none(), "{}", reply.body);
}
