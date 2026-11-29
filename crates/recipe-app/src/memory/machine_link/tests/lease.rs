//! The lease of a claim and the `claim_lost` rule.

use recipe_domain::machine_link::LoadRequestState;

use super::requests::text_of;
use super::{
    EntryRefusal, RESULT_TIMEOUT, applied, at, claimed, claiming, deadline_of, entry, load_id,
    pending, refusal, report, send, send_one, world,
};
use crate::memory::fixtures::Fixture;
use crate::ports::{Isolation, LoadRequestRepository as _, LoadRequestRow};

/// The deadline that a lease at the start of the test writes.
fn leased() -> recipe_domain::timestamp::Timestamp {
    at(i64::try_from(RESULT_TIMEOUT.as_secs()).unwrap())
}

#[tokio::test]
async fn machine_link_memory_store_extends_the_lease_of_a_named_claim() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(40, 1, 7, at(10)));

    let result = send_one(&fixture, &report(7, 1, 0, vec![claiming("M1", 40)])).await;

    let (_, claimed_request, claim_lost) = applied(result);
    assert_eq!(claim_lost, None);
    assert_eq!(claimed_request.unwrap().result_deadline, Some(leased()));
    assert_eq!(deadline_of(&fixture, 40), Some(leased()));
}

#[tokio::test]
async fn machine_link_memory_store_keeps_a_later_deadline_with_greatest() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(40, 1, 7, at(500)));

    let result = send_one(&fixture, &report(7, 1, 0, vec![claiming("M1", 40)])).await;

    let (_, claimed_request, _) = applied(result);
    assert_eq!(claimed_request.unwrap().result_deadline, Some(at(500)));
    assert_eq!(deadline_of(&fixture, 40), Some(at(500)));
}

#[tokio::test]
async fn machine_link_memory_store_leases_also_after_the_old_deadline_passed() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(40, 1, 7, at(-30)));

    let result = send_one(&fixture, &report(7, 1, 0, vec![claiming("M1", 40)])).await;

    let (_, claimed_request, claim_lost) = applied(result);
    assert_eq!(claim_lost, None);
    assert_eq!(claimed_request.unwrap().result_deadline, Some(leased()));
    assert_eq!(deadline_of(&fixture, 40), Some(leased()));
}

#[tokio::test]
async fn machine_link_memory_store_writes_no_lease_without_a_claim() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(40, 1, 7, at(10)));

    let result = send_one(&fixture, &report(7, 1, 0, vec![entry("M1")])).await;

    let (_, claimed_request, claim_lost) = applied(result);
    assert_eq!(claim_lost, None);
    assert_eq!(claimed_request.unwrap().result_deadline, Some(at(10)));
    assert_eq!(deadline_of(&fixture, 40), Some(at(10)));
}

#[tokio::test]
async fn machine_link_memory_store_names_a_claim_that_matches_no_claimed_request_of_the_account() {
    let fixture = world();
    let released = LoadRequestRow {
        state: LoadRequestState::Released,
        released_by: Some(super::account(90)),
        released_at: Some(at(-1)),
        ..claimed(41, 1, 7, at(-30))
    };
    assert!(fixture.store.seed_load_request(&released));
    assert!(fixture.store.seed_load_request(&claimed(42, 1, 8, at(10))));
    assert!(fixture.store.seed_load_request(&claimed(43, 2, 7, at(10))));

    for (seq, (claim, name)) in [
        (40, "unknown id"),
        (41, "released"),
        (42, "other account"),
        (43, "other machine"),
    ]
    .into_iter()
    .enumerate()
    {
        let seq = i128::try_from(seq).unwrap();
        let result = send_one(&fixture, &report(7, 1, seq, vec![claiming("M1", claim)])).await;
        let (_, _, claim_lost) = applied(result);
        assert_eq!(claim_lost, Some(load_id(claim)), "{name}");
    }

    // One machine holds one active request. The other account ends its request before the
    // pending request of the machine exists.
    let ended = LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(at(-1)),
        ..claimed(42, 1, 8, at(10))
    };
    assert!(fixture.store.seed_load_request(&ended));
    assert!(fixture.store.seed_load_request(&pending(44, 1)));
    let result = send_one(&fixture, &report(7, 1, 4, vec![claiming("M1", 44)])).await;
    let (_, _, claim_lost) = applied(result);
    assert_eq!(claim_lost, Some(load_id(44)), "pending");
    assert_eq!(deadline_of(&fixture, 42), Some(at(10)));
    assert_eq!(deadline_of(&fixture, 43), Some(at(10)));
    assert_eq!(deadline_of(&fixture, 41), Some(at(-30)));
}

#[tokio::test]
async fn machine_link_memory_store_reads_claim_lost_of_a_refused_entry_and_writes_no_lease() {
    let fixture = world();
    send(&fixture, &report(7, 1, 5, vec![entry("M1")])).await;
    fixture.store.seed_load_request(&claimed(40, 1, 7, at(10)));

    let stale_seq = send_one(&fixture, &report(7, 1, 5, vec![claiming("M1", 40)])).await;
    assert_eq!(refusal(&stale_seq), (EntryRefusal::StaleSeq, None));
    let other_run = send_one(&fixture, &report(7, 2, 0, vec![claiming("M1", 40)])).await;
    assert_eq!(refusal(&other_run), (EntryRefusal::OtherRun, None));
    assert_eq!(deadline_of(&fixture, 40), Some(at(10)));

    let lost = send_one(&fixture, &report(7, 2, 0, vec![claiming("M1", 99)])).await;
    assert_eq!(refusal(&lost), (EntryRefusal::OtherRun, Some(load_id(99))));
    let other_account = send_one(&fixture, &report(8, 1, 6, vec![claiming("M1", 40)])).await;
    assert_eq!(
        refusal(&other_account),
        (EntryRefusal::OtherRun, Some(load_id(40)))
    );
    assert_eq!(deadline_of(&fixture, 40), Some(at(10)));
}

#[tokio::test]
async fn machine_link_memory_store_gives_no_claim_lost_for_an_unknown_machine() {
    let fixture = world();

    let result = send_one(&fixture, &report(7, 1, 0, vec![claiming("M9", 40)])).await;

    assert_eq!(
        refusal(&result),
        (crate::ports::EntryRefusal::UnknownMachine, None)
    );
}

/// The `updated_at` of the audit image of the stored request `id`, as a lock reads it.
async fn updated_at_of(fixture: &Fixture, id: u128) -> serde_json::Value {
    let mut tx = fixture
        .store
        .begin_memory(Isolation::ReadCommitted)
        .unwrap();
    let locked = tx.lock_request(load_id(id)).await.unwrap().unwrap();
    locked.before.as_value()["updated_at"].clone()
}

#[tokio::test]
async fn machine_link_memory_store_a_lease_moves_updated_at_like_the_update_trigger() {
    // The lease of PostgreSQL is an UPDATE, so `load_request_set_updated_at` writes `now()`.
    // This holds also when `GREATEST` keeps the later deadline.
    for (deadline, name) in [(at(10), "extended"), (at(500), "kept")] {
        let fixture = world();
        fixture
            .store
            .seed_load_request(&claimed(40, 1, 7, deadline));
        assert_eq!(updated_at_of(&fixture, 40).await, text_of(-10), "{name}");
        fixture.clock.advance(time::Duration::seconds(30));

        send_one(&fixture, &report(7, 1, 0, vec![claiming("M1", 40)])).await;

        assert_eq!(updated_at_of(&fixture, 40).await, text_of(30), "{name}");
    }
}

#[tokio::test]
async fn machine_link_memory_store_writes_no_updated_at_without_a_lease() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(40, 1, 7, at(10)));
    fixture.store.seed_load_request(&claimed(41, 2, 8, at(10)));
    send_one(&fixture, &report(7, 1, 5, vec![entry("M1")])).await;
    fixture.clock.advance(time::Duration::seconds(30));

    // No claim, a stale number, another run, and a claim of another account lease nothing.
    send_one(&fixture, &report(7, 1, 6, vec![entry("M1")])).await;
    send_one(&fixture, &report(7, 1, 5, vec![claiming("M1", 40)])).await;
    send_one(&fixture, &report(7, 2, 0, vec![claiming("M1", 40)])).await;
    send_one(&fixture, &report(7, 3, 0, vec![claiming("M2", 41)])).await;

    assert_eq!(updated_at_of(&fixture, 40).await, text_of(-10));
    assert_eq!(updated_at_of(&fixture, 41).await, text_of(-10));
}
