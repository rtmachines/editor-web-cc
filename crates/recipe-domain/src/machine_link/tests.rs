use super::*;
use proptest::prelude::*;
use uuid::Uuid;

/// `i64::MAX` plus 1.
const FIRST_TOO_LARGE: i128 = 9_223_372_036_854_775_808;

const STATES: [(&str, MachineState); 4] = [
    ("ready_for_changeover", MachineState::ReadyForChangeover),
    ("running", MachineState::Running),
    ("stopped", MachineState::Stopped),
    ("fault", MachineState::Fault),
];

#[test]
fn every_listed_state_parses_and_prints_its_text() {
    for (text, state) in STATES {
        assert_eq!(MachineState::parse(text), Ok(state));
        assert_eq!(state.as_str(), text);
        assert_eq!(state.to_string(), text);
    }
}

#[test]
fn no_link_is_not_a_stored_state() {
    assert_eq!(
        MachineState::parse("no_link"),
        Err(LinkParseReason::UnknownMachineState)
    );
}

#[test]
fn state_text_is_case_and_space_sensitive() {
    for text in [
        "",
        "Running",
        "FAULT",
        " running",
        "running ",
        "ready-for-changeover",
    ] {
        assert_eq!(
            MachineState::parse(text),
            Err(LinkParseReason::UnknownMachineState),
            "{text:?}"
        );
    }
}

proptest! {
    #[test]
    fn every_text_outside_the_four_states_fails(text in ".*") {
        prop_assume!(STATES.iter().all(|(known, _)| *known != text));
        prop_assert_eq!(MachineState::parse(&text), Err(LinkParseReason::UnknownMachineState));
    }

    #[test]
    fn state_text_round_trips(index in 0_usize..STATES.len()) {
        let state = STATES.get(index).map(|(_, state)| *state);
        let parsed = state.map(|state| MachineState::parse(state.as_str()));
        prop_assert_eq!(parsed, state.map(Ok));
    }

    #[test]
    fn uuid_text_parses_and_round_trips(bytes in any::<u128>()) {
        let uuid = Uuid::from_u128(bytes);
        let parsed = AdapterRunId::parse(&uuid.to_string());
        prop_assert_eq!(parsed.map(|id| *id.as_uuid()), Ok(uuid));
    }

    #[test]
    fn text_that_is_no_uuid_fails_as_run_id(text in "[g-z]{1,40}") {
        prop_assert_eq!(AdapterRunId::parse(&text), Err(LinkParseReason::NotUuid));
    }

    #[test]
    fn seq_in_range_parses(value in 0_i64..=i64::MAX) {
        let parsed = ReportSeq::parse(i128::from(value));
        prop_assert_eq!(parsed.map(ReportSeq::as_i64), Ok(value));
    }

    #[test]
    fn negative_seq_fails(value in i128::MIN..0_i128) {
        prop_assert_eq!(ReportSeq::parse(value), Err(LinkParseReason::SeqNegative));
    }

    #[test]
    fn seq_above_i64_max_fails(value in (FIRST_TOO_LARGE)..=i128::MAX) {
        prop_assert_eq!(ReportSeq::parse(value), Err(LinkParseReason::SeqTooLarge));
    }
}

#[test]
fn seq_bounds_are_zero_and_i64_max() {
    assert_eq!(ReportSeq::parse(0).map(ReportSeq::as_i64), Ok(0));
    assert_eq!(
        ReportSeq::parse(i128::from(i64::MAX)).map(ReportSeq::as_i64),
        Ok(i64::MAX)
    );
    assert_eq!(ReportSeq::parse(-1), Err(LinkParseReason::SeqNegative));
    assert_eq!(
        ReportSeq::parse(FIRST_TOO_LARGE),
        Err(LinkParseReason::SeqTooLarge)
    );
}

#[test]
fn run_id_refuses_text_that_is_no_uuid() {
    for text in ["", "not-a-uuid", "6f1c"] {
        assert_eq!(AdapterRunId::parse(text), Err(LinkParseReason::NotUuid));
    }
}

#[test]
fn each_parse_reason_names_its_own_value() {
    let machine = LinkParseReason::UnknownMachineState.to_string();
    let request = LinkParseReason::UnknownLoadRequestState.to_string();
    assert!(machine.contains("ready_for_changeover"), "{machine}");
    assert!(
        request.contains("pending") && request.contains("released"),
        "{request}"
    );
    assert!(!request.contains("ready_for_changeover"), "{request}");
}

/// The eight reasons that the adapter can send (`api.md` section 10.7).
const ADAPTER_REASONS: [(&str, LoadFailureReason); 8] = [
    ("machine_not_ready", LoadFailureReason::MachineNotReady),
    ("interlock_refused", LoadFailureReason::InterlockRefused),
    ("plc_unreachable", LoadFailureReason::PlcUnreachable),
    ("write_failed", LoadFailureReason::WriteFailed),
    ("verify_failed", LoadFailureReason::VerifyFailed),
    ("document_changed", LoadFailureReason::DocumentChanged),
    ("adapter_restarted", LoadFailureReason::AdapterRestarted),
    ("other", LoadFailureReason::Other),
];

const EXTENTS: [(&str, WrittenExtent); 4] = [
    ("none", WrittenExtent::None),
    ("partial", WrittenExtent::Partial),
    ("all", WrittenExtent::All),
    ("unknown", WrittenExtent::Unknown),
];

#[test]
fn written_extent_accepts_its_four_texts() {
    for (text, extent) in EXTENTS {
        assert_eq!(WrittenExtent::parse(text), Ok(extent));
        assert_eq!(extent.as_str(), text);
        assert_eq!(extent.to_string(), text);
    }
}

#[test]
fn written_extent_refuses_every_other_text() {
    for text in ["", "None", "ALL", " all", "all ", "some", "partially"] {
        assert_eq!(
            WrittenExtent::parse(text),
            Err(LinkParseReason::UnknownWrittenExtent),
            "{text:?}"
        );
    }
}

#[test]
fn vendor_code_accepts_the_full_u32_range() {
    assert_eq!(VendorCode::parse(0).map(VendorCode::as_u32), Ok(0));
    assert_eq!(
        VendorCode::parse(4_294_967_295).map(VendorCode::as_u32),
        Ok(u32::MAX)
    );
}

#[test]
fn vendor_code_refuses_4294967296_and_minus_one() {
    assert_eq!(
        VendorCode::parse(4_294_967_296),
        Err(LinkParseReason::VendorCodeTooLarge)
    );
    assert_eq!(
        VendorCode::parse(-1),
        Err(LinkParseReason::VendorCodeNegative)
    );
}

#[test]
fn vendor_code_fits_the_bigint_column() {
    let code = VendorCode::parse(4_294_967_295);
    assert_eq!(code.map(VendorCode::as_i64), Ok(4_294_967_295_i64));
}

#[test]
fn adapter_reason_accepts_the_eight_texts() {
    for (text, reason) in ADAPTER_REASONS {
        assert_eq!(LoadFailureReason::parse(text), Ok(reason));
        assert_eq!(reason.as_str(), text);
        assert_eq!(reason.to_string(), text);
    }
}

#[test]
fn adapter_reason_refuses_hash_mismatch() {
    assert_eq!(
        LoadFailureReason::parse("hash_mismatch"),
        Err(LinkParseReason::UnknownFailureReason)
    );
}

#[test]
fn stored_reason_accepts_the_nine_texts() {
    for (text, reason) in ADAPTER_REASONS {
        assert_eq!(LoadFailureReason::from_stored(text), Ok(reason));
    }
    let stored = LoadFailureReason::from_stored("hash_mismatch");
    assert_eq!(stored, Ok(LoadFailureReason::HashMismatch));
    assert_eq!(LoadFailureReason::HashMismatch.as_str(), "hash_mismatch");
    assert_eq!(
        LoadFailureReason::from_stored("Other"),
        Err(LinkParseReason::UnknownFailureReason)
    );
}

#[test]
fn only_the_editor_reason_is_not_from_the_adapter() {
    assert!(!LoadFailureReason::HashMismatch.is_from_adapter());
    for (_, reason) in ADAPTER_REASONS {
        assert!(reason.is_from_adapter());
    }
}

#[test]
fn result_sha256_uses_the_export_hash_grammar() {
    use crate::export::Sha256;
    let valid = "a".repeat(64);
    assert!(Sha256::parse(&valid).is_ok());
    assert!(Sha256::parse(&"a".repeat(63)).is_err());
    assert!(Sha256::parse(&format!("{}G", "a".repeat(63))).is_err());
}

proptest! {
    #[test]
    fn reason_outside_the_eight_fails_for_the_adapter(text in ".*") {
        prop_assume!(ADAPTER_REASONS.iter().all(|(known, _)| *known != text));
        prop_assert_eq!(
            LoadFailureReason::parse(&text),
            Err(LinkParseReason::UnknownFailureReason)
        );
    }

    #[test]
    fn extent_outside_the_four_fails(text in ".*") {
        prop_assume!(EXTENTS.iter().all(|(known, _)| *known != text));
        prop_assert_eq!(
            WrittenExtent::parse(&text),
            Err(LinkParseReason::UnknownWrittenExtent)
        );
    }

    #[test]
    fn vendor_code_in_range_round_trips(value in 0_u32..=u32::MAX) {
        let parsed = VendorCode::parse(i128::from(value));
        prop_assert_eq!(parsed.map(VendorCode::as_u32), Ok(value));
    }

    #[test]
    fn vendor_code_above_u32_fails(value in 4_294_967_296_i128..=i128::from(i64::MAX)) {
        prop_assert_eq!(VendorCode::parse(value), Err(LinkParseReason::VendorCodeTooLarge));
    }
}

#[test]
fn new_parse_reasons_name_their_own_value() {
    let reason = LinkParseReason::UnknownFailureReason.to_string();
    let extent = LinkParseReason::UnknownWrittenExtent.to_string();
    let too_large = LinkParseReason::VendorCodeTooLarge.to_string();
    assert!(
        reason.contains("machine_not_ready") && reason.contains("other"),
        "{reason}"
    );
    assert!(!reason.contains("hash_mismatch"), "{reason}");
    assert!(
        extent.contains("partial") && extent.contains("unknown"),
        "{extent}"
    );
    assert!(too_large.contains("4294967295"), "{too_large}");
    assert!(
        LinkParseReason::VendorCodeNegative
            .to_string()
            .contains("not negative")
    );
}
