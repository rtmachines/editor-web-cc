use super::*;
use proptest::prelude::*;

#[test]
fn opc_ua_node_text_passes() {
    let symbol = PlcSymbol::parse("ns=4;s=MAIN.Recipe.Speed").expect("valid symbol");
    assert_eq!(symbol.as_str(), "ns=4;s=MAIN.Recipe.Speed");
}

#[test]
fn ads_symbol_passes() {
    assert!(PlcSymbol::parse("MAIN.fbRecipe.nSpeed").is_ok());
}

#[test]
fn quoted_s7_symbol_with_inner_space_passes() {
    assert!(PlcSymbol::parse("\"Recipe\".Speed").is_ok());
    assert!(PlcSymbol::parse("a b").is_ok());
}

#[test]
fn one_character_passes() {
    assert!(PlcSymbol::parse("A").is_ok());
}

#[test]
fn text_of_255_characters_passes() {
    assert!(PlcSymbol::parse(&"A".repeat(255)).is_ok());
}

#[test]
fn text_of_256_characters_fails_with_format() {
    assert_eq!(
        PlcSymbol::parse(&"A".repeat(256)),
        Err(SymbolReason::Format)
    );
}

#[test]
fn empty_text_fails_with_format() {
    assert_eq!(PlcSymbol::parse(""), Err(SymbolReason::Format));
}

#[test]
fn leading_space_fails_with_format() {
    assert_eq!(PlcSymbol::parse(" MAIN.Speed"), Err(SymbolReason::Format));
}

#[test]
fn trailing_space_fails_with_format() {
    assert_eq!(PlcSymbol::parse("MAIN.Speed "), Err(SymbolReason::Format));
}

#[test]
fn only_spaces_fail_with_format() {
    assert_eq!(PlcSymbol::parse(" "), Err(SymbolReason::Format));
    assert_eq!(PlcSymbol::parse("   "), Err(SymbolReason::Format));
}

#[test]
fn character_outside_ascii_fails_with_format() {
    assert_eq!(PlcSymbol::parse("MAIN.Prędkość"), Err(SymbolReason::Format));
}

#[test]
fn control_characters_fail_with_format() {
    for text in ["MAIN\t.Speed", "MAIN\n.Speed", "MAIN\u{7f}Speed", "\u{0}"] {
        assert_eq!(
            PlcSymbol::parse(text),
            Err(SymbolReason::Format),
            "{text:?}"
        );
    }
}

#[test]
fn length_counts_characters_not_bytes() {
    let text = format!("{}ę", "A".repeat(100));
    assert_eq!(PlcSymbol::parse(&text), Err(SymbolReason::Format));
}

#[test]
fn display_returns_the_text() {
    let symbol = PlcSymbol::parse("MAIN.Speed").expect("valid symbol");
    assert_eq!(symbol.to_string(), "MAIN.Speed");
}

#[test]
fn folded_changes_only_the_letters_a_to_z() {
    let symbol = PlcSymbol::parse("ns=4;s=MAIN.Recipe.Speed [Z]_1").expect("valid symbol");
    assert_eq!(symbol.folded(), "ns=4;s=main.recipe.speed [z]_1");
}

#[test]
fn symbols_that_differ_only_in_case_have_the_same_fold() {
    let upper = PlcSymbol::parse("MAIN.Speed").expect("valid symbol");
    let lower = PlcSymbol::parse("main.speed").expect("valid symbol");
    assert_ne!(upper, lower);
    assert_eq!(upper.folded(), lower.folded());
}

#[test]
fn format_text_is_a_lower_case_fragment_without_a_full_stop() {
    let text = SymbolReason::Format.to_string();
    assert!(
        text.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
        "{text}"
    );
    assert!(!text.ends_with('.'), "{text}");
    assert!(text.contains("1 to 255"), "{text}");
}

// domain-model.md section 2.2 gives the pattern. A hand-written check must equal it.
#[test]
fn documented_pattern_compiles() {
    assert!(regex::Regex::new(PATTERN).is_ok());
}

fn pattern() -> regex::Regex {
    regex::Regex::new(PATTERN).expect("pattern compiles")
}

proptest! {
    #[test]
    fn parse_equals_the_documented_pattern(text in "[ -~]{0,260}|[ -~é\t]{0,8}") {
        let matches = pattern().is_match(&text);
        prop_assert_eq!(PlcSymbol::parse(&text).is_ok(), matches);
    }

    #[test]
    fn parse_and_as_str_round_trip(text in "[!-~](?:[ -~]{0,253}[!-~])?") {
        let symbol = PlcSymbol::parse(&text).map_err(|e| TestCaseError::fail(e.to_string()))?;
        prop_assert_eq!(symbol.as_str(), text.as_str());
        prop_assert_eq!(symbol.to_string(), text);
    }

    // I29: the fold equals `lower()` of PostgreSQL with LC_CTYPE C.UTF-8 on ASCII text.
    // That function changes the letters A to Z and no other character.
    #[test]
    fn fold_equals_the_ascii_rule_of_lower(text in "[!-~](?:[ -~]{0,253}[!-~])?") {
        let symbol = PlcSymbol::parse(&text).map_err(|e| TestCaseError::fail(e.to_string()))?;
        let expected: String = text
            .chars()
            .map(|c| if c.is_ascii_uppercase() { c.to_ascii_lowercase() } else { c })
            .collect();
        prop_assert_eq!(symbol.folded(), expected);
    }
}
