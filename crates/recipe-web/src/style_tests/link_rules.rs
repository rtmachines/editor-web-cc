//! Rule tests of the badge classes of the machine link (`design-system.md` sections 9 and 10.15).
//!
//! Each state of the link panel has its own class in `components.css`. The class uses the three
//! tokens of the row of its state in section 9, so the look equals the look of the state.

use super::css::parse_tables;
use super::rules::{assert_classes_listed_and_used, value_of};
use super::{COMPONENTS_CSS, DESIGN, components_sheet};

/// The word key of each state of the machine link. The class is `badge-` and the word key.
const LINK_STATE_KEYS: [&str; 16] = [
    "link-state-no-link",
    "link-state-ready-for-changeover",
    "link-state-running",
    "link-state-stopped",
    "link-state-fault",
    "load-state-pending",
    "load-state-claimed",
    "load-state-unknown",
    "load-state-succeeded",
    "load-state-failed",
    "load-state-cancelled",
    "load-state-expired",
    "load-state-released",
    "link-loaded-approved",
    "link-loaded-other",
    "link-loaded-unknown",
];

/// Return the three tokens of the state row with the word key `key`.
fn row_tokens(key: &str) -> Vec<String> {
    let rows = parse_tables(DESIGN, &["State", "Word key", "Tokens", "Icon"]).unwrap();
    let row = rows.iter().find(|row| row[1] == key).unwrap();
    row[2]
        .split(", ")
        .map(|token| token.replace('`', ""))
        .collect()
}

#[test]
fn link_rules_each_link_state_class_uses_the_three_tokens_of_its_row_in_section_9() {
    let sheet = components_sheet();
    for key in LINK_STATE_KEYS {
        let selector = format!(".badge-{key}");
        let tokens = row_tokens(key);
        assert_eq!(tokens.len(), 3, "{key}");
        for (property, token) in ["color", "background", "border-color"].iter().zip(&tokens) {
            let expected = format!("var({token})");
            let actual = value_of(&sheet, &selector, property);
            assert_eq!(
                actual.as_deref(),
                Some(expected.as_str()),
                "{selector} {property}"
            );
        }
    }
}

#[test]
fn link_rules_the_first_comment_lists_each_link_state_class() {
    let classes: Vec<String> = LINK_STATE_KEYS
        .iter()
        .map(|key| format!("badge-{key}"))
        .collect();
    let names: Vec<&str> = classes.iter().map(String::as_str).collect();
    assert_classes_listed_and_used(COMPONENTS_CSS, &components_sheet(), &names);
}
