//! Tests of the field `plc_symbol` of the parameter forms (task 8.3 of `plc-comm-driver`).
//!
//! Specs "Symbol field on a TwinCAT machine", "Symbol field on an S7-300 machine", and
//! "Duplicate symbol in the edit form", ADR-0231 (a) and (d), ADR-0041.

use axum::http::StatusCode;

use super::test_kit::{
    ADD, INT_FIELDS, NEW_FORM, SPEED_FIELDS, assert_panel_error, changed, get_form_fragment,
    parameter_path, post_htmx,
};
use crate::pages::recipes::test_world::recipe_world;
use crate::pages::test_helpers::summary_lines;
use crate::test_support::recipes::{HOLD_KEY, SPEED_KEY};

/// The form of a new parameter of the TwinCAT 3 machine of the draft 1 of `R-200`.
const TWINCAT_FORM: &str = "/recipes/R-200/versions/1/parameters/new";
/// The path of `AddParameter` on the draft 1 of `R-200`.
const TWINCAT_ADD: &str = "/recipes/R-200/versions/1/parameters";
/// The label of the field `plc_symbol` in the English bundle.
const LABEL: &str = "<label for=\"plc_symbol\">PLC symbol</label>";
/// The definition fields of the stored parameter `HOLD` of `R-100`.
const HOLD_FIELDS: [(&str, &str); 12] = [
    ("row_version", "1"),
    ("unit_path", "U1"),
    ("tag", "HOLD"),
    ("name_en", "HOLD"),
    ("description_en", "A parameter of the press line"),
    ("type", "TIME"),
    ("value_type", "TIME"),
    ("s7_address", "DB2.DBD24"),
    ("ordinal", "3"),
    ("value", "T#90s"),
    ("limits[0].leaf_path", ""),
    ("limits[0].min", "T#90s"),
];

/// Return the tag of the input `plc_symbol` of `body`. The function fails when the form lacks it.
fn symbol_input(body: &str) -> &str {
    let (_before, rest) = body.split_once("<input id=\"plc_symbol\"").unwrap();
    rest.split('>').next().unwrap()
}

/// The fields of a valid new `INT` parameter for the TwinCAT 3 machine: no S7 address.
fn twincat_fields<'a>() -> Vec<(&'a str, &'a str)> {
    changed(&INT_FIELDS, &[("s7_address", None)])
}

#[tokio::test]
async fn plc_symbol_new_form_of_a_twincat_machine_holds_the_optional_field() {
    let world = recipe_world();
    let reply = get_form_fragment(&world, TWINCAT_FORM).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(reply.body.contains(LABEL), "{}", reply.body);
    assert!(
        reply
            .body
            .contains("<input id=\"plc_symbol\" name=\"plc_symbol\""),
        "{}",
        reply.body
    );
    assert!(!reply.body.contains("s7_address"), "{}", reply.body);
}

#[tokio::test]
async fn plc_symbol_new_form_of_an_s7_300_machine_holds_the_address_and_the_symbol() {
    let world = recipe_world();
    let reply = get_form_fragment(&world, NEW_FORM).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.contains(
            "<label for=\"s7_address\">PLC address <span class=\"field-required\">required</span></label>"
        ),
        "{}",
        reply.body
    );
    assert!(reply.body.contains(LABEL), "{}", reply.body);
    assert!(reply.body.contains("name=\"plc_symbol\""), "{}", reply.body);
}

#[tokio::test]
async fn plc_symbol_add_with_a_symbol_saves_and_the_edit_form_shows_it() {
    let world = recipe_world();
    let pairs = changed(&twincat_fields(), &[("plc_symbol", Some("MAIN.Speed"))]);
    let reply = post_htmx(&world, TWINCAT_ADD, &pairs).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let edit = changed(&SPEED_FIELDS, &[("plc_symbol", Some("MAIN.Speed"))]);
    let saved = post_htmx(&world, &parameter_path(SPEED_KEY, "/definition"), &edit).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    let page = world
        .get_en(&world.engineer, &parameter_path(SPEED_KEY, ""))
        .await;
    assert!(
        symbol_input(&page.body).contains("value=\"MAIN.Speed\""),
        "{}",
        page.body
    );
}

#[tokio::test]
async fn plc_symbol_empty_field_means_no_symbol() {
    let world = recipe_world();
    let pairs = changed(&twincat_fields(), &[("plc_symbol", Some(""))]);
    let reply = post_htmx(&world, TWINCAT_ADD, &pairs).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
}

#[tokio::test]
async fn plc_symbol_with_a_bad_text_gives_e_web_008_under_the_field_and_keeps_the_text() {
    let world = recipe_world();
    let before = world.fixture.snapshot();
    let pairs = changed(&INT_FIELDS, &[("plc_symbol", Some("Prędkość"))]);
    let reply = post_htmx(&world, ADD, &pairs).await;
    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    assert!(
        reply.body.contains("id=\"plc_symbol-error\""),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("value=\"Prędkość\""), "{}", reply.body);
    assert_eq!(summary_lines(&reply.body), 1, "{}", reply.body);
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn plc_symbol_fields_request_keeps_the_typed_symbol() {
    let world = recipe_world();
    let pairs = changed(
        &INT_FIELDS,
        &[("plc_symbol", Some("MAIN.Typed")), ("fields", Some("1"))],
    );
    let reply = post_htmx(&world, ADD, &pairs).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        symbol_input(&reply.body).contains("value=\"MAIN.Typed\""),
        "{}",
        reply.body
    );
}

#[tokio::test]
async fn plc_symbol_duplicate_in_the_edit_form_gives_e_rcp_059_under_the_field() {
    let world = recipe_world();
    let speed = changed(&SPEED_FIELDS, &[("plc_symbol", Some("MAIN.Speed"))]);
    let saved = post_htmx(&world, &parameter_path(SPEED_KEY, "/definition"), &speed).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    let before = world.fixture.snapshot();
    let hold = changed(
        &HOLD_FIELDS,
        &[
            ("plc_symbol", Some("main.speed")),
            ("row_version", Some("2")),
        ],
    );
    let reply = post_htmx(&world, &parameter_path(HOLD_KEY, "/definition"), &hold).await;
    assert_panel_error(&reply, StatusCode::CONFLICT, "E-RCP-059");
    let line = reply
        .body
        .split_once("id=\"plc_symbol-error\"")
        .map(|(_before, rest)| rest)
        .unwrap_or_default();
    assert!(line.contains("E-RCP-059"), "{}", reply.body);
    assert!(
        reply.body.contains("value=\"main.speed\""),
        "{}",
        reply.body
    );
    assert_eq!(world.fixture.snapshot(), before);
}

/// Post `text` as `plc_symbol` to the add form and expect `422 E-WEB-008` under the field.
async fn assert_added_symbol_is_refused(text: &str) {
    let world = recipe_world();
    let before = world.fixture.snapshot();
    let pairs = changed(&INT_FIELDS, &[("plc_symbol", Some(text))]);
    let reply = post_htmx(&world, ADD, &pairs).await;
    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    assert!(
        reply.body.contains("id=\"plc_symbol-error\""),
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains(&format!("value=\"{text}\"")),
        "{}",
        reply.body
    );
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn plc_symbol_with_a_leading_space_gives_e_web_008() {
    assert_added_symbol_is_refused(" MAIN.Speed").await;
}

#[tokio::test]
async fn plc_symbol_with_a_trailing_space_gives_e_web_008() {
    assert_added_symbol_is_refused("MAIN.Speed ").await;
}

#[tokio::test]
async fn plc_symbol_of_only_spaces_gives_e_web_008_and_keeps_the_stored_symbol() {
    let world = recipe_world();
    let speed = changed(&SPEED_FIELDS, &[("plc_symbol", Some("MAIN.Speed"))]);
    let saved = post_htmx(&world, &parameter_path(SPEED_KEY, "/definition"), &speed).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    let before = world.fixture.snapshot();
    let blank = changed(
        &SPEED_FIELDS,
        &[("plc_symbol", Some("   ")), ("row_version", Some("2"))],
    );
    let reply = post_htmx(&world, &parameter_path(SPEED_KEY, "/definition"), &blank).await;
    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    assert!(
        reply.body.contains("id=\"plc_symbol-error\""),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("value=\"   \""), "{}", reply.body);
    assert_eq!(world.fixture.snapshot(), before);
}
