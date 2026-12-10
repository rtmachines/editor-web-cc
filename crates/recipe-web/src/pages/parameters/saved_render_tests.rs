//! Test of the saved answer of a definition save whose render fails (task 3.3, design D6,
//! ADR-0245 (a), (d), (e)).
//!
//! The command is committed. The stored view has the tree of another type, so `stored_shown`
//! fails with `E-WEB-010`. The answer must still be the saved notice with the new `rowVersion`.
//! The request has no language cookie, so the notice has the default `pl` text.
use axum::body::to_bytes;
use axum::extract::FromRequestParts as _;
use axum::http::{Method, Request, StatusCode};
use recipe_app::recipe::DraftOutput;
use recipe_domain::audit::RequestId;
use recipe_domain::identity::SessionToken;
use recipe_domain::recipe::{ParameterKey, ReferenceNumber};
use uuid::Uuid;

use super::definition::check;
use super::edit::committed_answer;
use super::fields::{FieldSet, read_body};
use super::page::read_parameter;
use super::reply::{Ctx, Target, load_shown};
use super::test_kit::{SPEED_FIELDS, form, parameter_path};
use super::tree_kit::line_tree;
use crate::client::ClientAddr;
use crate::pages::PageRequest;
use crate::pages::recipes::test_world::recipe_world;
use crate::pipeline::HX_REQUEST;
use crate::state::WebState;
use crate::test_support::PEER;
use crate::test_support::capture_logs;
use crate::test_support::recipes::SPEED_KEY;

/// The number of the seeded ProcessEngineer session of the plant world.
const ENGINEER_SESSION: u8 = 2;
/// The new `row_version` that the committed command gave.
const COMMITTED_ROW_VERSION: i64 = 7;
/// The upper limit of the bytes of the answer that the test reads.
const BODY_LIMIT: usize = 64 * 1024;
/// The distinct, non-nil id of the request of the test.
const REQUEST_ID: u128 = 0x5a17_ed00_0000_0000_0000_0000_0000_0042;

/// Builds the request of the seeded ProcessEngineer session for the definition route.
async fn engineer_request(state: &WebState) -> PageRequest {
    let token = SessionToken::from_bytes([ENGINEER_SESSION; 16]);
    let auth = recipe_app::identity::authenticate(state.identity(), &token)
        .await
        .unwrap()
        .unwrap();
    let uri = parameter_path(SPEED_KEY, "/definition");
    let request = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(HX_REQUEST, "true");
    let (mut parts, ()) = request.body(()).unwrap().into_parts();
    parts.extensions.insert(ClientAddr::of(PEER.ip()));
    parts.extensions.insert(Some(auth));
    parts
        .extensions
        .insert(RequestId::from(Uuid::from_u128(REQUEST_ID)));
    PageRequest::from_request_parts(&mut parts, state)
        .await
        .map_err(|_rejection| "rejected")
        .unwrap()
}

/// Names the speed parameter of version 3 of recipe R-100.
fn speed_target() -> Target {
    Target {
        reference: ReferenceNumber::parse("R-100").unwrap(),
        number: 3,
        key: Some(ParameterKey::from(SPEED_KEY)),
    }
}

#[tokio::test]
async fn render_fault_after_a_committed_save_gives_the_saved_notice() {
    let world = recipe_world();
    let state = &world.fixture.state;
    let page = engineer_request(state).await;
    let target = speed_target();
    let ctx = Ctx {
        state,
        request: &page,
        target: &target,
    };
    let sent = read_body(form(&SPEED_FIELDS).as_bytes(), FieldSet::Parameter).unwrap();
    let checked = check(&sent);
    let definition = checked.definition.unwrap();
    let shown = load_shown(ctx, checked.type_expr, None).await.unwrap();
    let mut view = read_parameter(ctx).await.unwrap();
    view.tree = Some(line_tree());
    let output = DraftOutput {
        version: view.detail.id,
        row_version: COMMITTED_ROW_VERSION,
    };
    let key = ParameterKey::from(SPEED_KEY);
    let (logs, _guard) = capture_logs();
    let answer = committed_answer(ctx, (&shown.form, &definition), (key, output), Ok(view));
    let response = answer.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let headers = response.headers().clone();
    let header = |name: &str| headers.get(name).unwrap().to_str().unwrap().to_owned();
    assert_eq!(header("hx-retarget"), "#toast");
    assert_eq!(header("hx-trigger"), "{\"rowVersion\": 7}");
    let body = to_bytes(response.into_body(), BODY_LIMIT).await.unwrap();
    let body = String::from_utf8(body.to_vec()).unwrap();
    assert!(body.contains("Zmiana jest zapisana."), "{body}");
    let logs = logs.text();
    let lines: Vec<&str> = logs
        .lines()
        .filter(|line| line.contains("E-WEB-010"))
        .collect();
    assert_eq!(lines.len(), 1, "{logs}");
    let line = lines.first().unwrap();
    assert!(line.contains("WARN"), "{line}");
    let expected = format!("request_id={}", Uuid::from_u128(REQUEST_ID));
    assert!(line.contains(&expected), "{line}");
    assert!(!line.contains(&Uuid::nil().to_string()), "{line}");
    assert!(
        line.contains("answer failed after a committed change"),
        "{line}"
    );
}
