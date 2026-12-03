use super::*;
use crate::error_codes::ErrorCode;
use crate::plant::PlcPassword;

mod order;
mod password_target;

use crate::plant::connection::plc_address::tests::REST_ADDRESS_CASES;

const S7_PLATFORMS: [PlcPlatform; 3] = [
    PlcPlatform::S7_300,
    PlcPlatform::S7_1200,
    PlcPlatform::S7_1500,
];

fn machine() -> MachineCode {
    MachineCode::parse("M3").unwrap()
}

fn s7_fields() -> ConnectionFields {
    ConnectionFields {
        host: Some(PlcHost::parse("192.168.1.20").unwrap()),
        rack: Some(Rack::parse("0").unwrap()),
        slot: Some(Slot::parse("2").unwrap()),
        ..ConnectionFields::default()
    }
}

fn run(platform: PlcPlatform, fields: ConnectionFields) -> Result<ConnectionPlan, PlantErrors> {
    PlcConnection::for_platform(machine(), platform, fields, StoredPassword::Absent)
}

/// The code and the field name of each error of a refused request.
fn faults(result: Result<ConnectionPlan, PlantErrors>) -> Vec<(ErrorCode, &'static str)> {
    let errors = result.unwrap_err();
    errors
        .iter()
        .map(|error| {
            let field = match error {
                PlantError::ConnectionFieldNotOnPlatform { field, .. }
                | PlantError::ConnectionFieldMissing { field, .. }
                | PlantError::ConnectionFieldNotInMode { field, .. } => *field,
                PlantError::CommModeNotOnPlatform { .. } => "comm_mode",
                PlantError::PasswordForNewTarget { .. } => "password",
                PlantError::AddressNotAmsNetId { .. } | PlantError::AddressNotHttpUrl { .. } => {
                    "address"
                }
                _ => "other error",
            };
            (error.code(), field)
        })
        .collect()
}

#[test]
fn s7_request_with_all_fields_passes_on_every_s7_platform() {
    for platform in S7_PLATFORMS {
        let plan = run(platform, s7_fields()).unwrap();
        assert!(
            matches!(
                &plan.connection,
                PlcConnection::S7Comm { rack, slot, host }
                    if rack.value() == 0
                        && slot.value() == 2
                        && host.as_str() == "192.168.1.20"
            ),
            "{platform}: {plan:?}"
        );
        assert!(matches!(plan.password, PasswordPlan::Clear), "{platform}");
    }
}

#[test]
fn s7_request_with_a_port_gives_e_plt_028() {
    for platform in S7_PLATFORMS {
        let fields = ConnectionFields {
            port: Some(TcpPort::parse("102").unwrap()),
            ..s7_fields()
        };
        assert_eq!(
            faults(run(platform, fields)),
            vec![(ErrorCode::PLT_028, "port")],
            "{platform}"
        );
    }
}

#[test]
fn s7_comm_request_with_each_endpoint_field_gives_e_plt_028_for_that_field() {
    for mode in [None, Some(CommMode::S7Comm)] {
        let base = || ConnectionFields {
            mode,
            ..s7_fields()
        };
        let cases: [(&str, ConnectionFields); 4] = [
            (
                "port",
                ConnectionFields {
                    port: Some(TcpPort::parse("102").unwrap()),
                    ..base()
                },
            ),
            (
                "address",
                ConnectionFields {
                    address: Some(PlcAddress::parse("PLC1").unwrap()),
                    ..base()
                },
            ),
            (
                "login",
                ConnectionFields {
                    login: Some(PlcLogin::parse("adapter").unwrap()),
                    ..base()
                },
            ),
            (
                "password",
                ConnectionFields {
                    password: Some(PlcPassword::parse("secret").unwrap()),
                    ..base()
                },
            ),
        ];
        for (name, fields) in cases {
            assert_eq!(
                faults(run(PlcPlatform::S7_1500, fields)),
                vec![(ErrorCode::PLT_028, name)],
                "{mode:?}"
            );
        }
    }
}

#[test]
fn s7_password_error_does_not_show_the_password() {
    let fields = ConnectionFields {
        password: Some(PlcPassword::parse("hunter2-secret").unwrap()),
        ..s7_fields()
    };
    let errors = run(PlcPlatform::S7_300, fields).unwrap_err();
    let shown = format!("{errors} {errors:?}");
    assert!(!shown.contains("hunter2-secret"));
}

#[test]
fn s7_request_without_a_slot_gives_e_plt_023() {
    for platform in S7_PLATFORMS {
        let fields = ConnectionFields {
            slot: None,
            ..s7_fields()
        };
        assert_eq!(
            faults(run(platform, fields)),
            vec![(ErrorCode::PLT_023, "slot")],
            "{platform}"
        );
    }
}

#[test]
fn stored_password_state_does_not_change_the_s7_result() {
    let plan = PlcConnection::for_platform(
        machine(),
        PlcPlatform::S7_300,
        s7_fields(),
        StoredPassword::Stored(None),
    )
    .unwrap();
    assert!(matches!(plan.password, PasswordPlan::Clear));
}

/// A request of the mode `OpcUa` with all fields of the mode and no rack and no slot.
fn s7_opc_ua_fields() -> ConnectionFields {
    ConnectionFields {
        host: Some(PlcHost::parse("10.0.0.5").unwrap()),
        port: Some(TcpPort::parse("4840").unwrap()),
        address: Some(PlcAddress::parse("opc.tcp://10.0.0.5:4840").unwrap()),
        mode: Some(CommMode::OpcUa),
        login: Some(login()),
        password: Some(password()),
        ..ConnectionFields::default()
    }
}

#[test]
fn s7_comm_with_an_explicit_mode_builds_the_same_shape_as_an_empty_mode() {
    for platform in S7_PLATFORMS {
        let fields = ConnectionFields {
            mode: Some(CommMode::S7Comm),
            ..s7_fields()
        };
        let plan = run(platform, fields).unwrap();
        assert!(
            matches!(&plan.connection, PlcConnection::S7Comm { .. }),
            "{platform}: {plan:?}"
        );
    }
}

#[test]
fn opc_ua_request_on_each_s7_platform_builds_an_endpoint() {
    for platform in S7_PLATFORMS {
        let plan = run(platform, s7_opc_ua_fields()).unwrap();
        assert!(
            matches!(
                &plan.connection,
                PlcConnection::Endpoint { host, port, address, mode, login: Some(login) }
                    if host.as_str() == "10.0.0.5"
                        && port.value() == 4840
                        && address.as_str() == "opc.tcp://10.0.0.5:4840"
                        && *mode == CommMode::OpcUa
                        && login.as_str() == "adapter"
            ),
            "{platform}: {plan:?}"
        );
        assert!(
            matches!(&plan.password, PasswordPlan::Replace(new) if new.expose() == "s3cret-word"),
            "{platform}: {plan:?}"
        );
    }
}

#[test]
fn opc_ua_request_on_an_s7_platform_with_a_stored_password_gives_keep() {
    let fields = ConnectionFields {
        password: None,
        ..s7_opc_ua_fields()
    };
    let plan = password_plan(PlcPlatform::S7_300, fields, PasswordState::Stored);
    assert!(matches!(plan, PasswordPlan::Keep), "{plan:?}");
}

#[test]
fn opc_ua_request_on_an_s7_platform_without_credentials_gives_e_plt_023() {
    let fields = ConnectionFields {
        login: None,
        password: None,
        ..s7_opc_ua_fields()
    };
    assert_eq!(
        faults(run(PlcPlatform::S7_1500, fields)),
        vec![
            (ErrorCode::PLT_023, "login"),
            (ErrorCode::PLT_023, "password")
        ]
    );
}

#[test]
fn opc_ua_request_on_an_s7_platform_without_a_port_gives_e_plt_023() {
    let fields = ConnectionFields {
        port: None,
        ..s7_opc_ua_fields()
    };
    assert_eq!(
        faults(run(PlcPlatform::S7_1200, fields)),
        vec![(ErrorCode::PLT_023, "port")]
    );
}

#[test]
fn opc_ua_request_on_an_s7_platform_with_a_rack_gives_e_plt_028_with_the_mode() {
    for platform in S7_PLATFORMS {
        let fields = ConnectionFields {
            rack: Some(Rack::parse("0").unwrap()),
            ..s7_opc_ua_fields()
        };
        let errors = run(platform, fields).unwrap_err();
        assert_eq!(errors.len(), 1, "{platform}");
        assert!(
            matches!(
                errors.first(),
                PlantError::ConnectionFieldNotInMode { code, field, mode }
                    if *code == machine() && *field == "rack" && *mode == CommMode::OpcUa
            ),
            "{platform}: {errors:?}"
        );
        assert_eq!(errors.first().code(), ErrorCode::PLT_028);
    }
}

#[test]
fn opc_ua_request_on_an_s7_platform_with_a_rack_and_a_slot_lists_both_fields() {
    let fields = ConnectionFields {
        rack: Some(Rack::parse("0").unwrap()),
        slot: Some(Slot::parse("2").unwrap()),
        ..s7_opc_ua_fields()
    };
    assert_eq!(
        faults(run(PlcPlatform::S7_1500, fields)),
        vec![(ErrorCode::PLT_028, "rack"), (ErrorCode::PLT_028, "slot")]
    );
}

#[test]
fn s7_comm_request_with_a_port_gives_e_plt_028_with_the_mode() {
    let fields = ConnectionFields {
        port: Some(TcpPort::parse("102").unwrap()),
        ..s7_fields()
    };
    let errors = run(PlcPlatform::S7_300, fields).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(
        matches!(
            errors.first(),
            PlantError::ConnectionFieldNotInMode { code, field, mode }
                if *code == machine() && *field == "port" && *mode == CommMode::S7Comm
        ),
        "{errors:?}"
    );
    assert_eq!(errors.first().code(), ErrorCode::PLT_028);
}

#[test]
fn s7_comm_on_an_iec_platform_gives_e_plt_025() {
    for platform in IEC_PLATFORMS {
        let fields = ConnectionFields {
            mode: Some(CommMode::S7Comm),
            ..iec_fields()
        };
        assert_eq!(
            faults(run(platform, fields)),
            vec![(ErrorCode::PLT_025, "comm_mode")],
            "{platform}"
        );
    }
}

#[test]
fn ads_and_rest_api_on_an_s7_platform_give_e_plt_025() {
    for platform in S7_PLATFORMS {
        let rest_api = rest_api_fields("https://10.0.0.8/api");
        for fields in [ads_fields("192.168.1.10.1.1"), rest_api] {
            assert_eq!(
                faults(run(platform, fields)),
                vec![(ErrorCode::PLT_025, "comm_mode")],
                "{platform}"
            );
        }
    }
}

#[test]
fn a_slot_on_twincat_3_gives_e_plt_022() {
    let fields = ConnectionFields {
        slot: Some(Slot::parse("1").unwrap()),
        ..ads_fields("192.168.1.10.1.1")
    };
    assert_eq!(
        faults(run(PlcPlatform::TwinCat3, fields)),
        vec![(ErrorCode::PLT_022, "slot")]
    );
}

/// Scenario "Change of an S7 record from OPC UA to S7 comm" (ADR-0230 (f)).
#[test]
fn modes_without_credentials_give_clear_when_the_record_holds_a_password() {
    let s7_comm = password_plan(PlcPlatform::S7_1500, s7_fields(), PasswordState::Stored);
    assert!(matches!(s7_comm, PasswordPlan::Clear), "{s7_comm:?}");
    let modbus = password_plan(PlcPlatform::CodesysIec, iec_fields(), PasswordState::Stored);
    assert!(matches!(modbus, PasswordPlan::Clear), "{modbus:?}");
}

const IEC_PLATFORMS: [PlcPlatform; 2] = [PlcPlatform::CodesysIec, PlcPlatform::TwinCat3];

/// A request of the mode `ModbusTcp`, which both IEC platforms permit and which needs no login.
fn iec_fields() -> ConnectionFields {
    ConnectionFields {
        host: Some(PlcHost::parse("192.168.1.30").unwrap()),
        port: Some(TcpPort::parse("502").unwrap()),
        address: Some(PlcAddress::parse("PLC1").unwrap()),
        mode: Some(CommMode::ModbusTcp),
        ..ConnectionFields::default()
    }
}

fn ads_fields(address: &str) -> ConnectionFields {
    ConnectionFields {
        port: Some(TcpPort::parse("48898").unwrap()),
        address: Some(PlcAddress::parse(address).unwrap()),
        mode: Some(CommMode::Ads),
        ..iec_fields()
    }
}

fn rest_api_fields(address: &str) -> ConnectionFields {
    ConnectionFields {
        port: Some(TcpPort::parse("8443").unwrap()),
        address: Some(PlcAddress::parse(address).unwrap()),
        mode: Some(CommMode::RestApi),
        ..iec_fields()
    }
}

fn login() -> PlcLogin {
    PlcLogin::parse("adapter").unwrap()
}

fn password() -> PlcPassword {
    PlcPassword::parse("s3cret-word").unwrap()
}

/// A request of the given mode with a login and a new password.
fn with_credentials(mode: CommMode) -> ConnectionFields {
    ConnectionFields {
        mode: Some(mode),
        login: Some(login()),
        password: Some(password()),
        ..iec_fields()
    }
}

/// A request of the given mode with the credentials that the mode needs and no others.
fn credentials_of(mode: CommMode) -> ConnectionFields {
    match mode {
        CommMode::OpcUa | CommMode::CodesysV3 => with_credentials(mode),
        CommMode::S7Comm | CommMode::Ads | CommMode::ModbusTcp | CommMode::RestApi => {
            ConnectionFields {
                mode: Some(mode),
                ..iec_fields()
            }
        }
    }
}

fn run_stored(
    platform: PlcPlatform,
    fields: ConnectionFields,
) -> Result<ConnectionPlan, PlantErrors> {
    let stored = StoredPassword::of_fields(PasswordState::Stored, &fields);
    PlcConnection::for_platform(machine(), platform, fields, stored)
}

#[test]
fn iec_request_with_all_fields_passes_on_both_iec_platforms() {
    for platform in IEC_PLATFORMS {
        let plan = run(platform, iec_fields()).unwrap();
        assert!(
            matches!(
                &plan.connection,
                PlcConnection::Endpoint { host, port, address, mode, login }
                    if host.as_str() == "192.168.1.30"
                        && port.value() == 502
                        && address.as_str() == "PLC1"
                        && *mode == CommMode::ModbusTcp
                        && login.is_none()
            ),
            "{platform}: {plan:?}"
        );
    }
}

#[test]
fn iec_request_with_each_s7_field_gives_e_plt_022_for_that_field() {
    let cases: [(&str, ConnectionFields); 2] = [
        (
            "rack",
            ConnectionFields {
                rack: Some(Rack::parse("0").unwrap()),
                ..iec_fields()
            },
        ),
        (
            "slot",
            ConnectionFields {
                slot: Some(Slot::parse("2").unwrap()),
                ..iec_fields()
            },
        ),
    ];
    for (name, fields) in cases {
        assert_eq!(
            faults(run(PlcPlatform::CodesysIec, fields)),
            vec![(ErrorCode::PLT_022, name)]
        );
    }
}

#[test]
fn iec_request_with_a_rack_gives_e_plt_022_on_both_iec_platforms() {
    for platform in IEC_PLATFORMS {
        let fields = ConnectionFields {
            rack: Some(Rack::parse("0").unwrap()),
            ..iec_fields()
        };
        assert_eq!(
            faults(run(platform, fields)),
            vec![(ErrorCode::PLT_022, "rack")],
            "{platform}"
        );
    }
}

#[test]
fn ads_on_codesys_iec_gives_e_plt_025_with_mode_and_platform() {
    let errors = run(PlcPlatform::CodesysIec, ads_fields("192.168.1.10.1.1")).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(
        matches!(
            errors.first(),
            PlantError::CommModeNotOnPlatform { code, mode, platform }
                if *code == machine()
                    && *mode == CommMode::Ads
                    && *platform == PlcPlatform::CodesysIec
        ),
        "{errors:?}"
    );
    assert_eq!(errors.first().code(), ErrorCode::PLT_025);
}

#[test]
fn codesys_v3_on_twincat_3_gives_e_plt_025() {
    let fields = with_credentials(CommMode::CodesysV3);
    assert_eq!(
        faults(run(PlcPlatform::TwinCat3, fields)),
        vec![(ErrorCode::PLT_025, "comm_mode")]
    );
}

#[test]
fn modes_of_each_iec_platform_are_permitted() {
    let cases = [
        (PlcPlatform::CodesysIec, CommMode::OpcUa),
        (PlcPlatform::CodesysIec, CommMode::CodesysV3),
        (PlcPlatform::CodesysIec, CommMode::ModbusTcp),
        (PlcPlatform::TwinCat3, CommMode::Ads),
        (PlcPlatform::TwinCat3, CommMode::OpcUa),
        (PlcPlatform::TwinCat3, CommMode::ModbusTcp),
    ];
    for (platform, mode) in cases {
        let fields = ConnectionFields {
            mode: Some(mode),
            address: Some(PlcAddress::parse("192.168.1.10.1.1").unwrap()),
            ..credentials_of(mode)
        };
        let plan = run(platform, fields).unwrap();
        assert!(
            matches!(&plan.connection, PlcConnection::Endpoint { mode: kept, .. } if *kept == mode),
            "{platform} {mode}: {plan:?}"
        );
    }
}

#[test]
fn ads_with_a_text_address_gives_e_plt_026_with_the_address() {
    let errors = run(PlcPlatform::TwinCat3, ads_fields("PLC1")).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(
        matches!(
            errors.first(),
            PlantError::AddressNotAmsNetId { code, address }
                if *code == machine() && address.as_str() == "PLC1"
        ),
        "{errors:?}"
    );
    assert_eq!(errors.first().code(), ErrorCode::PLT_026);
}

#[test]
fn ads_with_a_short_ams_net_id_gives_e_plt_026() {
    assert_eq!(
        faults(run(PlcPlatform::TwinCat3, ads_fields("192.168.1.10.1"))),
        vec![(ErrorCode::PLT_026, "address")]
    );
}

#[test]
fn ads_with_an_ams_net_id_passes_on_twincat_3() {
    let plan = run(PlcPlatform::TwinCat3, ads_fields("192.168.1.10.1.1")).unwrap();
    assert!(
        matches!(
            &plan.connection,
            PlcConnection::Endpoint { address, mode, .. }
                if address.as_str() == "192.168.1.10.1.1" && *mode == CommMode::Ads
        ),
        "{plan:?}"
    );
}

#[test]
fn text_address_passes_with_a_mode_other_than_ads() {
    let fields = ConnectionFields {
        mode: Some(CommMode::OpcUa),
        address: Some(PlcAddress::parse("opc.tcp://10.0.0.9:4840").unwrap()),
        ..with_credentials(CommMode::OpcUa)
    };
    assert!(run(PlcPlatform::CodesysIec, fields).is_ok());
}

#[test]
fn iec_mode_and_address_faults_follow_the_missing_field_faults() {
    let fields = ConnectionFields {
        host: None,
        ..ads_fields("PLC1")
    };
    let codes: Vec<ErrorCode> = run(PlcPlatform::CodesysIec, fields)
        .unwrap_err()
        .iter()
        .map(PlantError::code)
        .collect();
    assert_eq!(
        codes,
        vec![ErrorCode::PLT_023, ErrorCode::PLT_025, ErrorCode::PLT_026]
    );
}

#[test]
fn opc_ua_without_a_login_gives_e_plt_023_for_the_login() {
    let fields = ConnectionFields {
        login: None,
        ..with_credentials(CommMode::OpcUa)
    };
    assert_eq!(
        faults(run(PlcPlatform::CodesysIec, fields)),
        vec![(ErrorCode::PLT_023, "login")]
    );
}

#[test]
fn codesys_v3_without_a_login_gives_e_plt_023_for_the_login() {
    let fields = ConnectionFields {
        login: None,
        ..with_credentials(CommMode::CodesysV3)
    };
    assert_eq!(
        faults(run(PlcPlatform::CodesysIec, fields)),
        vec![(ErrorCode::PLT_023, "login")]
    );
}

#[test]
fn opc_ua_with_a_login_and_no_password_gives_e_plt_023_for_the_password() {
    let fields = ConnectionFields {
        password: None,
        ..with_credentials(CommMode::OpcUa)
    };
    assert_eq!(
        faults(run(PlcPlatform::TwinCat3, fields)),
        vec![(ErrorCode::PLT_023, "password")]
    );
}

#[test]
fn opc_ua_with_a_login_and_a_stored_password_passes() {
    let fields = ConnectionFields {
        password: None,
        ..with_credentials(CommMode::OpcUa)
    };
    assert!(run_stored(PlcPlatform::TwinCat3, fields).is_ok());
}

#[test]
fn opc_ua_without_a_login_and_a_stored_password_still_needs_the_login() {
    let fields = ConnectionFields {
        login: None,
        password: None,
        ..with_credentials(CommMode::OpcUa)
    };
    assert_eq!(
        faults(run_stored(PlcPlatform::CodesysIec, fields)),
        vec![(ErrorCode::PLT_023, "login")]
    );
}

#[test]
fn opc_ua_with_a_login_and_a_new_password_passes() {
    let plan = run(PlcPlatform::CodesysIec, with_credentials(CommMode::OpcUa)).unwrap();
    assert!(
        matches!(
            &plan.connection,
            PlcConnection::Endpoint { login: Some(kept), .. } if kept.as_str() == "adapter"
        ),
        "{plan:?}"
    );
}

#[test]
fn ads_without_a_login_and_without_a_password_passes() {
    assert!(run(PlcPlatform::TwinCat3, ads_fields("192.168.1.10.1.1")).is_ok());
}

#[test]
fn ads_with_a_password_and_no_login_gives_e_plt_023_for_the_login() {
    let fields = ConnectionFields {
        password: Some(password()),
        ..ads_fields("192.168.1.10.1.1")
    };
    assert_eq!(
        faults(run(PlcPlatform::TwinCat3, fields)),
        vec![(ErrorCode::PLT_023, "login")]
    );
}

#[test]
fn ads_with_a_login_and_no_password_gives_e_plt_023_for_the_password() {
    let fields = ConnectionFields {
        login: Some(login()),
        ..ads_fields("192.168.1.10.1.1")
    };
    assert_eq!(
        faults(run(PlcPlatform::TwinCat3, fields)),
        vec![(ErrorCode::PLT_023, "password")]
    );
}

#[test]
fn ads_with_a_login_and_a_stored_password_passes() {
    let fields = ConnectionFields {
        login: Some(login()),
        ..ads_fields("192.168.1.10.1.1")
    };
    assert!(run_stored(PlcPlatform::TwinCat3, fields).is_ok());
}

#[test]
fn ads_with_a_login_and_a_password_passes() {
    let fields = ConnectionFields {
        login: Some(login()),
        password: Some(password()),
        ..ads_fields("192.168.1.10.1.1")
    };
    assert!(run(PlcPlatform::TwinCat3, fields).is_ok());
}

#[test]
fn modbus_tcp_with_a_login_gives_e_plt_028_with_the_mode() {
    let fields = ConnectionFields {
        login: Some(login()),
        ..iec_fields()
    };
    let errors = run(PlcPlatform::CodesysIec, fields).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(
        matches!(
            errors.first(),
            PlantError::ConnectionFieldNotInMode { code, field, mode }
                if *code == machine() && *field == "login" && *mode == CommMode::ModbusTcp
        ),
        "{errors:?}"
    );
    assert_eq!(errors.first().code(), ErrorCode::PLT_028);
}

#[test]
fn modbus_tcp_with_a_password_gives_e_plt_028_for_the_password() {
    let fields = ConnectionFields {
        password: Some(password()),
        ..iec_fields()
    };
    assert_eq!(
        faults(run(PlcPlatform::TwinCat3, fields)),
        vec![(ErrorCode::PLT_028, "password")]
    );
}

#[test]
fn modbus_tcp_with_a_login_and_a_password_lists_both_fields() {
    assert_eq!(
        faults(run(
            PlcPlatform::CodesysIec,
            with_credentials(CommMode::ModbusTcp)
        )),
        vec![
            (ErrorCode::PLT_028, "login"),
            (ErrorCode::PLT_028, "password")
        ]
    );
}

#[test]
fn credentials_are_not_checked_without_a_mode() {
    let fields = ConnectionFields {
        mode: None,
        login: Some(login()),
        ..iec_fields()
    };
    assert_eq!(
        faults(run(PlcPlatform::CodesysIec, fields)),
        vec![(ErrorCode::PLT_023, "comm_mode")]
    );
}

fn password_plan(
    platform: PlcPlatform,
    fields: ConnectionFields,
    stored: PasswordState,
) -> PasswordPlan {
    // The stored password belongs to the target of the request, so it never changes.
    let stored = StoredPassword::of_fields(stored, &fields);
    PlcConnection::for_platform(machine(), platform, fields, stored)
        .unwrap()
        .password
}

fn with_stored_state(stored: bool) -> PasswordState {
    if stored {
        PasswordState::Stored
    } else {
        PasswordState::Absent
    }
}

#[test]
fn empty_password_field_with_a_stored_password_gives_keep() {
    for mode in [CommMode::OpcUa, CommMode::CodesysV3] {
        let fields = ConnectionFields {
            password: None,
            ..with_credentials(mode)
        };
        let platform = PlcPlatform::CodesysIec;
        let plan = password_plan(platform, fields, PasswordState::Stored);
        assert!(matches!(plan, PasswordPlan::Keep), "{mode:?}: {plan:?}");
    }
}

#[test]
fn ads_with_a_login_and_a_stored_password_gives_keep() {
    let fields = ConnectionFields {
        login: Some(login()),
        ..ads_fields("192.168.1.10.1.1")
    };
    let plan = password_plan(PlcPlatform::TwinCat3, fields, PasswordState::Stored);
    assert!(matches!(plan, PasswordPlan::Keep), "{plan:?}");
}

#[test]
fn empty_password_field_without_a_stored_password_gives_e_plt_023_on_opc_ua() {
    let fields = ConnectionFields {
        password: None,
        ..with_credentials(CommMode::OpcUa)
    };
    assert_eq!(
        faults(run(PlcPlatform::TwinCat3, fields)),
        vec![(ErrorCode::PLT_023, "password")]
    );
}

#[test]
fn a_new_password_gives_replace_with_that_password() {
    for stored in [PasswordState::Absent, PasswordState::Stored] {
        let plan = password_plan(
            PlcPlatform::CodesysIec,
            with_credentials(CommMode::OpcUa),
            stored,
        );
        assert!(
            matches!(&plan, PasswordPlan::Replace(new) if new.expose() == "s3cret-word"),
            "{stored:?}: {plan:?}"
        );
    }
}

#[test]
fn ads_with_a_login_and_a_new_password_gives_replace() {
    let fields = ConnectionFields {
        login: Some(login()),
        password: Some(password()),
        ..ads_fields("192.168.1.10.1.1")
    };
    let plan = password_plan(PlcPlatform::TwinCat3, fields, PasswordState::Absent);
    assert!(matches!(plan, PasswordPlan::Replace(_)), "{plan:?}");
}

#[test]
fn modbus_tcp_gives_clear_with_and_without_a_stored_password() {
    for stored in [PasswordState::Absent, PasswordState::Stored] {
        let plan = password_plan(PlcPlatform::CodesysIec, iec_fields(), stored);
        assert!(matches!(plan, PasswordPlan::Clear), "{stored:?}: {plan:?}");
    }
}

#[test]
fn ads_without_a_login_gives_clear_with_and_without_a_stored_password() {
    for stored in [PasswordState::Absent, PasswordState::Stored] {
        let plan = password_plan(
            PlcPlatform::TwinCat3,
            ads_fields("192.168.1.10.1.1"),
            stored,
        );
        assert!(matches!(plan, PasswordPlan::Clear), "{stored:?}: {plan:?}");
    }
}

#[test]
fn s7_comm_record_gives_clear_with_and_without_a_stored_password() {
    for platform in S7_PLATFORMS {
        for is_stored in [false, true] {
            let plan = password_plan(platform, s7_fields(), with_stored_state(is_stored));
            assert!(
                matches!(plan, PasswordPlan::Clear),
                "{platform} {is_stored}: {plan:?}"
            );
        }
    }
}

#[test]
fn opc_ua_with_a_rack_and_no_login_on_twincat_3_gives_both_faults_in_one_error_list() {
    let fields = ConnectionFields {
        rack: Some(Rack::parse("0").unwrap()),
        login: None,
        ..with_credentials(CommMode::OpcUa)
    };
    assert_eq!(
        faults(run(PlcPlatform::TwinCat3, fields)),
        vec![(ErrorCode::PLT_022, "rack"), (ErrorCode::PLT_023, "login")]
    );
}

/// The cases of design decision D3 give the same answers through `for_platform`.
#[test]
fn rest_api_address_cases_give_e_plt_055_for_a_refused_address() {
    for platform in IEC_PLATFORMS {
        for (text, is_accepted) in REST_ADDRESS_CASES {
            let result = run(platform, rest_api_fields(text));
            if *is_accepted {
                assert!(result.is_ok(), "{platform} {text}");
            } else {
                assert_eq!(
                    faults(result),
                    vec![(ErrorCode::PLT_055, "address")],
                    "{platform} {text}"
                );
            }
        }
    }
}

#[test]
fn rest_api_accepted_address_keeps_its_text_and_mode() {
    let plan = run(
        PlcPlatform::CodesysIec,
        rest_api_fields("https://10.0.0.9:8443/api"),
    )
    .unwrap();
    assert!(
        matches!(
            &plan.connection,
            PlcConnection::Endpoint { address, mode, login: None, .. }
                if address.as_str() == "https://10.0.0.9:8443/api" && *mode == CommMode::RestApi
        ),
        "{plan:?}"
    );
    assert!(matches!(plan.password, PasswordPlan::Clear), "{plan:?}");
}

/// The rule of `E-PLT-055` applies to `RestApi` only. Another mode keeps a free text address.
#[test]
fn a_free_text_address_passes_in_the_modes_other_than_rest_api() {
    for mode in [CommMode::ModbusTcp, CommMode::OpcUa, CommMode::CodesysV3] {
        let fields = ConnectionFields {
            address: Some(PlcAddress::parse("https://adapter:secret@10.0.0.8/api?x#y").unwrap()),
            ..credentials_of(mode)
        };
        assert!(run(PlcPlatform::CodesysIec, fields).is_ok(), "{mode}");
    }
}

#[test]
fn rest_api_address_fault_stands_after_the_mode_fault_and_the_missing_field_fault() {
    let fields = ConnectionFields {
        host: None,
        ..rest_api_fields("10.0.0.8/api")
    };
    let codes: Vec<ErrorCode> = run(PlcPlatform::CodesysIec, fields)
        .unwrap_err()
        .iter()
        .map(PlantError::code)
        .collect();
    assert_eq!(codes, vec![ErrorCode::PLT_023, ErrorCode::PLT_055]);
    let on_s7 = run(PlcPlatform::S7_1500, rest_api_fields("10.0.0.8/api"));
    assert_eq!(
        faults(on_s7),
        vec![
            (ErrorCode::PLT_025, "comm_mode"),
            (ErrorCode::PLT_055, "address")
        ]
    );
}

/// A refused address can hold a secret. Neither the message nor `Debug` shows it.
#[test]
fn e_plt_055_shows_no_part_of_the_refused_address() {
    let secret = "hunter2-token";
    let address = format!("https://adapter:{secret}@10.0.0.8/api?token={secret}#{secret}");
    let errors = run(PlcPlatform::TwinCat3, rest_api_fields(&address)).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors.first().code(), ErrorCode::PLT_055);
    for text in [
        errors.first().to_string(),
        format!("{:?}", errors.first()),
        format!("{errors:?}"),
    ] {
        for part in [secret, "adapter", "10.0.0.8", "token="] {
            assert!(!text.contains(part), "{part} in {text}");
        }
    }
}

#[test]
fn rest_api_without_credentials_gives_clear() {
    for stored in [PasswordState::Absent, PasswordState::Stored] {
        let fields = rest_api_fields("https://10.0.0.8/api");
        let stored = StoredPassword::of_fields(stored, &fields);
        let plan = PlcConnection::for_platform(machine(), PlcPlatform::CodesysIec, fields, stored)
            .unwrap();
        assert!(
            matches!(plan.connection, PlcConnection::Endpoint { login: None, .. }),
            "{plan:?}"
        );
        assert!(matches!(plan.password, PasswordPlan::Clear), "{plan:?}");
    }
}

#[test]
fn rest_api_with_a_login_and_no_password_gives_e_plt_023_for_the_password() {
    for platform in IEC_PLATFORMS {
        let fields = ConnectionFields {
            login: Some(login()),
            ..rest_api_fields("https://10.0.0.8/api")
        };
        assert_eq!(
            faults(run(platform, fields)),
            vec![(ErrorCode::PLT_023, "password")],
            "{platform}"
        );
    }
}

#[test]
fn rest_api_with_a_password_and_no_login_gives_e_plt_023_for_the_login() {
    let fields = ConnectionFields {
        password: Some(password()),
        ..rest_api_fields("https://10.0.0.8/api")
    };
    assert_eq!(
        faults(run(PlcPlatform::CodesysIec, fields)),
        vec![(ErrorCode::PLT_023, "login")]
    );
}

#[test]
fn rest_api_with_a_login_and_a_password_gives_replace_also_on_an_http_address() {
    for address in ["https://10.0.0.8/api", "http://10.0.0.8/api"] {
        let fields = ConnectionFields {
            login: Some(login()),
            password: Some(password()),
            ..rest_api_fields(address)
        };
        let plan = run(PlcPlatform::TwinCat3, fields).unwrap();
        assert!(
            matches!(&plan.password, PasswordPlan::Replace(new) if new.expose() == "s3cret-word"),
            "{address}: {plan:?}"
        );
    }
}

#[test]
fn rest_api_with_a_login_and_a_stored_password_gives_keep() {
    let fields = ConnectionFields {
        login: Some(login()),
        ..rest_api_fields("https://10.0.0.8/api")
    };
    let plan = run_stored(PlcPlatform::CodesysIec, fields).unwrap();
    assert!(matches!(plan.password, PasswordPlan::Keep), "{plan:?}");
}
