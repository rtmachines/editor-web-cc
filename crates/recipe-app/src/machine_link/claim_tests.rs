//! Tests of `ClaimLoadRequest` (task 6.8 of `machine-link`, design D7 and decision 11).

use std::time::Duration;

use recipe_domain::audit::{AuditAction, AuditEntry};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::{MachineCode, PlcPlatform};
use recipe_domain::recipe::VersionState;
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use time::Duration as TimeDuration;

use super::request_tests::{pending, world};
use super::{ClaimLoadRequest, ClaimLoadRequestInput};
use crate::auth::Operation;
use crate::blocking::{AppSettings, Blocking, ExportSettings};
use crate::context::{AppContext, UseCase};
use crate::error::AppError;
use crate::memory::fixtures::{
    Fixture, actor, instant, machine_on, meta, recipe_with, reference, user, utf8_machine, uuid,
};
use crate::memory::{JournalEntry, LockMode};
use crate::ports::{Isolation, LinkPolicy, LoadRequestRow, OpenRequest};

mod stored_deadline;

/// The claim deadline of `pending`, in seconds after the start of the fixture.
const CLAIM_DEADLINE: i64 = 60;

/// The adapter account of the fixture: the `ExportClient` role.
const ADAPTER: Role = Role::ExportClient;

fn input(id: u128) -> ClaimLoadRequestInput {
    ClaimLoadRequestInput {
        request_id: LoadRequestId::from(uuid(id)),
    }
}

async fn run(
    context: AppContext,
    role: Role,
    input: ClaimLoadRequestInput,
) -> Result<OpenRequest, AppError> {
    ClaimLoadRequest::new(context, LinkPolicy::default())
        .execute(&actor(role), &meta(), input)
        .await
}

fn at(seconds: i64) -> Timestamp {
    Timestamp::from(
        instant()
            .checked_add(TimeDuration::seconds(seconds))
            .unwrap(),
    )
}

/// The answer for request `id` of M1: the code, the reference `R1`, and the number 1 of version 101.
fn open(id: u128, result_deadline: Timestamp) -> OpenRequest {
    OpenRequest {
        id: LoadRequestId::from(uuid(id)),
        machine: MachineCode::parse("M1").unwrap(),
        reference: reference("R1"),
        version: 1,
        content_sha256: Sha256::from([0; 32]),
        result_deadline: Some(result_deadline),
    }
}

fn row_id(id: u128) -> LoadRequestId {
    LoadRequestId::from(uuid(id))
}

fn advance(fixture: &Fixture, seconds: i64) {
    fixture.clock.advance(TimeDuration::seconds(seconds));
}

fn stored(fixture: &Fixture, id: u128) -> LoadRequestRow {
    fixture
        .store
        .state()
        .load_requests
        .get(&LoadRequestId::from(uuid(id)))
        .cloned()
        .unwrap()
}

fn code_of(result: Result<OpenRequest, AppError>) -> ErrorCode {
    result.unwrap_err().code()
}

fn audit_actions(fixture: &Fixture) -> Vec<AuditAction> {
    fixture
        .store
        .audit_entries()
        .iter()
        .map(AuditEntry::action)
        .collect()
}

/// Store the adapter account, because the claim writes it into the foreign key `claimed_by`.
fn seed_adapter(fixture: &Fixture) {
    fixture.seed_operator(5, "exporter");
}

/// A world with a `pending` request 9 of M1 for the approved version 101.
fn pending_world() -> (Fixture, LoadRequestRow) {
    let fixture = world();
    seed_adapter(&fixture);
    let row = pending(9, 101);
    fixture.store.seed_load_request(&row);
    (fixture, row)
}

/// A request of M1 in `state`, claimed by `by` at the start.
fn claimed_by(id: u128, by: u128, state: LoadRequestState) -> LoadRequestRow {
    LoadRequestRow {
        state,
        claimed_by: Some(user(by)),
        claimed_at: Some(at(0)),
        result_deadline: Some(at(120)),
        ..pending(id, 101)
    }
}

/// The context with one export permit.
fn one_permit(fixture: &Fixture) -> AppContext {
    fixture.context_with(AppSettings {
        blocking: Blocking::new(Duration::from_secs(10), Duration::from_secs(1)),
        export: ExportSettings { permits: 1 },
        ..AppSettings::default()
    })
}

#[test]
fn claim_load_request_is_a_command_of_the_machine_link_report_permission() {
    assert_eq!(
        <ClaimLoadRequest as UseCase>::OPERATION,
        Operation::ClaimLoadRequest
    );
}

#[tokio::test]
async fn claim_load_request_checks_the_permission_before_any_read() {
    let (fixture, row) = pending_world();
    let own_lines = fixture.store.journal().len();

    for role in [Role::Operator, Role::ProcessEngineer] {
        let result = run(fixture.context(), role, input(9)).await;
        assert!(
            matches!(result, Err(AppError::Forbidden { .. })),
            "{role:?}"
        );
    }

    assert_eq!(fixture.store.journal().len(), own_lines);
    assert_eq!(stored(&fixture, 9), row);
}

#[tokio::test]
async fn claim_load_request_rule_5_claims_a_pending_request_for_this_account() {
    let (fixture, row) = pending_world();
    advance(&fixture, 10);
    let own_lines = fixture.store.journal().len();

    let claimed = run(fixture.context(), ADAPTER, input(9)).await.unwrap();

    let expected = LoadRequestRow {
        state: LoadRequestState::Claimed,
        claimed_by: Some(user(5)),
        claimed_at: Some(at(10)),
        result_deadline: Some(at(10 + 120)),
        ..row
    };
    assert_eq!(claimed, open(9, at(10 + 120)));
    assert_eq!(stored(&fixture, 9), expected);
    let locks: Vec<_> = fixture
        .store
        .journal()
        .into_iter()
        .skip(own_lines)
        .filter_map(|line| match line {
            JournalEntry::Lock(lock) => Some((lock.table, lock.mode)),
            JournalEntry::Begin(_) => None,
        })
        .collect();
    assert_eq!(
        locks,
        vec![
            ("machine", LockMode::ForShare),
            ("recipe_version", LockMode::ForShare),
            ("load_request", LockMode::ForUpdate),
        ]
    );
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadClaimed]
    );
}

#[tokio::test]
async fn claim_load_request_entry_holds_the_pending_row_and_the_claimed_row() {
    let (fixture, _) = pending_world();

    run(fixture.context(), ADAPTER, input(9)).await.unwrap();

    let entries = fixture.store.audit_entries();
    let entry = entries.first().unwrap();
    assert_eq!(entry.actor(), Some(user(5)));
    let before = entry.before().unwrap();
    let after = entry.after().unwrap();
    assert_eq!(before["state"], Value::from("pending"));
    assert_eq!(before["claimed_by"], Value::Null);
    assert_eq!(before["result_deadline"], Value::Null);
    assert_eq!(after["state"], Value::from("claimed"));
    assert_eq!(after["claimed_by"], Value::from(user(5).to_string()));
    assert!(after["claimed_at"].is_string());
    assert!(after["result_deadline"].is_string());
}

#[tokio::test]
async fn claim_load_request_rule_5_claims_one_second_before_the_claim_deadline() {
    let (fixture, _) = pending_world();
    advance(&fixture, CLAIM_DEADLINE - 1);

    let claimed = run(fixture.context(), ADAPTER, input(9)).await.unwrap();

    assert_eq!(claimed.id, row_id(9));
    assert_eq!(stored(&fixture, 9).state, LoadRequestState::Claimed);
}

#[tokio::test]
async fn claim_load_request_rule_3_refuses_a_claim_at_the_claim_deadline() {
    let (fixture, row) = pending_world();
    advance(&fixture, CLAIM_DEADLINE);

    let code = code_of(run(fixture.context(), ADAPTER, input(9)).await);

    assert_eq!(code, ErrorCode::LNK_005);
    assert_eq!(stored(&fixture, 9), row);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn claim_load_request_rule_2_refuses_a_stored_state_other_than_pending() {
    for state in [
        LoadRequestState::Cancelled,
        LoadRequestState::Expired,
        LoadRequestState::Released,
        LoadRequestState::Succeeded,
        LoadRequestState::Failed,
    ] {
        let fixture = world();
        let row = LoadRequestRow {
            state,
            ..pending(9, 101)
        };
        fixture.store.seed_load_request(&row);
        advance(&fixture, CLAIM_DEADLINE + 1);

        let code = code_of(run(fixture.context(), ADAPTER, input(9)).await);

        assert_eq!(code, ErrorCode::LNK_006, "{state:?}");
        assert_eq!(stored(&fixture, 9), row);
        assert!(fixture.store.audit_entries().is_empty());
    }
}

#[tokio::test]
async fn claim_load_request_rule_2_refuses_a_request_claimed_by_another_account() {
    let fixture = world();
    let row = claimed_by(9, 1, LoadRequestState::Claimed);
    fixture.store.seed_load_request(&row);

    let code = code_of(run(fixture.context(), ADAPTER, input(9)).await);

    assert_eq!(code, ErrorCode::LNK_006);
    assert_eq!(stored(&fixture, 9), row);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn claim_load_request_rule_4_refuses_a_version_that_is_no_longer_approved() {
    let fixture = Fixture::new();
    let machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    fixture.seed_retired(&machine, 1, "R1");
    let row = pending(9, 101);
    fixture.store.seed_load_request(&row);

    let code = code_of(run(fixture.context(), ADAPTER, input(9)).await);

    assert_eq!(code, ErrorCode::LNK_014);
    assert_eq!(stored(&fixture, 9), row);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn claim_load_request_rule_4_gives_plt_010_for_an_archived_machine() {
    let (fixture, row) = pending_world();
    let mut machine = machine_on(PlcPlatform::TwinCat3, 1, "M1");
    machine.archive(at(0), None).unwrap();
    fixture.store.seed_machine(&machine);

    let code = code_of(run(fixture.context(), ADAPTER, input(9)).await);

    assert_eq!(code, ErrorCode::PLT_010);
    assert_eq!(stored(&fixture, 9), row);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn claim_load_request_rule_3_comes_before_rule_4() {
    let (fixture, _) = pending_world();
    let mut machine = machine_on(PlcPlatform::TwinCat3, 1, "M1");
    machine.archive(at(0), None).unwrap();
    fixture.store.seed_machine(&machine);
    advance(&fixture, CLAIM_DEADLINE);

    let code = code_of(run(fixture.context(), ADAPTER, input(9)).await);

    assert_eq!(code, ErrorCode::LNK_005);
}

#[tokio::test]
async fn claim_load_request_rule_1_gives_the_stored_claim_after_the_claim_deadline() {
    let fixture = world();
    let row = claimed_by(9, 5, LoadRequestState::Claimed);
    fixture.store.seed_load_request(&row);
    advance(&fixture, CLAIM_DEADLINE + 500);

    let claimed = run(fixture.context(), ADAPTER, input(9)).await.unwrap();

    assert_eq!(claimed, open(9, at(120)));
    assert_eq!(stored(&fixture, 9), row);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn claim_load_request_rule_1_gives_the_same_claim_for_a_repeated_claim() {
    let (fixture, _) = pending_world();
    let first = run(fixture.context(), ADAPTER, input(9)).await.unwrap();
    advance(&fixture, CLAIM_DEADLINE + 30);

    let second = run(fixture.context(), ADAPTER, input(9)).await.unwrap();

    assert_eq!(second, first);
    assert_eq!(first, open(9, at(120)));
    assert_eq!(stored(&fixture, 9).state, LoadRequestState::Claimed);
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadClaimed]
    );
}

#[tokio::test]
async fn claim_load_request_rule_1_comes_before_rule_4() {
    let fixture = world();
    let row = claimed_by(9, 5, LoadRequestState::Claimed);
    fixture.store.seed_load_request(&row);
    let mut machine = machine_on(PlcPlatform::TwinCat3, 1, "M1");
    machine.archive(at(0), None).unwrap();
    fixture.store.seed_machine(&machine);

    let claimed = run(fixture.context(), ADAPTER, input(9)).await.unwrap();

    assert_eq!(claimed, open(9, at(120)));
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test(start_paused = true)]
async fn claim_load_request_gives_claimed_for_loadable_false_and_takes_no_export_permit() {
    let fixture = Fixture::new();
    seed_adapter(&fixture);
    let machine = utf8_machine(1, "M1");
    fixture.store.seed_machine(&machine);
    let recipe = recipe_with((1, 1), "R1", &[(101, VersionState::Approved)]);
    fixture
        .store
        .seed_recipe(&recipe, machine.platform(), user(2));
    fixture.store.seed_load_request(&pending(9, 101));
    let context = one_permit(&fixture);
    let held = context.export_gate.acquire().await.unwrap();
    let own_lines = fixture.store.journal().len();

    let claimed = tokio::time::timeout(Duration::from_secs(10), run(context, ADAPTER, input(9)))
        .await
        .expect("the claim waited for an export permit")
        .unwrap();

    assert_eq!(stored(&fixture, 9).state, LoadRequestState::Claimed);
    assert_eq!(claimed.id, row_id(9));
    let begins: Vec<_> = fixture
        .store
        .journal()
        .into_iter()
        .skip(own_lines)
        .filter_map(|line| match line {
            JournalEntry::Begin(isolation) => Some(isolation),
            JournalEntry::Lock(_) => None,
        })
        .collect();
    assert_eq!(begins, vec![Isolation::ReadCommitted]);
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadClaimed]
    );
    drop(held);
}

#[tokio::test]
async fn claim_load_request_gives_lnk_004_for_an_unknown_request_and_takes_no_lock() {
    let fixture = world();
    let own_lines = fixture.store.journal().len();

    let code = code_of(run(fixture.context(), ADAPTER, input(9)).await);

    assert_eq!(code, ErrorCode::LNK_004);
    assert!(
        fixture
            .store
            .journal()
            .into_iter()
            .skip(own_lines)
            .all(|line| matches!(line, JournalEntry::Begin(_)))
    );
    assert!(fixture.store.audit_entries().is_empty());
}
