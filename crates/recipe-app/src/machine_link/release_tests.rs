//! Tests of `ReleaseRecipeLoad` (task 6.7 of `machine-link`, design D7 and D10).

use recipe_domain::audit::{AuditAction, AuditEntry};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{EffectiveLoadRequestState, LoadRequestId, LoadRequestState};
use recipe_domain::plant::{MachineCode, PlcPlatform};
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use time::Duration as TimeDuration;

use super::request_tests::{pending, world};
use super::{ReleaseRecipeLoad, ReleaseRecipeLoadInput, ReleaseRecipeLoadOutput};
use crate::auth::Operation;
use crate::context::{AppContext, UseCase};
use crate::error::{AppError, Missing};
use crate::memory::fixtures::{
    Fixture, actor, instant, machine_on, meta, mid, reference, user, uuid,
};
use crate::memory::{JournalEntry, LockMode};
use crate::ports::LoadRequestRow;

/// The result deadline of `claimed`, in seconds after the start of the fixture.
const RESULT_DEADLINE: i64 = 120;

fn input(id: u128) -> ReleaseRecipeLoadInput {
    ReleaseRecipeLoadInput {
        code: MachineCode::parse("M1").unwrap(),
        request_id: LoadRequestId::from(uuid(id)),
    }
}

async fn run(
    context: AppContext,
    role: Role,
    input: ReleaseRecipeLoadInput,
) -> Result<ReleaseRecipeLoadOutput, AppError> {
    ReleaseRecipeLoad::new(context)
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

fn missing_of(result: Result<ReleaseRecipeLoadOutput, AppError>) -> Option<Missing> {
    match result.unwrap_err() {
        AppError::NotFound { entity } => Some(entity),
        _ => None,
    }
}

fn code_of(result: Result<ReleaseRecipeLoadOutput, AppError>) -> ErrorCode {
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

/// A request of M1 in `state`, claimed by user 7 at the start. Its result deadline is 120 s.
fn with_state(id: u128, state: LoadRequestState) -> LoadRequestRow {
    LoadRequestRow {
        state,
        claimed_by: Some(user(7)),
        claimed_at: Some(at(0)),
        result_deadline: Some(at(RESULT_DEADLINE)),
        ended_at: matches!(state, LoadRequestState::Expired).then(|| at(60)),
        released_by: matches!(state, LoadRequestState::Released).then(|| user(4)),
        released_at: matches!(state, LoadRequestState::Released).then(|| at(130)),
        ..pending(id, 101)
    }
}

/// A `claimed` request of M1 whose result deadline is reached, with the clock set to `now`.
fn unknown_world(now: i64) -> (Fixture, LoadRequestRow) {
    let fixture = world();
    // The release writes its actor into the foreign key `released_by`.
    fixture.seed_actors();
    let claimed = with_state(9, LoadRequestState::Claimed);
    fixture.store.seed_load_request(&claimed);
    advance(&fixture, now);
    (fixture, claimed)
}

#[test]
fn release_recipe_load_is_a_command_of_the_recipe_load_request_permission() {
    assert_eq!(
        <ReleaseRecipeLoad as UseCase>::OPERATION,
        Operation::ReleaseRecipeLoad
    );
}

#[tokio::test]
async fn release_recipe_load_checks_the_permission_before_any_read() {
    let (fixture, claimed) = unknown_world(RESULT_DEADLINE);
    let own_lines = fixture.store.journal().len();

    let result = run(fixture.context(), Role::ExportClient, input(9)).await;

    assert!(matches!(result, Err(AppError::Forbidden { .. })));
    assert_eq!(fixture.store.journal().len(), own_lines);
    assert_eq!(stored(&fixture, 9), claimed);
}

#[tokio::test]
async fn release_recipe_load_rule_4_releases_an_unknown_request_at_its_result_deadline() {
    let (fixture, claimed) = unknown_world(RESULT_DEADLINE);
    let own_lines = fixture.store.journal().len();

    let output = run(fixture.context(), Role::Administrator, input(9))
        .await
        .unwrap();

    let expected = LoadRequestRow {
        state: LoadRequestState::Released,
        released_by: Some(user(1)),
        released_at: Some(at(RESULT_DEADLINE)),
        ..claimed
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
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadReleased]
    );
}

#[tokio::test]
async fn release_recipe_load_entry_holds_the_full_claimed_row_and_the_full_released_row() {
    let (fixture, _) = unknown_world(RESULT_DEADLINE + 5);

    run(fixture.context(), Role::Administrator, input(9))
        .await
        .unwrap();

    let entries = fixture.store.audit_entries();
    let entry = entries.first().unwrap();
    assert_eq!(entry.actor(), Some(user(1)));
    let before = entry.before().unwrap();
    let after = entry.after().unwrap();
    assert_eq!(before["state"], Value::from("claimed"));
    assert_eq!(before["claimed_by"], Value::from(user(7).to_string()));
    assert!(before["claimed_at"].is_string());
    assert!(before["result_deadline"].is_string());
    assert_eq!(before["released_by"], Value::Null);
    assert_eq!(before["released_at"], Value::Null);
    assert_eq!(after["state"], Value::from("released"));
    assert_eq!(after["claimed_by"], before["claimed_by"]);
    assert_eq!(after["result_deadline"], before["result_deadline"]);
    assert_eq!(after["released_by"], Value::from(user(1).to_string()));
    assert!(after["released_at"].is_string());
    assert_ne!(after["released_at"], before["released_at"]);
}

#[tokio::test]
async fn release_recipe_load_rule_3_refuses_a_claimed_request_before_its_result_deadline() {
    let (fixture, claimed) = unknown_world(RESULT_DEADLINE - 1);

    let code = code_of(run(fixture.context(), Role::Administrator, input(9)).await);

    assert_eq!(code, ErrorCode::LNK_017);
    assert_eq!(stored(&fixture, 9), claimed);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn release_recipe_load_rule_3_refuses_every_effective_state_other_than_unknown() {
    for state in [
        LoadRequestState::Pending,
        LoadRequestState::Succeeded,
        LoadRequestState::Failed,
        LoadRequestState::Cancelled,
        LoadRequestState::Expired,
    ] {
        let fixture = world();
        let row = LoadRequestRow {
            released_by: None,
            released_at: None,
            ..with_state(9, state)
        };
        fixture.store.seed_load_request(&row);
        advance(&fixture, RESULT_DEADLINE + 1);

        let code = code_of(run(fixture.context(), Role::Administrator, input(9)).await);

        assert_eq!(code, ErrorCode::LNK_017, "{state:?}");
        assert_eq!(stored(&fixture, 9), row);
        assert!(fixture.store.audit_entries().is_empty());
    }
}

#[tokio::test]
async fn release_recipe_load_rule_2_gives_success_for_a_repeated_release_and_writes_nothing() {
    let (fixture, _) = unknown_world(RESULT_DEADLINE);
    let first = run(fixture.context(), Role::Administrator, input(9))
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
        vec![AuditAction::RecipeLoadReleased]
    );
}

#[tokio::test]
async fn release_recipe_load_rule_2_gives_success_after_a_late_result_and_a_newer_pending_request()
{
    let (fixture, _) = unknown_world(RESULT_DEADLINE);
    let first = run(fixture.context(), Role::Administrator, input(9))
        .await
        .unwrap();
    // The answer is lost. The adapter then sends a late result: the row keeps `released_at`.
    let late = LoadRequestRow {
        state: LoadRequestState::Succeeded,
        reported_at: Some(at(RESULT_DEADLINE + 30)),
        ..first.request
    };
    fixture.store.seed_load_request(&late);
    let newer = LoadRequestRow {
        claim_deadline: at(1000),
        ..pending(10, 101)
    };
    fixture.store.seed_load_request(&newer);
    advance(&fixture, 200);

    let output = run(fixture.context(), Role::Administrator, input(9))
        .await
        .unwrap();

    assert_eq!(output.request, late);
    assert_eq!(stored(&fixture, 9), late);
    let active = output.active.unwrap();
    assert_eq!(active.request.row, newer);
    assert_eq!(active.request.state, EffectiveLoadRequestState::Pending);
    assert_eq!(active.reference, reference("R1"));
    assert_eq!(active.version_number, 1);
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadReleased]
    );
}

#[tokio::test]
async fn release_recipe_load_rule_1_refuses_a_request_of_another_machine_with_web_005() {
    let fixture = world();
    let other = LoadRequestRow {
        machine: mid(2),
        ..with_state(9, LoadRequestState::Claimed)
    };
    fixture.store.seed_load_request(&other);
    advance(&fixture, RESULT_DEADLINE);

    let result = run(fixture.context(), Role::Administrator, input(9)).await;

    assert_eq!(
        missing_of(result),
        Some(Missing::LoadRequest(LoadRequestId::from(uuid(9))))
    );
    assert_eq!(stored(&fixture, 9), other);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn release_recipe_load_rule_1_comes_before_rule_2() {
    let fixture = world();
    fixture.store.seed_load_request(&LoadRequestRow {
        machine: mid(2),
        ..with_state(9, LoadRequestState::Released)
    });

    let code = code_of(run(fixture.context(), Role::Administrator, input(9)).await);

    assert_eq!(code, ErrorCode::WEB_005);
}

#[tokio::test]
async fn release_recipe_load_gives_web_005_for_an_unknown_request() {
    let fixture = world();

    let missing = missing_of(run(fixture.context(), Role::Administrator, input(9)).await);

    assert_eq!(
        missing,
        Some(Missing::LoadRequest(LoadRequestId::from(uuid(9))))
    );
}

#[tokio::test]
async fn release_recipe_load_gives_web_005_for_an_unknown_machine_code() {
    let (fixture, claimed) = unknown_world(RESULT_DEADLINE);
    let unknown = ReleaseRecipeLoadInput {
        code: MachineCode::parse("M7").unwrap(),
        ..input(9)
    };

    let code = code_of(run(fixture.context(), Role::Administrator, unknown).await);

    assert_eq!(code, ErrorCode::WEB_005);
    assert_eq!(stored(&fixture, 9), claimed);
}

#[tokio::test]
async fn release_recipe_load_gives_web_005_when_the_machine_is_archived_before_the_lock() {
    let (fixture, claimed) = unknown_world(RESULT_DEADLINE);
    let mut machine = machine_on(PlcPlatform::TwinCat3, 1, "M1");
    machine.archive(at(0), None).unwrap();
    let context = fixture.context_racing(move |store| store.seed_machine(&machine));

    let code = code_of(run(context, Role::Administrator, input(9)).await);

    assert_eq!(code, ErrorCode::WEB_005);
    assert_eq!(stored(&fixture, 9), claimed);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn release_recipe_load_result_holds_no_active_request_after_a_release() {
    let (fixture, _) = unknown_world(RESULT_DEADLINE);

    let output = run(fixture.context(), Role::Administrator, input(9))
        .await
        .unwrap();

    assert_eq!(output.active, None);
}
