//! Tests of the PLC symbol on the approval preview (task 8.4 of `plc-comm-driver`, spec "PLC
//! symbol on the diff page and the approval preview").

use recipe_domain::recipe::{PlcSymbol, RecipeVersionId, StoredParameter};

use super::preview_rows_tests::stored_parameter;
use super::preview_tests::{admin_preview, assert_before, part_of, section};
use crate::pages::audit::test_world::audit_world;
use crate::test_support::Fixture;

/// Give `SPEED` of `version` the symbol `symbol`, or no symbol for `None`.
async fn set_symbol(fixture: &Fixture, version: RecipeVersionId, symbol: Option<&str>) {
    let speed = stored_parameter(fixture, version, "SPEED").await;
    let changed = StoredParameter {
        plc_symbol: symbol.map(|text| PlcSymbol::parse(text).unwrap()),
        ..speed
    };
    fixture.store.seed_parameter(version, &changed);
}

#[tokio::test]
async fn approve_preview_changed_symbol_shows_the_old_and_the_new_symbol() {
    let world = audit_world().await;
    set_symbol(&world.fixture, world.data.r500_v1, Some("MAIN.Speed")).await;
    set_symbol(&world.fixture, world.data.r500_v2, Some("MAIN.Speed2")).await;
    let main = admin_preview(&world).await;
    let definitions = section(&main, "definitions");
    let row = part_of(definitions, "<td>PLC symbol</td>", "</tr>");
    assert_before(
        row,
        "<td class=\"data\">MAIN.Speed</td>",
        "<td class=\"data\">MAIN.Speed2</td>",
    );
    assert!(!definitions.contains("plc_symbol"), "{definitions}");
}

#[tokio::test]
async fn approve_preview_deleted_symbol_shows_the_old_symbol_and_the_word_for_no_value() {
    let world = audit_world().await;
    set_symbol(&world.fixture, world.data.r500_v1, Some("MAIN.Speed")).await;
    let main = admin_preview(&world).await;
    let row = part_of(
        section(&main, "definitions"),
        "<td>PLC symbol</td>",
        "</tr>",
    );
    assert_before(
        row,
        "<td class=\"data\">MAIN.Speed</td>",
        "<span class=\"diff-none\">none</span>",
    );
}
