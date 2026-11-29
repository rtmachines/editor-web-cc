//! Tests of the route class `Access::Adapter` and its exemption from the CSRF token and the
//! `Origin` check (design D4, ADR-0227, `api.md` section 7.3).
//!
//! The table holds no adapter row yet, because tasks 7.6 to 7.8 write the handlers. The tests
//! therefore add probe rows: the smallest handler that answers a fixed text.

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use axum::routing::{MethodRouter, post};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use recipe_app::auth::Operation;
use recipe_domain::identity::Role;
use time::Duration;

use super::matrix::{assert_error, fill};
use super::{Access, RouteEntry, assemble, table};
use crate::state::WebState;
use crate::test_support::{Fixture, PEER, Reply, TestSession, call, request};

/// The text of the probe handlers.
const REACHED: &str = "probe reached";
/// The password of the adapter account.
const PASSWORD: &str = "adapt3r-s3cret";
/// The path of the adapter probe that stands for the report route.
const REPORTS: &str = "/adapter/v1/reports";
/// The path of the adapter probe that stands for the claim route.
const CLAIM: &str = "/adapter/v1/load-requests/{request_id}/claim";
/// The person page that shows whether a session is alive.
const PERSON_PAGE: &str = "/machines";
/// The idle timeout of a seeded session, in seconds (`session.idle_timeout`).
const IDLE_SECONDS: i64 = 1800;
/// A well-formed `{request_id}`.
const REQUEST_ID: &str = "0b8f7c52-4d1e-4a6b-9d3c-2f1e8a7b6c5d";
/// A path that only a test of the path text would take for an adapter route.
const LOOKALIKE: &str = "/adapter/v1x/reports";
/// The person route that the encoded forms try to reach.
const DEACTIVATE: &str = "/users/mhoffman/deactivate";
/// The forms of the path that climb out of `/adapter/v1/` to a person route.
const CLIMBING_PATHS: [&str; 5] = [
    "/adapter/v1/../users/mhoffman/deactivate",
    "/adapter/v1/%2e%2e/users/mhoffman/deactivate",
    "/adapter/v1/%2E%2E/users/mhoffman/deactivate",
    "/adapter/v1/..%2Fusers/mhoffman/deactivate",
    "/adapter/v1%2F..%2Fusers%2Fmhoffman%2Fdeactivate",
];

async fn probe() -> &'static str {
    REACHED
}

fn probe_handler() -> MethodRouter<WebState> {
    post(probe)
}

/// One probe row of the class `Access::Adapter`.
fn adapter_row(path: &'static str, operation: Operation) -> RouteEntry {
    RouteEntry {
        method: Method::POST,
        path,
        access: Access::Adapter(operation),
        handler: probe_handler(),
    }
}

/// One probe row of a person route: it needs a session, a token, and an `Origin`.
fn person_row(path: &'static str) -> RouteEntry {
    RouteEntry {
        method: Method::POST,
        path,
        access: Access::Operation(Operation::DeactivateUser),
        handler: probe_handler(),
    }
}

/// The real table and the adapter probes.
fn rows_with_adapter_probes() -> Vec<RouteEntry> {
    // The real rows have the same paths as their probes, so the probes replace them.
    let mut rows: Vec<RouteEntry> = table()
        .into_iter()
        .filter(|row| row.path != REPORTS && row.path != CLAIM)
        .collect();
    rows.push(adapter_row(REPORTS, Operation::ReportMachineState));
    rows.push(adapter_row(CLAIM, Operation::ClaimLoadRequest));
    rows
}

fn router_of(fixture: &Fixture, rows: Vec<RouteEntry>) -> Router {
    assemble(fixture.state.clone(), rows, Router::new()).layer(MockConnectInfo(PEER))
}

fn authorization(login: &str) -> String {
    format!("Basic {}", STANDARD.encode(format!("{login}:{PASSWORD}")))
}

/// A fixture with the person `user1` (Administrator, with a session) and the account `plc-m10`.
fn fixture() -> (Fixture, TestSession) {
    let fixture = Fixture::new();
    let session = fixture.seed_session(1, Role::Administrator, false);
    fixture.seed_account_as("plc-m10", 9, (Role::ExportClient, PASSWORD), false);
    (fixture, session)
}

/// A mutating request with no token and no `Origin` header. It has no fetch metadata either.
fn bare_post(path: &str, headers: &[(&str, &str)]) -> axum::http::Request<Body> {
    let mut builder = request(Method::POST, path).header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    builder.body(Body::from("{}")).unwrap()
}

/// Return true when the answer shows that a probe handler ran.
fn reached(reply: &Reply) -> bool {
    reply.body.contains(REACHED)
}

#[tokio::test]
async fn adapter_access_route_without_token_and_origin_reaches_its_handler() {
    let (fixture, _session) = fixture();
    let router = router_of(&fixture, rows_with_adapter_probes());
    let header = authorization("plc-m10");

    let claim = CLAIM.replace("{request_id}", REQUEST_ID);
    for path in [REPORTS, claim.as_str()] {
        let reply = call(&router, bare_post(path, &[("authorization", &header)])).await;

        assert_eq!(reply.status, StatusCode::OK, "{path}: {}", reply.body);
        assert!(reached(&reply), "{path}: {}", reply.body);
    }
    assert!(fixture.sink.events().is_empty());
}

#[tokio::test]
async fn adapter_access_route_with_only_a_session_cookie_gets_401() {
    let (fixture, session) = fixture();
    let router = router_of(&fixture, rows_with_adapter_probes());

    let reply = call(
        &router,
        bare_post(REPORTS, &[("cookie", session.cookie.as_str())]),
    )
    .await;

    // A cookie never replaces the Basic check, and no CSRF token is needed.
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{}", reply.body);
    assert!(!reached(&reply), "{}", reply.body);
}

/// Return true when the session cookie still opens a person page. The request renews the session.
async fn session_is_alive(router: &Router, session: &TestSession) -> bool {
    let reply = call(
        router,
        request(Method::GET, PERSON_PAGE)
            .header("cookie", session.cookie.as_str())
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    reply.status == StatusCode::OK
}

/// The session layer must not read or renew the session of an adapter request (design D4).
///
/// The request carries a valid Basic header and a live session cookie. If the layer renewed the
/// session, the second idle period would stay below the timeout and the session would live on.
#[tokio::test]
async fn adapter_access_route_with_a_valid_basic_header_does_not_renew_the_session_cookie() {
    let (fixture, session) = fixture();
    let router = router_of(&fixture, rows_with_adapter_probes());
    let header = authorization("plc-m10");
    let clock = fixture.store.clock();
    assert!(session_is_alive(&router, &session).await);

    clock.advance(Duration::seconds(IDLE_SECONDS / 2));
    let reply = call(
        &router,
        bare_post(
            REPORTS,
            &[
                ("cookie", session.cookie.as_str()),
                ("authorization", &header),
            ],
        ),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(reached(&reply), "{}", reply.body);

    clock.advance(Duration::seconds(IDLE_SECONDS / 2 + 1));
    assert!(!session_is_alive(&router, &session).await);
}

#[tokio::test]
async fn adapter_access_route_runs_the_basic_check_before_its_handler() {
    let (fixture, _session) = fixture();
    let router = router_of(&fixture, rows_with_adapter_probes());
    let person = format!("Basic {}", STANDARD.encode(format!("user1:{PASSWORD}")));

    let none = call(&router, bare_post(REPORTS, &[])).await;
    let wrong = call(&router, bare_post(REPORTS, &[("authorization", &person)])).await;

    for reply in [none, wrong] {
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{}", reply.body);
        assert!(!reached(&reply), "{}", reply.body);
    }
}

#[tokio::test]
async fn adapter_access_each_person_route_still_needs_the_token() {
    let (fixture, session) = fixture();
    let router = router_of(&fixture, rows_with_adapter_probes());
    let rows = rows_with_adapter_probes();
    let mut person_routes = 0_usize;

    for row in rows
        .iter()
        .filter(|row| crate::csrf::is_mutating(&row.method))
    {
        let path = fill(row.path);
        let what = format!("{} {path}", row.method);
        let events_before = fixture.sink.events().len();
        if matches!(row.access, Access::Adapter(_)) {
            continue;
        }
        person_routes = person_routes.checked_add(1).unwrap();
        // The session is valid and `Sec-Fetch-Site` vouches for the site. Only the token is missing.
        let bad = request(row.method.clone(), &path)
            .header("content-type", "application/x-www-form-urlencoded")
            .header("cookie", session.cookie.as_str())
            .header("sec-fetch-site", "same-origin")
            .body(Body::from("a=b"))
            .unwrap();
        let reply = call(&router, bad).await;
        assert_error(&reply, StatusCode::FORBIDDEN, "E-WEB-007", &what);
        assert_eq!(
            fixture.sink.events().len(),
            events_before.checked_add(1).unwrap(),
            "{what}"
        );
    }
    assert!(person_routes > 30, "{person_routes}");
}

#[test]
fn adapter_access_only_the_adapter_paths_have_the_adapter_class() {
    for row in rows_with_adapter_probes() {
        assert_eq!(
            matches!(row.access, Access::Adapter(_)),
            row.path.starts_with("/adapter/v1/"),
            "{} {}",
            row.method,
            row.path
        );
    }
}

#[tokio::test]
async fn adapter_access_lookalike_path_is_no_adapter_route() {
    let (fixture, session) = fixture();
    let mut rows = rows_with_adapter_probes();
    rows.push(person_row(LOOKALIKE));
    let router = router_of(&fixture, rows);
    let header = authorization("plc-m10");

    // A person route with a path that begins like an adapter path keeps the token rule.
    let reply = call(
        &router,
        bare_post(
            LOOKALIKE,
            &[
                ("cookie", session.cookie.as_str()),
                ("authorization", &header),
            ],
        ),
    )
    .await;

    assert_error(&reply, StatusCode::FORBIDDEN, "E-WEB-007", LOOKALIKE);
    assert!(!reached(&reply), "{}", reply.body);
    assert_eq!(fixture.sink.events().len(), 1);
}

#[tokio::test]
async fn adapter_access_lookalike_path_without_a_row_reaches_no_handler() {
    let (fixture, _session) = fixture();
    let router = router_of(&fixture, rows_with_adapter_probes());
    let header = authorization("plc-m10");

    let reply = call(&router, bare_post(LOOKALIKE, &[("authorization", &header)])).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND, "{}", reply.body);
    assert!(!reached(&reply), "{}", reply.body);
}

#[tokio::test]
async fn adapter_access_climbing_paths_reach_no_handler() {
    let (fixture, session) = fixture();
    let router = router_of(&fixture, rows_with_adapter_probes());
    let header = authorization("plc-m10");
    let before = format!("{:?}", fixture.store.state());

    for path in CLIMBING_PATHS {
        let reply = call(
            &router,
            bare_post(
                path,
                &[
                    ("cookie", session.cookie.as_str()),
                    ("authorization", &header),
                ],
            ),
        )
        .await;

        assert_eq!(
            reply.status,
            StatusCode::NOT_FOUND,
            "{path}: {}",
            reply.body
        );
        assert!(!reached(&reply), "{path}: {}", reply.body);
    }
    assert_eq!(format!("{:?}", fixture.store.state()), before);
}

#[tokio::test]
async fn adapter_access_climbing_paths_that_name_a_person_route_keep_the_token_rule() {
    let (fixture, session) = fixture();
    let mut rows = rows_with_adapter_probes();
    rows.extend(CLIMBING_PATHS.iter().map(|path| person_row(path)));
    rows.push(person_row(DEACTIVATE));
    let router = router_of(&fixture, rows);
    let header = authorization("plc-m10");

    for path in CLIMBING_PATHS {
        let reply = call(
            &router,
            bare_post(
                path,
                &[
                    ("cookie", session.cookie.as_str()),
                    ("authorization", &header),
                ],
            ),
        )
        .await;

        assert_error(&reply, StatusCode::FORBIDDEN, "E-WEB-007", path);
        assert!(!reached(&reply), "{path}: {}", reply.body);
    }
}

/// The three adapter paths of the real table. `{request_id}` holds a well-formed value.
fn adapter_paths() -> [String; 3] {
    [
        REPORTS.to_owned(),
        CLAIM.replace("{request_id}", REQUEST_ID),
        format!("/adapter/v1/load-requests/{REQUEST_ID}/result"),
    ]
}

/// `GET` is no listed method of an adapter route. The answer is the plain `404` of every other
/// route and not the JSON error body (`api.md` section 10.2, ADR-0227 (bz)).
#[tokio::test]
async fn adapter_access_unlisted_method_gets_the_plain_404_and_no_json_body() {
    let (fixture, _session) = fixture();
    let router = router_of(&fixture, table());
    let header = authorization("plc-m10");

    for path in adapter_paths() {
        let reply = call(
            &router,
            request(Method::GET, &path)
                .header("authorization", &header)
                .body(Body::empty())
                .unwrap(),
        )
        .await;

        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(reply.body, "Not found", "{path}");
        assert!(
            reply.header("content-type").starts_with("text/plain"),
            "{path}: {}",
            reply.header("content-type")
        );
        assert!(
            serde_json::from_str::<serde_json::Value>(&reply.body).is_err(),
            "{path}: {}",
            reply.body
        );
    }
}
