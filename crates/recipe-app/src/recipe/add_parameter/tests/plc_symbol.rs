//! Tests of `AddParameter` for the PLC symbol of a parameter (ADR-0231, design D4 and D5).

use recipe_domain::error_codes::ErrorCode;
use recipe_domain::plant::{
    CommMode, PlcAddress, PlcConnection, PlcHost, PlcPlatform, S7Address, TcpPort,
};
use recipe_domain::recipe::{ParameterTag, PlcSymbol, RecipeError, StoredParameter};
use serde_json::{Value, json};

use super::{
    AddParameterInput, assert_nothing_added, assert_nothing_written, empty_draft, found, input,
    int_input, run,
};
use crate::error::AppError;
use crate::memory::Fault;
use crate::memory::fixtures::{Fixture, mid, parameter_on, uid, vid};
use crate::recipe::test_support::{DRAFT_VERSION, stored_parameters};

fn symbol(text: &str) -> PlcSymbol {
    PlcSymbol::parse(text).unwrap()
}

/// The request `FEED` with the symbol `text`.
fn with_symbol(text: &str) -> AddParameterInput {
    AddParameterInput {
        plc_symbol: Some(symbol(text)),
        ..int_input()
    }
}

/// A draft on `platform` that holds `SPEED` with the symbol `MAIN.Speed`.
fn draft_with_symbol(platform: PlcPlatform) -> Fixture {
    let fixture = empty_draft(platform);
    let speed = StoredParameter {
        plc_symbol: Some(symbol("MAIN.Speed")),
        ..parameter_on(platform, 1, "SPEED", uid(101), 0)
    };
    fixture.store.seed_parameter(vid(DRAFT_VERSION), &speed);
    fixture
}

fn endpoint_record(mode: CommMode, address: &str) -> PlcConnection {
    PlcConnection::Endpoint {
        host: PlcHost::parse("plc.local").unwrap(),
        port: TcpPort::parse("4840").unwrap(),
        address: PlcAddress::parse(address).unwrap(),
        mode,
        login: None,
    }
}

#[tokio::test]
async fn a_symbol_on_a_twincat_parameter_is_stored() {
    let fixture = empty_draft(PlcPlatform::TwinCat3);
    run(&fixture, with_symbol("ns=4;s=MAIN.Recipe.Speed"))
        .await
        .unwrap();
    assert_eq!(
        found(&fixture, "FEED").plc_symbol,
        Some(symbol("ns=4;s=MAIN.Recipe.Speed"))
    );
}

#[tokio::test]
async fn a_request_without_a_symbol_stores_no_symbol() {
    let fixture = empty_draft(PlcPlatform::TwinCat3);
    run(&fixture, int_input()).await.unwrap();
    assert_eq!(found(&fixture, "FEED").plc_symbol, None);
}

#[tokio::test]
async fn a_symbol_next_to_an_s7_address_on_s7_1500_is_stored_with_both() {
    let fixture = empty_draft(PlcPlatform::S7_1500);
    let request = AddParameterInput {
        s7_address: Some(S7Address::parse("DB1.DBW0").unwrap()),
        ..with_symbol("\"Recipe\".Speed")
    };
    run(&fixture, request).await.unwrap();
    let added = found(&fixture, "FEED");
    assert_eq!(added.plc_symbol, Some(symbol("\"Recipe\".Speed")));
    assert_eq!(
        added.s7_address,
        Some(S7Address::parse("DB1.DBW0").unwrap())
    );
}

#[tokio::test]
async fn a_symbol_without_an_address_on_s7_300_in_opc_ua_gives_rcp_003_and_adds_nothing() {
    let fixture = empty_draft(PlcPlatform::S7_300);
    fixture.store.seed_connection(
        mid(1),
        &endpoint_record(CommMode::OpcUa, "opc.tcp://plc.local:4840"),
        None,
    );
    let error = run(&fixture, with_symbol("\"Recipe\".Speed"))
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_003);
    assert!(stored_parameters(&fixture).is_empty());
    assert_nothing_written(&fixture);
}

#[tokio::test]
async fn a_symbol_without_an_address_on_s7_300_gives_rcp_003_in_every_mode() {
    let fixture = empty_draft(PlcPlatform::S7_300);
    let error = run(&fixture, with_symbol("\"Recipe\".Speed"))
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_003);
    assert!(stored_parameters(&fixture).is_empty());
}

#[tokio::test]
async fn a_symbol_with_a_modbus_record_on_twincat_is_stored() {
    let fixture = empty_draft(PlcPlatform::TwinCat3);
    fixture
        .store
        .seed_connection(mid(1), &endpoint_record(CommMode::ModbusTcp, "1"), None);
    run(&fixture, with_symbol("Application.GVL.Speed"))
        .await
        .unwrap();
    assert_eq!(
        found(&fixture, "FEED").plc_symbol,
        Some(symbol("Application.GVL.Speed"))
    );
}

#[tokio::test]
async fn a_symbol_that_differs_only_in_case_gives_rcp_059_and_adds_nothing() {
    let fixture = draft_with_symbol(PlcPlatform::TwinCat3);
    let request = AddParameterInput {
        tag: ParameterTag::parse("SPEED2").unwrap(),
        ..with_symbol("main.speed")
    };
    let error = run(&fixture, request).await.unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_059);
    assert_nothing_added(&fixture);
}

#[tokio::test]
async fn the_symbol_index_of_the_store_gives_rcp_059_with_the_symbol_and_adds_nothing() {
    let fixture = empty_draft(PlcPlatform::TwinCat3);
    fixture
        .store
        .fail_parameter_write(Fault::DuplicatePlcSymbol);
    let error = run(&fixture, with_symbol("MAIN.Speed")).await.unwrap_err();
    assert!(
        matches!(
            &error,
            AppError::Recipe(RecipeError::DuplicatePlcSymbol { symbol, number: 1 })
                if symbol.as_str() == "MAIN.Speed"
        ),
        "{error:?}"
    );
    assert_eq!(error.code(), ErrorCode::RCP_059);
    assert_nothing_written(&fixture);
    assert!(stored_parameters(&fixture).is_empty());
}

#[tokio::test]
async fn a_second_parameter_without_a_symbol_is_no_duplicate() {
    let fixture = draft_with_symbol(PlcPlatform::TwinCat3);
    run(&fixture, input("INT", "120", Vec::new()))
        .await
        .unwrap();
    assert_eq!(found(&fixture, "FEED").plc_symbol, None);
    assert_eq!(stored_parameters(&fixture).len(), 2);
}

#[tokio::test]
async fn the_added_entry_holds_the_symbol_in_its_full_row() {
    let fixture = empty_draft(PlcPlatform::TwinCat3);
    run(&fixture, with_symbol("MAIN.Speed")).await.unwrap();
    let entries = fixture.store.audit_entries();
    let after = entries.first().and_then(|entry| entry.after()).unwrap();
    assert_eq!(after.get("plc_symbol"), Some(&json!("MAIN.Speed")));
}

#[tokio::test]
async fn the_added_entry_without_a_symbol_holds_the_key_with_null() {
    let fixture = empty_draft(PlcPlatform::TwinCat3);
    run(&fixture, int_input()).await.unwrap();
    let entries = fixture.store.audit_entries();
    let after = entries.first().and_then(|entry| entry.after()).unwrap();
    assert_eq!(after.get("plc_symbol"), Some(&Value::Null));
}
