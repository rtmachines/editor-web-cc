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
/// Each row is the address and the answer of the grammar. The in-memory store (task 3.2) and the
/// database check `plc_connection_rest_address` (task 4.2) run the same rows.
pub(crate) const REST_ADDRESS_CASES: &[(&str, bool)] = &[
    // Accepted.
    ("https://10.0.0.9:8443/api", true),
    ("https://10.0.0.8/api", true),
    ("http://plc-8.local", true),
    ("http://10.0.0.8", true),
    ("https://plc-8.local:1", true),
    ("https://plc-8.local:65535/", true),
    ("https://10.0.0.8/api/v1.2/a_b~c-d", true),
    ("https://10.0.0.8/api%2Fv1", true),
    ("https://10.0.0.8/a%2fb%2F", true),
    // Refused: no scheme, a scheme in upper or mixed case, or another scheme.
    ("10.0.0.8/api", false),
    ("HTTPS://10.0.0.8/api", false),
    ("HTTP://10.0.0.8/api", false),
    ("Https://10.0.0.8/api", false),
    ("ftp://10.0.0.8/api", false),
    ("opc.tcp://10.0.0.8:4840", false),
    ("https:/10.0.0.8", false),
    // Refused: userinfo, a query, a fragment, or an `@` in the path.
    ("https://adapter:secret@10.0.0.8/api", false),
    ("https://adapter@10.0.0.8/api", false),
    ("https://10.0.0.8/api?token=abc", false),
    ("https://10.0.0.8?token=abc", false),
    ("https://10.0.0.8/api#main", false),
    ("https://10.0.0.8#main", false),
    ("https://10.0.0.8/api@x", false),
    // Refused: a port outside 1 to 65535 or with a leading zero.
    ("https://10.0.0.8:0/api", false),
    ("https://10.0.0.8:65536/api", false),
    ("https://10.0.0.8:080/api", false),
    ("https://10.0.0.8:99999/api", false),
    ("https://10.0.0.8:/api", false),
    ("https://10.0.0.8:80a/api", false),
    // Refused: an IPv6 literal, or a host that `PlcHost` refuses.
    ("https://[::1]/api", false),
    ("https://[::1]:8443/api", false),
    ("https://999.1.1.1/", false),
    ("https://10.0.0/", false),
    ("https://010.0.0.8/", false),
    ("https://plc..local/", false),
    ("https://plc.local./", false),
    ("https://-plc.local/", false),
    ("https:///api", false),
    ("https://", false),
    // Refused: a character outside the path set.
    ("https://10.0.0.8/a b", false),
    ("https://10.0.0.8/a%2", false),
    ("https://10.0.0.8/a%zz", false),
    ("https://10.0.0.8/a%", false),
    ("https://10.0.0.8/a\\b", false),
    ("https://10.0.0.8/a;b", false),
    ("https://10.0.0.8/a:b", false),
    ("https://10.0.0.8/\u{105}", false),
    ("https://plc-\u{105}.local/", false),
];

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
