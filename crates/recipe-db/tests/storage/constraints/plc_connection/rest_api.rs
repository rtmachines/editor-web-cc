//! Tests of the address check `plc_connection_rest_address` (ADR-0230 (i), design D3 and D9).
//!
//! Each address of the table goes through the table and through the value objects. Both sides
//! must give the verdict of the table, which is the verdict of the grammar.

use super::*;

/// The cases of the `RestApi` address grammar of design decision D3.
///
/// The table is a copy of `REST_ADDRESS_CASES` in `recipe-domain` (task 2.4). A case there is a
/// case here. Each row is the address and the answer of the grammar.
const REST_ADDRESS_CASES: &[(&str, bool)] = &[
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

/// The platforms of the mode `RestApi`.
const REST_PLATFORMS: [&str; 2] = [CODESYS, TWIN_CAT];

fn table_cases() -> Vec<(String, Case, Expect)> {
    let refused = Expect::Reject(&["plc_connection_rest_address"][..]);
    let mut cases = Vec::new();
    for platform in REST_PLATFORMS {
        for (address, is_accepted) in REST_ADDRESS_CASES {
            let expect = if *is_accepted {
                Expect::Accept
            } else {
                refused
            };
            cases.push((
                format!("{platform} RestApi {address:?}"),
                Case::iec(platform, "RestApi").with_address(address),
                expect,
            ));
        }
    }
    cases
}

#[tokio::test]
async fn rest_address_cases_get_the_same_verdict_from_the_check_and_from_the_domain() {
    assert_same(table_cases()).await;
}

#[tokio::test]
async fn rest_address_check_leaves_the_address_of_every_other_mode_free() {
    let cases = [
        (CODESYS, "OpcUa", "opc.tcp://plc-line1:4840"),
        (CODESYS, "CodesysV3", "plc-name"),
        (CODESYS, "ModbusTcp", "unit 1"),
        (TWIN_CAT, "Ads", "5.12.34.56.1.1"),
        (TWIN_CAT, "OpcUa", "https://adapter:secret@10.0.0.8/api?x#y"),
    ]
    .into_iter()
    .map(|(platform, mode, address)| {
        (
            format!("{platform} {mode} {address:?}"),
            Case::iec(platform, mode).with_address(address),
            Expect::Accept,
        )
    })
    .collect();

    assert_same(cases).await;
}

#[tokio::test]
async fn rest_address_check_refuses_a_credentials_pair_only_through_the_credentials_check() {
    let case = Case::iec(TWIN_CAT, "RestApi").with_login("operator");

    assert_same(vec![(
        "RestApi with a login and no password".to_owned(),
        case,
        Expect::Reject(&["plc_connection_credentials"]),
    )])
    .await;
}
