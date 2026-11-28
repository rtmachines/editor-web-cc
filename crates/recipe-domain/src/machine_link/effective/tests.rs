use super::*;
use proptest::prelude::*;
use time::OffsetDateTime;
use uuid::Uuid;

const STALE_AFTER: Duration = Duration::from_secs(30);

fn at(seconds: i64) -> Timestamp {
    Timestamp::from(OffsetDateTime::from_unix_timestamp(seconds).unwrap())
}

fn plus(a: i64, b: i64) -> i64 {
    a.checked_add(b).unwrap()
}

fn id(n: u128) -> LoadRequestId {
    LoadRequestId::from(Uuid::from_u128(n))
}

fn stored_link(received_at: i64) -> StoredLinkState {
    StoredLinkState {
        state: MachineState::Running,
        received_at: at(received_at),
    }
}

/// A pending request made at `requested_at` with the claim deadline 60 s later.
fn pending(n: u128, requested_at: i64) -> LoadRequestTimes {
    LoadRequestTimes {
        id: id(n),
        state: LoadRequestState::Pending,
        requested_at: at(requested_at),
        claim_deadline: at(plus(requested_at, 60)),
        result_deadline: None,
        reported_at: None,
        ended_at: None,
        released_at: None,
    }
}

/// A claimed request with the result deadline at `result_deadline`.
fn claimed(n: u128, result_deadline: i64) -> LoadRequestTimes {
    LoadRequestTimes {
        state: LoadRequestState::Claimed,
        result_deadline: Some(at(result_deadline)),
        ..pending(n, 0)
    }
}

fn succeeded(n: u128, requested_at: i64, reported_at: i64) -> LoadRequestTimes {
    LoadRequestTimes {
        state: LoadRequestState::Succeeded,
        result_deadline: Some(at(plus(reported_at, 600))),
        reported_at: Some(at(reported_at)),
        ..pending(n, requested_at)
    }
}

// ---- link freshness (D5) ----

#[test]
fn row_exactly_stale_after_old_is_stale_and_gives_no_link() {
    let row = stored_link(1_000);
    let now = at(1_030);
    assert!(is_link_stale(row.received_at, now, STALE_AFTER));
    assert_eq!(
        effective_link_state(Some(row), now, STALE_AFTER),
        EffectiveLinkState::NoLink
    );
}

#[test]
fn row_one_second_younger_than_stale_after_is_fresh() {
    let row = stored_link(1_000);
    let now = at(1_029);
    assert!(!is_link_stale(row.received_at, now, STALE_AFTER));
    assert_eq!(
        effective_link_state(Some(row), now, STALE_AFTER),
        EffectiveLinkState::Reported(MachineState::Running)
    );
}

#[test]
fn row_older_than_stale_after_is_stale() {
    assert!(is_link_stale(at(0), at(31), STALE_AFTER));
}

#[test]
fn machine_without_row_has_no_link() {
    assert_eq!(
        effective_link_state(None, at(0), STALE_AFTER),
        EffectiveLinkState::NoLink
    );
}

#[test]
fn row_received_after_now_is_fresh() {
    assert!(!is_link_stale(at(1_010), at(1_000), STALE_AFTER));
}

#[test]
fn deadline_beyond_the_representable_range_is_never_reached() {
    let last = Timestamp::from(OffsetDateTime::from_unix_timestamp(253_402_300_799).unwrap());
    assert!(!is_link_stale(last, last, Duration::from_secs(u64::MAX)));
    assert!(!is_link_stale(last, last, Duration::from_secs(1)));
}

#[test]
fn effective_link_state_prints_its_text() {
    assert_eq!(EffectiveLinkState::NoLink.as_str(), "no_link");
    assert_eq!(EffectiveLinkState::NoLink.to_string(), "no_link");
    for state in [
        MachineState::ReadyForChangeover,
        MachineState::Running,
        MachineState::Stopped,
        MachineState::Fault,
    ] {
        assert_eq!(EffectiveLinkState::Reported(state).as_str(), state.as_str());
    }
}

// ---- effective states of a load request (D6) ----

#[test]
fn pending_request_expires_at_its_claim_deadline_and_not_one_second_before() {
    let request = pending(1, 0);
    assert_eq!(
        request.effective_state(at(59)),
        EffectiveLoadRequestState::Pending
    );
    assert_eq!(
        request.effective_state(at(60)),
        EffectiveLoadRequestState::Expired
    );
    assert_eq!(
        request.effective_state(at(61)),
        EffectiveLoadRequestState::Expired
    );
}

#[test]
fn claimed_request_is_unknown_at_its_result_deadline_and_not_one_second_before() {
    let request = claimed(1, 600);
    assert_eq!(
        request.effective_state(at(599)),
        EffectiveLoadRequestState::Claimed
    );
    assert_eq!(
        request.effective_state(at(600)),
        EffectiveLoadRequestState::Unknown
    );
    assert_eq!(
        request.effective_state(at(601)),
        EffectiveLoadRequestState::Unknown
    );
}

#[test]
fn claim_deadline_does_not_end_a_claimed_request() {
    let request = LoadRequestTimes {
        claim_deadline: at(60),
        ..claimed(1, 600)
    };
    assert_eq!(
        request.effective_state(at(100)),
        EffectiveLoadRequestState::Claimed
    );
}

#[test]
fn every_other_stored_state_is_its_own_effective_state() {
    let table = [
        (
            LoadRequestState::Succeeded,
            EffectiveLoadRequestState::Succeeded,
        ),
        (LoadRequestState::Failed, EffectiveLoadRequestState::Failed),
        (
            LoadRequestState::Cancelled,
            EffectiveLoadRequestState::Cancelled,
        ),
        (
            LoadRequestState::Expired,
            EffectiveLoadRequestState::Expired,
        ),
        (
            LoadRequestState::Released,
            EffectiveLoadRequestState::Released,
        ),
    ];
    for (stored, effective) in table {
        let request = LoadRequestTimes {
            state: stored,
            result_deadline: Some(at(10)),
            ..pending(1, 0)
        };
        assert_eq!(request.effective_state(at(1_000_000)), effective);
    }
}

#[test]
fn claimed_request_without_result_deadline_stays_claimed() {
    let request = LoadRequestTimes {
        state: LoadRequestState::Claimed,
        ..pending(1, 0)
    };
    assert_eq!(
        request.effective_state(at(1_000_000)),
        EffectiveLoadRequestState::Claimed
    );
}

#[test]
fn active_and_finished_states_follow_the_definitions() {
    use EffectiveLoadRequestState as E;
    for (state, active, finished) in [
        (E::Pending, true, false),
        (E::Claimed, true, false),
        (E::Unknown, true, false),
        (E::Succeeded, false, true),
        (E::Failed, false, true),
        (E::Cancelled, false, true),
        (E::Expired, false, true),
        (E::Released, false, true),
    ] {
        assert_eq!(state.is_active(), active, "{state}");
        assert_eq!(state.is_finished(), finished, "{state}");
    }
}

#[test]
fn effective_states_print_their_texts() {
    use EffectiveLoadRequestState as E;
    for (state, text) in [
        (E::Pending, "pending"),
        (E::Claimed, "claimed"),
        (E::Succeeded, "succeeded"),
        (E::Failed, "failed"),
        (E::Cancelled, "cancelled"),
        (E::Expired, "expired"),
        (E::Released, "released"),
        (E::Unknown, "unknown"),
    ] {
        assert_eq!(state.as_str(), text);
        assert_eq!(state.to_string(), text);
    }
}

// ---- finish time and the last finished request ----

#[test]
fn finish_time_follows_the_stored_state() {
    let mut request = pending(1, 0);
    request.reported_at = Some(at(11));
    request.ended_at = Some(at(22));
    request.released_at = Some(at(33));
    let cases = [
        (LoadRequestState::Succeeded, Some(at(11))),
        (LoadRequestState::Failed, Some(at(11))),
        (LoadRequestState::Cancelled, Some(at(22))),
        (LoadRequestState::Expired, Some(at(22))),
        (LoadRequestState::Released, Some(at(33))),
        (LoadRequestState::Claimed, None),
    ];
    for (state, expected) in cases {
        let row = LoadRequestTimes {
            state,
            result_deadline: Some(at(900)),
            ..request.clone()
        };
        assert_eq!(row.finished_at(at(500)), expected, "{state}");
    }
}

#[test]
fn lazy_expiry_finishes_at_the_claim_deadline() {
    let request = pending(1, 0);
    assert_eq!(request.finished_at(at(59)), None);
    assert_eq!(request.finished_at(at(500)), Some(at(60)));
}

#[test]
fn unfinished_request_has_no_finish_time() {
    assert_eq!(pending(1, 0).finished_at(at(10)), None);
    assert_eq!(claimed(1, 600).finished_at(at(700)), None);
}

#[test]
fn finished_state_without_its_time_column_has_no_finish_time() {
    let request = LoadRequestTimes {
        state: LoadRequestState::Cancelled,
        ..pending(1, 0)
    };
    assert_eq!(request.finished_at(at(500)), None);
}

#[test]
fn lazy_expiry_is_the_last_one_after_two_finished_requests() {
    let early = succeeded(1, 0, 100);
    let later = succeeded(2, 0, 200);
    let lazy = pending(3, 250); // claim deadline 310, expired for now = 400
    let all = [early, later, lazy];
    let last = last_finished_request(all.iter(), at(400));
    assert_eq!(last.map(|r| r.id), Some(id(3)));
}

#[test]
fn lazy_expiry_is_not_finished_before_its_claim_deadline() {
    let early = succeeded(1, 0, 100);
    let lazy = pending(3, 250);
    let all = [early, lazy];
    let last = last_finished_request(all.iter(), at(309));
    assert_eq!(last.map(|r| r.id), Some(id(1)));
}

#[test]
fn tie_in_finish_time_takes_the_later_requested_at() {
    let older = succeeded(9, 10, 100);
    let newer = succeeded(1, 20, 100);
    let all = [older, newer];
    assert_eq!(
        last_finished_request(all.iter(), at(500)).map(|r| r.id),
        Some(id(1))
    );
}

#[test]
fn tie_in_finish_time_and_requested_at_takes_the_higher_id() {
    let low = succeeded(1, 10, 100);
    let high = succeeded(2, 10, 100);
    let all = [high.clone(), low.clone()];
    assert_eq!(
        last_finished_request(all.iter(), at(500)).map(|r| r.id),
        Some(id(2))
    );
    let all = [low, high];
    assert_eq!(
        last_finished_request(all.iter(), at(500)).map(|r| r.id),
        Some(id(2))
    );
}

#[test]
fn active_requests_are_not_last_finished() {
    let all = [pending(1, 450), claimed(2, 900)];
    assert!(last_finished_request(all.iter(), at(460)).is_none());
}

#[test]
fn no_request_gives_no_last_finished_request() {
    let none: [LoadRequestTimes; 0] = [];
    assert!(last_finished_request(none.iter(), at(0)).is_none());
}

proptest! {
    #[test]
    fn last_finished_request_does_not_depend_on_input_order(
        rows in proptest::collection::vec((0u128..6, 0i64..5, 0i64..5), 0..8),
        rotation in 0usize..8,
    ) {
        let requests: Vec<LoadRequestTimes> = rows
            .iter()
            .enumerate()
            .map(|(index, (id_low, requested, reported))| {
                // Distinct ids keep the order total.
                let n = id_low.saturating_mul(100).saturating_add(index as u128);
                succeeded(n, *requested, *reported)
            })
            .collect();
        let now = at(1_000);
        let expected = last_finished_request(requests.iter(), now).map(|r| r.id);
        let mut rotated = requests.clone();
        if !rotated.is_empty() {
            let by = rotation.checked_rem(rotated.len()).unwrap();
            rotated.rotate_left(by);
        }
        rotated.reverse();
        prop_assert_eq!(last_finished_request(rotated.iter(), now).map(|r| r.id), expected);
    }

    #[test]
    fn stale_matches_the_integer_rule(
        received in 0i64..1_000_000, now in 0i64..1_000_000, stale_after in 0u64..100_000,
    ) {
        let stale_after_i = i64::try_from(stale_after).unwrap();
        let expected = now >= plus(received, stale_after_i);
        prop_assert_eq!(
            is_link_stale(at(received), at(now), Duration::from_secs(stale_after)),
            expected
        );
    }
}
