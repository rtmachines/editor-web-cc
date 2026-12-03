//! The stored password stays only on the same connection target (ADR-0235 (f), (g)).

use super::*;

/// The fields of a stored record: `OpcUa` with a login on the target of `iec_fields`.
fn stored_fields() -> ConnectionFields {
    ConnectionFields {
        password: None,
        ..with_credentials(CommMode::OpcUa)
    }
}

/// Run a request against a stored password on the target of `stored_fields`.
fn run_against_stored(
    platform: PlcPlatform,
    fields: ConnectionFields,
) -> Result<ConnectionPlan, PlantErrors> {
    let stored = StoredPassword::of_fields(PasswordState::Stored, &stored_fields());
    PlcConnection::for_platform(machine(), platform, fields, stored)
}

fn empty_password(fields: ConnectionFields) -> ConnectionFields {
    ConnectionFields {
        password: None,
        ..fields
    }
}

#[test]
fn same_target_keeps_the_stored_password() {
    let plan = run_against_stored(PlcPlatform::CodesysIec, stored_fields()).unwrap();
    assert!(
        matches!(plan.password, PasswordPlan::Keep),
        "{:?}",
        plan.password
    );
}

#[test]
fn new_login_on_the_same_target_keeps_the_stored_password() {
    let fields = ConnectionFields {
        login: Some(PlcLogin::parse("other-login").unwrap()),
        ..stored_fields()
    };
    let plan = run_against_stored(PlcPlatform::CodesysIec, fields).unwrap();
    assert!(
        matches!(plan.password, PasswordPlan::Keep),
        "{:?}",
        plan.password
    );
}

#[test]
fn changed_host_port_or_address_gives_e_plt_058_on_password() {
    let changed = [
        ConnectionFields {
            host: Some(PlcHost::parse("192.168.1.99").unwrap()),
            ..stored_fields()
        },
        ConnectionFields {
            port: Some(TcpPort::parse("4841").unwrap()),
            ..stored_fields()
        },
        ConnectionFields {
            address: Some(PlcAddress::parse("PLC2").unwrap()),
            ..stored_fields()
        },
    ];
    for fields in changed {
        assert_eq!(
            faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
            vec![(ErrorCode::PLT_058, "password")]
        );
    }
}

#[test]
fn changed_mode_with_a_login_gives_e_plt_058_on_password() {
    let fields = ConnectionFields {
        mode: Some(CommMode::CodesysV3),
        ..stored_fields()
    };
    assert_eq!(
        faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
        vec![(ErrorCode::PLT_058, "password")]
    );
}

#[test]
fn changed_target_with_a_new_password_replaces() {
    let fields = ConnectionFields {
        host: Some(PlcHost::parse("192.168.1.99").unwrap()),
        password: Some(password()),
        ..stored_fields()
    };
    let plan = run_against_stored(PlcPlatform::CodesysIec, fields).unwrap();
    assert!(
        matches!(plan.password, PasswordPlan::Replace(_)),
        "{:?}",
        plan.password
    );
}

#[test]
fn ads_and_rest_api_without_a_login_on_a_changed_target_give_clear() {
    for fields in [
        ads_fields("192.168.1.10.1.1"),
        rest_api_fields("https://10.0.0.8/api"),
    ] {
        let plan = run_against_stored(PlcPlatform::TwinCat3, empty_password(fields)).unwrap();
        assert!(
            matches!(plan.password, PasswordPlan::Clear),
            "{:?}",
            plan.password
        );
    }
}

#[test]
fn ads_with_a_login_on_a_changed_target_gives_e_plt_058() {
    let fields = ConnectionFields {
        login: Some(login()),
        ..ads_fields("192.168.1.10.1.1")
    };
    assert_eq!(
        faults(run_against_stored(PlcPlatform::TwinCat3, fields)),
        vec![(ErrorCode::PLT_058, "password")]
    );
}

#[test]
fn mode_without_credentials_on_a_changed_target_gives_clear() {
    let plan = run_against_stored(PlcPlatform::CodesysIec, iec_fields()).unwrap();
    assert!(
        matches!(plan.password, PasswordPlan::Clear),
        "{:?}",
        plan.password
    );
}

#[test]
fn mode_without_credentials_clears_on_s7_comm() {
    let stored = StoredPassword::of_fields(PasswordState::Stored, &stored_fields());
    let plan =
        PlcConnection::for_platform(machine(), PlcPlatform::S7_1500, s7_fields(), stored).unwrap();
    assert!(
        matches!(plan.password, PasswordPlan::Clear),
        "{:?}",
        plan.password
    );
}

#[test]
fn no_stored_password_and_an_empty_field_gives_e_plt_023_not_e_plt_058() {
    let plan = run(PlcPlatform::CodesysIec, stored_fields());
    assert_eq!(faults(plan), vec![(ErrorCode::PLT_023, "password")]);
}

#[test]
fn stored_password_without_a_stored_target_counts_as_a_new_target() {
    let stored = StoredPassword::Stored(None);
    let result =
        PlcConnection::for_platform(machine(), PlcPlatform::CodesysIec, stored_fields(), stored);
    assert_eq!(faults(result), vec![(ErrorCode::PLT_058, "password")]);
}

#[test]
fn e_plt_058_follows_the_other_field_faults() {
    let fields = ConnectionFields {
        host: Some(PlcHost::parse("192.168.1.99").unwrap()),
        rack: Some(Rack::parse("0").unwrap()),
        ..stored_fields()
    };
    assert_eq!(
        faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
        vec![
            (ErrorCode::PLT_022, "rack"),
            (ErrorCode::PLT_058, "password")
        ]
    );
}

#[test]
fn changed_host_with_an_empty_port_lists_the_port_then_e_plt_058() {
    let fields = ConnectionFields {
        host: Some(PlcHost::parse("192.168.1.99").unwrap()),
        port: None,
        ..stored_fields()
    };
    assert_eq!(
        faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
        vec![
            (ErrorCode::PLT_023, "port"),
            (ErrorCode::PLT_058, "password")
        ]
    );
}

#[test]
fn same_host_with_an_empty_port_gives_no_e_plt_058() {
    let fields = ConnectionFields {
        port: None,
        ..stored_fields()
    };
    let fault_fields = faults(run_against_stored(PlcPlatform::CodesysIec, fields));
    assert!(
        fault_fields.iter().all(|(_, field)| *field != "password"),
        "{fault_fields:?}"
    );
}

/// The faults of a request with a missing value and a changed value: the missing value, then
/// `E-PLT-058` (ADR-0041, ADR-0235 (g)).
fn missing_then_password(field: &'static str) -> Vec<(ErrorCode, &'static str)> {
    vec![
        (ErrorCode::PLT_023, field),
        (ErrorCode::PLT_058, "password"),
    ]
}

#[test]
fn changed_mode_with_an_empty_host_lists_the_host_then_e_plt_058() {
    let fields = ConnectionFields {
        mode: Some(CommMode::CodesysV3),
        host: None,
        ..stored_fields()
    };
    assert_eq!(
        faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
        missing_then_password("host")
    );
}

#[test]
fn changed_port_with_an_empty_host_lists_the_host_then_e_plt_058() {
    let fields = ConnectionFields {
        port: Some(TcpPort::parse("4841").unwrap()),
        host: None,
        ..stored_fields()
    };
    assert_eq!(
        faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
        missing_then_password("host")
    );
}

#[test]
fn changed_address_with_an_empty_port_lists_the_port_then_e_plt_058() {
    let fields = ConnectionFields {
        address: Some(PlcAddress::parse("PLC2").unwrap()),
        port: None,
        ..stored_fields()
    };
    assert_eq!(
        faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
        missing_then_password("port")
    );
}

#[test]
fn changed_host_with_an_empty_address_lists_the_address_then_e_plt_058() {
    let fields = ConnectionFields {
        host: Some(PlcHost::parse("192.168.1.99").unwrap()),
        address: None,
        ..stored_fields()
    };
    assert_eq!(
        faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
        missing_then_password("address")
    );
}

#[test]
fn stored_password_without_a_stored_target_and_an_empty_port_lists_both_faults() {
    let fields = ConnectionFields {
        port: None,
        ..stored_fields()
    };
    let result = PlcConnection::for_platform(
        machine(),
        PlcPlatform::CodesysIec,
        fields,
        StoredPassword::Stored(None),
    );
    assert_eq!(faults(result), missing_then_password("port"));
}

#[test]
fn empty_mode_with_a_changed_host_and_a_stored_password_gives_no_e_plt_058() {
    let fields = ConnectionFields {
        mode: None,
        host: Some(PlcHost::parse("192.168.1.99").unwrap()),
        ..stored_fields()
    };
    assert_eq!(
        faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
        vec![(ErrorCode::PLT_023, "comm_mode")]
    );
}

#[test]
fn empty_mode_with_a_stored_password_without_a_target_gives_no_e_plt_058() {
    let fields = ConnectionFields {
        mode: None,
        ..stored_fields()
    };
    let result = PlcConnection::for_platform(
        machine(),
        PlcPlatform::CodesysIec,
        fields,
        StoredPassword::Stored(None),
    );
    assert_eq!(faults(result), vec![(ErrorCode::PLT_023, "comm_mode")]);
}

#[test]
fn each_empty_value_on_the_stored_target_lists_only_that_value() {
    let on_target = [
        (
            "host",
            ConnectionFields {
                host: None,
                ..stored_fields()
            },
        ),
        (
            "port",
            ConnectionFields {
                port: None,
                ..stored_fields()
            },
        ),
        (
            "address",
            ConnectionFields {
                address: None,
                ..stored_fields()
            },
        ),
        (
            "comm_mode",
            ConnectionFields {
                mode: None,
                ..stored_fields()
            },
        ),
    ];
    for (field, fields) in on_target {
        assert_eq!(
            faults(run_against_stored(PlcPlatform::CodesysIec, fields)),
            vec![(ErrorCode::PLT_023, field)],
            "{field}"
        );
    }
}
