//! Tests of the load form of the version page (task 7.16, ADR-0227 (bj), (bk), design D10,
//! `design-system.md` section 10.15).
//!
//! The form stands only on an `Approved` version of a live machine with `loadable = true`, for a
//! role that may run `RequestRecipeLoad`. A `Utf8` machine gets a notice in its place. Every other
//! page holds neither the heading nor the element `#version-load`.

use std::path::Path;

use axum::http::StatusCode;
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::PlcPlatform;
use recipe_domain::recipe::{
    Recipe, RecipeId, RecipeVersionId, ReferenceNumber, StoredRecipe, StoredVersionHeader,
    VersionState,
};
use recipe_domain::text::Text;
use uuid::Uuid;

use super::export_notice_tests::CURRENT_DATE_END;
use super::parameter_table_value_tests::{DATE_PAGE, EARLIER_DATE_COUNT, seed_date_world};
use crate::i18n::Lang;
use crate::pages::test_helpers::assert_clean_html;
use crate::test_support::plant::{POLISH, World, main_of, world};
use crate::test_support::recipes::utf8_world::{APPROVED_REFERENCE, utf8_approved_world};
use crate::test_support::text;

/// The start of the wrapper of the load part.
const WRAPPER: &str = "<div id=\"version-load\">";
/// The start of the load form of `R-400` version 1.
const FORM_START: &str = "<form method=\"post\" action=\"/recipes/R-400/versions/1/load\"";
/// The English heading of the load part.
const HEADING_EN: &str = "<h2>Load into the machine</h2>";
/// The Polish heading of the load part.
const HEADING_PL: &str = "<h2>Załaduj do maszyny</h2>";
/// The English text of the button of the machine `M30`.
const BUTTON_EN: &str = "Load into M30";
/// The Polish text of the button of the machine `M30`.
const BUTTON_PL: &str = "Załaduj do M30";
/// The English text of the notice of a `Utf8` machine.
const UTF8_EN: &str =
    "This machine uses UTF-8 for STRING values. The link does not load a recipe into this machine.";
/// The identifier of the recipe `R-800` on the archived machine `M12`.
const ARCHIVED_RECIPE_ID: Uuid = Uuid::from_u128(0x7357_0004_0000_0000_0000_0000_0000_0800);
/// The identifier of the version 1 of `R-800`.
const ARCHIVED_VERSION_ID: Uuid = Uuid::from_u128(0x7357_0005_0000_0000_0000_0000_0000_0801);
/// The address of the approved version 1 of `R-800`.
const ARCHIVED_PAGE: &str = "/recipes/R-800/versions/1";

/// Seed the approved version 1 of `R-400` on the live `Latin1` machine `M30`.
///
/// The stored count `count` decides whether the version breaks a current rule.
fn approved_world(count: i64) -> World {
    let world = world();
    seed_date_world(&world, count, VersionState::Approved);
    world
}

/// Seed the approved version 1 of `R-800` on the archived machine `M12`.
fn archived_machine_world() -> World {
    let world = world();
    let recipe = Recipe::try_from(StoredRecipe {
        id: RecipeId::from(ARCHIVED_RECIPE_ID),
        machine: world.ids.m12,
        reference: ReferenceNumber::parse("R-800").unwrap(),
        name: Text::parse("Archived line recipe").unwrap(),
        deleted_at: None,
        versions: vec![StoredVersionHeader {
            id: RecipeVersionId::from(ARCHIVED_VERSION_ID),
            number: 1,
            state: VersionState::Approved,
            row_version: 1,
        }],
    })
    .unwrap();
    world.fixture.store.seed_recipe(
        &recipe,
        PlcPlatform::TwinCat3,
        recipe_domain::identity::UserId::from(Uuid::from_u128(1)),
    );
    world
}

/// Return the markup of `main` from the wrapper of the load part to the end of the page.
fn load_part(main: &str) -> &str {
    main.split_once(WRAPPER)
        .map(|(_before, rest)| rest)
        .expect("the page holds the element #version-load")
}

/// Assert that `main` holds neither the heading nor the wrapper of the load part.
fn assert_no_load_part(main: &str) {
    assert!(!main.contains("version-load"), "{main}");
    assert!(!main.contains("/load\""), "{main}");
    assert!(!main.contains("Load into the machine"), "{main}");
}

/// Return the value of the hidden field `load_request_id` in `main`.
fn load_request_id_of(main: &str) -> String {
    let (_before, rest) = main
        .split_once("name=\"load_request_id\" value=\"")
        .expect("the form holds the field load_request_id");
    rest.split_once('"').unwrap().0.to_owned()
}

#[tokio::test]
async fn load_form_stands_on_a_loadable_approved_version_of_a_live_machine() {
    let world = approved_world(CURRENT_DATE_END);

    let reply = world.get_en(&world.operator, DATE_PAGE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let main = main_of(&reply.body);
    assert!(main.contains(HEADING_EN), "{main}");
    let part = load_part(main);
    assert!(part.starts_with(FORM_START), "{part}");
    assert!(part.contains("hx-boost=\"true\""), "{part}");
    assert!(
        part.contains("<input type=\"hidden\" name=\"csrf_token\""),
        "{part}"
    );
    assert!(part.contains(&format!(">{BUTTON_EN}</button>")), "{part}");
    assert!(part.contains("class=\"btn btn-primary\""), "{part}");
    assert!(!part.contains("alert-info"), "{part}");
    assert_clean_html(&reply.body);
}

#[tokio::test]
async fn load_form_stands_after_the_header_and_before_the_parameter_table() {
    let world = approved_world(CURRENT_DATE_END);

    let reply = world.get_en(&world.engineer, DATE_PAGE).await;

    let main = main_of(&reply.body);
    let header_end = main.find("</dl>").unwrap();
    let heading = main.find(HEADING_EN).unwrap();
    let wrapper = main.find(WRAPPER).unwrap();
    let table = main.find("<h2>Parameters</h2>").unwrap();
    assert!(header_end < heading, "{main}");
    assert!(heading < wrapper, "{main}");
    assert!(wrapper < table, "{main}");
}

#[tokio::test]
async fn load_form_field_load_request_id_is_a_fresh_uuid_at_each_render() {
    let world = approved_world(CURRENT_DATE_END);

    let first = world.get_en(&world.operator, DATE_PAGE).await;
    let second = world.get_en(&world.operator, DATE_PAGE).await;

    let first_id = load_request_id_of(main_of(&first.body));
    let second_id = load_request_id_of(main_of(&second.body));
    assert!(LoadRequestId::parse(&first_id).is_ok(), "{first_id}");
    assert!(LoadRequestId::parse(&second_id).is_ok(), "{second_id}");
    assert_ne!(first_id, second_id);
}

#[tokio::test]
async fn load_form_sends_the_csrf_token_of_the_session() {
    let world = approved_world(CURRENT_DATE_END);

    let reply = world.get_en(&world.operator, DATE_PAGE).await;

    let part = load_part(main_of(&reply.body));
    let field = format!(
        "<input type=\"hidden\" name=\"csrf_token\" value=\"{}\">",
        world.operator.csrf
    );
    assert!(part.contains(&field), "{part}");
}

#[tokio::test]
async fn load_form_is_polish_in_the_polish_interface() {
    let world = approved_world(CURRENT_DATE_END);

    let reply = world.get(&world.operator, DATE_PAGE, &[POLISH]).await;

    let main = main_of(&reply.body);
    assert!(main.contains(HEADING_PL), "{main}");
    assert!(
        load_part(main).contains(&format!(">{BUTTON_PL}</button>")),
        "{main}"
    );
}

#[tokio::test]
async fn load_form_is_absent_from_a_draft() {
    let world = world();
    seed_date_world(&world, CURRENT_DATE_END, VersionState::LiveDraft);

    let reply = world.get_en(&world.engineer, DATE_PAGE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_no_load_part(main_of(&reply.body));
}

#[tokio::test]
async fn load_form_is_absent_from_a_version_that_is_not_loadable() {
    let world = approved_world(EARLIER_DATE_COUNT);

    let reply = world.get_en(&world.operator, DATE_PAGE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let main = main_of(&reply.body);
    assert!(main.contains("Rule codes: E-RCP-005."), "{main}");
    assert_no_load_part(main);
}

#[tokio::test]
async fn load_form_is_absent_from_a_machine_that_is_archived() {
    let world = archived_machine_world();

    let reply = world.get_en(&world.operator, ARCHIVED_PAGE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_no_load_part(main_of(&reply.body));
}

#[tokio::test]
async fn load_form_of_a_utf8_machine_is_a_notice() {
    let world = utf8_approved_world().await;
    let path = format!("/recipes/{APPROVED_REFERENCE}/versions/1");

    let reply = world.get_en(&world.operator, &path).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let main = main_of(&reply.body);
    assert!(main.contains(HEADING_EN), "{main}");
    let part = load_part(main);
    assert!(
        part.starts_with("<div class=\"alert alert-info\">"),
        "{part}"
    );
    assert!(part.contains(&format!("<span>{UTF8_EN}</span>")), "{part}");
    assert!(!main.contains("/load\""), "{main}");
    assert!(!main.contains("load_request_id"), "{main}");
    assert_clean_html(&reply.body);
}

#[tokio::test]
async fn load_form_in_read_only_mode_shows_neither_form_nor_notice() {
    let world = approved_world(CURRENT_DATE_END);
    world.fixture.state.read_only().set(true);

    let reply = world.get_en(&world.operator, DATE_PAGE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_no_load_part(main_of(&reply.body));
}

#[tokio::test]
async fn read_only_version_page_shows_no_load_form_no_link_form_and_no_hint_to_reload_the_page() {
    let world = approved_world(CURRENT_DATE_END);
    let open = world.get_en(&world.operator, DATE_PAGE).await;
    assert!(main_of(&open.body).contains(FORM_START), "{}", open.body);
    world.fixture.state.read_only().set(true);

    let reply = world.get_en(&world.operator, DATE_PAGE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let main = main_of(&reply.body);
    assert_no_load_part(main);
    for needle in [
        "/load-requests/",
        "/cancel\"",
        "/release\"",
        "load_request_id",
    ] {
        assert!(!main.contains(needle), "{needle}: {main}");
    }
    assert!(
        !main.contains(&text(Lang::En, "link-panel-reload-hint")),
        "{main}"
    );
}

#[tokio::test]
async fn load_form_notice_of_a_utf8_machine_hides_in_read_only_mode() {
    let world = utf8_approved_world().await;
    world.fixture.state.read_only().set(true);
    let path = format!("/recipes/{APPROVED_REFERENCE}/versions/1");

    let reply = world.get_en(&world.operator, &path).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_no_load_part(main_of(&reply.body));
}

/// Return the text of the template `version-load.html`.
fn template() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/version-load.html");
    std::fs::read_to_string(&path).expect("the template version-load.html exists")
}

#[test]
fn load_form_template_has_the_literals_of_adr_0049_and_adr_0227() {
    let text = template();

    assert!(text.contains("hx-sync=\"closest form:drop\""), "{text}");
    assert!(text.contains("hx-target=\"#version-load\""), "{text}");
    assert!(text.contains("hx-swap=\"outerHTML\""), "{text}");
    assert!(text.contains("hx-push-url=\"false\""), "{text}");
    assert!(text.contains("id=\"version-load\""), "{text}");
    assert!(text.contains("name=\"load_request_id\""), "{text}");
}

#[test]
fn load_form_template_has_no_hx_disabled_elt() {
    assert!(!template().contains("hx-disabled-elt"));
}

#[test]
fn load_form_template_holds_no_user_data_in_an_hx_attribute() {
    let text = template();

    let attributes: Vec<(&str, &str)> = text
        .split(" hx-")
        .skip(1)
        .filter_map(|piece| piece.split_once("=\""))
        .map(|(name, rest)| (name, rest.split_once('"').unwrap().0))
        .collect();
    assert!(attributes.len() >= 5, "{attributes:?}");
    for (name, value) in attributes {
        assert!(!value.contains("{{"), "hx-{name}={value}");
    }
}
