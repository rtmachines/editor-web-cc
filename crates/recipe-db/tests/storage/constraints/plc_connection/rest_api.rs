//! Tests of the address check `plc_connection_rest_address` (ADR-0230 (i), design D3 and D9).
//!
//! Each address of the table goes through the table and through the value objects. Both sides
//! must give the verdict of the table, which is the verdict of the grammar.

use super::*;

/// The cases of the `RestApi` address grammar of design decision D3.
///
/// The rows come from `crates/recipe-domain/tests/data/rest_address_cases.rs`, the one table of the
/// domain, the in-memory store, and this check. Each row is the address and the answer of the grammar.
const REST_ADDRESS_CASES: &[(&str, bool)] = include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../recipe-domain/tests/data/rest_address_cases.rs"
));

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
