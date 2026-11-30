//! The XSS corpus through the stored `plc_symbol` of a parameter (task 8.5 of `plc-comm-driver`).
//!
//! `PlcSymbol` allows printable ASCII, so a payload with `<`, `>`, or `"` is a valid symbol. Only
//! the field `plc_symbol` holds the payload, so an escaped payload in an answer comes from the
//! symbol. The cell of the parameter table and the line of the parameter summary show it escaped.

use axum::http::StatusCode;

use super::{ADD, DRAFT, endpoint_of, key_of_row, post, with_value};
use crate::pages::recipes::test_world::recipe_world;
use crate::pages::test_helpers::{askama_escape, payloads};
use crate::pages::xss_kit::{assert_safe, has_control};
use crate::routes::matrix::fill;
use crate::test_support::Reply;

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
