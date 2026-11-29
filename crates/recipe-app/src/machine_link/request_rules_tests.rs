//! Tests of the rule order of `RequestRecipeLoad` (task 6.5 of `machine-link`, design D7).

use std::time::Duration;

use recipe_domain::audit::AuditAction;
use recipe_domain::audit::AuditEntry;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{
    AdapterRunId, EffectiveLoadRequestState, LoadRequestId, LoadRequestState, MachineState,
    ReportSeq,
};
use recipe_domain::plant::MachineCode;
use recipe_domain::recipe::VersionState;
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use time::Duration as TimeDuration;

use super::request_tests::{input, pending, use_case, world};
use super::{RequestPolicy, RequestRecipeLoadInput};
use crate::error::AppError;
use crate::memory::fixtures::{
    Fixture, actor, instant, machine_on, meta, mid, recipe_with, user, utf8_machine, uuid,
};
use crate::memory::{JournalEntry, LockMode, MemoryStore};
use crate::ports::{LinkPolicy, LoadRequestRow, MachineLinkStore as _, StatusEntry, StatusReport};

const RELIABILITY_DOC: &str = include_str!("../../../../docs/architecture/reliability.md");

pub(super) async fn run(
    context: crate::context::AppContext,
    role: Role,
    input: RequestRecipeLoadInput,
) -> Result<LoadRequestRow, AppError> {
    use_case(context)
        .execute(&actor(role), &meta(), input)
        .await
        .map(|request| request.request.row)
}

/// Store a status report of M1 at the current time of the clock.
pub(super) async fn report_state(fixture: &Fixture, state: MachineState) {
    let report = StatusReport {
        account: user(7),
        run_id: AdapterRunId::from(uuid(1)),
        seq: ReportSeq::parse(0).unwrap(),
        entries: vec![StatusEntry {
            machine: MachineCode::parse("M1").unwrap(),
            state,
            loaded: None,
            claim: None,
        }],
    };
    fixture
        .store
        .record(&report, &LinkPolicy::default())
        .await
        .unwrap();
}

async fn ready_world() -> Fixture {
    let fixture = world();
    // The adapter checks the foreign key `load_request.requested_by`, so the requester must exist.
    fixture.seed_actors();
    report_state(&fixture, MachineState::ReadyForChangeover).await;
    fixture
}

fn at(seconds: i64) -> Timestamp {
    Timestamp::from(
        instant()
            .checked_add(TimeDuration::seconds(seconds))
            .unwrap(),
    )
}

pub(super) fn advance(fixture: &Fixture, seconds: i64) {
    fixture.clock.advance(TimeDuration::seconds(seconds));
}

fn code_of(result: Result<LoadRequestRow, AppError>) -> ErrorCode {
    result.unwrap_err().code()
}

pub(super) fn rows(fixture: &Fixture) -> Vec<LoadRequestRow> {
    let mut rows: Vec<LoadRequestRow> = fixture
        .store
        .state()
        .load_requests
        .values()
        .cloned()
        .collect();
    rows.sort_by_key(|row| row.id.to_string());
    rows
}

/// A `claimed` request of M1 with the given result deadline.
fn claimed(id: u128, result_deadline: Timestamp) -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Claimed,
        claimed_by: Some(user(7)),
        claimed_at: Some(at(0)),
        result_deadline: Some(result_deadline),
        ..pending(id, 101)
    }
}

fn locks_taken(store: &MemoryStore, skip: usize) -> Vec<(&'static str, LockMode)> {
    store
        .journal()
        .into_iter()
        .skip(skip)
        .filter_map(|line| match line {
            JournalEntry::Lock(lock) => Some((lock.table, lock.mode)),
            JournalEntry::Begin(_) => None,
        })
        .collect()
}

fn audit_actions(fixture: &Fixture) -> Vec<AuditAction> {
    fixture
        .store
        .audit_entries()
        .iter()
        .map(AuditEntry::action)
        .collect()
}

#[tokio::test]
async fn request_recipe_load_checks_the_permission_before_any_read() {
    let fixture = ready_world().await;
    fixture.seed_actors();
    let own_lines = fixture.store.journal().len();

    let result = run(fixture.context(), Role::ExportClient, input(1, 9)).await;

    assert!(matches!(result, Err(AppError::Forbidden { .. })));
    assert_eq!(fixture.store.journal().len(), own_lines);
    assert!(rows(&fixture).is_empty());
    assert!(audit_actions(&fixture).is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_7_stores_a_pending_request_and_one_audit_entry() {
    let fixture = ready_world().await;
    let own_lines = fixture.store.journal().len();

    let row = run(fixture.context(), Role::Operator, input(1, 9))
        .await
        .unwrap();

    assert_eq!(row.id, LoadRequestId::from(uuid(9)));
    assert_eq!(row.machine, mid(1));
    assert_eq!(row.state, LoadRequestState::Pending);
    assert_eq!(row.requested_by, user(4));
    assert_eq!(row.requested_at, at(0));
    assert_eq!(row.claim_deadline, at(60));
    assert_eq!(row.content_sha256, Sha256::from([0; 32]));
    assert_eq!(rows(&fixture), vec![row]);
    assert_eq!(
        locks_taken(&fixture.store, own_lines),
        vec![
            ("machine", LockMode::ForNoKeyUpdate),
            ("recipe", LockMode::ForKeyShare),
            ("recipe_version", LockMode::ForShare),
        ]
    );
    let entries = fixture.store.audit_entries();
    assert_eq!(entries.len(), 1);
    let entry = entries.first().unwrap();
    assert_eq!(entry.action(), AuditAction::RecipeLoadRequested);
    assert_eq!(entry.before(), None);
    assert_eq!(entry.after().unwrap()["state"], Value::from("pending"));
    assert_eq!(entry.actor(), Some(user(4)));
}

#[tokio::test]
async fn request_recipe_load_rule_1_gives_the_stored_request_of_a_retry_and_writes_nothing() {
    let fixture = ready_world().await;
    let first = run(fixture.context(), Role::Operator, input(1, 9))
        .await
        .unwrap();
    let own_lines = fixture.store.journal().len();

    let second = run(fixture.context(), Role::Operator, input(1, 9))
        .await
        .unwrap();

    assert_eq!(second, first);
    assert_eq!(
        audit_actions(&fixture),
        vec![AuditAction::RecipeLoadRequested]
    );
    assert!(locks_taken(&fixture.store, own_lines).is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_1_names_the_stored_state_of_a_finished_request() {
    let fixture = world();
    let stored = LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(at(0)),
        ..pending(9, 101)
    };
    fixture.store.seed_load_request(&stored);

    let answer = run(fixture.context(), Role::Operator, input(1, 9))
        .await
        .unwrap();

    assert_eq!(answer, stored);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_1_names_expired_for_a_pending_request_past_its_claim_deadline() {
    let fixture = world();
    let stored = pending(9, 101);
    fixture.store.seed_load_request(&stored);
    advance(&fixture, 60);

    let answer = use_case(fixture.context())
        .execute(&actor(Role::Operator), &meta(), input(1, 9))
        .await
        .unwrap();

    assert_eq!(answer.request.state, EffectiveLoadRequestState::Expired);
    assert_eq!(answer.request.row, stored);
    assert_eq!(rows(&fixture), vec![stored]);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_1_names_pending_for_a_pending_request_before_its_deadline() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));
    advance(&fixture, 59);

    let answer = use_case(fixture.context())
        .execute(&actor(Role::Operator), &meta(), input(1, 9))
        .await
        .unwrap();

    assert_eq!(answer.request.state, EffectiveLoadRequestState::Pending);
}

#[tokio::test]
async fn request_recipe_load_rule_1_names_unknown_for_a_claimed_request_past_its_result_deadline() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(9, at(120)));
    advance(&fixture, 119);
    let before = use_case(fixture.context())
        .execute(&actor(Role::Operator), &meta(), input(1, 9))
        .await
        .unwrap();
    advance(&fixture, 1);

    let after = use_case(fixture.context())
        .execute(&actor(Role::Operator), &meta(), input(1, 9))
        .await
        .unwrap();

    assert_eq!(before.request.state, EffectiveLoadRequestState::Claimed);
    assert_eq!(after.request.state, EffectiveLoadRequestState::Unknown);
    assert_eq!(after.request.row.state, LoadRequestState::Claimed);
}

#[tokio::test]
async fn request_recipe_load_answer_of_a_new_request_names_the_code_of_the_machine() {
    let fixture = ready_world().await;

    let answer = use_case(fixture.context())
        .execute(&actor(Role::Operator), &meta(), input(1, 9))
        .await
        .unwrap();

    assert_eq!(answer.machine, MachineCode::parse("M1").unwrap());
}

#[tokio::test]
async fn request_recipe_load_answer_of_a_known_id_names_the_code_of_the_machine() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));

    let answer = use_case(fixture.context())
        .execute(&actor(Role::Operator), &meta(), input(1, 9))
        .await
        .unwrap();

    assert_eq!(answer.machine, MachineCode::parse("M1").unwrap());
}

#[tokio::test]
async fn request_recipe_load_gives_pending_for_a_new_request() {
    let fixture = ready_world().await;

    let answer = use_case(fixture.context())
        .execute(&actor(Role::Operator), &meta(), input(1, 9))
        .await
        .unwrap();

    assert_eq!(answer.request.state, EffectiveLoadRequestState::Pending);
    assert_eq!(rows(&fixture), vec![answer.request.row]);
}

#[tokio::test]
async fn request_recipe_load_rule_2_gives_lnk_018_for_an_id_with_another_version() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 102));

    let code = code_of(run(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_018);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_3_gives_plt_010_for_an_archived_machine() {
    let fixture = ready_world().await;
    let mut machine = machine_on(recipe_domain::plant::PlcPlatform::TwinCat3, 1, "M1");
    machine.archive(at(0), None).unwrap();
    let context = fixture.context_racing(move |store| store.seed_machine(&machine));

    let code = code_of(run(context, Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::PLT_010);
    assert!(rows(&fixture).is_empty());
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_3_gives_lnk_014_for_a_draft_before_the_link_rules() {
    let fixture = world();

    let code = code_of(run(fixture.context(), Role::Operator, input(2, 9)).await);

    assert_eq!(code, ErrorCode::LNK_014);
    assert!(rows(&fixture).is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_3_gives_lnk_014_for_a_version_that_lost_its_approval() {
    let fixture = ready_world().await;
    let retired = recipe_with(
        (1, 1),
        "R1",
        &[(101, VersionState::Retired), (102, VersionState::LiveDraft)],
    );
    let context = fixture.context_racing(move |store| {
        store.seed_recipe(
            &retired,
            recipe_domain::plant::PlcPlatform::TwinCat3,
            user(2),
        );
    });

    let code = code_of(run(context, Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_014);
    assert!(rows(&fixture).is_empty());
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_3_gives_lnk_014_when_the_precheck_ran_before_the_approval() {
    let fixture = ready_world().await;
    let approved = recipe_with(
        (1, 1),
        "R1",
        &[(101, VersionState::Retired), (102, VersionState::Approved)],
    );
    let context = fixture.context_racing(move |store| {
        store.seed_recipe(
            &approved,
            recipe_domain::plant::PlcPlatform::TwinCat3,
            user(2),
        );
    });

    let code = code_of(run(context, Role::Operator, input(2, 9)).await);

    assert_eq!(code, ErrorCode::LNK_014);
    assert!(rows(&fixture).is_empty());
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_4_gives_lnk_015_before_the_link_rules() {
    let fixture = Fixture::new();
    let machine = utf8_machine(1, "M1");
    fixture.store.seed_machine(&machine);
    let recipe = recipe_with((1, 1), "R1", &[(101, VersionState::Approved)]);
    fixture
        .store
        .seed_recipe(&recipe, machine.platform(), user(2));

    let code = code_of(run(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_015);
    assert!(rows(&fixture).is_empty());
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_5_gives_lnk_001_without_a_report() {
    let fixture = world();

    let code = code_of(run(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_001);
    assert!(rows(&fixture).is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_5_gives_lnk_001_for_a_stale_report() {
    let fixture = ready_world().await;
    advance(&fixture, 30);

    let code = code_of(run(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_001);
}

#[tokio::test]
async fn request_recipe_load_rule_5_gives_lnk_002_for_a_machine_that_is_not_ready() {
    let fixture = world();
    report_state(&fixture, MachineState::Running).await;

    let code = code_of(run(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_002);
    assert!(rows(&fixture).is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_5_comes_before_rule_6() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(8, 101));

    let code = code_of(run(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_001);
}

#[tokio::test]
async fn request_recipe_load_rule_6_gives_lnk_003_for_a_live_pending_request() {
    let fixture = ready_world().await;
    let stored = pending(8, 101);
    fixture.store.seed_load_request(&stored);

    let code = code_of(run(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_003);
    assert_eq!(rows(&fixture), vec![stored]);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_rule_6_gives_lnk_003_for_a_claimed_request() {
    let fixture = ready_world().await;
    fixture.store.seed_load_request(&claimed(8, at(120)));

    let code = code_of(run(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_003);
}

#[tokio::test]
async fn request_recipe_load_rule_6_gives_lnk_003_for_a_request_with_an_unknown_result() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(8, at(5)));
    advance(&fixture, 10);
    report_state(&fixture, MachineState::ReadyForChangeover).await;

    let code = code_of(run(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(code, ErrorCode::LNK_003);
    assert_eq!(rows(&fixture).len(), 1);
}

#[tokio::test]
async fn request_recipe_load_rule_6_expires_an_overdue_request_before_the_new_one() {
    let fixture = world();
    fixture.seed_actors();
    fixture.store.seed_load_request(&pending(8, 101));
    advance(&fixture, 60);
    report_state(&fixture, MachineState::ReadyForChangeover).await;

    let row = run(fixture.context(), Role::Operator, input(1, 9))
        .await
        .unwrap();

    let stored = rows(&fixture);
    assert_eq!(stored.len(), 2);
    let old = stored
        .iter()
        .find(|row| row.id.to_string() == uuid(8).to_string());
    let old = old.unwrap();
    assert_eq!(old.state, LoadRequestState::Expired);
    assert_eq!(old.ended_at, Some(at(60)));
    assert_eq!(row.state, LoadRequestState::Pending);
    assert_eq!(row.claim_deadline, at(120));
    assert_eq!(
        audit_actions(&fixture),
        vec![
            AuditAction::RecipeLoadExpired,
            AuditAction::RecipeLoadRequested
        ]
    );
    let entries = fixture.store.audit_entries();
    let expired = entries.first().unwrap();
    assert_eq!(expired.before().unwrap()["state"], Value::from("pending"));
    assert_eq!(expired.after().unwrap()["state"], Value::from("expired"));
    assert_eq!(expired.actor(), Some(user(4)));
    let requested = entries.get(1).unwrap();
    assert_eq!(requested.before(), None);
    assert_eq!(requested.after().unwrap()["state"], Value::from("pending"));
}

#[tokio::test]
async fn request_recipe_load_takes_the_active_request_lock_after_the_version_lock() {
    let fixture = world();
    fixture.seed_actors();
    fixture.store.seed_load_request(&pending(8, 101));
    advance(&fixture, 60);
    report_state(&fixture, MachineState::ReadyForChangeover).await;
    let own_lines = fixture.store.journal().len();

    run(fixture.context(), Role::Operator, input(1, 9))
        .await
        .unwrap();

    assert_eq!(
        locks_taken(&fixture.store, own_lines),
        vec![
            ("machine", LockMode::ForNoKeyUpdate),
            ("recipe", LockMode::ForKeyShare),
            ("recipe_version", LockMode::ForShare),
            ("load_request", LockMode::ForUpdate),
        ]
    );
}

#[tokio::test]
async fn request_recipe_load_uses_the_claim_timeout_of_its_policy() {
    let fixture = ready_world().await;
    let policy = RequestPolicy {
        claim_timeout: Duration::from_secs(5),
    };
    let use_case = super::RequestRecipeLoad::new(fixture.context(), LinkPolicy::default(), policy);

    let row = use_case
        .execute(&actor(Role::Operator), &meta(), input(1, 9))
        .await
        .unwrap();

    assert_eq!(row.request.row.claim_deadline, at(5));
}

#[test]
fn request_recipe_load_policy_default_equals_the_table_of_the_settings() {
    let (_, table) = RELIABILITY_DOC.split_once("### 7.11 Settings").unwrap();
    let row = table
        .lines()
        .find(|line| line.starts_with("| `machine_link.claim_timeout`"))
        .unwrap();
    let cell = row.split('|').nth(2).unwrap();
    let mut words = cell.split_whitespace();
    let number: u64 = words.next().unwrap().parse().unwrap();

    assert_eq!(words.next(), Some("s."), "the unit of the cell is seconds");
    assert_eq!(RequestPolicy::default().claim_timeout.as_secs(), number);
}
