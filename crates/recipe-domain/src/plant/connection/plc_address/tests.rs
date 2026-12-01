use super::*;

#[test]
fn plc_address_of_one_and_two_hundred_characters_passes() {
    let longest = "a".repeat(200);
    assert_eq!(
        PlcAddress::parse("a").as_ref().map(PlcAddress::as_str),
        Ok("a")
    );
    assert_eq!(
        PlcAddress::parse(&longest).as_ref().map(PlcAddress::as_str),
        Ok(longest.as_str())
    );
}

#[test]
fn plc_address_counts_characters_not_bytes() {
    let longest = "\u{105}".repeat(200);
    assert!(PlcAddress::parse(&longest).is_ok());
}

#[test]
fn plc_address_of_two_hundred_and_one_characters_fails() {
    assert_eq!(
        PlcAddress::parse(&"a".repeat(201)),
        Err(ConnectionTextReason::TooLong { max: 200 })
    );
}

#[test]
fn plc_address_that_is_empty_fails() {
    assert_eq!(PlcAddress::parse(""), Err(ConnectionTextReason::Empty));
}

#[test]
fn plc_address_with_a_control_character_fails() {
    for text in ["a\0b", "a\tb", "a\nb", "a\r\nb", "a\u{7f}b", "\u{1b}"] {
        assert_eq!(
            PlcAddress::parse(text),
            Err(ConnectionTextReason::ControlCharacter),
            "{text:?}"
        );
    }
}

#[test]
fn plc_address_keeps_its_text_and_prints_it() {
    let address = PlcAddress::parse(" 192.168.1.10.1.1 ");
    assert_eq!(
        address.as_ref().map(ToString::to_string),
        Ok(" 192.168.1.10.1.1 ".to_owned())
    );
}

/// Cases of the `RestApi` address grammar of design decision D3.
///
/// Each row is the address and the answer of the grammar. The rows live in
/// `tests/data/rest_address_cases.rs`. The in-memory store of `recipe-app` and the database check
/// `plc_connection_rest_address` read the same file.
pub(crate) const REST_ADDRESS_CASES: &[(&str, bool)] = include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/rest_address_cases.rs"
));

#[test]
fn rest_address_cases_give_the_answers_of_the_grammar() {
    for (text, is_accepted) in REST_ADDRESS_CASES {
        let address = PlcAddress::parse(text).unwrap();
        assert_eq!(address.check_rest_url().is_ok(), *is_accepted, "{text}");
    }
}

#[test]
fn rest_address_form_pattern_compiles() {
    assert!(REST_URL_FORM.as_ref().is_ok());
}

#[test]
fn rest_address_with_a_refused_host_names_the_host_reason() {
    let address = PlcAddress::parse("https://999.1.1.1/").unwrap();
    assert_eq!(
        address.check_rest_url(),
        Err(RestUrlReason::Host(HostReason::Ipv4))
    );
}

#[test]
fn rest_address_outside_the_form_names_the_form_reason() {
    let address = PlcAddress::parse("HTTPS://10.0.0.8/api").unwrap();
    assert_eq!(address.check_rest_url(), Err(RestUrlReason::Form));
}

#[test]
fn rest_address_keeps_the_general_rules_of_an_address() {
    assert_eq!(
        PlcAddress::parse(&format!("https://10.0.0.8/{}", "a".repeat(200))),
        Err(ConnectionTextReason::TooLong { max: 200 })
    );
    assert_eq!(
        PlcAddress::parse("https://10.0.0.8/a\nb"),
        Err(ConnectionTextReason::ControlCharacter)
    );
    let longest = format!("https://10.0.0.8/{}", "a".repeat(200 - 17));
    assert_eq!(longest.len(), 200);
    assert!(
        PlcAddress::parse(&longest)
            .unwrap()
            .check_rest_url()
            .is_ok()
    );
}
