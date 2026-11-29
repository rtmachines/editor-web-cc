//! Tests of `CancelRecipeLoad` (task 6.6 of `machine-link`, design D7 and D10).

use recipe_domain::audit::{AuditAction, AuditEntry};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{EffectiveLoadRequestState, LoadRequestId, LoadRequestState};
use recipe_domain::plant::{MachineCode, PlcPlatform};
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use time::Duration as TimeDuration;

use super::request_tests::{pending, world};
use super::{CancelRecipeLoad, CancelRecipeLoadInput, CancelRecipeLoadOutput};
use crate::auth::Operation;
use crate::context::{AppContext, UseCase};
use crate::error::{AppError, Missing};
use crate::memory::fixtures::{
    Fixture, actor, instant, machine_on, meta, mid, reference, user, uuid,
};
use crate::memory::{JournalEntry, LockMode};
use crate::ports::LoadRequestRow;

fn input(id: u128) -> CancelRecipeLoadInput {
    CancelRecipeLoadInput {
        code: MachineCode::parse("M1").unwrap(),
        request_id: LoadRequestId::from(uuid(id)),
    }
}

async fn run(
    context: AppContext,
    role: Role,
    input: CancelRecipeLoadInput,
) -> Result<CancelRecipeLoadOutput, AppError> {
    CancelRecipeLoad::new(context)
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

fn missing_of(result: Result<CancelRecipeLoadOutput, AppError>) -> Option<Missing> {
    match result.unwrap_err() {
        AppError::NotFound { entity } => Some(entity),
        _ => None,
    }
}

fn code_of(result: Result<CancelRecipeLoadOutput, AppError>) -> ErrorCode {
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

fn with_state(id: u128, state: LoadRequestState) -> LoadRequestRow {
    LoadRequestRow {
        state,
        claimed_by: Some(user(7)),
        claimed_at: Some(at(0)),
        result_deadline: Some(at(120)),
        ended_at: matches!(state, LoadRequestState::Expired).then(|| at(60)),
        released_by: matches!(state, LoadRequestState::Released).then(|| user(4)),
        released_at: matches!(state, LoadRequestState::Released).then(|| at(130)),
        ..pending(id, 101)
    }
}

#[test]
fn cancel_recipe_load_is_a_command_of_the_recipe_load_request_permission() {
    assert_eq!(
        <CancelRecipeLoad as UseCase>::OPERATION,
        Operation::CancelRecipeLoad
    );
}

#[tokio::test]
async fn cancel_recipe_load_checks_the_permission_before_any_read() {
    let fixture = world();
    fixture.seed_actors();
    fixture.store.seed_load_request(&pending(9, 101));
    let own_lines = fixture.store.journal().len();

    let result = run(fixture.context(), Role::ExportClient, input(9)).await;

    assert!(matches!(result, Err(AppError::Forbidden { .. })));
    assert_eq!(fixture.store.journal().len(), own_lines);
    assert_eq!(stored(&fixture, 9), pending(9, 101));
}

#[tokio::test]
async fn cancel_recipe_load_rule_5_cancels_a_pending_request_with_one_audit_entry() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));
    advance(&fixture, 30);
    let own_lines = fixture.store.journal().len();

    let output = run(fixture.context(), Role::Operator, input(9))
        .await
        .unwrap();

    let expected = LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(at(30)),
        ..pending(9, 101)
    };
    assert_eq!(output.request, expected);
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
            ("machine", LockMode::ForNoKeyUpdate),
            ("load_request", LockMode::ForUpdate),
        ]
    );
    let entries = fixture.store.audit_entries();
    assert_eq!(entries.len(), 1);
    let entry = entries.first().unwrap();
    assert_eq!(entry.action(), AuditAction::RecipeLoadCancelled);
    assert_eq!(entry.before().unwrap()["state"], Value::from("pending"));
    assert_eq!(entry.after().unwrap()["state"], Value::from("cancelled"));
    assert_eq!(entry.actor(), Some(user(4)));
}

#[tokio::test]
async fn cancel_recipe_load_cancels_a_request_one_second_before_the_claim_deadline() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));
    advance(&fixture, 59);

    let output = run(fixture.context(), Role::Operator, input(9))
        .await
        .unwrap();

    assert_eq!(output.request.state, LoadRequestState::Cancelled);
}

#[tokio::test]
async fn cancel_recipe_load_rule_3_refuses_a_claimed_request_with_lnk_006() {
    let fixture = world();
    let claimed = with_state(9, LoadRequestState::Claimed);
    fixture.store.seed_load_request(&claimed);

    let code = code_of(run(fixture.context(), Role::Operator, input(9)).await);

    assert_eq!(code, ErrorCode::LNK_006);
    assert_eq!(stored(&fixture, 9), claimed);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn cancel_recipe_load_rule_3_refuses_every_other_stored_state_with_lnk_006() {
    for state in [
        LoadRequestState::Succeeded,
        LoadRequestState::Failed,
        LoadRequestState::Expired,
        LoadRequestState::Released,
    ] {
        let fixture = world();
        fixture.store.seed_load_request(&with_state(9, state));

        let code = code_of(run(fixture.context(), Role::Operator, input(9)).await);

        assert_eq!(code, ErrorCode::LNK_006, "{state:?}");
        assert!(fixture.store.audit_entries().is_empty());
    }
}

#[tokio::test]
async fn cancel_recipe_load_rule_4_refuses_a_request_at_its_claim_deadline_with_lnk_005() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));
    advance(&fixture, 60);

    let code = code_of(run(fixture.context(), Role::Operator, input(9)).await);

    assert_eq!(code, ErrorCode::LNK_005);
    assert_eq!(stored(&fixture, 9), pending(9, 101));
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn cancel_recipe_load_rule_2_gives_success_for_a_repeated_cancel_and_writes_nothing() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));
    let first = run(fixture.context(), Role::Operator, input(9))
        .await
        .unwrap();
    advance(&fixture, 600);

    let second = run(fixture.context(), Role::Operator, input(9))
        .await
        .unwrap();

    assert_eq!(second.request, first.request);
    assert_eq!(stored(&fixture, 9), first.request);
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadCancelled]
    );
}

#[tokio::test]
async fn cancel_recipe_load_rule_1_refuses_a_request_of_another_machine_with_web_005() {
    let fixture = world();
    let other = LoadRequestRow {
        machine: mid(2),
        ..pending(9, 101)
    };
    fixture.store.seed_load_request(&other);

    let result = run(fixture.context(), Role::Operator, input(9)).await;

    assert_eq!(
        missing_of(result),
        Some(Missing::LoadRequest(LoadRequestId::from(uuid(9))))
    );
    assert_eq!(stored(&fixture, 9), other);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn cancel_recipe_load_rule_1_comes_before_rule_2() {
    let fixture = world();
    fixture.store.seed_load_request(&LoadRequestRow {
        machine: mid(2),
        state: LoadRequestState::Cancelled,
        ended_at: Some(at(0)),
        ..pending(9, 101)
    });

    let code = code_of(run(fixture.context(), Role::Operator, input(9)).await);

    assert_eq!(code, ErrorCode::WEB_005);
}

#[tokio::test]
async fn cancel_recipe_load_gives_web_005_for_an_unknown_request() {
    let fixture = world();

    let missing = missing_of(run(fixture.context(), Role::Operator, input(9)).await);

    assert_eq!(
        missing,
        Some(Missing::LoadRequest(LoadRequestId::from(uuid(9))))
    );
}

#[tokio::test]
async fn cancel_recipe_load_gives_web_005_for_an_unknown_machine_code() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));
    let unknown = CancelRecipeLoadInput {
        code: MachineCode::parse("M7").unwrap(),
        ..input(9)
    };

    let code = code_of(run(fixture.context(), Role::Operator, unknown).await);

    assert_eq!(code, ErrorCode::WEB_005);
    assert_eq!(stored(&fixture, 9), pending(9, 101));
}

#[tokio::test]
async fn cancel_recipe_load_gives_web_005_when_the_machine_is_archived_before_the_lock() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));
    let mut machine = machine_on(PlcPlatform::TwinCat3, 1, "M1");
    machine.archive(at(0), None).unwrap();
    let context = fixture.context_racing(move |store| store.seed_machine(&machine));

    let code = code_of(run(context, Role::Operator, input(9)).await);

    assert_eq!(code, ErrorCode::WEB_005);
    assert_eq!(stored(&fixture, 9), pending(9, 101));
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn cancel_recipe_load_result_holds_no_active_request_after_a_cancel() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));

    let output = run(fixture.context(), Role::Operator, input(9))
        .await
        .unwrap();

    assert_eq!(output.active, None);
}

#[tokio::test]
async fn cancel_recipe_load_result_holds_the_newer_active_request_of_a_repeated_cancel() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));
    run(fixture.context(), Role::Operator, input(9))
        .await
        .unwrap();
    let newer = pending(10, 101);
    fixture.store.seed_load_request(&newer);

    let output = run(fixture.context(), Role::Operator, input(9))
        .await
        .unwrap();

    assert_eq!(output.request.state, LoadRequestState::Cancelled);
    let active = output.active.unwrap();
    assert_eq!(active.request.row, newer);
    assert_eq!(active.request.state, EffectiveLoadRequestState::Pending);
    assert_eq!(active.reference, reference("R1"));
    assert_eq!(active.version_number, 1);
}

#[tokio::test]
async fn cancel_recipe_load_result_shows_a_claimed_request_past_its_result_deadline_as_unknown() {
    let fixture = world();
    fixture.store.seed_load_request(&LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(at(0)),
        ..pending(9, 101)
    });
    let claimed = with_state(10, LoadRequestState::Claimed);
    fixture.store.seed_load_request(&claimed);
    advance(&fixture, 121);

    let output = run(fixture.context(), Role::Operator, input(9))
        .await
        .unwrap();

    let active = output.active.unwrap();
    assert_eq!(active.request.row, claimed);
    assert_eq!(active.request.state, EffectiveLoadRequestState::Unknown);
    assert_eq!(active.reference, reference("R1"));
    assert_eq!(active.version_number, 1);
}

#[tokio::test]
async fn cancel_recipe_load_result_leaves_out_an_overdue_pending_request() {
    let fixture = world();
    fixture.store.seed_load_request(&LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(at(0)),
        ..pending(9, 101)
    });
    fixture.store.seed_load_request(&pending(10, 101));
    advance(&fixture, 60);

    let output = run(fixture.context(), Role::Operator, input(9))
        .await
        .unwrap();

    assert_eq!(output.active, None);
}
