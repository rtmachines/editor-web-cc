//! Tests of the answer to a failed passive request (task 7.14 of `machine-link`, design D10,
//! `api.md` section 5.3, `reliability.md` section 2.4 rule 3, ADR-0227 (bh)).
//!
//! A passive request is the poll of the status part of the link panel. When it fails in the error
//! layer, the answer is `204` with no body and no `HX-*` header, so the status part keeps its
//! content. `E-WEB-004` keeps `HX-Redirect: /login`. `E-IDN-007` gets `HX-Redirect: /me/password`
//! (ADR-0228). The backstop panic layer keeps its `500`.

use std::hint::black_box;

use axum::Router;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use axum::routing::get;
use recipe_app::auth::Operation;
use recipe_app::memory::{Fault, FaultPoint};
use recipe_domain::identity::Role;
use time::Duration;

use crate::routes::{Access, RouteEntry, assemble};
use crate::test_support::plant::{HTMX, M7_ID, World, world};
use crate::test_support::{Fixture, PEER, Reply, capture_logs, get_with};

/// The two headers of a poll of the status part.
const POLL: [(&str, &str); 2] = [HTMX, ("hx-target", "machine-link-panel")];
/// The machine page `M7` without the query key of a poll.
const M7_PAGE: &str = "/machines/M7";
/// The password form, the target of the redirect of `E-IDN-007` (ADR-0228).
const PASSWORD_PATH: &str = "/me/password";
/// The number of the seeded user whose password must change.
const MUST_CHANGE_USER: u8 = 4;
/// The route of a test machine page that panics.
const PANIC_ROUTE: &str = "/machines/{code}";
/// The message of the test panic. No answer and no log line may hold it.
const PAYLOAD: &str = "the test value is missing";
/// The idle timeout of a seeded session is 30 minutes. This step passes it.
const PAST_IDLE: Duration = Duration::seconds(1900);

/// The poll of the machine page `M7` with its machine identifier.
fn poll_path() -> String {
    format!("/machines/M7?machine_id={M7_ID}")
}

/// Assert that `reply` is the answer `204` of a failed passive request.
///
/// The answer has no body, no `HX-*` header, and no cookie.
fn assert_no_content(reply: &Reply) {
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert!(reply.body.is_empty(), "{}", reply.body);
    let hx: Vec<_> = reply
        .headers
        .keys()
        .filter(|name| name.as_str().starts_with("hx-"))
        .collect();
    assert!(hx.is_empty(), "{hx:?}");
    assert!(reply.set_cookies().is_empty(), "{:?}", reply.set_cookies());
}

/// Return the poll of the machine page `M7` by its identifier (`api.md` section 7.2).
fn poll_by_id_path() -> String {
    format!("/machines/by-id/{M7_ID}")
}

/// Assert that `reply` is the answer of ADR-0228: `204`, `HX-Redirect: /me/password`, and nothing else.
fn assert_password_redirect(reply: &Reply) {
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(reply.header("hx-redirect"), PASSWORD_PATH, "{}", reply.body);
    assert!(reply.body.is_empty(), "{}", reply.body);
    assert!(
        reply.headers.get("location").is_none(),
        "{:?}",
        reply.headers
    );
    assert!(reply.set_cookies().is_empty(), "{:?}", reply.set_cookies());
    let other: Vec<_> = reply
        .headers
        .keys()
        .filter(|name| name.as_str().starts_with("hx-") && name.as_str() != "hx-redirect")
        .collect();
    assert!(other.is_empty(), "{other:?}");
}

/// Return the log lines that the error mapping writes.
fn failure_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.contains("request failed"))
        .collect()
}

/// Send the poll of `M7` as an Operator.
async fn poll(world: &World) -> Reply {
    world.get(&world.operator, &poll_path(), &POLL).await
}

#[tokio::test]
async fn passive_error_database_outage_gives_no_content() {
    let world = world();
    world
        .fixture
        .store
        .fail_next(FaultPoint::Begin, Fault::Unavailable, 1);
    let reply = poll(&world).await;
    assert_no_content(&reply);
}

#[tokio::test]
async fn passive_error_database_outage_writes_one_log_line() {
    let world = world();
    world
        .fixture
        .store
        .fail_next(FaultPoint::Begin, Fault::Unavailable, 1);
    let (logs, _guard) = capture_logs();
    let reply = poll(&world).await;
    assert_no_content(&reply);
    let text = logs.text();
    let lines = failure_lines(&text);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = lines.first().unwrap();
    assert!(line.contains("error_code=E-DB-"), "{line}");
}

#[tokio::test]
async fn passive_error_outage_of_a_normal_htmx_request_keeps_the_error_answer() {
    let world = world();
    world
        .fixture
        .store
        .fail_next(FaultPoint::Begin, Fault::Unavailable, 1);
    let reply = world.get(&world.operator, M7_PAGE, &[HTMX]).await;
    assert!(reply.status.is_server_error(), "{}", reply.status);
    assert!(reply.body.contains("E-DB-"), "{}", reply.body);
    assert_eq!(reply.header("hx-retarget"), "#error-panel");
}

#[tokio::test]
async fn passive_error_outage_of_a_poll_with_one_header_keeps_the_error_answer() {
    let world = world();
    world
        .fixture
        .store
        .fail_next(FaultPoint::Begin, Fault::Unavailable, 1);
    let reply = world.get(&world.operator, M7_PAGE, &[POLL[1]]).await;
    assert!(reply.status.is_server_error(), "{}", reply.status);
    assert!(reply.body.contains("E-DB-"), "{}", reply.body);
}

#[tokio::test]
async fn passive_error_ended_session_keeps_the_login_redirect() {
    let world = world();
    world.fixture.store.clock().advance(PAST_IDLE);
    let reply = poll(&world).await;
    assert_eq!(reply.header("hx-redirect"), "/login", "{}", reply.body);
    assert!(!reply.status.is_success(), "{}", reply.status);
    assert!(reply.body.contains("E-WEB-004"), "{}", reply.body);
}

#[tokio::test]
async fn passive_error_missing_cookie_keeps_the_login_redirect() {
    let world = world();
    let reply = get_with(&world.fixture.router(), &poll_path(), &POLL).await;
    assert_eq!(reply.header("hx-redirect"), "/login", "{}", reply.body);
    assert!(!reply.status.is_success(), "{}", reply.status);
}

#[tokio::test]
async fn passive_error_password_change_gives_the_password_redirect() {
    let world = world();
    let session = world
        .fixture
        .seed_session(MUST_CHANGE_USER, Role::Operator, true);
    for path in [poll_path(), poll_by_id_path()] {
        let (logs, _guard) = capture_logs();
        let reply = world.get(&session, &path, &POLL).await;
        assert_password_redirect(&reply);
        let text = logs.text();
        let lines = failure_lines(&text);
        assert_eq!(lines.len(), 1, "{path}: {lines:?}");
        let line = lines.first().unwrap();
        assert!(line.contains("error_code=E-IDN-007"), "{path}: {line}");
    }
}

#[tokio::test]
async fn passive_error_password_change_of_a_normal_htmx_request_keeps_the_see_other() {
    let world = world();
    let session = world
        .fixture
        .seed_session(MUST_CHANGE_USER, Role::Operator, true);
    let reply = world.get(&session, M7_PAGE, &[HTMX]).await;
    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    assert_eq!(reply.header("location"), PASSWORD_PATH, "{}", reply.body);
}

/// A handler that panics. `black_box` hides the `None` from the optimizer and from clippy.
async fn explode() -> &'static str {
    black_box(None::<&'static str>).expect(PAYLOAD)
}

/// Build the full router with a machine page route that panics, and an Administrator session.
fn panic_router(fixture: &Fixture) -> (Router, String) {
    let session = fixture.seed_session(1, Role::Administrator, false);
    let rows = vec![RouteEntry {
        method: Method::GET,
        path: PANIC_ROUTE,
        access: Access::Operation(Operation::GetMachine),
        handler: get(explode),
    }];
    let router = assemble(fixture.state.clone(), rows, Router::new()).layer(MockConnectInfo(PEER));
    (router, session.cookie)
}

#[tokio::test]
async fn passive_error_handler_panic_gives_no_content() {
    let fixture = Fixture::new();
    let (router, cookie) = panic_router(&fixture);
    let headers = [POLL[0], POLL[1], ("cookie", cookie.as_str())];
    let reply = get_with(&router, "/machines/M7", &headers).await;
    assert_no_content(&reply);
}

#[tokio::test]
async fn passive_error_handler_panic_writes_one_log_line_without_the_payload() {
    let fixture = Fixture::new();
    let (router, cookie) = panic_router(&fixture);
    let headers = [POLL[0], POLL[1], ("cookie", cookie.as_str())];
    let (logs, _guard) = capture_logs();
    let reply = get_with(&router, "/machines/M7", &headers).await;
    assert_no_content(&reply);
    let text = logs.text();
    let lines = failure_lines(&text);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = lines.first().unwrap();
    assert!(line.contains("error_code=E-WEB-010"), "{line}");
    assert!(!text.contains(PAYLOAD), "{text}");
}

#[tokio::test]
async fn passive_error_handler_panic_of_a_normal_request_keeps_the_error_answer() {
    let fixture = Fixture::new();
    let (router, cookie) = panic_router(&fixture);
    let headers = [HTMX, ("cookie", cookie.as_str())];
    let reply = get_with(&router, "/machines/M7", &headers).await;
    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(reply.body.contains("E-WEB-010"), "{}", reply.body);
    assert_eq!(reply.header("hx-retarget"), "#error-panel");
}
