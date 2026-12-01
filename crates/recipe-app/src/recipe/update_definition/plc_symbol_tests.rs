//! Tests of `UpdateParameterDefinition` for the PLC symbol of a parameter (ADR-0231, design D5).

use recipe_domain::error_codes::ErrorCode;
use recipe_domain::plant::PlcPlatform;
use recipe_domain::recipe::{ParameterTag, PlcSymbol, RecipeError, StoredParameter};
use serde_json::{Value, json};

use super::UpdateParameterDefinitionInput;
use super::requests::{run, speed_request};
use crate::error::AppError;
use crate::memory::Fault;
use crate::memory::fixtures::{Fixture, parameter_on, pkey, text, uid, vid};
use crate::recipe::test_support::{
    DRAFT_VERSION, DraftSnapshot, s7_draft, seed_speed_draft, stored_parameters,
};

fn symbol(text: &str) -> PlcSymbol {
    PlcSymbol::parse(text).unwrap()
}

/// The request for `SPEED` with the symbol `text`, or without a symbol for `None`.
fn with_symbol(text: Option<&str>) -> UpdateParameterDefinitionInput {
    UpdateParameterDefinitionInput {
        plc_symbol: text.map(symbol),
        ..speed_request()
    }
}

fn symbol_of(fixture: &Fixture, key: u128) -> Option<PlcSymbol> {
    stored_parameters(fixture)
        .into_iter()
        .find(|row| row.key == pkey(key))
        .unwrap()
        .plc_symbol
}

/// A `TwinCat3` draft with `SPEED` (symbol `MAIN.Speed`) and `HOLD` (no symbol).
fn draft_with_two() -> Fixture {
    let fixture = Fixture::new();
    seed_speed_draft(&fixture);
    let speed = StoredParameter {
        plc_symbol: Some(symbol("MAIN.Speed")),
        ..parameter_on(PlcPlatform::TwinCat3, 1, "SPEED", uid(101), 0)
    };
    fixture.store.seed_parameter(vid(DRAFT_VERSION), &speed);
    let hold = parameter_on(PlcPlatform::TwinCat3, 2, "HOLD", uid(101), 1);
    fixture.store.seed_parameter(vid(DRAFT_VERSION), &hold);
    fixture
}

#[tokio::test]
async fn a_symbol_is_set_on_a_parameter_without_one() {
    let fixture = Fixture::new();
    seed_speed_draft(&fixture);
    run(&fixture, with_symbol(Some("MAIN.Speed")))
        .await
        .unwrap();
    assert_eq!(symbol_of(&fixture, 1), Some(symbol("MAIN.Speed")));
}

#[tokio::test]
async fn a_symbol_is_changed_in_a_draft() {
    let fixture = draft_with_two();
    run(&fixture, with_symbol(Some("MAIN.Speed2")))
        .await
        .unwrap();
    assert_eq!(symbol_of(&fixture, 1), Some(symbol("MAIN.Speed2")));
}

#[tokio::test]
async fn a_request_without_a_symbol_deletes_the_symbol() {
    let fixture = draft_with_two();
    run(&fixture, with_symbol(None)).await.unwrap();
    assert_eq!(symbol_of(&fixture, 1), None);
}

#[tokio::test]
async fn a_symbol_of_another_parameter_in_another_case_gives_rcp_059_and_keeps_the_row() {
    let fixture = draft_with_two();
    let request = UpdateParameterDefinitionInput {
        key: pkey(2),
        tag: ParameterTag::parse("HOLD").unwrap(),
        plc_symbol: Some(symbol("main.SPEED")),
        ..speed_request()
    };
    let before = DraftSnapshot::capture(&fixture);
    let error = run(&fixture, request).await.unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_059);
    before.assert_unchanged(&fixture);
    assert_eq!(symbol_of(&fixture, 2), None);
}

#[tokio::test]
async fn the_symbol_index_of_the_store_gives_rcp_059_with_the_symbol_and_keeps_the_row() {
    let fixture = draft_with_two();
    fixture
        .store
        .fail_parameter_write(Fault::DuplicatePlcSymbol);
    let before = DraftSnapshot::capture(&fixture);
    let error = run(&fixture, with_symbol(Some("MAIN.Speed2")))
        .await
        .unwrap_err();
    assert!(
        matches!(
            &error,
            AppError::Recipe(RecipeError::DuplicatePlcSymbol { symbol, number: 1 })
                if symbol.as_str() == "MAIN.Speed2"
        ),
        "{error:?}"
    );
    assert_eq!(error.code(), ErrorCode::RCP_059);
    before.assert_unchanged(&fixture);
}

#[tokio::test]
async fn the_own_symbol_in_another_case_is_no_duplicate() {
    let fixture = draft_with_two();
    run(&fixture, with_symbol(Some("main.speed")))
        .await
        .unwrap();
    assert_eq!(symbol_of(&fixture, 1), Some(symbol("main.speed")));
}

#[tokio::test]
async fn a_symbol_in_an_approved_version_gives_rcp_002_and_keeps_the_symbol() {
    let fixture = Fixture::new();
    let machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    let (_recipe, approved, _draft) = fixture.seed_approved_and_draft(&machine, 1, "R-1");
    let speed = StoredParameter {
        plc_symbol: Some(symbol("MAIN.Speed")),
        ..parameter_on(PlcPlatform::TwinCat3, 1, "SPEED", uid(101), 0)
    };
    fixture.store.seed_parameter(approved, &speed);
    let error = run(&fixture, with_symbol(Some("MAIN.Speed2")))
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_002);
    let kept = fixture.store.state().parameters_of(approved);
    assert_eq!(
        kept.first().map(|row| row.plc_symbol.clone()),
        Some(Some(symbol("MAIN.Speed")))
    );
}

#[tokio::test]
async fn a_symbol_without_an_address_on_s7_300_gives_rcp_003() {
    let fixture = s7_draft();
    let speed = parameter_on(PlcPlatform::S7_300, 1, "SPEED", uid(101), 0);
    fixture.store.seed_parameter(vid(DRAFT_VERSION), &speed);
    let before = DraftSnapshot::capture(&fixture);
    let error = run(&fixture, with_symbol(Some("\"Recipe\".Speed")))
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_003);
    before.assert_unchanged(&fixture);
}

/// The `before_state` and the `after_state` of the only audit entry of the fixture.
fn entry_states(fixture: &Fixture) -> (Value, Value) {
    let entries = fixture.store.audit_entries();
    let entry = entries.first().unwrap();
    (
        entry.before().unwrap().clone(),
        entry.after().unwrap().clone(),
    )
}

#[tokio::test]
async fn a_deleted_symbol_gives_the_old_text_before_and_null_after() {
    let fixture = draft_with_two();
    run(&fixture, with_symbol(None)).await.unwrap();
    let (before, after) = entry_states(&fixture);
    assert_eq!(before.get("plc_symbol"), Some(&json!("MAIN.Speed")));
    assert_eq!(after.get("plc_symbol"), Some(&Value::Null));
}

#[tokio::test]
async fn an_equal_symbol_gives_no_symbol_key_next_to_a_new_name() {
    let fixture = draft_with_two();
    let request = UpdateParameterDefinitionInput {
        name_en: text("Other"),
        ..with_symbol(Some("MAIN.Speed"))
    };
    run(&fixture, request).await.unwrap();
    let (before, after) = entry_states(&fixture);
    assert_eq!(before.get("name_en"), Some(&json!("Name")));
    assert_eq!(before.get("plc_symbol"), None);
    assert_eq!(after.get("plc_symbol"), None);
}
