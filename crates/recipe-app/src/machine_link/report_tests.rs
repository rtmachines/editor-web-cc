//! Tests of the adapter report `ReportMachineState` (task 6.3 of `machine-link`).

use std::sync::Arc;
use std::time::Duration;

use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{
    AdapterRunId, LinkError, LoadRequestId, LoadRequestState, MachineState, ReportSeq,
};
use recipe_domain::plant::{MachineCode, PlcPlatform};
use recipe_domain::recipe::ReferenceNumber;
use recipe_domain::timestamp::Timestamp;
use time::Duration as TimeDuration;

use super::report::REPORT_MAX_MACHINES;
use super::{ReportMachineState, ReportMachineStateInput};
use crate::auth::Operation;
use crate::context::UseCase;
use crate::error::AppError;
use crate::memory::fixtures::{Fixture, actor, instant, meta, mid, user, uuid, vid};
use crate::ports::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, LoadRequestRow, LoadedRecipe, OpenRequest,
    StatusEntry,
};

/// `machine_link.result_timeout` of the tests.
const RESULT_TIMEOUT: Duration = Duration::from_secs(120);

/// The account of the adapter.
const ADAPTER: u128 = 7;

fn policy() -> LinkPolicy {
    LinkPolicy {
        stale_after: Duration::from_secs(30),
        result_timeout: RESULT_TIMEOUT,
    }
}

/// The instant `seconds` after the start of the test clock.
fn at(seconds: i64) -> Timestamp {
    Timestamp::from(
        instant()
            .checked_add(TimeDuration::seconds(seconds))
            .unwrap(),
    )
}

fn load_id(n: u128) -> LoadRequestId {
    LoadRequestId::from(uuid(n))
}

/// A fixture with the live machines M1 and M2. Each has one approved version.
fn world() -> Fixture {
    let fixture = Fixture::new();
    for (n, code, reference) in [(1, "M1", "R1"), (2, "M2", "R2")] {
        let machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, n, code);
        fixture.seed_approved_and_draft(&machine, n, reference);
    }
    fixture
}

fn use_case(fixture: &Fixture) -> ReportMachineState {
    ReportMachineState::new(fixture.context(), Arc::new(fixture.store.clone()), policy())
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

/// The input of a report of run `run` with number `seq`.
fn input(run: u128, seq: i128, entries: Vec<StatusEntry>) -> ReportMachineStateInput {
    ReportMachineStateInput {
        run_id: AdapterRunId::from(uuid(run)),
        seq: ReportSeq::parse(seq).unwrap(),
        entries,
    }
}

/// Send a report as the `ExportClient` account `ADAPTER`.
async fn send(
    fixture: &Fixture,
    input: ReportMachineStateInput,
) -> Result<Vec<EntryOutcome>, AppError> {
    let mut adapter = actor(Role::ExportClient);
    adapter =
        crate::auth::CurrentUser::new(user(ADAPTER), adapter.login().clone(), Role::ExportClient);
    use_case(fixture).execute(&adapter, &meta(), input).await
}

/// Send a report and return the result of its only entry.
async fn send_one(fixture: &Fixture, input: ReportMachineStateInput) -> EntryResult {
    let mut outcomes = send(fixture, input).await.unwrap();
    assert_eq!(outcomes.len(), 1);
    outcomes.remove(0).result
}

/// A `pending` request of M1 for the approved version of recipe 1.
fn pending(id: u128) -> LoadRequestRow {
    LoadRequestRow {
        id: load_id(id),
        machine: mid(1),
        version: vid(101),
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

/// A request of M1 that `by` claimed 5 seconds before the start.
fn claimed(id: u128, by: u128, result_deadline: Timestamp) -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Claimed,
        claimed_by: Some(user(by)),
        claimed_at: Some(at(-5)),
        result_deadline: Some(result_deadline),
        ..pending(id)
    }
}

fn released(id: u128, by: u128) -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Released,
        released_by: Some(user(90)),
        released_at: Some(at(-1)),
        ..claimed(id, by, at(-30))
    }
}

fn deadline_of(fixture: &Fixture, id: u128) -> Option<Timestamp> {
    fixture
        .store
        .state()
        .load_requests
        .get(&load_id(id))
        .and_then(|row| row.result_deadline)
}

fn open(row: &LoadRequestRow, code: &str, reference: &str) -> OpenRequest {
    OpenRequest {
        id: row.id,
        machine: MachineCode::parse(code).unwrap(),
        reference: crate::memory::fixtures::reference(reference),
        version: 1,
        content_sha256: row.content_sha256,
        result_deadline: row.result_deadline,
    }
}

fn applied(
    result: EntryResult,
) -> (
    Option<OpenRequest>,
    Option<OpenRequest>,
    Option<LoadRequestId>,
) {
    match result {
        EntryResult::Applied {
            pending,
            claimed,
            claim_lost,
        } => Some((pending, claimed, claim_lost)),
        EntryResult::Refused { .. } => None,
    }
    .expect("the entry was refused")
}

fn refused(result: &EntryResult) -> (EntryRefusal, Option<LoadRequestId>) {
    match result {
        EntryResult::Refused { reason, claim_lost } => Some((*reason, *claim_lost)),
        EntryResult::Applied { .. } => None,
    }
    .expect("the entry was applied")
}

#[tokio::test]
async fn report_machine_state_checks_the_permission_first() {
    let fixture = world();
    let result = use_case(&fixture)
        .execute(
            &actor(Role::Operator),
            &meta(),
            input(1, 0, vec![entry("M1")]),
        )
        .await;

    assert!(matches!(
        result,
        Err(AppError::Forbidden {
            operation: Operation::ReportMachineState
        })
    ));
    assert_eq!(
        result.err().map(|error| error.code()),
        Some(ErrorCode::WEB_002)
    );
    assert_eq!(fixture.sink.events().len(), 1, "one security event");
    assert!(fixture.store.journal().is_empty(), "no transaction opens");
    assert!(
        fixture.store.state().link_states.is_empty(),
        "a refused report writes nothing"
    );
    assert_eq!(ReportMachineState::OPERATION, Operation::ReportMachineState);
}

#[tokio::test]
async fn report_machine_state_checks_the_permission_before_the_entry_list() {
    let fixture = world();
    let result = use_case(&fixture)
        .execute(&actor(Role::Operator), &meta(), input(1, 0, Vec::new()))
        .await;

    assert!(matches!(result, Err(AppError::Forbidden { .. })));
}

#[tokio::test]
async fn report_machine_state_refuses_a_bad_entry_list_and_writes_nothing() {
    let fixture = world();
    let too_many: Vec<StatusEntry> = (0..=REPORT_MAX_MACHINES)
        .map(|n| entry(&format!("M{}", n + 10)))
        .collect();
    let lists = [
        ("empty", Vec::new()),
        ("too many", too_many),
        ("a code twice", vec![entry("M1"), entry("M2"), entry("M1")]),
    ];

    for (name, entries) in lists {
        let error = send(&fixture, input(1, 0, entries)).await.unwrap_err();
        assert_eq!(error.code(), ErrorCode::LNK_010, "{name}");
        assert!(matches!(error, AppError::Link(_)), "{name}");
    }
    assert!(fixture.store.state().link_states.is_empty());
    assert!(fixture.store.journal().is_empty(), "no store call");
}

#[tokio::test]
async fn report_machine_state_refuses_a_loaded_version_above_i32_max_and_writes_nothing() {
    let fixture = world();
    let too_high = u32::try_from(i32::MAX).unwrap() + 1;
    let mut bad = entry("M2");
    bad.loaded = Some(LoadedRecipe {
        reference: ReferenceNumber::parse("R2").unwrap(),
        version: too_high,
        content_sha256: Sha256::from([0xab; 32]),
    });

    let error = send(&fixture, input(1, 0, vec![entry("M1"), bad]))
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_009);
    assert!(
        matches!(&error, AppError::Link(LinkError::BadBody { path }) if path == "$.machines[1].loaded.version"),
        "{error:?}"
    );
    assert!(fixture.store.state().link_states.is_empty());
    assert!(fixture.store.journal().is_empty(), "no store call");
}

#[tokio::test]
async fn report_machine_state_accepts_the_largest_entry_list() {
    let fixture = world();
    let entries: Vec<StatusEntry> = (0..REPORT_MAX_MACHINES)
        .map(|n| entry(&format!("M{}", n + 10)))
        .collect();

    let outcomes = send(&fixture, input(1, 0, entries)).await.unwrap();

    assert_eq!(outcomes.len(), REPORT_MAX_MACHINES);
    assert!(outcomes.iter().all(|outcome| matches!(
        outcome.result,
        EntryResult::Refused {
            reason: EntryRefusal::UnknownMachine,
            claim_lost: None
        }
    )));
}

#[tokio::test]
async fn report_machine_state_gives_an_unknown_code_and_applies_the_other_entries() {
    let fixture = world();

    let outcomes = send(&fixture, input(1, 0, vec![entry("M99"), entry("M1")]))
        .await
        .unwrap();

    assert_eq!(outcomes[0].machine, MachineCode::parse("M99").unwrap());
    assert_eq!(
        refused(&outcomes[0].result),
        (EntryRefusal::UnknownMachine, None)
    );
    assert!(matches!(outcomes[1].result, EntryResult::Applied { .. }));
    assert!(fixture.store.state().link_states.contains_key(&mid(1)));
}

#[tokio::test]
async fn report_machine_state_gives_an_archived_machine_no_claim_lost() {
    let fixture = world();
    fixture.store.update_state(|state, now| {
        if let Some(row) = state.machines.get_mut(&mid(2)) {
            row.archived_at = Some(now);
        }
    });

    let result = send_one(&fixture, input(1, 0, vec![claiming("M2", 40)])).await;

    assert_eq!(refused(&result), (EntryRefusal::ArchivedMachine, None));
    assert!(fixture.store.state().link_states.is_empty());
}

#[tokio::test]
async fn report_machine_state_refuses_a_stale_seq_of_the_same_run() {
    let fixture = world();
    send_one(&fixture, input(1, 5, vec![entry("M1")])).await;

    let result = send_one(&fixture, input(1, 5, vec![entry("M1")])).await;

    assert_eq!(refused(&result), (EntryRefusal::StaleSeq, None));
    let stored = fixture.store.state().link_states.get(&mid(1)).cloned();
    assert_eq!(
        stored.map(|row| row.seq),
        Some(ReportSeq::parse(5).unwrap())
    );
}

#[tokio::test]
async fn report_machine_state_refuses_a_second_run_while_the_row_is_fresh() {
    let fixture = world();
    send_one(&fixture, input(1, 5, vec![entry("M1")])).await;

    let result = send_one(&fixture, input(2, 0, vec![entry("M1")])).await;

    assert_eq!(refused(&result), (EntryRefusal::OtherRun, None));
    let stored = fixture.store.state().link_states.get(&mid(1)).cloned();
    assert_eq!(
        stored.map(|row| row.run_id),
        Some(AdapterRunId::from(uuid(1)))
    );
}

#[tokio::test]
async fn report_machine_state_replaces_the_row_of_another_run_after_it_is_stale() {
    let fixture = world();
    send_one(&fixture, input(1, 5, vec![entry("M1")])).await;
    fixture.clock.advance(TimeDuration::seconds(30));

    let result = send_one(&fixture, input(2, 0, vec![entry("M1")])).await;

    assert!(matches!(result, EntryResult::Applied { .. }));
}

#[tokio::test]
async fn report_machine_state_returns_the_pending_request_of_the_machine() {
    let fixture = world();
    let row = pending(30);
    fixture.store.seed_load_request(&row);

    let (pending_request, claimed_request, claim_lost) =
        applied(send_one(&fixture, input(1, 0, vec![entry("M1")])).await);

    assert_eq!(pending_request, Some(open(&row, "M1", "R1")));
    assert_eq!(claimed_request, None);
    assert_eq!(claim_lost, None);
}

#[tokio::test]
async fn report_machine_state_returns_the_claimed_request_and_leases_it() {
    let fixture = world();
    fixture
        .store
        .seed_load_request(&claimed(31, ADAPTER, at(10)));

    let (pending_request, claimed_request, claim_lost) =
        applied(send_one(&fixture, input(1, 0, vec![claiming("M1", 31)])).await);

    let leased = at(i64::try_from(RESULT_TIMEOUT.as_secs()).unwrap());
    assert_eq!(pending_request, None);
    assert_eq!(claim_lost, None);
    assert_eq!(
        claimed_request.and_then(|c| c.result_deadline),
        Some(leased)
    );
    assert_eq!(deadline_of(&fixture, 31), Some(leased));
}

#[tokio::test]
async fn report_machine_state_returns_the_open_claim_of_a_restarted_adapter() {
    let fixture = world();
    let row = claimed(31, ADAPTER, at(-60));
    fixture.store.seed_load_request(&row);

    let (_, claimed_request, claim_lost) =
        applied(send_one(&fixture, input(9, 0, vec![entry("M1")])).await);

    assert_eq!(claimed_request, Some(open(&row, "M1", "R1")));
    assert_eq!(claim_lost, None);
    assert_eq!(
        deadline_of(&fixture, 31),
        Some(at(-60)),
        "no claim, no lease"
    );
}

#[tokio::test]
async fn report_machine_state_an_old_process_names_a_released_request_after_a_new_claim() {
    let fixture = world();
    fixture.store.seed_load_request(&released(40, ADAPTER));
    fixture
        .store
        .seed_load_request(&claimed(41, ADAPTER, at(10)));

    let (_, claimed_request, claim_lost) =
        applied(send_one(&fixture, input(1, 0, vec![claiming("M1", 40)])).await);

    assert_eq!(claim_lost, Some(load_id(40)));
    assert_eq!(
        claimed_request.map(|c| c.id),
        Some(load_id(41)),
        "the new claim stays visible"
    );
    assert_eq!(deadline_of(&fixture, 41), Some(at(10)), "no lease for it");
    assert_eq!(deadline_of(&fixture, 40), Some(at(-30)));
}

#[tokio::test]
async fn report_machine_state_a_claim_of_another_account_is_lost_and_keeps_its_deadline() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(42, 8, at(10)));

    let (_, claimed_request, claim_lost) =
        applied(send_one(&fixture, input(1, 0, vec![claiming("M1", 42)])).await);

    assert_eq!(claim_lost, Some(load_id(42)));
    assert_eq!(claimed_request, None);
    assert_eq!(deadline_of(&fixture, 42), Some(at(10)));
}

#[tokio::test]
async fn report_machine_state_an_old_run_gets_claim_lost_while_the_new_row_is_fresh() {
    let fixture = world();
    send_one(&fixture, input(2, 0, vec![entry("M1")])).await;
    fixture.store.seed_load_request(&released(40, ADAPTER));
    let stored = fixture.store.state().link_states.get(&mid(1)).cloned();

    let result = send_one(&fixture, input(1, 0, vec![claiming("M1", 40)])).await;

    assert_eq!(
        refused(&result),
        (EntryRefusal::OtherRun, Some(load_id(40)))
    );
    assert_eq!(
        fixture.store.state().link_states.get(&mid(1)).cloned(),
        stored
    );
}

#[tokio::test]
async fn report_machine_state_a_stale_seq_also_holds_claim_lost() {
    let fixture = world();
    send_one(&fixture, input(1, 5, vec![entry("M1")])).await;
    fixture.store.seed_load_request(&released(40, ADAPTER));

    let result = send_one(&fixture, input(1, 5, vec![claiming("M1", 40)])).await;

    assert_eq!(
        refused(&result),
        (EntryRefusal::StaleSeq, Some(load_id(40)))
    );
}

#[tokio::test]
async fn report_machine_state_a_refused_entry_does_not_lease_a_live_claim() {
    let fixture = world();
    send_one(&fixture, input(2, 0, vec![entry("M1")])).await;
    fixture
        .store
        .seed_load_request(&claimed(41, ADAPTER, at(10)));

    let result = send_one(&fixture, input(1, 0, vec![claiming("M1", 41)])).await;

    assert_eq!(refused(&result), (EntryRefusal::OtherRun, None));
    assert_eq!(deadline_of(&fixture, 41), Some(at(10)));
}

#[tokio::test]
async fn report_machine_state_writes_no_audit_entry() {
    let fixture = world();
    send_one(&fixture, input(1, 0, vec![entry("M1")])).await;

    assert!(fixture.store.state().chain.is_empty());
}

const RELIABILITY_DOC: &str = include_str!("../../../../docs/architecture/reliability.md");

/// Return the leading number of the value cell of the row of section 7.11 with the key `key`.
fn settings_number(key: &str) -> u64 {
    let (_, table) = RELIABILITY_DOC.split_once("### 7.11 Settings").unwrap();
    let marker = format!("| `{key}`");
    let row = table
        .lines()
        .find(|line| line.starts_with(&marker))
        .unwrap();
    let cell = row.split('|').nth(2).unwrap();
    cell.split_whitespace()
        .next()
        .unwrap()
        .trim_end_matches('.')
        .parse()
        .unwrap()
}

#[test]
fn report_machine_state_defaults_equal_the_table_of_the_settings() {
    let policy = LinkPolicy::default();

    assert!(
        RELIABILITY_DOC.contains("| `machine_link.stale_after` | 30 s."),
        "the unit of the cell is seconds"
    );
    assert!(RELIABILITY_DOC.contains("| `machine_link.result_timeout` | 120 s."));
    assert_eq!(
        policy.stale_after.as_secs(),
        settings_number("machine_link.stale_after")
    );
    assert_eq!(
        policy.result_timeout.as_secs(),
        settings_number("machine_link.result_timeout")
    );
    assert_eq!(
        u64::try_from(REPORT_MAX_MACHINES).unwrap(),
        settings_number("machine_link.report_max_machines")
    );
}
