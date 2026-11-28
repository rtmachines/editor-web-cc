//! The `seq` rule, the run rule, `received_at`, and the order of the entries.

use recipe_domain::machine_link::MachineState;

use super::{
    EntryRefusal, STALE_AFTER, account, at, claiming, entry, is_applied, mid, refusal, report, run,
    send, send_one, world,
};
use crate::memory::{JournalEntry, Lock, LockMode};

#[tokio::test]
async fn machine_link_memory_store_inserts_the_row_of_a_first_report() {
    let fixture = world();
    let mut first = entry("M1");
    first.state = MachineState::Fault;

    let result = send_one(&fixture, &report(7, 1, 0, vec![first])).await;

    assert!(is_applied(&result));
    let state = fixture.store.state();
    let row = state.link_states.get(&mid(1)).unwrap();
    assert_eq!(row.state, MachineState::Fault);
    assert_eq!(row.run_id, run(1));
    assert_eq!(row.seq.as_i64(), 0);
    assert_eq!(row.reported_by, account(7));
    assert_eq!(row.received_at, at(0));
    assert_eq!(row.loaded, None);
    assert!(!state.link_states.contains_key(&mid(2)));
}

#[tokio::test]
async fn machine_link_memory_store_applies_only_a_higher_seq_of_the_same_run_and_account() {
    let fixture = world();
    send(&fixture, &report(7, 1, 5, vec![entry("M1")])).await;

    for seq in [5, 4, 0] {
        let result = send_one(&fixture, &report(7, 1, seq, vec![entry("M1")])).await;
        assert_eq!(
            refusal(&result),
            (EntryRefusal::StaleSeq, None),
            "seq {seq}"
        );
    }
    let state = fixture.store.state();
    assert_eq!(state.link_states.get(&mid(1)).unwrap().seq.as_i64(), 5);

    let result = send_one(&fixture, &report(7, 1, 6, vec![entry("M1")])).await;
    assert!(is_applied(&result));
    let state = fixture.store.state();
    assert_eq!(state.link_states.get(&mid(1)).unwrap().seq.as_i64(), 6);
}

#[tokio::test]
async fn machine_link_memory_store_refuses_a_lower_seq_also_when_the_row_is_stale() {
    let fixture = world();
    send(&fixture, &report(7, 1, 5, vec![entry("M1")])).await;
    fixture.clock.advance(time::Duration::seconds(3_600));

    let result = send_one(&fixture, &report(7, 1, 5, vec![entry("M1")])).await;
    assert_eq!(refusal(&result).0, EntryRefusal::StaleSeq);

    let result = send_one(&fixture, &report(7, 1, 6, vec![entry("M1")])).await;
    assert!(is_applied(&result));
}

#[tokio::test]
async fn machine_link_memory_store_refuses_another_run_or_account_while_the_row_is_fresh() {
    let fixture = world();
    send(&fixture, &report(7, 1, 5, vec![entry("M1")])).await;

    let other_run = send_one(&fixture, &report(7, 2, 9, vec![entry("M1")])).await;
    assert_eq!(refusal(&other_run).0, EntryRefusal::OtherRun);
    let other_account = send_one(&fixture, &report(8, 1, 9, vec![entry("M1")])).await;
    assert_eq!(refusal(&other_account).0, EntryRefusal::OtherRun);

    let state = fixture.store.state();
    let row = state.link_states.get(&mid(1)).unwrap();
    assert_eq!(
        (row.run_id, row.reported_by, row.seq.as_i64()),
        (run(1), account(7), 5)
    );
}

#[tokio::test]
async fn machine_link_memory_store_applies_another_run_exactly_at_the_stale_limit() {
    let fixture = world();
    send(&fixture, &report(7, 1, 5, vec![entry("M1")])).await;
    let limit = i64::try_from(STALE_AFTER.as_secs()).unwrap();

    fixture.clock.set(at(limit - 1));
    let early = send_one(&fixture, &report(8, 2, 0, vec![entry("M1")])).await;
    assert_eq!(refusal(&early).0, EntryRefusal::OtherRun);

    fixture.clock.set(at(limit));
    let on_time = send_one(&fixture, &report(8, 2, 0, vec![entry("M1")])).await;
    assert!(is_applied(&on_time));
    let state = fixture.store.state();
    let row = state.link_states.get(&mid(1)).unwrap();
    assert_eq!(
        (row.run_id, row.reported_by, row.seq.as_i64()),
        (run(2), account(8), 0)
    );
    assert_eq!(row.received_at, at(limit));
}

#[tokio::test]
async fn machine_link_memory_store_never_moves_received_at_back() {
    let fixture = world();
    fixture.clock.set(at(500));
    send(&fixture, &report(7, 1, 0, vec![entry("M1")])).await;
    fixture.clock.set(at(200));

    let result = send_one(&fixture, &report(7, 1, 1, vec![entry("M1")])).await;

    assert!(is_applied(&result));
    let state = fixture.store.state();
    let row = state.link_states.get(&mid(1)).unwrap();
    assert_eq!(row.seq.as_i64(), 1);
    assert_eq!(row.received_at, at(500));
}

#[tokio::test]
async fn machine_link_memory_store_moves_received_at_forward() {
    let fixture = world();
    send(&fixture, &report(7, 1, 0, vec![entry("M1")])).await;
    fixture.clock.set(at(30));

    send(&fixture, &report(7, 1, 1, vec![entry("M1")])).await;

    let state = fixture.store.state();
    assert_eq!(state.link_states.get(&mid(1)).unwrap().received_at, at(30));
}

#[tokio::test]
async fn machine_link_memory_store_answers_in_entry_order_and_locks_in_machine_order() {
    let fixture = world();
    let entries = vec![entry("M2"), entry("M9"), entry("M1")];

    let outcomes = send(&fixture, &report(7, 1, 0, entries)).await;

    let codes: Vec<String> = outcomes.iter().map(|o| o.machine.to_string()).collect();
    assert_eq!(codes, ["M2", "M9", "M1"]);
    assert!(is_applied(&outcomes[0].result));
    assert_eq!(
        refusal(&outcomes[1].result),
        (EntryRefusal::UnknownMachine, None)
    );
    assert!(is_applied(&outcomes[2].result));
    let locks: Vec<Lock> = fixture
        .store
        .journal()
        .into_iter()
        .filter_map(|line| match line {
            JournalEntry::Lock(lock) => Some(lock),
            JournalEntry::Begin(_) => None,
        })
        .collect();
    let expected: Vec<Lock> = [mid(1), mid(2)]
        .iter()
        .map(|id| Lock {
            table: "machine",
            mode: LockMode::ForShare,
            key: id.to_string(),
        })
        .collect();
    assert_eq!(locks, expected);
}

#[tokio::test]
async fn machine_link_memory_store_refuses_an_archived_machine_and_applies_the_other_entries() {
    let fixture = world();
    fixture.store.update_state(|state, now| {
        if let Some(row) = state.machines.get_mut(&mid(2)) {
            row.archived_at = Some(now);
        }
    });

    let outcomes = send(
        &fixture,
        &report(7, 1, 0, vec![entry("M1"), claiming("M2", 40)]),
    )
    .await;

    assert!(is_applied(&outcomes[0].result));
    assert_eq!(
        refusal(&outcomes[1].result),
        (EntryRefusal::ArchivedMachine, None)
    );
    let state = fixture.store.state();
    assert!(state.link_states.contains_key(&mid(1)));
    assert!(!state.link_states.contains_key(&mid(2)));
}
