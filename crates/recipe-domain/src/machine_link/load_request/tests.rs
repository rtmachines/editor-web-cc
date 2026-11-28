use super::*;
use proptest::prelude::*;
use uuid::Uuid;

use LoadRequestState::{Cancelled, Claimed, Expired, Failed, Pending, Released, Succeeded};

/// The seven stored states in the order of the rows and columns of `ALLOWED`.
const STATES: [(&str, LoadRequestState); 7] = [
    ("pending", Pending),
    ("claimed", Claimed),
    ("succeeded", Succeeded),
    ("failed", Failed),
    ("cancelled", Cancelled),
    ("expired", Expired),
    ("released", Released),
];

/// Transition table of `domain-model.md` section 3 (I25). Row is the old state, column the new one.
/// The pair `claimed` to `claimed` is the lease.
#[rustfmt::skip]
const ALLOWED: [[bool; 7]; 7] = [
    //            pend   clmd   succ   fail   canc   expd   rlsd
    /* pending   */ [false, true,  false, false, true,  true,  false],
    /* claimed   */ [false, true,  true,  true,  false, false, true ],
    /* succeeded */ [false, false, false, false, false, false, false],
    /* failed    */ [false, false, false, false, false, false, false],
    /* cancelled */ [false, false, false, false, false, false, false],
    /* expired   */ [false, false, false, false, false, false, false],
    /* released  */ [false, false, true,  true,  false, false, false],
];

#[test]
fn load_request_transition_matches_the_table_for_all_49_pairs() {
    let mut checked = 0_usize;
    for ((_, from), row) in STATES.iter().zip(ALLOWED.iter()) {
        for ((_, to), allowed) in STATES.iter().zip(row.iter()) {
            assert_eq!(from.can_move_to(*to), *allowed, "{from} -> {to}");
            checked = checked.checked_add(1).unwrap();
        }
    }
    assert_eq!(checked, 49);
}

#[test]
fn load_request_lease_is_the_pair_claimed_to_claimed() {
    assert!(Claimed.can_move_to(Claimed));
    for (_, state) in STATES {
        if state != Claimed {
            assert!(!state.can_move_to(state), "{state}");
        }
    }
}

#[test]
fn load_request_end_states_move_nowhere() {
    for end in [Succeeded, Failed, Cancelled, Expired] {
        for (_, to) in STATES {
            assert!(!end.can_move_to(to), "{end} -> {to}");
        }
    }
}

#[test]
fn load_request_released_moves_only_to_a_result() {
    let targets: Vec<_> = STATES
        .iter()
        .map(|(_, to)| *to)
        .filter(|to| Released.can_move_to(*to))
        .collect();
    assert_eq!(targets, [Succeeded, Failed]);
}

#[test]
fn load_request_state_parses_and_prints_its_snake_case_text() {
    for (text, state) in STATES {
        assert_eq!(LoadRequestState::parse(text), Ok(state));
        assert_eq!(state.as_str(), text);
        assert_eq!(state.to_string(), text);
    }
}

#[test]
fn load_request_state_refuses_unknown_and_effective_only_texts() {
    for text in ["", "unknown", "Pending", " claimed", "claimed ", "no_link"] {
        assert_eq!(
            LoadRequestState::parse(text),
            Err(LinkParseReason::UnknownLoadRequestState),
            "{text:?}"
        );
    }
}

#[test]
fn load_request_id_parses_a_uuid_and_prints_it() {
    let text = "67e55044-10b1-426f-9247-bb680e5fe0c8";
    let id = LoadRequestId::parse(text).unwrap();
    assert_eq!(id.to_string(), text);
    assert_eq!(id.as_uuid(), &Uuid::parse_str(text).unwrap());
    assert_eq!(LoadRequestId::from(*id.as_uuid()), id);
}

#[test]
fn load_request_id_refuses_a_text_that_is_not_a_uuid() {
    for text in [
        "",
        "abc",
        "67e55044-10b1-426f-9247-bb680e5fe0c",
        "g7e55044-10b1-426f-9247-bb680e5fe0c8",
    ] {
        assert_eq!(
            LoadRequestId::parse(text),
            Err(LinkParseReason::NotUuid),
            "{text:?}"
        );
    }
}

proptest! {
    #[test]
    fn load_request_state_text_outside_the_seven_fails(text in ".*") {
        prop_assume!(STATES.iter().all(|(known, _)| *known != text));
        prop_assert_eq!(LoadRequestState::parse(&text), Err(LinkParseReason::UnknownLoadRequestState));
    }

    #[test]
    fn load_request_id_round_trips(bits in any::<u128>()) {
        let uuid = Uuid::from_u128(bits);
        let id = LoadRequestId::parse(&uuid.to_string());
        prop_assert_eq!(id, Ok(LoadRequestId::from(uuid)));
    }
}
