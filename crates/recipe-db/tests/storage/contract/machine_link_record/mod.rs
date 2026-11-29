//! Contract cases of `MachineLinkStore::record`, review finding A-R3 of `machine-link` (ADR-0227
//! items (s), (t), (u), design D5, `data-model.md` sections 3.19 and 6).
//!
//! Each case runs on `MemoryStore` and on `Database` with the same assertions, so a drift between
//! the two adapters shows as one failing test of the pair. The seeds and the reads go through the
//! ports. A zero `stale_after` makes a stored row stale at once, because a row is stale when
//! `now()` is equal to or later than `received_at + stale_after`. The cases that need a lock
//! wait, a rollback, or a clock in SQL stay in `machine_link_store_*.rs`.

mod lease;
mod rules;

use std::time::Duration;

use recipe_app::ports::{
    EntryOutcome, EntryRefusal, EntryResult, Isolation, LinkPolicy, LinkStateRow, LoadRequestRow,
    OpenRequest, StatusEntry, StatusReport,
};
use recipe_domain::machine_link::{AdapterRunId, LoadRequestId, MachineState, ReportSeq};
use recipe_domain::plant::{MachineCode, MachineId};
use uuid::Uuid;

use super::harness::{Harness, begin, commit};
use super::load_request_request::fixtures::{World, new_request, read, seed_request};

/// The policy that makes every stored row stale at once.
fn stale_at_once() -> LinkPolicy {
    LinkPolicy {
        stale_after: Duration::ZERO,
        ..LinkPolicy::default()
    }
}

/// The code that `world` gives to the machine number `n`.
fn code(n: u128) -> MachineCode {
    MachineCode::parse(&format!("M{n}")).unwrap()
}

/// The adapter run number `n`.
fn run(n: u128) -> AdapterRunId {
    AdapterRunId::from(Uuid::from_u128(0x7700_u128.checked_add(n).unwrap()))
}

/// An entry of `state` for the machine number `n`, with an optional `claim`.
fn entry(n: u128, state: MachineState, claim: Option<LoadRequestId>) -> StatusEntry {
    StatusEntry {
        machine: code(n),
        state,
        loaded: None,
        claim,
    }
}

/// A report of the harness user for the run number `run_number`.
fn report(
    h: &dyn Harness,
    (run_number, seq): (u128, i128),
    entries: Vec<StatusEntry>,
) -> StatusReport {
    StatusReport {
        account: h.user(),
        run_id: run(run_number),
        seq: ReportSeq::parse(seq).unwrap(),
        entries,
    }
}

/// Send a report with `policy` and return one outcome per entry.
async fn send_with(
    h: &dyn Harness,
    report: &StatusReport,
    policy: &LinkPolicy,
) -> Vec<EntryOutcome> {
    let outcomes = h.machine_link_store().record(report, policy).await.unwrap();
    assert_eq!(outcomes.len(), report.entries.len());
    outcomes
}

/// Send a report with one entry and the default policy. Return the result of that entry.
async fn send_one(h: &dyn Harness, key: (u128, i128), entry: StatusEntry) -> EntryResult {
    send_one_with(h, key, entry, &LinkPolicy::default()).await
}

/// Send a report with one entry and `policy`. Return the result of that entry.
async fn send_one_with(
    h: &dyn Harness,
    key: (u128, i128),
    entry: StatusEntry,
    policy: &LinkPolicy,
) -> EntryResult {
    let mut outcomes = send_with(h, &report(h, key, vec![entry]), policy).await;
    outcomes.remove(0).result
}

/// The reason of a refused result, or `None` for an applied result.
fn refusal(result: &EntryResult) -> Option<EntryRefusal> {
    match result {
        EntryResult::Refused { reason, .. } => Some(*reason),
        EntryResult::Applied { .. } => None,
    }
}

/// The `claim_lost` of a result, for an applied and for a refused entry.
fn claim_lost(result: &EntryResult) -> Option<LoadRequestId> {
    match result {
        EntryResult::Applied { claim_lost, .. } | EntryResult::Refused { claim_lost, .. } => {
            *claim_lost
        }
    }
}

/// The `claimed` request of an applied result.
fn claimed(result: &EntryResult) -> Option<&OpenRequest> {
    match result {
        EntryResult::Applied { claimed, .. } => claimed.as_ref(),
        EntryResult::Refused { .. } => None,
    }
}

/// The `pending` request of an applied result.
fn pending(result: &EntryResult) -> Option<&OpenRequest> {
    match result {
        EntryResult::Applied { pending, .. } => pending.as_ref(),
        EntryResult::Refused { .. } => None,
    }
}

/// Read the stored link row of `machine` in a `READ ONLY` transaction.
async fn link_row(h: &dyn Harness, machine: MachineId) -> Option<LinkStateRow> {
    let mut tx = h.unit_of_work().begin(Isolation::ReadOnly).await.unwrap();
    tx.machine_link_reads()
        .machine_link(machine)
        .await
        .unwrap()
        .link
}

/// The run, the number, and the state of the stored link row of `machine`.
async fn stored(h: &dyn Harness, machine: MachineId) -> (AdapterRunId, i64, MachineState) {
    let row = link_row(h, machine)
        .await
        .expect("the machine has a link row");
    (row.run_id, row.seq.as_i64(), row.state)
}

/// Insert the request number `n` of `world` and claim it by the harness user.
///
/// The result deadline lies `timeout` after `now()` of the claim.
async fn claim(h: &dyn Harness, world: &World, n: u128, timeout: Duration) -> LoadRequestRow {
    let stored = seed_request(h, &new_request(h, world, n)).await;
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(stored.id).await.unwrap();
    tx.load_requests()
        .claim_request(stored.id, h.user(), timeout)
        .await
        .unwrap();
    commit(h, tx, world.machine).await;
    reread(h, stored.id).await
}

/// Read the stored row of the request `id`.
async fn reread(h: &dyn Harness, id: LoadRequestId) -> LoadRequestRow {
    read(h, id).await.expect("the row stays")
}
