use super::*;
use crate::plant::PlcPlatform;

#[test]
fn the_six_mode_names_pass() {
    assert_eq!(CommMode::parse("S7Comm"), Ok(CommMode::S7Comm));
    assert_eq!(CommMode::parse("RestApi"), Ok(CommMode::RestApi));
    assert_eq!(CommMode::parse("Ads"), Ok(CommMode::Ads));
    assert_eq!(CommMode::parse("OpcUa"), Ok(CommMode::OpcUa));
    assert_eq!(CommMode::parse("CodesysV3"), Ok(CommMode::CodesysV3));
    assert_eq!(CommMode::parse("ModbusTcp"), Ok(CommMode::ModbusTcp));
}

#[test]
fn an_unknown_mode_name_fails() {
    assert_eq!(CommMode::parse("Profinet"), Err(ModeReason::Unknown));
}

#[test]
fn a_mode_name_is_case_sensitive() {
    for text in [
        "ads",
        "ADS",
        "opcua",
        "OPCUA",
        "codesysv3",
        "modbustcp",
        "s7comm",
        "S7COMM",
        "restapi",
        "RESTAPI",
    ] {
        assert_eq!(CommMode::parse(text), Err(ModeReason::Unknown), "{text:?}");
    }
}

#[test]
fn a_mode_name_with_extra_characters_fails() {
    for text in ["", " Ads", "Ads ", "Ads\n", "Opc Ua", "Ads\0"] {
        assert_eq!(CommMode::parse(text), Err(ModeReason::Unknown), "{text:?}");
    }
}

#[test]
fn as_str_returns_the_name_that_parse_accepts() {
    for mode in [
        CommMode::S7Comm,
        CommMode::RestApi,
        CommMode::Ads,
        CommMode::OpcUa,
        CommMode::CodesysV3,
        CommMode::ModbusTcp,
    ] {
        assert_eq!(CommMode::parse(mode.as_str()), Ok(mode));
    }
}

#[test]
fn as_str_returns_the_exact_names() {
    assert_eq!(CommMode::S7Comm.as_str(), "S7Comm");
    assert_eq!(CommMode::RestApi.as_str(), "RestApi");
    assert_eq!(CommMode::Ads.as_str(), "Ads");
    assert_eq!(CommMode::OpcUa.as_str(), "OpcUa");
    assert_eq!(CommMode::CodesysV3.as_str(), "CodesysV3");
    assert_eq!(CommMode::ModbusTcp.as_str(), "ModbusTcp");
}

#[test]
fn the_mode_displays_as_its_name_and_the_reason_has_a_message() {
    assert_eq!(CommMode::OpcUa.to_string(), "OpcUa");
    assert!(!ModeReason::Unknown.to_string().is_empty());
}

#[test]
fn each_s7_platform_permits_s7_comm_and_opc_ua() {
    for platform in [
        PlcPlatform::S7_300,
        PlcPlatform::S7_1200,
        PlcPlatform::S7_1500,
    ] {
        assert_eq!(
            CommMode::permitted_on(platform),
            &[CommMode::S7Comm, CommMode::OpcUa],
            "{platform}"
        );
    }
}

#[test]
fn each_iec_platform_permits_its_modes() {
    assert_eq!(
        CommMode::permitted_on(PlcPlatform::CodesysIec),
        &[
            CommMode::OpcUa,
            CommMode::CodesysV3,
            CommMode::ModbusTcp,
            CommMode::RestApi
        ]
    );
    assert_eq!(
        CommMode::permitted_on(PlcPlatform::TwinCat3),
        &[
            CommMode::Ads,
            CommMode::OpcUa,
            CommMode::ModbusTcp,
            CommMode::RestApi
        ]
    );
}
