//! Tests of the PLC symbol in the parameter table of a version (task 8.4 of `plc-comm-driver`).
//!
//! The tests send `GET /recipes/R-100/versions/{n}` through the router with the memory adapter.

use axum::http::StatusCode;
use recipe_domain::recipe::{ParameterId, PlcSymbol, RecipeVersionId, StoredParameter};
use uuid::Uuid;

use crate::pages::recipes::test_world::recipe_world;
use crate::test_support::plant::{APPROVED_ID, DRAFT_ID, World, main_of};

/// The version page of the approved version 2 of `R-100`.
const APPROVED_PAGE: &str = "/recipes/R-100/versions/2";
/// The version page of the draft version 3 of `R-100`.
const DRAFT_PAGE: &str = "/recipes/R-100/versions/3";
/// The symbol that the tests store.
const SYMBOL: &str = "MAIN.Speed";

/// The identifier of the copy of `SPEED` that the approved version holds.
const COPY_ID: u128 = 0x7357_0007_0000_0000_0000_0000_0e50_0001;

/// Give `SPEED` of the draft the symbol `SYMBOL`. Copy it into `version` when that is another version.
fn seed_symbol(world: &World, version: RecipeVersionId) {
    let state = world.fixture.store.state();
    let found = state
        .parameters_of(RecipeVersionId::from(DRAFT_ID))
        .into_iter()
        .find(|parameter| parameter.tag.as_str() == "SPEED")
        .unwrap();
    drop(state);
    let id = if version == RecipeVersionId::from(DRAFT_ID) {
        found.id
    } else {
        ParameterId::from(Uuid::from_u128(COPY_ID))
    };
    let symbolic = StoredParameter {
        id,
        plc_symbol: Some(PlcSymbol::parse(SYMBOL).unwrap()),
        ..found
    };
    world.fixture.store.seed_parameter(version, &symbolic);
}

/// Return the row of the parameter `tag` in `html`.
fn row_of<'a>(html: &'a str, tag: &str) -> &'a str {
    let table = html.rsplit("<tbody id=\"parameter-rows\">").next().unwrap();
    let start = table.find(&format!(">{tag}</a></td>")).unwrap();
    let rest = table.get(start..).unwrap();
    rest.get(..rest.find("</tr>").unwrap()).unwrap()
}

#[tokio::test]
async fn parameter_table_of_an_approved_version_shows_the_symbol_in_the_row() {
    let world = recipe_world();
    seed_symbol(&world, RecipeVersionId::from(APPROVED_ID));
    let reply = world.get_en(&world.operator, APPROVED_PAGE).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let main = main_of(&reply.body);
    assert!(main.contains("<th scope=\"col\">PLC symbol</th>"), "{main}");
    let row = row_of(main, "SPEED");
    assert!(
        row.contains(&format!("<td class=\"data\">{SYMBOL}</td>")),
        "{row}"
    );
}

#[tokio::test]
async fn parameter_table_of_a_draft_shows_the_symbol_and_an_empty_cell_for_a_row_without_one() {
    let world = recipe_world();
    seed_symbol(&world, RecipeVersionId::from(DRAFT_ID));
    let reply = world.get_en(&world.engineer, DRAFT_PAGE).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let main = main_of(&reply.body);
    assert!(row_of(main, "SPEED").contains(SYMBOL), "{main}");
    assert!(!row_of(main, "LINE_A").contains(SYMBOL), "{main}");
}

#[tokio::test]
async fn parameter_summary_of_the_read_only_page_shows_the_symbol_under_its_label() {
    let world = recipe_world();
    seed_symbol(&world, RecipeVersionId::from(DRAFT_ID));
    let key = world
        .fixture
        .store
        .state()
        .parameters_of(RecipeVersionId::from(DRAFT_ID))
        .into_iter()
        .find(|parameter| parameter.tag.as_str() == "SPEED")
        .unwrap()
        .key;
    let path = format!("{DRAFT_PAGE}/parameters/{key}");
    let reply = world.get_en(&world.operator, &path).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let main = main_of(&reply.body);
    assert!(
        main.contains(&format!(
            "<dt>PLC symbol</dt>\n<dd class=\"data\">{SYMBOL}</dd>"
        )),
        "{main}"
    );
}
