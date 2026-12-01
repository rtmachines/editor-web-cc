//! The XSS corpus through the stored `plc_symbol` of a parameter (task 8.5 of `plc-comm-driver`).
//!
//! `PlcSymbol` allows printable ASCII, so a payload with `<`, `>`, or `"` is a valid symbol. Only
//! the field `plc_symbol` holds the payload, so an escaped payload in an answer comes from the
//! symbol. The cell of the parameter table and the line of the parameter summary show it escaped.
//! The diff page, the approval preview, and the message of `E-RCP-059` show it escaped too
//! (finding W4 of the code review).

use axum::http::StatusCode;
use recipe_app::ports::{Isolation, Transaction as _};
use recipe_domain::recipe::{PlcSymbol, RecipeVersionId, StoredParameter};

use super::{ADD, DRAFT, endpoint_of, key_of_row, post, with_value};
use crate::pages::audit::test_world::audit_world;
use crate::pages::recipes::test_world::recipe_world;
use crate::pages::test_helpers::{askama_escape, part_of, payloads, section};
use crate::pages::xss_kit::{assert_safe, has_control};
use crate::routes::matrix::fill;
use crate::test_support::plant::main_of;
use crate::test_support::{Fixture, Reply};

/// The diff page of version 2 of `R-500` against version 1.
const R500_DIFF: &str = "/recipes/R-500/versions/2/diff/1";
/// The approval preview of version 2 of `R-500`.
const R500_PREVIEW: &str = "/recipes/R-500/versions/2/approve";
/// A symbol without markup, for the side of a change that holds no payload.
const PLAIN_SYMBOL: &str = "MAIN.Plain";

/// Assert that the answer holds the escaped payload in the table cell and nowhere else as raw text.
fn assert_cell(reply: &Reply, payload: &str, what: &str) {
    let cell = format!("<td class=\"data\">{}</td>", askama_escape(payload));
    assert_eq!(reply.status, StatusCode::OK, "{what}: {}", reply.body);
    assert!(
        reply.body.contains(&cell),
        "{what}: no cell in {}",
        reply.body
    );
    assert_safe(reply, payload, what);
}

#[tokio::test]
async fn recipe_xss_plc_symbol_is_stored_and_shown_escaped_in_the_table_and_the_summary() {
    let mut stored = 0_usize;
    for payload in payloads().iter().filter(|payload| !has_control(payload)) {
        let world = recipe_world();
        let body = with_value(&fill(endpoint_of(ADD).body), "plc_symbol", payload, "");
        let added = post(&world, &fill(ADD), &body).await;
        assert_cell(&added, payload, "POST parameters");
        let table = world
            .get(&world.admin, &format!("{DRAFT}/parameters"), &[])
            .await;
        assert_cell(&table, payload, "GET parameters");
        let page = format!("{DRAFT}/parameters/{}", key_of_row(&added.body));
        let summary = world.get(&world.admin, &page, &[]).await;
        let line = format!("<dd class=\"data\">{}</dd>", askama_escape(payload));
        assert_eq!(summary.status, StatusCode::OK, "{page}");
        assert!(summary.body.contains(&line), "{page}: {}", summary.body);
        assert_safe(&summary, payload, &page);
        stored = stored.checked_add(1).unwrap();
    }
    assert!(stored > 0, "no payload was stored");
}

/// Give `SPEED` of `version` the symbol `symbol`.
async fn set_symbol(fixture: &Fixture, version: RecipeVersionId, symbol: &str) {
    let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();
    let stored = tx.recipes().version_parameters(version).await.unwrap();
    drop(tx);
    let speed = stored
        .into_iter()
        .find(|parameter| parameter.tag.as_str() == "SPEED")
        .unwrap();
    let changed = StoredParameter {
        plc_symbol: Some(PlcSymbol::parse(symbol).unwrap()),
        ..speed
    };
    fixture.store.seed_parameter(version, &changed);
}

/// Assert that the row "PLC symbol" of the definitions shows the escaped payload as a cell.
fn assert_symbol_row(reply: &Reply, payload: &str, what: &str) {
    assert_eq!(reply.status, StatusCode::OK, "{what}: {}", reply.body);
    let definitions = section(main_of(&reply.body), "definitions");
    let row = part_of(definitions, "<td>PLC symbol</td>", "</tr>");
    let cell = format!("<td class=\"data\">{}</td>", askama_escape(payload));
    assert!(row.contains(&cell), "{what}: no cell in {row}");
    assert_safe(reply, payload, what);
}

/// Send the page `path` after the symbol of `SPEED` changed from `old` to `new`.
///
/// Version 1 of `R-500` is the old side. Version 2 is the new side.
async fn page_after_symbol_change(path: &str, old: &str, new: &str) -> Reply {
    let world = audit_world().await;
    set_symbol(&world.fixture, world.data.r500_v1, old).await;
    set_symbol(&world.fixture, world.data.r500_v2, new).await;
    world.get_en(&world.data.admin, path).await
}

/// Assert that `path` shows the payload escaped as the old and as the new symbol of a change.
async fn assert_page_escapes_symbol_on_both_sides(path: &str) {
    let mut shown = 0_usize;
    for payload in payloads().iter().filter(|payload| !has_control(payload)) {
        let old = page_after_symbol_change(path, payload, PLAIN_SYMBOL).await;
        assert_symbol_row(&old, payload, &format!("{path} old side"));
        let new = page_after_symbol_change(path, PLAIN_SYMBOL, payload).await;
        assert_symbol_row(&new, payload, &format!("{path} new side"));
        shown = shown.checked_add(1).unwrap();
    }
    assert!(shown > 0, "no payload was shown");
}

#[tokio::test]
async fn recipe_xss_plc_symbol_is_shown_escaped_on_the_diff_page() {
    assert_page_escapes_symbol_on_both_sides(R500_DIFF).await;
}

#[tokio::test]
async fn recipe_xss_plc_symbol_is_shown_escaped_in_the_approval_preview() {
    assert_page_escapes_symbol_on_both_sides(R500_PREVIEW).await;
}

#[tokio::test]
async fn recipe_xss_plc_symbol_is_shown_escaped_in_the_e_rcp_059_message() {
    let mut refused = 0_usize;
    for payload in payloads().iter().filter(|payload| !has_control(payload)) {
        let world = recipe_world();
        let first = with_value(&fill(endpoint_of(ADD).body), "plc_symbol", payload, "");
        let added = post(&world, &fill(ADD), &first).await;
        assert_eq!(added.status, StatusCode::OK, "{}", added.body);
        let second = with_value(&first, "tag", "OTHER_P", "");
        let second = with_value(&second, "s7_address", "DB9.DBW2", "");
        let second = with_value(&second, "ordinal", "1", "");
        let second = with_value(&second, "row_version", "2", "");
        let reply = post(&world, &fill(ADD), &second).await;
        assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.body);
        assert!(reply.body.contains("E-RCP-059"), "{}", reply.body);
        let message = askama_escape(payload);
        assert!(
            reply.body.contains(&message),
            "no message in {}",
            reply.body
        );
        assert_safe(&reply, payload, "E-RCP-059");
        refused = refused.checked_add(1).unwrap();
    }
    assert!(refused > 0, "no payload was refused");
}
