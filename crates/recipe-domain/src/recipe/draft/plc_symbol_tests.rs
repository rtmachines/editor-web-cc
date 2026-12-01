//! Tests of the PLC symbol rule I29 in `Draft::add_parameter` and `Draft::set_definition`.

use super::add::support::{INT, assert_rejected, draft_with, live_unit, snapshot, trees_on};
use super::add::support::{new_parameter, try_add};
use super::support::{key, stored_parameter, tag};
use super::{DefinitionUpdate, Draft, NewParameter, StoredParameter};
use crate::error_codes::ErrorCode;
use crate::plant::PlcPlatform;
use crate::plant::fixtures::id;
use crate::recipe::{DraftError, Ordinal, PlcSymbol, RecipeError};
use crate::text::{LongText, Text};

fn symbol(text: &str) -> PlcSymbol {
    PlcSymbol::parse(text).unwrap()
}

/// A stored parameter of type INT with the given symbol. The key derives from `n`.
fn with_symbol(n: u128, tag_text: &str, text: Option<&str>) -> StoredParameter {
    StoredParameter {
        plc_symbol: text.map(symbol),
        ..stored_parameter(n, tag_text, id(INT), None)
    }
}

/// A draft with `SPEED` (key 1, symbol `MAIN.Speed`) and `HOLD` (key 2, no symbol).
fn draft_with_symbol() -> Draft {
    draft_with(
        PlcPlatform::TwinCat3,
        vec![
            with_symbol(1, "SPEED", Some("MAIN.Speed")),
            with_symbol(2, "HOLD", None),
        ],
    )
}

fn new_with(n: u128, tag_text: &str, text: Option<&str>) -> NewParameter {
    NewParameter {
        plc_symbol: text.map(symbol),
        ..new_parameter(n, tag_text, INT, "0")
    }
}

fn update_with(tag_text: &str, text: Option<&str>) -> DefinitionUpdate {
    DefinitionUpdate {
        unit: live_unit(),
        tag: tag(tag_text),
        name_en: Text::parse("Name").unwrap(),
        description_en: LongText::parse("Description").unwrap(),
        plc_type: id(INT),
        s7_address: None,
        plc_symbol: text.map(symbol),
        ordinal: Ordinal::parse(9).unwrap(),
    }
}

fn assert_duplicate_symbol(error: &DraftError, expected: &str) {
    assert!(
        matches!(
            error,
            DraftError::Recipe(RecipeError::DuplicatePlcSymbol { symbol, number: 3 })
                if symbol.as_str() == expected
        ),
        "{error:?}"
    );
}

#[test]
fn add_refuses_a_symbol_that_differs_only_in_case() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    let error = assert_rejected(
        &mut draft,
        &trees,
        new_with(3, "SPEED2", Some("main.speed")),
        ErrorCode::RCP_059,
    );
    assert_duplicate_symbol(&error, "main.speed");
}

#[test]
fn add_refuses_a_symbol_of_the_same_text() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    assert_rejected(
        &mut draft,
        &trees,
        new_with(3, "SPEED2", Some("MAIN.Speed")),
        ErrorCode::RCP_059,
    );
}

#[test]
fn add_stores_the_symbol_and_keeps_its_case() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    try_add(&mut draft, &trees, new_with(3, "TEMP", Some("MAIN.Temp"))).unwrap();
    let stored = draft.parameter(key(3)).unwrap();
    assert_eq!(
        stored.plc_symbol().map(PlcSymbol::as_str),
        Some("MAIN.Temp")
    );
}

#[test]
fn add_allows_a_symbol_that_differs_in_more_than_case() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    try_add(&mut draft, &trees, new_with(3, "TEMP", Some("MAIN.Speed2"))).unwrap();
}

#[test]
fn add_allows_many_parameters_without_a_symbol() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    try_add(&mut draft, &trees, new_with(3, "TEMP", None)).unwrap();
    try_add(&mut draft, &trees, new_with(4, "PRESS", None)).unwrap();
}

#[test]
fn update_refuses_a_symbol_that_another_parameter_uses_in_another_case() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    let before = snapshot(&draft);
    let error = draft
        .set_definition(
            key(2),
            update_with("HOLD", Some("main.speed")),
            None,
            &trees,
        )
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_059, "{error}");
    assert_duplicate_symbol(&error, "main.speed");
    assert_eq!(snapshot(&draft), before);
}

#[test]
fn update_that_keeps_its_own_symbol_passes() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    draft
        .set_definition(
            key(1),
            update_with("SPEED", Some("MAIN.Speed")),
            None,
            &trees,
        )
        .unwrap();
}

#[test]
fn update_can_change_the_case_of_its_own_symbol() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    draft
        .set_definition(
            key(1),
            update_with("SPEED", Some("MAIN.SPEED")),
            None,
            &trees,
        )
        .unwrap();
    let changed = draft.parameter(key(1)).unwrap();
    assert_eq!(
        changed.plc_symbol().map(PlcSymbol::as_str),
        Some("MAIN.SPEED")
    );
}

#[test]
fn update_sets_and_deletes_the_symbol() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    draft
        .set_definition(key(2), update_with("HOLD", Some("MAIN.Hold")), None, &trees)
        .unwrap();
    assert!(draft.parameter(key(2)).unwrap().plc_symbol().is_some());
    draft
        .set_definition(key(2), update_with("HOLD", None), None, &trees)
        .unwrap();
    assert!(draft.parameter(key(2)).unwrap().plc_symbol().is_none());
}

#[test]
fn a_deleted_parameter_frees_its_symbol() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    draft.remove_parameter(key(1)).unwrap();
    try_add(
        &mut draft,
        &trees,
        new_with(3, "SPEED2", Some("main.speed")),
    )
    .unwrap();
}

#[test]
fn a_duplicate_tag_is_reported_before_a_duplicate_symbol() {
    let mut draft = draft_with_symbol();
    let trees = trees_on(PlcPlatform::TwinCat3);
    assert_rejected(
        &mut draft,
        &trees,
        new_with(3, "SPEED", Some("main.speed")),
        ErrorCode::RCP_014,
    );
}
