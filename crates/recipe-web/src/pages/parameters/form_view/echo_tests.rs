//! Tests of `SentEcho::for_faults`: the check exists only when a rule fault has a line to match.
//!
//! The stored `REAL` value of 8 digits breaks `E-RCP-055` under the current rule set and passes
//! the earlier rule set (ADR-0118). The read check gives the one fault of these tests.

use std::collections::BTreeMap;

use recipe_domain::plant::{LeafPath, PlcTypeId, Primitive, S7Address, UnitId};
use recipe_domain::recipe::{
    Ordinal, Parameter, ParameterId, ParameterKey, ParameterTag, RuleFault, StoredParameter,
    StoredValue, check_stored_parameter,
};
use recipe_domain::text::{LongText, Text};
use serde_json::json;
use uuid::Uuid;

use super::super::grid::{GridSource, GridView, ValueTexts};
use super::super::tree_kit::Kit;
use super::{SentEcho, StoredParts};
use crate::i18n::{Bundles, Lang};
use crate::pages::Texts;

/// The stored value, and the sent text, of the `REAL` parameter. It has 8 significant digits.
const LONG_REAL: &str = "16777217";

/// The sent text of the S7 address field.
const ADDRESS: &str = "DB1.DBD0";

/// The grid of the sent `text` of a `REAL` parameter, and its stored parts and read-check faults.
fn real_parameter(text: &str) -> (StoredParts, GridView, Vec<RuleFault>) {
    let mut kit = Kit::new();
    let root: PlcTypeId = kit.primitive(Primitive::Real);
    let tree = kit.tree(root);
    let id = Uuid::from_u128(1);
    let stored = StoredParameter {
        id: ParameterId::from(id),
        key: ParameterKey::from(id),
        unit: UnitId::from(Uuid::from_u128(2)),
        tag: ParameterTag::parse("RATE").unwrap(),
        name_en: Text::parse("RATE").unwrap(),
        description_en: LongText::parse("A seeded parameter").unwrap(),
        translations: Vec::new(),
        plc_type: root,
        s7_address: None::<S7Address>,
        plc_symbol: None,
        limits: Vec::new(),
        value: StoredValue::from(json!(16_777_217)),
        ordinal: Ordinal::parse(1).unwrap(),
    };
    let faults = check_stored_parameter(&Parameter::from(stored), &tree).unwrap();
    let bundles = Bundles::load().unwrap();
    let grid = GridView::build(
        GridSource {
            tree: &tree,
            values: ValueTexts::from_sent(&[(LeafPath::parse("").unwrap(), text.to_owned())]),
            limits: Vec::new(),
            toggle: None,
            chunk: 100,
            root_label: "RATE".to_owned(),
        },
        Texts::new(&bundles, Lang::En),
    );
    let parts = StoredParts {
        values: BTreeMap::from([(String::new(), LONG_REAL.to_owned())]),
        limits: Vec::new(),
        address: String::new(),
    };
    (parts, grid, faults)
}

#[test]
fn builds_no_echo_when_the_form_has_no_rule_fault() {
    let (stored, grid, _faults) = real_parameter(LONG_REAL);

    assert!(SentEcho::for_faults(&[], &stored, &grid, ADDRESS).is_none());
}

#[test]
fn builds_the_echo_of_the_sent_texts_when_the_form_has_one_rule_fault() {
    let (stored, grid, faults) = real_parameter("1.5");
    assert_eq!(faults.len(), 1, "{faults:?}");

    let echo = SentEcho::for_faults(&faults, &stored, &grid, ADDRESS).unwrap();

    assert_eq!(echo.address, ADDRESS);
    assert_eq!(echo.inputs, grid.input_texts());
    assert!(echo.inputs.values().any(|text| *text == "1.5"));
}
