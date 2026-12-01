//! Tests of the PLC symbol on the diff page (task 8.4 of `plc-comm-driver`, spec "PLC symbol on
//! the diff page and the approval preview").

use axum::http::StatusCode;
use recipe_app::ports::{Isolation, Transaction as _};
use recipe_domain::recipe::{PlcSymbol, RecipeVersionId, StoredParameter};

use super::test_world::R500_DIFF;
use crate::pages::audit::test_world::audit_world;
use crate::pages::test_helpers::{assert_before, assert_clean_html, part_of, section};
use crate::test_support::Fixture;
use crate::test_support::plant::main_of;

/// Return the stored parameter `SPEED` of `version`.
async fn stored_speed(fixture: &Fixture, version: RecipeVersionId) -> StoredParameter {
    let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();
    let stored = tx.recipes().version_parameters(version).await.unwrap();
    drop(tx);
    stored
        .into_iter()
        .find(|parameter| parameter.tag.as_str() == "SPEED")
        .unwrap()
}

/// Give `SPEED` of `version` the symbol `symbol`, or no symbol for `None`.
async fn set_symbol(fixture: &Fixture, version: RecipeVersionId, symbol: Option<&str>) {
    let speed = stored_speed(fixture, version).await;
    let changed = StoredParameter {
        plc_symbol: symbol.map(|text| PlcSymbol::parse(text).unwrap()),
        ..speed
    };
    fixture.store.seed_parameter(version, &changed);
}

#[tokio::test]
async fn diff_page_deleted_symbol_shows_the_old_symbol_and_the_word_for_no_value() {
    let world = audit_world().await;
    set_symbol(&world.fixture, world.data.r500_v1, Some("MAIN.Speed")).await;
    let reply = world.get_en(&world.data.admin, R500_DIFF).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_clean_html(&reply.body);
    let definitions = section(main_of(&reply.body), "definitions");
    assert!(!definitions.contains("plc_symbol"), "{definitions}");
    let row = part_of(definitions, "<td>PLC symbol</td>", "</tr>");
    assert_before(
        row,
        "<td class=\"data\">MAIN.Speed</td>",
        "<span class=\"diff-none\">none</span>",
    );
}
