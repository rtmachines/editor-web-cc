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
