//! Tests of the texts of the link panel and of the `E-LNK` errors (change `machine-link`, task
//! 7.20, follow-up F48).
//!
//! Every reason word, every `written` word, and every `E-LNK` code that an answer can show has a
//! text in both bundles. The English text equals its row in `reliability.md` section 1.2.

use recipe_domain::machine_link::{LoadFailureReason, WrittenExtent};

use super::tests::{fluent_text, ftl_message, registry_message};
use super::*;

/// The registry of `reliability.md`, which holds the rows `E-LNK-*`.
const REGISTRY: &str = include_str!("../../../../docs/architecture/reliability.md");

/// The nine texts of the column `load_request.reason` (`api.md` section 10.7).
const REASONS: [&str; 9] = [
    "machine_not_ready",
    "interlock_refused",
    "plc_unreachable",
    "write_failed",
    "verify_failed",
    "document_changed",
    "adapter_restarted",
    "hash_mismatch",
    "other",
];

/// The four texts of the column `load_request.written` (`api.md` section 10.7).
const WRITTEN: [&str; 4] = ["none", "partial", "all", "unknown"];

/// The labels of the failure line of a request.
const LABEL_KEYS: [&str; 3] = [
    "link-failure-label-reason",
    "link-failure-label-written",
    "link-failure-label-vendor-code",
];

/// The sources of the link panel. They name keys as literals.
const KEY_SOURCES: &[&str] = &[
    include_str!("../../templates/machine-link-panel.html"),
    include_str!("../pages/machines/link_panel.rs"),
];

/// Return the `en` source text: the base file and the approval file.
fn en_text() -> String {
    format!("{EN_SOURCE}\n{EN_APPROVAL_SOURCE}")
}

/// Return the `pl` source text: the base file and the approval file.
fn pl_text() -> String {
    format!("{PL_SOURCE}\n{PL_APPROVAL_SOURCE}")
}

/// Return the key of the word of a reason or a `written` value, for example `link-reason-other`.
fn word_key(kind: &str, text: &str) -> String {
    format!("link-{kind}-{}", text.replace('_', "-"))
}

/// Return the codes `E-LNK-*` that an answer can show: the rows with an HTTP status.
///
/// The rows with `-` as status are the entry results of a status report. No route returns them.
fn answer_codes() -> Vec<&'static str> {
    REGISTRY
        .lines()
        .filter(|line| line.starts_with("| `E-LNK-"))
        .filter_map(|line| {
            let cells: Vec<&'static str> = line.split('|').map(str::trim).collect();
            let [_, code, _cause, status, ..] = cells.as_slice() else {
                return None;
            };
            (*status != "-").then_some(code.trim_matches('`'))
        })
        .collect()
}

/// Return the literal keys that a source passes to `get(` or `with_arg(`.
fn keys_of_calls(source: &str) -> Vec<&str> {
    ["get(\"", "with_arg(\""]
        .iter()
        .flat_map(|call| source.split(call).skip(1))
        .filter_map(|tail| tail.split_once('"').map(|(key, _rest)| key))
        .collect()
}

/// Return the names of the placeables `{ $name }` of a text, sorted.
fn placeables_of(text: &str) -> Vec<&str> {
    let mut names: Vec<&str> = text
        .split("{ $")
        .skip(1)
        .filter_map(|tail| tail.split_once(" }").map(|(name, _rest)| name))
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn link_texts_the_reasons_and_the_written_values_are_those_of_the_domain() {
    for text in REASONS {
        assert!(LoadFailureReason::from_stored(text).is_ok(), "{text}");
    }
    for text in WRITTEN {
        assert!(WrittenExtent::parse(text).is_ok(), "{text}");
    }
}

#[test]
fn link_texts_each_reason_and_each_written_value_has_its_own_word_in_both_bundles() {
    let (pl, en) = (pl_text(), en_text());
    let keys = REASONS
        .iter()
        .map(|text| word_key("reason", text))
        .chain(WRITTEN.iter().map(|text| word_key("written", text)))
        .chain(LABEL_KEYS.iter().map(|key| (*key).to_owned()));
    for key in keys {
        let polish = ftl_message(&pl, &key);
        let english = ftl_message(&en, &key);
        assert!(polish.is_some_and(|text| !text.is_empty()), "{key} in pl");
        assert!(english.is_some_and(|text| !text.is_empty()), "{key} in en");
        assert_ne!(polish, english, "{key} has an English text in pl");
    }
}

#[test]
fn link_texts_the_words_of_the_reasons_differ_from_each_other() {
    let en = en_text();
    let mut words: Vec<&str> = REASONS
        .iter()
        .filter_map(|text| ftl_message(&en, &word_key("reason", text)))
        .collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), REASONS.len());
}

#[test]
fn link_texts_each_key_of_the_panel_exists_in_pl_and_en() {
    let (pl, en) = (pl_text(), en_text());
    for source in KEY_SOURCES {
        for key in keys_of_calls(source) {
            assert!(ftl_message(&pl, key).is_some(), "{key} in the pl files");
            assert!(ftl_message(&en, key).is_some(), "{key} in the en files");
        }
    }
}

#[test]
fn link_texts_the_codes_that_an_answer_can_show_are_found_in_the_registry() {
    let codes = answer_codes();
    for known in [
        "E-LNK-001",
        "E-LNK-009",
        "E-LNK-018",
        "E-LNK-030",
        "E-LNK-037",
    ] {
        assert!(codes.contains(&known), "{known}");
    }
    for silent in ["E-LNK-012", "E-LNK-016"] {
        assert!(!codes.contains(&silent), "{silent}");
    }
}

#[test]
fn link_texts_error_english_equals_its_registry_row() {
    let en = en_text();
    for code in answer_codes() {
        let expected = fluent_text(registry_message(code).unwrap_or("<no registry row>"));
        let actual = ftl_message(&en, &format!("error-{code}"));
        assert_eq!(actual, Some(expected.as_str()), "{code}");
    }
}

#[test]
fn link_texts_error_polish_has_the_placeables_of_the_english_text() {
    let (pl, en) = (pl_text(), en_text());
    for code in answer_codes() {
        let key = format!("error-{code}");
        let polish = ftl_message(&pl, &key);
        let english = ftl_message(&en, &key);
        assert!(polish.is_some(), "{key} in the pl files");
        assert_ne!(polish, english, "{key} has an English text in pl");
        assert_eq!(
            polish.map(placeables_of),
            english.map(placeables_of),
            "{key}"
        );
    }
}

#[test]
fn link_texts_error_e_lnk_009_has_the_polish_text_of_the_adapter_api() {
    assert_eq!(
        ftl_message(&pl_text(), "error-E-LNK-009"),
        Some("Treść żądania jest nieprawidłowa.")
    );
}
