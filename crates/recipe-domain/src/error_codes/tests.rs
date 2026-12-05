use super::*;

#[test]
fn text_form_and_display_show_the_code() {
    let code = ErrorCode::new("E-PLT-001");
    assert_eq!(code.as_str(), "E-PLT-001");
    assert_eq!(code.to_string(), "E-PLT-001");
}

#[test]
fn codes_order_by_text() {
    assert!(ErrorCode::new("E-PLT-001") < ErrorCode::new("E-PLT-002"));
    assert!(ErrorCode::new("E-PLT-009") < ErrorCode::new("E-PLT-010"));
}

#[test]
fn range_check_accepts_codes_inside_the_ranges() {
    for code in [
        "E-PLT-001",
        "E-PLT-049",
        "E-PLT-050",
        "E-PLT-069",
        "E-RCP-050",
        "E-RCP-069",
        "E-WEB-019",
    ] {
        assert!(in_registry_range(code), "{code}");
    }
}

#[test]
fn range_check_rejects_codes_outside_the_ranges() {
    for code in [
        "E-PLT-070",
        "E-RCP-070",
        "E-IDN-020",
        "E-PLT-1",
        "E-XYZ-001",
        "E-PLT-0010",
        "X-PLT-001",
        "PLT-001",
        "E-PLT001",
    ] {
        assert!(!in_registry_range(code), "{code}");
    }
}

#[test]
fn every_registry_row_is_inside_its_range() {
    for code in REGISTRY {
        assert!(in_registry_range(code.as_str()), "{code}");
    }
}

#[test]
fn registry_is_sorted_and_unique() {
    for pair in REGISTRY.windows(2) {
        assert!(pair[0] < pair[1], "{} then {}", pair[0], pair[1]);
    }
}

/// The codes that tasks 2.1 adds, in text order.
const ADDED_CODES: [ErrorCode; 36] = [
    ErrorCode::AUD_001,
    ErrorCode::AUD_002,
    ErrorCode::DB_001,
    ErrorCode::DB_002,
    ErrorCode::DB_003,
    ErrorCode::DB_004,
    ErrorCode::DB_005,
    ErrorCode::DB_006,
    ErrorCode::DB_007,
    ErrorCode::DB_008,
    ErrorCode::EXP_001,
    ErrorCode::EXP_002,
    ErrorCode::EXP_003,
    ErrorCode::EXP_004,
    ErrorCode::PLT_030,
    ErrorCode::PLT_031,
    ErrorCode::PLT_032,
    ErrorCode::PLT_033,
    ErrorCode::PLT_034,
    ErrorCode::PLT_035,
    ErrorCode::PLT_036,
    ErrorCode::PLT_037,
    ErrorCode::PLT_038,
    ErrorCode::RCP_030,
    ErrorCode::RCP_031,
    ErrorCode::RCP_032,
    ErrorCode::RCP_033,
    ErrorCode::RCP_034,
    ErrorCode::RCP_035,
    ErrorCode::RCP_036,
    ErrorCode::WEB_001,
    ErrorCode::WEB_002,
    ErrorCode::WEB_004,
    ErrorCode::WEB_005,
    ErrorCode::WEB_009,
    ErrorCode::WEB_011,
];

#[test]
fn added_codes_are_in_registry() {
    for code in ADDED_CODES {
        assert!(REGISTRY.contains(&code), "{code}");
    }
}

/// The five codes that `WebError` of `recipe-web` owns (`reliability.md` section 1.1).
#[test]
fn web_error_codes_are_in_registry() {
    let owned = [
        (ErrorCode::WEB_003, "E-WEB-003"),
        (ErrorCode::WEB_006, "E-WEB-006"),
        (ErrorCode::WEB_007, "E-WEB-007"),
        (ErrorCode::WEB_008, "E-WEB-008"),
        (ErrorCode::WEB_010, "E-WEB-010"),
    ];
    for (code, text) in owned {
        assert_eq!(code.as_str(), text);
        assert_eq!(ErrorCode::find(text), Some(code));
    }
}

/// `E-WEB-012` is the code of `WebError::MissingBasicCredentials` (`reliability.md` section 1.2).
#[test]
fn web_012_is_in_registry() {
    assert!(
        ErrorCode::find("E-WEB-012").is_some(),
        "E-WEB-012 is missing from the registry"
    );
}

#[test]
fn find_returns_the_registry_entry_of_a_text() {
    assert_eq!(ErrorCode::find("E-RCP-031"), Some(ErrorCode::RCP_031));
}

#[test]
fn find_returns_none_for_an_unknown_text() {
    assert_eq!(ErrorCode::find("E-XYZ-001"), None);
}

#[test]
fn find_returns_every_registry_entry_for_its_text() {
    for code in REGISTRY {
        assert_eq!(ErrorCode::find(code.as_str()), Some(*code));
    }
}

/// The codes of the change `plc-connection-config` (`reliability.md` section 1.2).
#[test]
fn plc_connection_codes_are_in_registry() {
    let added = [
        ("E-PLT-022", ErrorCode::PLT_022),
        ("E-PLT-023", ErrorCode::PLT_023),
        ("E-PLT-024", ErrorCode::PLT_024),
        ("E-PLT-025", ErrorCode::PLT_025),
        ("E-PLT-026", ErrorCode::PLT_026),
        ("E-PLT-027", ErrorCode::PLT_027),
        ("E-PLT-028", ErrorCode::PLT_028),
        ("E-PLT-029", ErrorCode::PLT_029),
        ("E-WEB-013", ErrorCode::WEB_013),
        ("E-WEB-014", ErrorCode::WEB_014),
    ];
    for (text, code) in added {
        assert_eq!(code.as_str(), text);
        assert_eq!(ErrorCode::find(text), Some(code), "{text}");
    }
}

/// The codes of the change `machine-data-block-number` (`reliability.md` section 1.2).
#[test]
fn machine_data_block_codes_are_in_registry() {
    let added = [
        ("E-PLT-050", ErrorCode::PLT_050),
        ("E-PLT-051", ErrorCode::PLT_051),
    ];
    for (text, code) in added {
        assert_eq!(code.as_str(), text);
        assert_eq!(ErrorCode::find(text), Some(code), "{text}");
    }
}

/// The codes of the change `plc-comm-driver` with the HTTP column of their rows (design D13).
#[test]
fn plc_comm_driver_codes_are_in_registry_with_their_status() {
    for (code, text, http) in [
        (ErrorCode::PLT_055, "E-PLT-055", "422"),
        (ErrorCode::PLT_056, "E-PLT-056", "409"),
        (ErrorCode::PLT_057, "E-PLT-057", "409"),
        (ErrorCode::PLT_058, "E-PLT-058", "422"),
        (ErrorCode::RCP_059, "E-RCP-059", "409"),
    ] {
        assert_eq!(code.as_str(), text);
        assert_eq!(ErrorCode::find(text), Some(code), "{text}");
        assert!(REGISTRY.contains(&code), "{text}");
        let rows = rows_of_code(text);
        assert_eq!(rows.len(), 1, "{text}");
        assert_eq!(rows.first().and_then(|cells| cells.get(3)), Some(&http));
    }
}

/// The code of the change `machine-form-reuse-guard` with the HTTP column of its row (design D5).
#[test]
fn machine_form_guard_code_is_in_registry_with_its_status() {
    let text = "E-PLT-059";
    assert_eq!(ErrorCode::PLT_059.as_str(), text);
    assert_eq!(ErrorCode::find(text), Some(ErrorCode::PLT_059));
    assert!(REGISTRY.contains(&ErrorCode::PLT_059));
    let rows = rows_of_code(text);
    assert_eq!(rows.len(), 1, "{text}");
    assert_eq!(rows.first().and_then(|cells| cells.get(3)), Some(&"409"));
}

/// The row of `E-PLT-019` names a variant without a field and keeps its status (design D8).
#[test]
fn machine_not_found_row_has_no_field_and_status_404() {
    let rows = rows_of_code("E-PLT-019");
    assert_eq!(rows.len(), 1);
    let row = rows.first().unwrap();
    assert_eq!(row.get(2), Some(&"`PlantError::MachineNotFound`"));
    assert_eq!(row.get(3), Some(&"404"));
    assert_eq!(
        row.get(4),
        Some(&"The selected machine does not exist. Reload the page and select a machine again.")
    );
    assert_eq!(ErrorCode::PLT_019.as_str(), "E-PLT-019");
}

/// The code of the change `ui-form-fixes` (`reliability.md` section 1.2).
#[test]
fn revision_unchanged_code_is_in_registry() {
    assert_eq!(ErrorCode::PLT_052.as_str(), "E-PLT-052");
    assert_eq!(ErrorCode::find("E-PLT-052"), Some(ErrorCode::PLT_052));
}

/// The code of the change `ui-request-state` (`reliability.md` section 1.2).
#[test]
fn lost_answer_code_is_in_registry() {
    assert_eq!(ErrorCode::WEB_015.as_str(), "E-WEB-015");
    assert_eq!(ErrorCode::find("E-WEB-015"), Some(ErrorCode::WEB_015));
    assert!(REGISTRY.contains(&ErrorCode::WEB_015));
}

/// The codes of `CheckResultFault` (`reliability.md` section 1.2).
#[test]
fn check_result_fault_codes_are_in_registry() {
    for (code, text) in [
        (ErrorCode::WEB_016, "E-WEB-016"),
        (ErrorCode::WEB_017, "E-WEB-017"),
    ] {
        assert_eq!(code.as_str(), text);
        assert_eq!(ErrorCode::find(text), Some(code));
        assert!(REGISTRY.contains(&code));
    }
}

/// The registry text of `reliability.md` (`include_str!` reads the file at build time).
const RELIABILITY: &str = include_str!("../../../../docs/architecture/reliability.md");

/// The seventeen codes of `LinkError` with the HTTP column of their rows (ADR-0227).
/// `E-LNK-011` stays free. `E-LNK-012` and `E-LNK-016` are entry results and have no HTTP answer.
const LINK_REQUEST_CODES: [(ErrorCode, &str, &str); 17] = [
    (ErrorCode::LNK_001, "E-LNK-001", "409"),
    (ErrorCode::LNK_002, "E-LNK-002", "409"),
    (ErrorCode::LNK_003, "E-LNK-003", "409"),
    (ErrorCode::LNK_004, "E-LNK-004", "404"),
    (ErrorCode::LNK_005, "E-LNK-005", "409"),
    (ErrorCode::LNK_006, "E-LNK-006", "409"),
    (ErrorCode::LNK_007, "E-LNK-007", "409"),
    (ErrorCode::LNK_008, "E-LNK-008", "409"),
    (ErrorCode::LNK_009, "E-LNK-009", "422"),
    (ErrorCode::LNK_010, "E-LNK-010", "422"),
    (ErrorCode::LNK_012, "E-LNK-012", "-"),
    (ErrorCode::LNK_013, "E-LNK-013", "409"),
    (ErrorCode::LNK_014, "E-LNK-014", "409"),
    (ErrorCode::LNK_015, "E-LNK-015", "409"),
    (ErrorCode::LNK_016, "E-LNK-016", "-"),
    (ErrorCode::LNK_017, "E-LNK-017", "409"),
    (ErrorCode::LNK_018, "E-LNK-018", "409"),
];

/// Return the cells of the rows of section 1.2 that start with `code`.
fn rows_of_code(code: &str) -> Vec<Vec<&'static str>> {
    let start = format!("| `{code}` |");
    RELIABILITY
        .lines()
        .filter(|line| line.starts_with(&start))
        .map(|line| line.split('|').map(str::trim).collect())
        .collect()
}

#[test]
fn link_codes_have_the_text_form_and_are_in_registry() {
    for (code, text, _http) in LINK_REQUEST_CODES {
        assert_eq!(code.as_str(), text);
        assert_eq!(ErrorCode::find(text), Some(code), "{text}");
    }
}

#[test]
fn link_codes_have_exactly_one_row_with_their_status() {
    for (_code, text, http) in LINK_REQUEST_CODES {
        let rows = rows_of_code(text);
        assert_eq!(rows.len(), 1, "{text}");
        assert_eq!(rows.first().and_then(|cells| cells.get(3)), Some(&http));
    }
}

#[test]
fn link_range_check_accepts_the_request_and_trigger_ranges() {
    for code in ["E-LNK-001", "E-LNK-029", "E-LNK-030", "E-LNK-049"] {
        assert!(in_registry_range(code), "{code}");
    }
    assert!(!in_registry_range("E-LNK-050"));
}

#[test]
fn link_code_e_lnk_011_has_no_row_and_no_registry_entry() {
    assert!(rows_of_code("E-LNK-011").is_empty());
    assert_eq!(ErrorCode::find("E-LNK-011"), None);
}

/// The eight trigger codes of the load request with the HTTP column of their rows (ADR-0227).
/// A trigger code owns no `LinkError` variant. A shape rule gives `422` and a state rule gives `409`.
const LINK_TRIGGER_CODES: [(ErrorCode, &str, &str); 8] = [
    (ErrorCode::LNK_030, "E-LNK-030", "409"),
    (ErrorCode::LNK_031, "E-LNK-031", "422"),
    (ErrorCode::LNK_032, "E-LNK-032", "422"),
    (ErrorCode::LNK_033, "E-LNK-033", "409"),
    (ErrorCode::LNK_034, "E-LNK-034", "422"),
    (ErrorCode::LNK_035, "E-LNK-035", "422"),
    (ErrorCode::LNK_036, "E-LNK-036", "409"),
    (ErrorCode::LNK_037, "E-LNK-037", "409"),
];

#[test]
fn link_trigger_codes_have_the_text_form_and_are_in_registry() {
    for (code, text, _http) in LINK_TRIGGER_CODES {
        assert_eq!(code.as_str(), text);
        assert_eq!(ErrorCode::find(text), Some(code), "{text}");
    }
}

#[test]
fn link_trigger_codes_have_exactly_one_row_with_their_status() {
    for (_code, text, http) in LINK_TRIGGER_CODES {
        let rows = rows_of_code(text);
        assert_eq!(rows.len(), 1, "{text}");
        assert_eq!(rows.first().and_then(|cells| cells.get(3)), Some(&http));
    }
}

#[test]
fn link_trigger_codes_name_a_storage_constraint_and_a_trigger_function() {
    for (_code, text, _http) in LINK_TRIGGER_CODES {
        let rows = rows_of_code(text);
        let source = rows.first().and_then(|cells| cells.get(2)).copied();
        let source = source.unwrap_or_default();
        assert!(source.starts_with("`StorageError::Constraint`"), "{text}");
        assert!(source.contains("trigger function `load_request_"), "{text}");
    }
}

#[test]
fn link_codes_have_no_registry_entry_between_the_request_and_trigger_codes() {
    let link_entries = REGISTRY
        .iter()
        .filter(|code| code.as_str().starts_with("E-LNK-"))
        .count();
    assert_eq!(
        link_entries,
        LINK_REQUEST_CODES.len() + LINK_TRIGGER_CODES.len()
    );
    assert_eq!(ErrorCode::find("E-LNK-038"), None);
}
