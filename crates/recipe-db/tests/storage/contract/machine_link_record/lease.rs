//! The lease, `claim_lost`, and the open requests of an answer of `MachineLinkStore::record`.

use std::time::Duration;

use recipe_app::ports::{EntryRefusal, LoadRequestRow};
use recipe_domain::machine_link::{LoadRequestState, MachineState};
use time::OffsetDateTime;

use super::super::harness::{Harness, fixture_hash};
use super::super::load_request_request::fixtures::{new_request, request_id, seed_request, world};
use super::super::machine_link_read::release;
use super::{
    claim, claim_lost, claimed, entry, link_row, pending, refusal, report, reread, send_one,
    send_with,
};
use recipe_app::ports::LinkPolicy;

/// The least move of a deadline that a claim of 10 seconds and the default lease of 120 seconds give.
const MIN_MOVE_SECONDS: i64 = 90;
/// The result timeout of a claim that the lease must lengthen, in seconds.
const SHORT_CLAIM_SECONDS: u64 = 10;
/// The result timeout of a claim that the lease must not shorten, in seconds.
const LONG_CLAIM_SECONDS: u64 = 3_600;

/// The result deadline of a claimed row.
fn deadline(row: &LoadRequestRow) -> OffsetDateTime {
    *row.result_deadline
        .expect("a claimed request has a deadline")
        .as_offset_date_time()
}

/// Assert that the lease moved the deadline forward by about the result timeout of the policy.
fn assert_leased(before: OffsetDateTime, after: OffsetDateTime) {
    let floor = before
        .checked_add(time::Duration::seconds(MIN_MOVE_SECONDS))
        .unwrap();
    assert!(after > floor, "the deadline moved from {before} to {after}");
}

async fn a_claim_of_the_entry_moves_the_deadline_forward(h: &dyn Harness) {
    let world = world(h, 1).await;
    let seeded = claim(h, &world, 1, Duration::from_secs(SHORT_CLAIM_SECONDS)).await;

    let result = send_one(h, (1, 1), entry(1, MachineState::Running, Some(seeded.id))).await;

    let after = reread(h, seeded.id).await;
    assert_leased(deadline(&seeded), deadline(&after));
    assert_eq!(claim_lost(&result), None);
    let held = claimed(&result).expect("the entry reads its claimed request");
    assert_eq!(held.id, seeded.id);
    assert_eq!(
        held.result_deadline.map(|time| *time.as_offset_date_time()),
        Some(deadline(&after))
    );
}

contract_case!(
    a_claim_of_the_entry_moves_the_deadline_forward,
    machine_link_record_claim_moves_the_deadline_memory,
    machine_link_record_claim_moves_the_deadline_postgres
);

async fn a_claim_after_the_old_deadline_applies(h: &dyn Harness) {
    let world = world(h, 1).await;
    let seeded = claim(h, &world, 1, Duration::ZERO).await;

    let result = send_one(h, (1, 1), entry(1, MachineState::Running, Some(seeded.id))).await;

    assert_leased(deadline(&seeded), deadline(&reread(h, seeded.id).await));
    assert_eq!(claim_lost(&result), None);
}

contract_case!(
    a_claim_after_the_old_deadline_applies,
    machine_link_record_claim_after_the_old_deadline_memory,
    machine_link_record_claim_after_the_old_deadline_postgres
);

async fn a_later_deadline_stays(h: &dyn Harness) {
    let world = world(h, 1).await;
    let seeded = claim(h, &world, 1, Duration::from_secs(LONG_CLAIM_SECONDS)).await;

    let result = send_one(h, (1, 1), entry(1, MachineState::Running, Some(seeded.id))).await;

    assert_eq!(
        reread(h, seeded.id).await.result_deadline,
        seeded.result_deadline
    );
    assert_eq!(claim_lost(&result), None);
    assert!(claimed(&result).is_some());
}

contract_case!(
    a_later_deadline_stays,
    machine_link_record_a_later_deadline_stays_memory,
    machine_link_record_a_later_deadline_stays_postgres
);

async fn a_released_request_gives_claim_lost_and_no_lease(h: &dyn Harness) {
    let world = world(h, 1).await;
    let seeded = claim(h, &world, 1, Duration::from_secs(SHORT_CLAIM_SECONDS)).await;
    let released = release(h, &world, seeded.id).await;

    let result = send_one(h, (1, 1), entry(1, MachineState::Running, Some(seeded.id))).await;

    assert!(refusal(&result).is_none(), "the report itself applies");
    assert_eq!(claim_lost(&result), Some(seeded.id));
    assert!(claimed(&result).is_none());
    assert_eq!(reread(h, seeded.id).await, released);
    assert_eq!(released.state, LoadRequestState::Released);
}

contract_case!(
    a_released_request_gives_claim_lost_and_no_lease,
    machine_link_record_released_request_gives_claim_lost_memory,
    machine_link_record_released_request_gives_claim_lost_postgres
);

async fn a_missing_id_gives_claim_lost(h: &dyn Harness) {
    world(h, 1).await;
    let missing = request_id(77);

    let result = send_one(h, (1, 1), entry(1, MachineState::Running, Some(missing))).await;

    assert!(refusal(&result).is_none(), "the report itself applies");
    assert_eq!(claim_lost(&result), Some(missing));
}

contract_case!(
    a_missing_id_gives_claim_lost,
    machine_link_record_missing_id_gives_claim_lost_memory,
    machine_link_record_missing_id_gives_claim_lost_postgres
);

async fn a_request_of_another_machine_gives_claim_lost_and_no_lease(h: &dyn Harness) {
    world(h, 1).await;
    let second = world(h, 2).await;
    let seeded = claim(h, &second, 2, Duration::from_secs(SHORT_CLAIM_SECONDS)).await;

    let result = send_one(h, (1, 1), entry(1, MachineState::Running, Some(seeded.id))).await;

    assert!(refusal(&result).is_none(), "the report itself applies");
    assert_eq!(claim_lost(&result), Some(seeded.id));
    assert_eq!(reread(h, seeded.id).await, seeded);
}

contract_case!(
    a_request_of_another_machine_gives_claim_lost_and_no_lease,
    machine_link_record_request_of_another_machine_memory,
    machine_link_record_request_of_another_machine_postgres
);

async fn a_refused_entry_still_reports_claim_lost_and_writes_no_row(h: &dyn Harness) {
    let world = world(h, 1).await;
    let seeded = claim(h, &world, 1, Duration::from_secs(SHORT_CLAIM_SECONDS)).await;
    release(h, &world, seeded.id).await;
    send_one(h, (1, 5), entry(1, MachineState::Running, None)).await;
    let before = link_row(h, world.machine).await;

    let stale = send_one(h, (1, 5), entry(1, MachineState::Fault, Some(seeded.id))).await;
    let other = send_one(h, (2, 0), entry(1, MachineState::Fault, Some(seeded.id))).await;

    assert_eq!(refusal(&stale), Some(EntryRefusal::StaleSeq));
    assert_eq!(refusal(&other), Some(EntryRefusal::OtherRun));
    assert_eq!(claim_lost(&stale), Some(seeded.id));
    assert_eq!(claim_lost(&other), Some(seeded.id));
    assert_eq!(link_row(h, world.machine).await, before);
}

contract_case!(
    a_refused_entry_still_reports_claim_lost_and_writes_no_row,
    machine_link_record_refused_entry_reports_claim_lost_memory,
    machine_link_record_refused_entry_reports_claim_lost_postgres
);

async fn a_refused_entry_with_a_valid_claim_writes_no_lease(h: &dyn Harness) {
    let world = world(h, 1).await;
    let seeded = claim(h, &world, 1, Duration::from_secs(SHORT_CLAIM_SECONDS)).await;
    send_one(h, (1, 5), entry(1, MachineState::Running, None)).await;

    let stale = send_one(h, (1, 5), entry(1, MachineState::Fault, Some(seeded.id))).await;
    let other = send_one(h, (2, 0), entry(1, MachineState::Fault, Some(seeded.id))).await;

    assert_eq!(refusal(&stale), Some(EntryRefusal::StaleSeq));
    assert_eq!(refusal(&other), Some(EntryRefusal::OtherRun));
    assert_eq!(claim_lost(&stale), None);
    assert_eq!(claim_lost(&other), None);
    assert_eq!(reread(h, seeded.id).await, seeded);
}

contract_case!(
    a_refused_entry_with_a_valid_claim_writes_no_lease,
    machine_link_record_refused_entry_with_a_valid_claim_memory,
    machine_link_record_refused_entry_with_a_valid_claim_postgres
);

async fn an_applied_entry_reads_pending_and_claimed(h: &dyn Harness) {
    world(h, 1).await;
    let waiting = world(h, 2).await;
    let held = world(h, 3).await;
    let overdue = world(h, 4).await;
    let pending_row = seed_request(h, &new_request(h, &waiting, 2)).await;
    let claimed_row = claim(h, &held, 3, Duration::ZERO).await;
    let mut late = new_request(h, &overdue, 4);
    late.claim_timeout = Duration::ZERO;
    seed_request(h, &late).await;
    let entries = (1..=4)
        .map(|n| entry(n, MachineState::Running, None))
        .collect();

    let outcomes = send_with(h, &report(h, (1, 1), entries), &LinkPolicy::default()).await;

    let results: Vec<_> = outcomes.iter().map(|outcome| &outcome.result).collect();
    assert!(pending(results[0]).is_none() && claimed(results[0]).is_none());
    let open = pending(results[1]).expect("a live pending request");
    assert_eq!(open.id, pending_row.id);
    assert_eq!(open.machine, super::code(2));
    assert_eq!(open.version, 1);
    assert_eq!(open.content_sha256, fixture_hash());
    assert_eq!(open.result_deadline, None);
    assert!(claimed(results[1]).is_none());
    let unknown = claimed(results[2]).expect("the claim with an overdue deadline");
    assert_eq!(unknown.id, claimed_row.id);
    assert!(unknown.result_deadline.is_some());
    assert!(pending(results[2]).is_none());
    assert!(
        pending(results[3]).is_none(),
        "an overdue pending request is expired"
    );
}

contract_case!(
    an_applied_entry_reads_pending_and_claimed,
    machine_link_record_applied_entry_reads_pending_and_claimed_memory,
    machine_link_record_applied_entry_reads_pending_and_claimed_postgres
);
