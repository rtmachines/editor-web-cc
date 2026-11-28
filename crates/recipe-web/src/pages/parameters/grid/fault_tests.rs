//! Tests of the input of a fault in the leaf grid (ADR-0039 (n), ADR-0041 (e)).
//!
//! A fault of a value stands under the value input of its leaf. A fault of a limit stands under the
//! first input of the limit row of its leaf. The line, `aria-invalid`, and the summary link all use
//! this input.

use recipe_domain::plant::{LeafPath, Primitive, TypeTree};
use recipe_domain::recipe::{ParameterTag, PrecisionField, RecipeError, RuleField};

use super::limits::LimitTexts;
use super::{GridSource, GridView, LeafInput, ValueTexts};
use crate::i18n::{Bundles, Lang};
use crate::pages::Texts;
use crate::pages::parameters::tree_kit::{array_tree, primitive_tree, string_tree};

/// Build the English grid of `tree` with the limit rows `limits`.
fn grid(tree: &TypeTree, limits: &[(&str, &str, &str)]) -> GridView {
    let bundles = Bundles::load().unwrap();
    let limits = limits
        .iter()
        .map(|(path, min, max)| LimitTexts {
            path: (*path).to_owned(),
            min: (*min).to_owned(),
            max: (*max).to_owned(),
            max_length: String::new(),
        })
        .collect();
    let source = GridSource {
        tree,
        values: ValueTexts::default(),
        limits,
        toggle: None,
        chunk: 100,
        root_label: "SPEED".to_owned(),
    };
    GridView::build(source, Texts::new(&bundles, Lang::En))
}

/// Return the tag `SPEED` and the leaf path `text`.
fn spot(text: &str) -> (ParameterTag, LeafPath) {
    (
        ParameterTag::parse("SPEED").unwrap(),
        LeafPath::parse(text).unwrap(),
    )
}

/// Return one fault of each kind on the leaf `text`, with the kind of input that it names.
fn faults(text: &str) -> Vec<(RecipeError, LeafInput)> {
    let (tag, leaf) = spot(text);
    let bounds = || ("10".to_owned(), "5".to_owned());
    vec![
        (
            RecipeError::ValueOutOfLimit {
                tag: tag.clone(),
                leaf: leaf.clone(),
                value: "42".to_owned(),
                min: bounds().1,
                max: bounds().0,
            },
            LeafInput::Value,
        ),
        (
            RecipeError::LimitOutsideTypeRange {
                tag: tag.clone(),
                leaf: leaf.clone(),
            },
            LeafInput::Limit,
        ),
        (
            RecipeError::MinGreaterThanMax {
                tag: tag.clone(),
                leaf: leaf.clone(),
                min: bounds().0,
                max: bounds().1,
            },
            LeafInput::Limit,
        ),
        (RecipeError::LimitMissing { tag, leaf }, LeafInput::Limit),
    ]
}

#[test]
fn grid_fault_of_a_value_names_the_value_input_and_of_a_limit_its_limit_input() {
    let view = grid(&primitive_tree(Primitive::Int), &[("", "0", "10")]);
    for (fault, kind) in faults("") {
        let want = match kind {
            LeafInput::Value => "value-0",
            LeafInput::Limit => "limits-0-min",
            LeafInput::LimitMax => "limits-0-max",
            LeafInput::LimitMaxLength => "limits-0-max_length",
        };
        assert_eq!(view.input_of(&fault), Some(want.to_owned()), "{fault}");
    }
}

#[test]
fn grid_fault_of_a_limit_of_an_element_names_the_input_of_the_row_all() {
    let view = grid(&array_tree(Primitive::Int, &[(1, 8)]), &[("[*]", "0", "1")]);
    let found: Vec<Option<String>> = faults("[3]")
        .iter()
        .map(|(fault, _kind)| view.input_of(fault))
        .collect();
    let all = Some("limits-0-min".to_owned());
    assert_eq!(
        found,
        [Some("value-2".to_owned()), all.clone(), all.clone(), all]
    );
}

#[test]
fn grid_fault_of_a_string_limit_names_the_maximum_length() {
    let view = grid(&string_tree(Primitive::String, 4), &[]);
    let (tag, leaf) = spot("");
    let fault = RecipeError::LimitOutsideTypeRange { tag, leaf };
    assert_eq!(
        view.input_of(&fault),
        Some("limits-0-max_length".to_owned())
    );
}

/// Return `E-RCP-055` for the field `field` of the leaf `text` of a `REAL`.
fn precision(text: &str, field: PrecisionField) -> RecipeError {
    let (tag, leaf) = spot(text);
    RecipeError::PrecisionExceeded {
        tag,
        leaf,
        field,
        type_name: "REAL".to_owned(),
        max_digits: 7,
    }
}

#[test]
fn grid_fault_of_too_many_digits_in_a_value_names_the_value_input_of_its_leaf() {
    let view = grid(&primitive_tree(Primitive::Real), &[("", "0", "10")]);
    let fault = precision("", PrecisionField::Value);
    assert_eq!(view.input_of(&fault), Some("value-0".to_owned()));
    let view = grid(
        &array_tree(Primitive::Real, &[(1, 8)]),
        &[("[*]", "0", "1")],
    );
    let fault = precision("[3]", PrecisionField::Value);
    assert_eq!(view.input_of(&fault), Some("value-2".to_owned()));
}

#[test]
fn grid_fault_of_too_many_digits_in_a_limit_names_the_input_of_that_bound() {
    let view = grid(&primitive_tree(Primitive::Real), &[("", "0", "10")]);
    let max = precision("", PrecisionField::LimitMax);
    assert_eq!(view.input_of(&max), Some("limits-0-max".to_owned()));
    let min = precision("", PrecisionField::LimitMin);
    assert_eq!(view.input_of(&min), Some("limits-0-min".to_owned()));
}

#[test]
fn grid_fault_of_too_many_digits_in_a_limit_of_all_elements_names_the_input_of_the_row_all() {
    let view = grid(
        &array_tree(Primitive::Real, &[(1, 8)]),
        &[("[*]", "0", "1")],
    );
    for leaf in ["[*]", "[3]"] {
        let max = precision(leaf, PrecisionField::LimitMax);
        assert_eq!(
            view.input_of(&max),
            Some("limits-0-max".to_owned()),
            "{leaf}"
        );
        let min = precision(leaf, PrecisionField::LimitMin);
        assert_eq!(
            view.input_of(&min),
            Some("limits-0-min".to_owned()),
            "{leaf}"
        );
    }
}

#[test]
fn grid_fault_of_too_many_digits_in_a_value_on_a_row_all_names_its_limit_input() {
    let view = grid(
        &array_tree(Primitive::Real, &[(1, 8)]),
        &[("[*]", "0", "1")],
    );
    let fault = precision("[*]", PrecisionField::Value);
    assert_eq!(view.input_of(&fault), Some("limits-0-min".to_owned()));
}

#[test]
fn grid_fault_of_a_limit_on_a_bool_leaf_names_no_input() {
    let view = grid(&primitive_tree(Primitive::Bool), &[]);
    let (tag, leaf) = spot("");
    let fault = RecipeError::LimitNotApplicable { tag, leaf };
    assert_eq!(view.input_of(&fault), None);
    let fault = RecipeError::ValueShapeMismatch {
        tag: ParameterTag::parse("SPEED").unwrap(),
        leaf: LeafPath::parse("").unwrap(),
        expected: recipe_domain::recipe::Expected::Scalar,
    };
    assert_eq!(view.input_of(&fault), Some("value-0".to_owned()));
}

#[test]
fn grid_fault_of_all_elements_lists_the_inputs_of_eleven_elements_by_index_not_by_text() {
    let rows: Vec<(String, &str, &str)> = (1..=12).map(|n| (format!("[{n}]"), "0", "1")).collect();
    let borrowed: Vec<(&str, &str, &str)> = rows
        .iter()
        .map(|(path, min, max)| (path.as_str(), *min, *max))
        .collect();
    let view = grid(&array_tree(Primitive::Int, &[(1, 12)]), &borrowed);
    let field = RuleField::LimitMin(LeafPath::parse("[*]").unwrap());
    let found = view.inputs_of_field(&field);
    let wanted: Vec<String> = (0..12).map(|n| format!("limits-{n}-min")).collect();
    assert_eq!(found, wanted);
    let two = found.iter().position(|id| id == "limits-2-min");
    let ten = found.iter().position(|id| id == "limits-10-min");
    assert!(two < ten, "limits-2-min must come before limits-10-min");
}
