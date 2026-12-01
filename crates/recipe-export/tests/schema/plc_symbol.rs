//! Schema tests of the optional field `parameters[].plc_symbol` in both schema files (design D7).
//!
//! Each case runs against the v1 file and the v2 file. A document without the field stays valid.

use super::{Value, changed, example, failures, json, v2_document, v2_failures};

/// The path of the symbol of the first parameter.
const SYMBOL_PATH: &str = "/parameters/0/plc_symbol";

/// A symbol of the longest permitted length: 255 characters of printable ASCII.
fn longest_symbol() -> String {
    format!("a{}z", " ".repeat(253))
}

/// The v1 example with a symbol in the first parameter.
fn v1_with(symbol: Value) -> Value {
    changed(example(), |doc| doc["parameters"][0]["plc_symbol"] = symbol)
}

/// The v2 golden document with a symbol in the first parameter.
fn v2_with(symbol: Value) -> Value {
    v2_document(|doc| doc["parameters"][0]["plc_symbol"] = symbol)
}

/// Both documents with the same symbol, each paired with the failures of its own schema file.
fn both_failures(symbol: &Value) -> [(&'static str, Vec<(String, String)>); 2] {
    [
        ("v1", failures(&v1_with(symbol.clone()))),
        ("v2", v2_failures(&v2_with(symbol.clone()))),
    ]
}

fn assert_symbol_passes(symbol: Value) {
    for (file, found) in both_failures(&symbol) {
        assert_eq!(found, Vec::new(), "{file} with {symbol}");
    }
}

fn assert_symbol_fails(symbol: Value, keyword: &str) {
    let expected = (SYMBOL_PATH.to_owned(), keyword.to_owned());
    for (file, found) in both_failures(&symbol) {
        assert!(
            found.contains(&expected),
            "{file} with {symbol}: expected {expected:?}, found {found:?}"
        );
    }
}

#[test]
fn symbol_of_an_opc_ua_node_passes_both_files() {
    assert_symbol_passes(json!("ns=4;s=MAIN.Recipe.Speed"));
}

#[test]
fn symbol_of_an_ads_variable_passes_both_files() {
    assert_symbol_passes(json!("MAIN.fbRecipe.nSpeed"));
}

#[test]
fn symbol_of_one_character_passes_both_files() {
    assert_symbol_passes(json!("a"));
}

#[test]
fn symbol_with_an_inner_space_passes_both_files() {
    assert_symbol_passes(json!("a b"));
}

#[test]
fn symbol_of_255_characters_passes_both_files() {
    let symbol = longest_symbol();
    assert_eq!(symbol.len(), 255);
    assert_symbol_passes(json!(symbol));
}

#[test]
fn document_without_a_symbol_passes_both_files() {
    assert_eq!(failures(&example()), Vec::new());
    assert_eq!(v2_failures(&v2_document(|_| {})), Vec::new());
}

#[test]
fn null_symbol_fails_both_files() {
    assert_symbol_fails(Value::Null, "type");
}

#[test]
fn number_symbol_fails_both_files() {
    assert_symbol_fails(json!(7), "type");
}

#[test]
fn empty_symbol_fails_both_files() {
    assert_symbol_fails(json!(""), "pattern");
}

#[test]
fn symbol_with_a_leading_space_fails_both_files() {
    assert_symbol_fails(json!(" a"), "pattern");
}

#[test]
fn symbol_with_a_trailing_space_fails_both_files() {
    assert_symbol_fails(json!("a "), "pattern");
}

#[test]
fn symbol_of_256_characters_fails_both_files() {
    let symbol = json!(format!("a{}z", " ".repeat(254)));
    assert_symbol_fails(symbol.clone(), "maxLength");
    assert_symbol_fails(symbol, "pattern");
}

#[test]
fn symbol_with_a_character_outside_ascii_fails_both_files() {
    assert_symbol_fails(json!("a\u{e9}"), "pattern");
}

#[test]
fn symbol_with_a_control_character_fails_both_files() {
    assert_symbol_fails(json!("a\tb"), "pattern");
    assert_symbol_fails(json!("a\nb"), "pattern");
    assert_symbol_fails(json!("a\n"), "pattern");
}

#[test]
fn unknown_field_next_to_a_symbol_still_fails_both_files() {
    let v1 = changed(v1_with(json!("a")), |doc| {
        doc["parameters"][0]["plc_name"] = json!("a");
    });
    let v2 = v2_document(|doc| {
        doc["parameters"][0]["plc_symbol"] = json!("a");
        doc["parameters"][0]["plc_name"] = json!("a");
    });
    let expected = (
        "/parameters/0".to_owned(),
        "additionalProperties".to_owned(),
    );
    assert!(failures(&v1).contains(&expected));
    assert!(v2_failures(&v2).contains(&expected));
}
