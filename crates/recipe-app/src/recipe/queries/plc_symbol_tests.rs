//! Tests of the PLC symbol in the approval preview and in the parameter queries (task 6.4,
//! ADR-0231 (o), ADR-0050).

use recipe_domain::identity::Role;
use recipe_domain::plant::PlcPlatform;
use recipe_domain::recipe::{DefinitionChange, DiffKind, DiffPart, PlcSymbol, StoredParameter};

use super::approval_preview_tests::{admin, preview_as};
use super::diff_tests::{copy, seed, world};
use super::parameter_form::GetParameterForm;
use super::parameters::{GetParameter, ListParameters, ListParametersInput, ParameterRef};
use super::test_world::seed_users;
use crate::memory::fixtures::{
    Fixture, actor, meta, param, parameter_on, pkey, reference, scenarios, uid, vid,
};

fn symbol(text: &str) -> PlcSymbol {
    PlcSymbol::parse(text).unwrap()
}

/// Return `parameter` with the symbol `text`, or without a symbol for `None`.
fn with_symbol(parameter: &StoredParameter, text: Option<&str>) -> StoredParameter {
    StoredParameter {
        plc_symbol: text.map(symbol),
        ..parameter.clone()
    }
}

/// Return the symbol changes of the definition rows of the preview of the draft version 2.
async fn symbol_changes(fixture: &Fixture) -> Vec<(Option<PlcSymbol>, Option<PlcSymbol>)> {
    let preview = preview_as(fixture, &admin(), 2).await.unwrap();
    let diff = preview.diff.as_ref().unwrap();
    diff.sections
        .iter()
        .filter(|section| section.kind == DiffKind::Definitions)
        .flat_map(|section| section.rows.iter())
        .filter_map(|row| match row.part() {
            DiffPart::Definition(DefinitionChange::PlcSymbol { old, new }) => {
                Some((old.clone(), new.clone()))
            }
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn approval_preview_of_a_changed_symbol_holds_the_old_and_the_new_text() {
    let fixture = world();
    let old = with_symbol(&param(1, 101, "A"), Some("MAIN.Speed"));
    let new = with_symbol(&copy(&old), Some("MAIN.Rate"));
    seed(&fixture, &[old], &[new]);

    let changes = symbol_changes(&fixture).await;

    assert_eq!(
        changes,
        vec![(Some(symbol("MAIN.Speed")), Some(symbol("MAIN.Rate")))]
    );
}

#[tokio::test]
async fn approval_preview_of_a_new_symbol_holds_no_old_text() {
    let fixture = world();
    let old = param(1, 101, "A");
    let new = with_symbol(&copy(&old), Some("MAIN.Speed"));
    seed(&fixture, &[old], &[new]);

    let changes = symbol_changes(&fixture).await;

    assert_eq!(changes, vec![(None, Some(symbol("MAIN.Speed")))]);
}

#[tokio::test]
async fn approval_preview_of_a_cleared_symbol_holds_no_new_text() {
    let fixture = world();
    let old = with_symbol(&param(1, 101, "A"), Some("MAIN.Speed"));
    let new = with_symbol(&copy(&old), None);
    seed(&fixture, &[old], &[new]);

    let changes = symbol_changes(&fixture).await;

    assert_eq!(changes, vec![(Some(symbol("MAIN.Speed")), None)]);
}

#[tokio::test]
async fn approval_preview_of_an_unchanged_symbol_holds_no_symbol_row() {
    let fixture = world();
    let old = with_symbol(&param(1, 101, "A"), Some("MAIN.Speed"));
    let new = copy(&old);
    seed(&fixture, &[old], &[new]);

    let preview = preview_as(&fixture, &admin(), 2).await.unwrap();

    assert!(symbol_changes(&fixture).await.is_empty());
    assert!(preview.diff.as_ref().unwrap().sections.is_empty());
}

/// The draft `R-1` with `SPEED` (key 1) that holds the symbol `MAIN.Speed`, and `FLOW` (key 2)
/// without a symbol.
fn symbol_world() -> Fixture {
    let fixture = scenarios::draft();
    seed_users(&fixture);
    let speed = StoredParameter {
        plc_symbol: Some(symbol("MAIN.Speed")),
        ..parameter_on(PlcPlatform::TwinCat3, 1, "SPEED", uid(101), 0)
    };
    fixture.store.seed_parameter(vid(101), &speed);
    let flow = StoredParameter {
        ordinal: recipe_domain::recipe::Ordinal::parse(1).unwrap(),
        ..parameter_on(PlcPlatform::TwinCat3, 2, "FLOW", uid(101), 0)
    };
    fixture.store.seed_parameter(vid(101), &flow);
    fixture
}

fn target(key: u128) -> ParameterRef {
    ParameterRef {
        reference: reference("R-1"),
        number: 1,
        key: pkey(key),
    }
}

#[tokio::test]
async fn the_parameter_list_of_a_draft_gives_the_stored_symbol_of_each_row() {
    let fixture = symbol_world();

    let list = ListParameters::new(fixture.context())
        .execute(
            &actor(Role::Operator),
            &meta(),
            ListParametersInput {
                reference: reference("R-1"),
                number: 1,
                unit: None,
                page: 0,
                lang: None,
            },
        )
        .await
        .unwrap();

    let symbols: Vec<_> = list
        .rows
        .iter()
        .map(|row| (row.tag.to_string(), row.plc_symbol.clone()))
        .collect();
    assert_eq!(
        symbols,
        vec![
            ("SPEED".to_owned(), Some(symbol("MAIN.Speed"))),
            ("FLOW".to_owned(), None),
        ]
    );
}

#[tokio::test]
async fn the_parameter_of_a_draft_gives_the_stored_symbol() {
    let fixture = symbol_world();

    let with = GetParameter::new(fixture.context())
        .execute(&actor(Role::Operator), &meta(), target(1))
        .await
        .unwrap();
    let without = GetParameter::new(fixture.context())
        .execute(&actor(Role::Operator), &meta(), target(2))
        .await
        .unwrap();

    assert_eq!(with.parameter.plc_symbol, Some(symbol("MAIN.Speed")));
    assert_eq!(without.parameter.plc_symbol, None);
}

#[tokio::test]
async fn the_edit_form_of_a_draft_parameter_gives_the_stored_symbol() {
    let fixture = symbol_world();

    let form = GetParameterForm::new(fixture.context())
        .execute(
            &actor(Role::ProcessEngineer),
            &meta(),
            super::parameter_form_tests::input(Some(1), None, None),
        )
        .await
        .unwrap();

    let stored = form.parameter.unwrap();
    assert_eq!(stored.plc_symbol, Some(symbol("MAIN.Speed")));
}
