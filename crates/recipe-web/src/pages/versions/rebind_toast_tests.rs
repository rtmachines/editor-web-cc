//! Tests of the toast of a rebind: the change number (task 4.5, design D4, ADR-0108 (f)) and the
//! name of the target (task 3.2, design D5, ADR-0245 (b), (c)).

use axum::http::StatusCode;
use recipe_domain::plant::{PlcTypeId, Primitive, RecordShape};
use recipe_domain::recipe::ParameterKey;

use super::rebind_world::{REBIND, body_v3, bounded_world, seed_zone_v4};
use crate::pages::draft_reply::toast_number_tests::assert_toast_number;
use crate::pages::recipes::test_world::recipe_world;
use crate::test_support::capture_logs;
use crate::test_support::plant::World;
use crate::test_support::recipes::ZONES_KEY;

/// The four elements of `ZONES`.
const ALL: [u32; 4] = [1, 2, 3, 4];

/// Return the struct row that the array type of `ZONES` holds, read from the stored draft.
fn zones_element(world: &World) -> PlcTypeId {
    let key = ParameterKey::from(ZONES_KEY);
    let state = world.fixture.store.state();
    let stored = state
        .parameters_of(world.ids.draft)
        .into_iter()
        .find(|parameter| parameter.key == key)
        .unwrap();
    let shape = state.plc_type(stored.plc_type).unwrap().shape();
    let element = match shape {
        RecordShape::Array { element, .. } => Some(*element),
        _other => None,
    };
    element.unwrap()
}

/// Return the content of the out-of-band `#toast` of a success answer: the text up to the panel.
fn toast_of(body: &str) -> &str {
    let (_before, rest) = body
        .split_once("<div id=\"toast\" hx-swap-oob=\"innerHTML\">")
        .unwrap();
    rest.split("<div id=\"error-panel\"").next().unwrap()
}

#[tokio::test]
async fn toast_of_a_rebind_names_the_change_number() {
    let world = recipe_world();
    let body = body_v3(&world, "1", &ALL, "12.5");
    let reply = world.post(&world.engineer, REBIND, &body, true).await;
    assert_toast_number(&reply, "The parameters use ST_Zone@3.", 2);
}

/// W-21: a stale form finds no group, so the name of the target comes from the version view.
#[tokio::test]
async fn toast_of_a_rebind_by_a_stale_form_names_the_target_and_holds_no_uuid() {
    let world = recipe_world();
    let zone_v3 = super::rebind_world::zone_v3(&world);
    seed_zone_v4(
        &world,
        &[("speed", Primitive::Int), ("temp_min", Primitive::Real)],
    );
    let body = body_v3(&world, "1", &ALL, "12.5");
    let reply = world.post(&world.engineer, REBIND, &body, true).await;
    assert_eq!(zones_element(&world), zone_v3, "the commit uses ST_Zone@3");
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let toast = toast_of(&reply.body);
    assert!(toast.contains("ST_Zone@3"), "{}", reply.body);
    assert!(!toast.contains(&zone_v3.to_string()), "{toast}");
    assert!(!toast.contains(&world.ids.zone_v2.to_string()), "{toast}");
}

/// ADR-0245 (b), (c): no source names the target, so the answer is the saved notice.
#[tokio::test]
async fn rebind_to_the_newest_revision_without_a_form_gives_the_saved_notice() {
    let world = bounded_world(3);
    let zone_v3 = super::rebind_world::zone_v3(&world);
    let body = body_v3(&world, "1", &ALL, "12.5");
    let (logs, _guard) = capture_logs();
    let reply = world.post(&world.engineer, REBIND, &body, true).await;
    assert_eq!(zones_element(&world), zone_v3, "the commit uses ST_Zone@3");
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.header("hx-retarget"), "#toast", "{:?}", reply.headers);
    assert_eq!(reply.header("hx-reswap"), "innerHTML");
    assert_eq!(reply.header("hx-trigger"), "{\"rowVersion\": 2}");
    let toast = reply.body.as_str();
    assert!(
        toast.contains("The change is saved. Reload the page."),
        "{}",
        reply.body
    );
    assert!(!toast.contains(&zone_v3.to_string()), "{toast}");
    let id = reply.header("x-request-id");
    let logs = logs.text();
    let lines: Vec<&str> = logs
        .lines()
        .filter(|line| line.contains("E-WEB-010"))
        .collect();
    assert_eq!(lines.len(), 1, "{logs}");
    let line = lines.first().unwrap();
    assert!(line.contains("WARN"), "{line}");
    assert!(line.contains(&format!("request_id={id}")), "{line}");
}
