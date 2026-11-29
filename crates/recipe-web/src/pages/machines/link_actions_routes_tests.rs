//! Tests of `POST /machines/{code}/load-requests/{request_id}/cancel` and `.../release` (task 7.19
//! of `machine-link`, design D10, ADR-0227, ADR-0163, `api.md` section 2.2).
//!
//! The tests use the live machine `M7`. A success answers with a fresh action part built from the
//! result of the command, so no read follows the commit.

use axum::http::StatusCode;
use recipe_app::memory::Fault;
use recipe_app::ports::LoadRequestRow;
use recipe_domain::audit::AuditAction;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use uuid::Uuid;

use super::machine_link_panel_tests::{at, request, unknown_request};
use crate::pages::test_helpers::assert_refusal_headers;
use crate::pages::test_helpers::{assert_clean_html, assert_error, assert_htmx_error};
use crate::test_support::plant::{M12_ID, World, world};
use crate::test_support::{Reply, TestSession};

/// The id of the pending request of `pending_request`.
const PENDING_ID: u128 = 8;
/// The id of the request of `unknown_request`.
const UNKNOWN_ID: u128 = 5;
/// The id of a request that no machine holds.
const MISSING_ID: u128 = 99;
/// The text of the nil UUID. No answer to a malformed `{request_id}` shows an invented id.
const NIL_ID: &str = "00000000-0000-0000-0000-000000000000";
/// The start of the answer: the action part.
const PART_START: &str = "<div id=\"machine-link-actions\">";
/// The address of the machine page of `M7`.
const MACHINE_HREF: &str = "/machines/M7";

/// Return a `pending` request of `M7` that the adapter may still claim.
fn pending_request() -> LoadRequestRow {
    LoadRequestRow {
        claim_deadline: at(60),
        requested_at: at(-1),
        ..request(PENDING_ID, LoadRequestState::Pending)
    }
}

/// Return the route of the request `id` of `M7` with the last segment `verb`.
fn route(id: &str, verb: &str) -> String {
    format!("/machines/M7/load-requests/{id}/{verb}")
}

/// Return the route of the request `number` of `M7` with the last segment `verb`.
fn route_of(number: u128, verb: &str) -> String {
    route(
        &LoadRequestId::from(Uuid::from_u128(number)).to_string(),
        verb,
    )
}

/// Send the form with only the CSRF token to `path` as `session`. `htmx` adds `HX-Request`.
async fn send(world: &World, session: &TestSession, path: &str, htmx: bool) -> Reply {
    let body = format!("csrf_token={}", session.csrf);
    world.post(session, path, &body, htmx).await
}

/// Return the actions of the audit entries of the store.
fn audit_actions(world: &World) -> Vec<AuditAction> {
    world
        .fixture
        .store
        .audit_entries()
        .iter()
        .map(|entry| entry.action())
        .collect()
}

/// Assert that `reply` is the action part without a form.
fn assert_part_without_form(reply: &Reply) {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(reply.body.starts_with(PART_START), "{}", reply.body);
    assert!(reply.body.ends_with("</div>"), "{}", reply.body);
    assert!(!reply.body.contains("<form"), "{}", reply.body);
    assert_clean_html(&reply.body);
}

/// Assert that `reply` is the action part with the one form `verb` that posts to `action`.
///
/// The button names the reference number and the version number of the request.
fn assert_part_with_form(reply: &Reply, action: &str, verb: &str) {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(reply.body.starts_with(PART_START), "{}", reply.body);
    assert_eq!(reply.body.matches("<form").count(), 1, "{}", reply.body);
    assert!(
        reply.body.contains(&format!("action=\"{action}\"")),
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains("the load of R-100 version 2"),
        "{verb}: {}",
        reply.body
    );
    assert_clean_html(&reply.body);
}

// --- Cancel --------------------------------------------------------------------------------------

#[tokio::test]
async fn link_actions_routes_cancel_success_answers_a_fresh_action_part() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());

    let reply = send(
        &world,
        &world.operator,
        &route_of(PENDING_ID, "cancel"),
        true,
    )
    .await;

    assert_part_without_form(&reply);
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadCancelled]);
}

#[tokio::test]
async fn link_actions_routes_cancel_without_htmx_gives_303_to_the_machine_page() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());

    let reply = send(
        &world,
        &world.operator,
        &route_of(PENDING_ID, "cancel"),
        false,
    )
    .await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    assert_eq!(reply.header("location"), MACHINE_HREF);
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadCancelled]);
}

#[tokio::test]
async fn link_actions_routes_cancel_answers_from_the_result_when_a_read_fails_after_the_commit() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    world
        .fixture
        .store
        .fail_begin_after_commit(Fault::Unavailable);

    let reply = send(
        &world,
        &world.operator,
        &route_of(PENDING_ID, "cancel"),
        true,
    )
    .await;

    assert_part_without_form(&reply);
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadCancelled]);
}

#[tokio::test]
async fn link_actions_routes_cancel_without_htmx_redirects_when_a_read_fails_after_the_commit() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    world
        .fixture
        .store
        .fail_begin_after_commit(Fault::Unavailable);

    let reply = send(
        &world,
        &world.operator,
        &route_of(PENDING_ID, "cancel"),
        false,
    )
    .await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    assert_eq!(reply.header("location"), MACHINE_HREF);
}

#[tokio::test]
async fn link_actions_routes_repeated_cancel_gives_the_same_part_and_writes_nothing() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    let path = route_of(PENDING_ID, "cancel");
    let first = send(&world, &world.operator, &path, true).await;
    assert_part_without_form(&first);
    let after_first = world.fixture.snapshot();

    let again = send(&world, &world.operator, &path, true).await;

    assert_part_without_form(&again);
    assert_eq!(world.fixture.snapshot(), after_first);
}

#[tokio::test]
async fn link_actions_routes_cancel_of_an_old_request_with_a_newer_pending_one_holds_its_cancel_form()
 {
    let world = world();
    let old = LoadRequestRow {
        ended_at: Some(at(-30)),
        ..request(PENDING_ID, LoadRequestState::Cancelled)
    };
    let newer = LoadRequestRow {
        claim_deadline: at(60),
        requested_at: at(-1),
        ..request(PENDING_ID + 1, LoadRequestState::Pending)
    };
    world.fixture.store.seed_load_request(&old);
    world.fixture.store.seed_load_request(&newer);

    let reply = send(
        &world,
        &world.operator,
        &route_of(PENDING_ID, "cancel"),
        true,
    )
    .await;

    assert_part_with_form(&reply, &route_of(PENDING_ID + 1, "cancel"), "cancel");
    assert!(audit_actions(&world).is_empty());
}

#[tokio::test]
async fn link_actions_routes_cancel_after_the_claim_deadline_gives_e_lnk_005() {
    let world = world();
    world
        .fixture
        .store
        .seed_load_request(&request(PENDING_ID, LoadRequestState::Pending));
    let before = world.fixture.snapshot();

    let reply = send(
        &world,
        &world.operator,
        &route_of(PENDING_ID, "cancel"),
        true,
    )
    .await;

    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-LNK-005");
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn link_actions_routes_cancel_of_a_claimed_request_gives_e_lnk_006() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());

    let reply = send(
        &world,
        &world.operator,
        &route_of(UNKNOWN_ID, "cancel"),
        true,
    )
    .await;

    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-LNK-006");
}

// --- Release -------------------------------------------------------------------------------------

#[tokio::test]
async fn link_actions_routes_release_success_answers_a_fresh_action_part() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());

    let reply = send(
        &world,
        &world.operator,
        &route_of(UNKNOWN_ID, "release"),
        true,
    )
    .await;

    assert_part_without_form(&reply);
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadReleased]);
}

#[tokio::test]
async fn link_actions_routes_release_without_htmx_gives_303_to_the_machine_page() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());

    let reply = send(
        &world,
        &world.operator,
        &route_of(UNKNOWN_ID, "release"),
        false,
    )
    .await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    assert_eq!(reply.header("location"), MACHINE_HREF);
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadReleased]);
}

#[tokio::test]
async fn link_actions_routes_release_answers_from_the_result_when_a_read_fails_after_the_commit() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());
    world
        .fixture
        .store
        .fail_begin_after_commit(Fault::Unavailable);

    let reply = send(
        &world,
        &world.operator,
        &route_of(UNKNOWN_ID, "release"),
        true,
    )
    .await;

    assert_part_without_form(&reply);
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadReleased]);
}

#[tokio::test]
async fn link_actions_routes_repeated_release_gives_the_same_part_and_writes_nothing() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());
    let path = route_of(UNKNOWN_ID, "release");
    let first = send(&world, &world.operator, &path, true).await;
    assert_part_without_form(&first);
    let after_first = world.fixture.snapshot();

    let again = send(&world, &world.operator, &path, true).await;

    assert_part_without_form(&again);
    assert_eq!(world.fixture.snapshot(), after_first);
}

#[tokio::test]
async fn link_actions_routes_release_of_an_old_request_with_a_newer_unknown_one_holds_its_release_form()
 {
    let world = world();
    let old = LoadRequestRow {
        released_by: Some(UserId::from(Uuid::from_u128(1))),
        released_at: Some(at(-30)),
        ..request(PENDING_ID, LoadRequestState::Released)
    };
    let newer = LoadRequestRow {
        id: LoadRequestId::from(Uuid::from_u128(UNKNOWN_ID)),
        ..unknown_request()
    };
    world.fixture.store.seed_load_request(&old);
    world.fixture.store.seed_load_request(&newer);

    let reply = send(
        &world,
        &world.operator,
        &route_of(PENDING_ID, "release"),
        true,
    )
    .await;

    assert_part_with_form(&reply, &route_of(UNKNOWN_ID, "release"), "release");
    assert!(audit_actions(&world).is_empty());
}

#[tokio::test]
async fn link_actions_routes_release_of_a_running_request_gives_e_lnk_017() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());

    let reply = send(
        &world,
        &world.operator,
        &route_of(PENDING_ID, "release"),
        true,
    )
    .await;

    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-LNK-017");
    assert!(audit_actions(&world).is_empty());
}

// --- Path values, form, and mode (both routes) ---------------------------------------------------

#[tokio::test]
async fn link_actions_routes_malformed_request_id_gives_404_e_web_005() {
    let world = world();
    for verb in ["cancel", "release"] {
        for id in ["abc", "0", "not-a-uuid-at-all"] {
            let reply = send(&world, &world.operator, &route(id, verb), true).await;
            assert_htmx_error(&reply, StatusCode::NOT_FOUND, "E-WEB-005");
            assert!(!reply.body.contains(NIL_ID), "{id}: {}", reply.body);
        }
    }
}

#[tokio::test]
async fn link_actions_routes_unknown_request_id_gives_404_e_web_005() {
    let world = world();
    for verb in ["cancel", "release"] {
        let reply = send(&world, &world.operator, &route_of(MISSING_ID, verb), true).await;
        assert_htmx_error(&reply, StatusCode::NOT_FOUND, "E-WEB-005");
    }
}

#[tokio::test]
async fn link_actions_routes_request_of_another_machine_gives_404_and_changes_nothing() {
    // One machine holds one active request, so each request gets its own world.
    let other = recipe_domain::plant::MachineId::from(M12_ID);
    let cases = [
        (
            LoadRequestRow {
                machine: other,
                ..pending_request()
            },
            route_of(PENDING_ID, "cancel"),
        ),
        (
            LoadRequestRow {
                machine: other,
                ..unknown_request()
            },
            route_of(UNKNOWN_ID, "release"),
        ),
    ];

    for (row, path) in &cases {
        let world = world();
        assert!(world.fixture.store.seed_load_request(row));
        let before = world.fixture.snapshot();

        let reply = send(&world, &world.operator, path, true).await;

        assert_htmx_error(&reply, StatusCode::NOT_FOUND, "E-WEB-005");
        assert_eq!(world.fixture.snapshot(), before, "{path}");
    }
}

#[tokio::test]
async fn link_actions_routes_malformed_machine_code_gives_404_e_web_005() {
    let world = world();
    let id = LoadRequestId::from(Uuid::from_u128(PENDING_ID));
    let path = format!("/machines/bad%20code/load-requests/{id}/cancel");

    let reply = send(&world, &world.operator, &path, true).await;

    assert_htmx_error(&reply, StatusCode::NOT_FOUND, "E-WEB-005");
}

#[tokio::test]
async fn link_actions_routes_unknown_form_field_gives_422_e_web_008() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    let body = format!("csrf_token={}&extra=1", world.operator.csrf);

    let reply = world
        .post(
            &world.operator,
            &route_of(PENDING_ID, "cancel"),
            &body,
            true,
        )
        .await;

    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    assert!(audit_actions(&world).is_empty());
}

#[tokio::test]
async fn link_actions_routes_read_only_mode_gives_503_e_web_006_and_writes_nothing() {
    // One machine holds one active request, so each request gets its own world.
    let cases = [
        (pending_request(), route_of(PENDING_ID, "cancel")),
        (unknown_request(), route_of(UNKNOWN_ID, "release")),
    ];

    for (row, path) in &cases {
        let world = world();
        assert!(world.fixture.store.seed_load_request(row));
        world.fixture.state.read_only().set(true);
        let before = world.fixture.snapshot();

        for htmx in [false, true] {
            let reply = send(&world, &world.operator, path, htmx).await;
            assert_error(&reply, StatusCode::SERVICE_UNAVAILABLE, "E-WEB-006", path);
            assert_refusal_headers(&reply, htmx, path);
        }

        assert_eq!(world.fixture.snapshot(), before, "{path}");
    }
}

#[tokio::test]
async fn link_actions_routes_a_forbidden_role_gets_no_change() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    let session =
        world
            .fixture
            .seed_session(50, recipe_domain::identity::Role::ExportClient, false);
    let before = world.fixture.snapshot();

    let reply = send(&world, &session, &route_of(PENDING_ID, "cancel"), true).await;

    assert_htmx_error(&reply, StatusCode::FORBIDDEN, "E-WEB-002");
    assert_eq!(world.fixture.snapshot(), before);
}
