//! Contract tests of the in-memory `MachineLinkStore` (task 3.2 of `machine-link`).

mod answers;
mod lease;
mod request_reads;
mod request_writes;
mod requests;
mod rules;
mod seed;
mod triggers;

use std::time::Duration;

use recipe_domain::export::Sha256;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{
    AdapterRunId, LoadRequestId, LoadRequestState, MachineState, ReportSeq,
};
use recipe_domain::plant::{MachineCode, PlcPlatform};
use recipe_domain::timestamp::Timestamp;
use time::{Duration as TimeDuration, OffsetDateTime};

use crate::memory::fixtures::{Fixture, instant, mid, user, uuid, vid};
use crate::ports::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, LoadRequestRow, MachineLinkStore as _,
    OpenRequest, StatusEntry, StatusReport,
};

/// `machine_link.stale_after` of the tests.
const STALE_AFTER: Duration = Duration::from_secs(60);
/// `machine_link.result_timeout` of the tests.
const RESULT_TIMEOUT: Duration = Duration::from_secs(120);

/// The instant `seconds` after the start of the test clock. A negative value is before it.
fn at(seconds: i64) -> Timestamp {
    let start: OffsetDateTime = instant();
    Timestamp::from(start.checked_add(TimeDuration::seconds(seconds)).unwrap())
}

fn policy() -> LinkPolicy {
    LinkPolicy {
        stale_after: STALE_AFTER,
        result_timeout: RESULT_TIMEOUT,
    }
}

fn run(n: u128) -> AdapterRunId {
    AdapterRunId::from(uuid(n))
}

fn load_id(n: u128) -> LoadRequestId {
    LoadRequestId::from(uuid(n))
}

/// Return a fixture with the live machines M1 and M2. Each has one approved version.
///
/// The approved version of recipe `n` has the id `vid(n * 100 + 1)` and the number 1.
fn world() -> Fixture {
    let fixture = Fixture::new();
    for (n, code, reference) in [(1, "M1", "R1"), (2, "M2", "R2")] {
        let machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, n, code);
        fixture.seed_approved_and_draft(&machine, n, reference);
    }
    // The person of the pending and claimed rows of the tests (`load_request.requested_by`).
    fixture.seed_operator(90, "requester");
    fixture
}

fn entry(code: &str) -> StatusEntry {
    StatusEntry {
        machine: MachineCode::parse(code).unwrap(),
        state: MachineState::Running,
        loaded: None,
        claim: None,
    }
}

fn claiming(code: &str, claim: u128) -> StatusEntry {
    StatusEntry {
        claim: Some(load_id(claim)),
        ..entry(code)
    }
}

/// A report of account `account` in run `run_number` with number `seq`.
fn report(account: u128, run_number: u128, seq: i128, entries: Vec<StatusEntry>) -> StatusReport {
    StatusReport {
        account: user(account),
        run_id: run(run_number),
        seq: ReportSeq::parse(seq).unwrap(),
        entries,
    }
}

async fn send(fixture: &Fixture, report: &StatusReport) -> Vec<EntryOutcome> {
    fixture.store.record(report, &policy()).await.unwrap()
}

/// Return the result of the only entry of a one-entry report.
async fn send_one(fixture: &Fixture, report: &StatusReport) -> EntryResult {
    let mut outcomes = send(fixture, report).await;
    assert_eq!(outcomes.len(), 1);
    outcomes.remove(0).result
}

fn is_applied(result: &EntryResult) -> bool {
    matches!(result, EntryResult::Applied { .. })
}

/// Return the refusal of an entry that changed nothing.
fn refusal(result: &EntryResult) -> (EntryRefusal, Option<LoadRequestId>) {
    match result {
        EntryResult::Refused { reason, claim_lost } => Some((*reason, *claim_lost)),
        EntryResult::Applied { .. } => None,
    }
    .expect("the entry was applied")
}

/// Return `(pending, claimed, claim_lost)` of an applied entry. A refused entry gives `None`.
fn try_applied(
    result: EntryResult,
) -> Option<(
    Option<OpenRequest>,
    Option<OpenRequest>,
    Option<LoadRequestId>,
)> {
    match result {
        EntryResult::Applied {
            pending,
            claimed,
            claim_lost,
        } => Some((pending, claimed, claim_lost)),
        EntryResult::Refused { .. } => None,
    }
}

/// Return `(pending, claimed, claim_lost)` of an applied entry.
fn applied(
    result: EntryResult,
) -> (
    Option<OpenRequest>,
    Option<OpenRequest>,
    Option<LoadRequestId>,
) {
    try_applied(result).expect("the entry was refused")
}

/// The id of the approved version of recipe `machine`, which belongs to machine `machine`.
fn version_of(machine: u128) -> recipe_domain::recipe::RecipeVersionId {
    vid(machine.checked_mul(100).unwrap().checked_add(1).unwrap())
}

/// A `pending` request of machine `machine` for the approved version of recipe `machine`.
///
/// It was made 10 seconds before the start of the test and expires 50 seconds after it.
fn pending(id: u128, machine: u128) -> LoadRequestRow {
    LoadRequestRow {
        id: load_id(id),
        machine: mid(machine),
        version: version_of(machine),
        content_sha256: Sha256::from([0xab; 32]),
        requested_by: user(90),
        requested_at: at(-10),
        claim_deadline: at(50),
        state: LoadRequestState::Pending,
        claimed_by: None,
        claimed_at: None,
        result_deadline: None,
        ended_at: None,
        released_by: None,
        released_at: None,
        reported_at: None,
        received: None,
        outcome: None,
    }
}

/// A request that `by` claimed 5 seconds before the start, with the given result deadline.
fn claimed(id: u128, machine: u128, by: u128, result_deadline: Timestamp) -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Claimed,
        claimed_by: Some(user(by)),
        claimed_at: Some(at(-5)),
        result_deadline: Some(result_deadline),
        ..pending(id, machine)
    }
}

/// Return the stored result deadline of request `id`.
fn deadline_of(fixture: &Fixture, id: u128) -> Option<Timestamp> {
    fixture
        .store
        .state()
        .load_requests
        .get(&load_id(id))
        .and_then(|row| row.result_deadline)
}

/// Return the account number `n` as the account of a stored row.
fn account(n: u128) -> UserId {
    user(n)
}
