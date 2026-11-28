//! Tests of the texts that the grid shows as sent, as stored, and as the root label.

use askama::Template;
use recipe_domain::plant::{LeafPath, Primitive};
use recipe_domain::recipe::StoredLimit;

use super::super::grid::{GridValuesFragment, LimitTexts, ValueTexts};
use super::super::tree_kit::{array_tree, primitive_tree, string_tree};
use super::{bounds, grid, leaf_rows, paths, row, stored_grid};
use crate::i18n::{Bundles, Lang};
use crate::pages::Texts;

#[test]
fn grid_sent_texts_show_as_sent() {
    let tree = array_tree(Primitive::Int, &[(1, 2)]);
    let sent = vec![
        (LeafPath::parse("[1]").unwrap(), " 12,5 ".to_owned()),
        (LeafPath::parse("[2]").unwrap(), "<b>".to_owned()),
    ];
    let view = grid(&tree, ValueTexts::from_sent(&sent), Vec::new(), None);
    assert_eq!(row(&view, "[1]").value.as_ref().unwrap().text, " 12,5 ");
    assert_eq!(row(&view, "[2]").value.as_ref().unwrap().text, "<b>");
}

#[test]
fn grid_the_sent_limit_rows_of_a_form_show_as_sent() {
    let pairs: Vec<(String, String)> = [
        ("limits[0].leaf_path", "[*]"),
        ("limits[0].min", " 1,5 "),
        ("limits[0].max", ""),
    ]
    .iter()
    .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
    .collect();
    let sent =
        super::super::fields::read(&pairs, super::super::fields::FieldSet::Parameter).unwrap();
    let tree = array_tree(Primitive::Int, &[(1, 2)]);
    let view = grid(
        &tree,
        ValueTexts::from_sent(sent.values()),
        LimitTexts::from_sent(sent.limits()),
        None,
    );
    assert_eq!(
        bounds(row(&view, "[*]")),
        Some((" 1,5 ".to_owned(), String::new()))
    );
}

#[test]
fn grid_stored_limits_of_a_time_leaf_show_as_iec_literals() {
    let tree = array_tree(Primitive::Time, &[(1, 2)]);
    let stored = [StoredLimit {
        leaf_path: LeafPath::parse("[*]").unwrap(),
        min: Some("1000".parse().unwrap()),
        max: Some("90000".parse().unwrap()),
        max_length: None,
    }];
    let limits = LimitTexts::from_stored(&tree, &stored);
    let texts: Vec<(String, &str, &str)> = limits
        .iter()
        .map(|row| (row.path.to_string(), row.min.as_str(), row.max.as_str()))
        .collect();
    assert_eq!(texts, [("[*]".to_owned(), "T#1s", "T#1m30s")]);
    let length = StoredLimit {
        leaf_path: LeafPath::parse("").unwrap(),
        min: None,
        max: None,
        max_length: Some(12),
    };
    let strings = string_tree(Primitive::String, 20);
    let rows = LimitTexts::from_stored(&strings, &[length]);
    assert_eq!(rows.first().map(|row| row.max_length.as_str()), Some("12"));
}

#[test]
fn grid_the_row_of_a_primitive_shows_the_root_label() {
    let view = stored_grid(&primitive_tree(Primitive::Int), "7");
    assert_eq!(paths(&view), ["SPEED"]);
    let first = leaf_rows(&view).into_iter().next().unwrap();
    assert_eq!((first.number, first.path.as_str()), (0, ""));
    assert_eq!(view.root_label, "SPEED");
}

#[test]
fn grid_the_read_only_row_of_a_primitive_renders_the_root_label_header() {
    let bundles = Bundles::load().unwrap();
    let view = stored_grid(&primitive_tree(Primitive::Int), "7");
    let html = GridValuesFragment {
        t: Texts::new(&bundles, Lang::En),
        view: &view,
    }
    .render()
    .unwrap();
    assert!(html.contains("<tr><th scope=\"row\">SPEED</th>"), "{html}");
}
