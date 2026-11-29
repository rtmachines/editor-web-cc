//! Tests of `ReportLoadResult` (task 6.9 of `machine-link`, design D7 and D8).

use recipe_domain::audit::{AuditAction, AuditEntry};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{
    LoadFailureReason, LoadRequestId, LoadRequestState, VendorCode, WrittenExtent,
};
use recipe_domain::plant::PlcPlatform;
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use time::Duration as TimeDuration;

use super::request_tests::{pending, world};
use super::{ReportLoadResult, ReportLoadResultInput};
use crate::auth::Operation;
use crate::context::{AppContext, UseCase};
use crate::error::AppError;
use crate::memory::fixtures::{Fixture, actor, instant, machine_on, meta, user, uuid};
use crate::memory::{JournalEntry, LockMode};
use crate::ports::{LoadRequestRow, LoadResultBody, StoredOutcome};

/// The adapter account of the fixture: the `ExportClient` role.
const ADAPTER: Role = Role::ExportClient;

/// The result deadline of a claimed request, in seconds after the start of the fixture.
const RESULT_DEADLINE: i64 = 120;

/// The hash of the fixture request (`pending` stores 32 zero bytes).
fn right_hash() -> Sha256 {
    Sha256::from([0; 32])
}

fn wrong_hash(byte: u8) -> Sha256 {
    Sha256::from([byte; 32])
}

fn succeeded(hash: Sha256) -> LoadResultBody {
    LoadResultBody::Succeeded {
        content_sha256: hash,
    }
}

fn failed(reason: LoadFailureReason, written: WrittenExtent) -> LoadResultBody {
    LoadResultBody::Failed {
        reason,
        written,
        vendor_code: None,
    }
}

fn input(id: u128, body: LoadResultBody) -> ReportLoadResultInput {
    ReportLoadResultInput {
        request_id: LoadRequestId::from(uuid(id)),
        body,
    }
}

async fn run(
    context: AppContext,
    role: Role,
    input: ReportLoadResultInput,
) -> Result<LoadRequestRow, AppError> {
    ReportLoadResult::new(context)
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

fn code_of(result: Result<LoadRequestRow, AppError>) -> ErrorCode {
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

/// A request 9 of M1 in `state`, claimed by the adapter account (user 5) at the start.
fn claimed(state: LoadRequestState) -> LoadRequestRow {
    LoadRequestRow {
        state,
        claimed_by: Some(user(5)),
        claimed_at: Some(at(0)),
        result_deadline: Some(at(RESULT_DEADLINE)),
        ..pending(9, 101)
    }
}

/// A `released` request 9 that the adapter account claimed and a person released.
fn released() -> LoadRequestRow {
    LoadRequestRow {
        released_by: Some(user(1)),
        released_at: Some(at(RESULT_DEADLINE + 10)),
        ..claimed(LoadRequestState::Released)
    }
}

/// A world with the request `row` stored.
fn world_with(row: &LoadRequestRow) -> Fixture {
    let fixture = world();
    fixture.store.seed_load_request(row);
    fixture
}

#[test]
fn report_load_result_is_a_command_of_the_machine_link_report_permission() {
    assert_eq!(
        <ReportLoadResult as UseCase>::OPERATION,
        Operation::ReportLoadResult
    );
}

#[tokio::test]
async fn report_load_result_checks_the_permission_before_any_read() {
    let row = claimed(LoadRequestState::Claimed);
    let fixture = world_with(&row);
    let own_lines = fixture.store.journal().len();

    for role in [Role::Operator, Role::ProcessEngineer] {
        let result = run(fixture.context(), role, input(9, succeeded(right_hash()))).await;
        assert!(
            matches!(result, Err(AppError::Forbidden { .. })),
            "{role:?}"
        );
    }

    assert_eq!(fixture.store.journal().len(), own_lines);
    assert_eq!(stored(&fixture, 9), row);
}

#[tokio::test]
async fn report_load_result_rule_4_stores_a_success_with_the_right_hash() {
    let row = claimed(LoadRequestState::Claimed);
    let fixture = world_with(&row);
    advance(&fixture, 30);
    let own_lines = fixture.store.journal().len();
    let body = succeeded(right_hash());

    let result = run(fixture.context(), ADAPTER, input(9, body))
        .await
        .unwrap();

    let expected = LoadRequestRow {
        state: LoadRequestState::Succeeded,
        reported_at: Some(at(30)),
        received: Some(body),
        outcome: Some(StoredOutcome::Succeeded),
        ..row
    };
    assert_eq!(result, expected);
    assert_eq!(stored(&fixture, 9), expected);
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadSucceeded]
    );
    let entries = fixture.store.audit_entries();
    let entry = entries.first().unwrap();
    assert_eq!(entry.actor(), Some(user(5)));
    assert_eq!(entry.before().unwrap()["state"], Value::from("claimed"));
    assert_eq!(entry.after().unwrap()["state"], Value::from("succeeded"));
    assert_eq!(entry.after().unwrap()["reason"], Value::Null);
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
    assert_eq!(locks, vec![("load_request", LockMode::ForUpdate)]);
}

#[tokio::test]
async fn report_load_result_rule_4_applies_after_the_result_deadline() {
    let row = claimed(LoadRequestState::Claimed);
    let fixture = world_with(&row);
    advance(&fixture, RESULT_DEADLINE + 500);

    let result = run(
        fixture.context(),
        ADAPTER,
        input(9, succeeded(right_hash())),
    )
    .await
    .unwrap();

    assert_eq!(result.state, LoadRequestState::Succeeded);
    assert_eq!(result.reported_at, Some(at(RESULT_DEADLINE + 500)));
}

#[tokio::test]
async fn report_load_result_rule_4_stores_a_failure_with_its_reason_written_and_vendor_code() {
    let row = claimed(LoadRequestState::Claimed);
    let fixture = world_with(&row);
    let body = LoadResultBody::Failed {
        reason: LoadFailureReason::InterlockRefused,
        written: WrittenExtent::Partial,
        vendor_code: Some(VendorCode::parse(1793).unwrap()),
    };

    let result = run(fixture.context(), ADAPTER, input(9, body))
        .await
        .unwrap();

    assert_eq!(result.state, LoadRequestState::Failed);
    assert_eq!(result.received, Some(body));
    assert_eq!(
        result.outcome,
        Some(StoredOutcome::Failed {
            reason: LoadFailureReason::InterlockRefused,
            written: WrittenExtent::Partial,
        })
    );
    assert_eq!(audit_actions(&fixture), vec![AuditAction::RecipeLoadFailed]);
    let entries = fixture.store.audit_entries();
    let after = entries.first().unwrap().after().unwrap();
    assert_eq!(after["reason"], Value::from("interlock_refused"));
    assert_eq!(after["written"], Value::from("partial"));
    assert_eq!(after["vendor_code"], Value::from(1793));
}

#[tokio::test]
async fn report_load_result_stores_written_unknown() {
    let fixture = world_with(&claimed(LoadRequestState::Claimed));
    let body = failed(LoadFailureReason::AdapterRestarted, WrittenExtent::Unknown);

    let result = run(fixture.context(), ADAPTER, input(9, body))
        .await
        .unwrap();

    assert_eq!(result.state, LoadRequestState::Failed);
    assert_eq!(
        result.outcome,
        Some(StoredOutcome::Failed {
            reason: LoadFailureReason::AdapterRestarted,
            written: WrittenExtent::Unknown,
        })
    );
    let entries = fixture.store.audit_entries();
    let after = entries.first().unwrap().after().unwrap();
    assert_eq!(after["written"], Value::from("unknown"));
}

#[tokio::test]
async fn report_load_result_hash_mismatch_stores_failed_with_written_all_and_the_received_hash() {
    let row = claimed(LoadRequestState::Claimed);
    let fixture = world_with(&row);
    let body = succeeded(wrong_hash(7));

    let result = run(fixture.context(), ADAPTER, input(9, body))
        .await
        .unwrap();

    assert_eq!(result.state, LoadRequestState::Failed);
    assert_eq!(result.received, Some(body));
    assert_eq!(
        result.outcome,
        Some(StoredOutcome::Failed {
            reason: LoadFailureReason::HashMismatch,
            written: WrittenExtent::All,
        })
    );
    assert_eq!(audit_actions(&fixture), vec![AuditAction::RecipeLoadFailed]);
    let entries = fixture.store.audit_entries();
    let entry = entries.first().unwrap();
    let before = entry.before().unwrap();
    assert_eq!(before["state"], Value::from("claimed"));
    assert_eq!(before["claimed_by"], Value::from(user(5).to_string()));
    assert!(before["claimed_at"].is_string());
    assert!(before["result_deadline"].is_string());
    assert_eq!(
        before["content_sha256"],
        Value::from(right_hash().to_string())
    );
    assert_eq!(before["received_sha256"], Value::Null);
    let after = entry.after().unwrap();
    assert_eq!(after["state"], Value::from("failed"));
    assert_eq!(after["reason"], Value::from("hash_mismatch"));
    assert_eq!(after["written"], Value::from("all"));
    assert_eq!(after["received_outcome"], Value::from("succeeded"));
    assert_eq!(
        after["received_sha256"],
        Value::from(wrong_hash(7).to_string())
    );
}

#[tokio::test]
async fn report_load_result_rule_1_refuses_a_request_that_was_never_claimed() {
    for state in [
        LoadRequestState::Pending,
        LoadRequestState::Cancelled,
        LoadRequestState::Expired,
    ] {
        let row = LoadRequestRow {
            state,
            ..pending(9, 101)
        };
        let fixture = world_with(&row);

        let code = code_of(
            run(
                fixture.context(),
                ADAPTER,
                input(9, succeeded(right_hash())),
            )
            .await,
        );

        assert_eq!(code, ErrorCode::LNK_008, "{state:?}");
        assert_eq!(stored(&fixture, 9), row);
        assert!(fixture.store.audit_entries().is_empty());
    }
}

#[tokio::test]
async fn report_load_result_rule_1_refuses_a_pending_request_after_its_claim_deadline() {
    let row = pending(9, 101);
    let fixture = world_with(&row);
    advance(&fixture, 500);

    let code = code_of(
        run(
            fixture.context(),
            ADAPTER,
            input(9, succeeded(right_hash())),
        )
        .await,
    );

    assert_eq!(code, ErrorCode::LNK_008);
    assert_eq!(stored(&fixture, 9), row);
}

#[tokio::test]
async fn report_load_result_rule_2_refuses_a_request_of_another_account() {
    for state in [
        LoadRequestState::Claimed,
        LoadRequestState::Released,
        LoadRequestState::Succeeded,
        LoadRequestState::Failed,
    ] {
        let row = LoadRequestRow {
            claimed_by: Some(user(1)),
            ..claimed(state)
        };
        let fixture = world_with(&row);

        let code = code_of(
            run(
                fixture.context(),
                ADAPTER,
                input(9, succeeded(right_hash())),
            )
            .await,
        );

        assert_eq!(code, ErrorCode::LNK_013, "{state:?}");
        assert_eq!(stored(&fixture, 9), row);
        assert!(fixture.store.audit_entries().is_empty());
    }
}

#[tokio::test]
async fn report_load_result_rule_4_applies_a_late_result_after_a_release() {
    let row = released();
    let fixture = world_with(&row);
    advance(&fixture, RESULT_DEADLINE + 60);

    let result = run(
        fixture.context(),
        ADAPTER,
        input(9, succeeded(right_hash())),
    )
    .await
    .unwrap();

    let expected = LoadRequestRow {
        state: LoadRequestState::Succeeded,
        reported_at: Some(at(RESULT_DEADLINE + 60)),
        received: Some(succeeded(right_hash())),
        outcome: Some(StoredOutcome::Succeeded),
        ..row
    };
    assert_eq!(result, expected);
    assert_eq!(stored(&fixture, 9), expected);
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadSucceeded]
    );
    let entries = fixture.store.audit_entries();
    let before = entries.first().unwrap().before().unwrap();
    assert_eq!(before["state"], Value::from("released"));
    assert_eq!(before["released_by"], Value::from(user(1).to_string()));
}

#[tokio::test]
async fn report_load_result_rule_4_applies_a_late_result_on_an_archived_machine_without_a_machine_lock()
 {
    let fixture = world_with(&released());
    let mut machine = machine_on(PlcPlatform::TwinCat3, 1, "M1");
    machine.archive(at(0), None).unwrap();
    fixture.store.seed_machine(&machine);
    let own_lines = fixture.store.journal().len();

    let result = run(
        fixture.context(),
        ADAPTER,
        input(
            9,
            failed(LoadFailureReason::WriteFailed, WrittenExtent::Partial),
        ),
    )
    .await
    .unwrap();

    assert_eq!(result.state, LoadRequestState::Failed);
    assert_eq!(stored(&fixture, 9).state, LoadRequestState::Failed);
    assert_eq!(audit_actions(&fixture), vec![AuditAction::RecipeLoadFailed]);
    let tables: Vec<_> = fixture
        .store
        .journal()
        .into_iter()
        .skip(own_lines)
        .filter_map(|line| match line {
            JournalEntry::Lock(lock) => Some(lock.table),
            JournalEntry::Begin(_) => None,
        })
        .collect();
    assert_eq!(tables, vec!["load_request"]);
}

#[tokio::test]
async fn report_load_result_rule_3_gives_the_stored_outcome_for_a_repeated_result() {
    let fixture = world_with(&claimed(LoadRequestState::Claimed));
    let body = succeeded(right_hash());
    let first = run(fixture.context(), ADAPTER, input(9, body))
        .await
        .unwrap();
    advance(&fixture, 400);

    let second = run(fixture.context(), ADAPTER, input(9, body))
        .await
        .unwrap();

    assert_eq!(second, first);
    assert_eq!(stored(&fixture, 9), first);
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadSucceeded]
    );
}

#[tokio::test]
async fn report_load_result_rule_3_compares_with_the_received_body_not_the_stored_outcome() {
    let fixture = world_with(&claimed(LoadRequestState::Claimed));
    let body = succeeded(wrong_hash(7));
    let first = run(fixture.context(), ADAPTER, input(9, body))
        .await
        .unwrap();

    let second = run(fixture.context(), ADAPTER, input(9, body))
        .await
        .unwrap();

    assert_eq!(second, first);
    assert_eq!(second.state, LoadRequestState::Failed);
    assert_eq!(audit_actions(&fixture), vec![AuditAction::RecipeLoadFailed]);
}

#[tokio::test]
async fn report_load_result_rule_3_refuses_a_different_second_result() {
    let fixture = world_with(&claimed(LoadRequestState::Claimed));
    let first = run(
        fixture.context(),
        ADAPTER,
        input(9, succeeded(right_hash())),
    )
    .await
    .unwrap();

    let different = [
        failed(LoadFailureReason::Other, WrittenExtent::None),
        succeeded(wrong_hash(7)),
    ];
    for body in different {
        let code = code_of(run(fixture.context(), ADAPTER, input(9, body)).await);

        assert_eq!(code, ErrorCode::LNK_007, "{body:?}");
    }

    assert_eq!(stored(&fixture, 9), first);
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadSucceeded]
    );
}

#[tokio::test]
async fn report_load_result_rule_3_refuses_a_second_wrong_hash_that_differs_from_the_first() {
    let fixture = world_with(&claimed(LoadRequestState::Claimed));
    let first = run(
        fixture.context(),
        ADAPTER,
        input(9, succeeded(wrong_hash(7))),
    )
    .await
    .unwrap();

    let code = code_of(
        run(
            fixture.context(),
            ADAPTER,
            input(9, succeeded(wrong_hash(8))),
        )
        .await,
    );

    assert_eq!(code, ErrorCode::LNK_007);
    assert_eq!(stored(&fixture, 9), first);
    assert_eq!(audit_actions(&fixture), vec![AuditAction::RecipeLoadFailed]);
}

#[tokio::test]
async fn report_load_result_rule_3_refuses_a_failure_that_differs_only_in_the_vendor_code() {
    let fixture = world_with(&claimed(LoadRequestState::Claimed));
    let with_code = |code: i128| LoadResultBody::Failed {
        reason: LoadFailureReason::WriteFailed,
        written: WrittenExtent::Unknown,
        vendor_code: Some(VendorCode::parse(code).unwrap()),
    };
    run(fixture.context(), ADAPTER, input(9, with_code(1)))
        .await
        .unwrap();

    let code = code_of(run(fixture.context(), ADAPTER, input(9, with_code(2))).await);

    assert_eq!(code, ErrorCode::LNK_007);
}

#[tokio::test]
async fn report_load_result_rule_2_comes_before_rule_3() {
    let row = LoadRequestRow {
        claimed_by: Some(user(1)),
        received: Some(succeeded(right_hash())),
        outcome: Some(StoredOutcome::Succeeded),
        reported_at: Some(at(10)),
        ..claimed(LoadRequestState::Succeeded)
    };
    let fixture = world_with(&row);

    let code = code_of(
        run(
            fixture.context(),
            ADAPTER,
            input(9, succeeded(right_hash())),
        )
        .await,
    );

    assert_eq!(code, ErrorCode::LNK_013);
}

#[tokio::test]
async fn report_load_result_gives_lnk_004_for_an_unknown_request_and_takes_no_lock() {
    let fixture = world();
    let own_lines = fixture.store.journal().len();

    let code = code_of(
        run(
            fixture.context(),
            ADAPTER,
            input(9, succeeded(right_hash())),
        )
        .await,
    );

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
