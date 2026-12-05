//! Tests of the passive request of the session layer (task 7.11, design D10, `api.md` section 7.2).

use axum::http::StatusCode;
use time::Duration;

use crate::test_support::plant::{M7_ID, World, world};
use crate::test_support::{Reply, TestSession};

/// The idle timeout of a seeded session, in seconds (`session.idle_timeout`).
const IDLE_SECONDS: i64 = 1800;
/// The two headers that mark a passive request of the machine page.
const PASSIVE: [(&str, &str); 2] = [("hx-request", "true"), ("hx-target", "machine-link-panel")];
/// The same headers with another target. The request is a normal request.
const OTHER_TARGET: [(&str, &str); 2] = [("hx-request", "true"), ("hx-target", "content")];
/// The machine page. It is the route of the passive request.
const MACHINE_PAGE: &str = "/machines/M7";
/// A route that is not a machine page.
const OTHER_ROUTE: &str = "/machines/M7/units";

/// Return the path of the machine page by identifier. It is the second route of the passive request.
fn by_id() -> String {
    format!("/machines/by-id/{M7_ID}")
}

fn pass(world: &World, seconds: i64) {
    world
        .fixture
        .store
        .clock()
        .advance(Duration::seconds(seconds));
}

async fn get_as(
    world: &World,
    session: &TestSession,
    path: &str,
    headers: &[(&str, &str)],
) -> Reply {
    world.get(session, path, headers).await
}

fn assert_ended(reply: &Reply) {
    assert_eq!(reply.header("hx-redirect"), "/login", "{}", reply.body);
    assert!(!reply.status.is_success(), "{}", reply.status);
}

#[tokio::test]
async fn passive_request_session_with_only_passive_requests_ends_after_the_idle_timeout() {
    let world = world();
    let session = &world.admin;
    pass(&world, 1000);
    let first = get_as(&world, session, MACHINE_PAGE, &PASSIVE).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    pass(&world, 700);
    let second = get_as(&world, session, MACHINE_PAGE, &PASSIVE).await;
    assert_eq!(second.status, StatusCode::OK, "{}", second.body);
    pass(&world, 200);
    let ended = get_as(&world, session, MACHINE_PAGE, &PASSIVE).await;
    assert_ended(&ended);
}

#[tokio::test]
async fn passive_request_by_identifier_route_does_not_renew_the_session() {
    let world = world();
    let session = &world.admin;
    pass(&world, 1000);
    get_as(&world, session, &by_id(), &PASSIVE).await;
    pass(&world, 900);
    let ended = get_as(&world, session, MACHINE_PAGE, &PASSIVE).await;
    assert_ended(&ended);
}

#[tokio::test]
async fn passive_request_that_is_not_passive_renews_the_session() {
    let world = world();
    let session = &world.admin;
    pass(&world, 1000);
    let renewing = get_as(&world, session, MACHINE_PAGE, &[]).await;
    assert_eq!(renewing.status, StatusCode::OK, "{}", renewing.body);
    pass(&world, 1500);
    let kept = get_as(&world, session, MACHINE_PAGE, &PASSIVE).await;
    assert_eq!(kept.status, StatusCode::OK, "{}", kept.body);
    pass(&world, IDLE_SECONDS - 1000);
    let ended = get_as(&world, session, MACHINE_PAGE, &PASSIVE).await;
    assert_ended(&ended);
}

#[tokio::test]
async fn passive_request_with_only_one_header_renews_the_session() {
    for headers in [&PASSIVE[..1], &PASSIVE[1..], &OTHER_TARGET[..]] {
        let world = world();
        let session = &world.admin;
        pass(&world, 1000);
        let renewing = get_as(&world, session, MACHINE_PAGE, headers).await;
        assert_eq!(renewing.status, StatusCode::OK, "{}", renewing.body);
        pass(&world, 1500);
        let kept = get_as(&world, session, MACHINE_PAGE, &PASSIVE).await;
        assert_eq!(kept.status, StatusCode::OK, "{headers:?}: {}", kept.body);
    }
}

#[tokio::test]
async fn passive_request_get_of_another_route_with_both_headers_renews_the_session() {
    let world = world();
    let session = &world.admin;
    pass(&world, 1000);
    let renewing = get_as(&world, session, OTHER_ROUTE, &PASSIVE).await;
    assert_eq!(renewing.status, StatusCode::OK, "{}", renewing.body);
    pass(&world, 1500);
    let kept = get_as(&world, session, MACHINE_PAGE, &PASSIVE).await;
    assert_eq!(kept.status, StatusCode::OK, "{}", kept.body);
}

#[tokio::test]
async fn passive_request_form_post_with_both_headers_renews_the_session() {
    let world = world();
    let session = &world.engineer;
    pass(&world, 1000);
    let renewing = world
        .post_with(
            session,
            "/machines/M7/rename",
            "name=Renamed&machine_id=73570001-0000-0000-0000-000000000007",
            &PASSIVE,
        )
        .await;
    assert_eq!(renewing.status, StatusCode::OK, "{}", renewing.body);
    pass(&world, 1500);
    let kept = get_as(&world, session, MACHINE_PAGE, &PASSIVE).await;
    assert_eq!(kept.status, StatusCode::OK, "{}", kept.body);
}

#[tokio::test]
async fn passive_request_without_a_session_gets_the_redirect_to_the_login() {
    let world = world();
    let reply =
        crate::test_support::get_with(&world.fixture.router(), MACHINE_PAGE, &PASSIVE).await;
    assert_ended(&reply);
}
