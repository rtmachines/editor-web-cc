//! Tests of the active request rule of `ArchiveMachine` (task 6.10 of `machine-link`, design D7).

use recipe_domain::audit::{AuditAction, AuditEntry};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{LinkError, LoadRequestId, LoadRequestState};
use recipe_domain::plant::{MachineCode, PlcPlatform};
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use time::Duration as TimeDuration;

use super::{ArchiveMachine, ArchiveMachineInput};
use crate::error::AppError;
use crate::memory::fixtures::{Fixture, actor, instant, lock_line, meta, mid, user, uuid, vid};
use crate::memory::{JournalEntry, LockMode};
use crate::ports::{Isolation, LoadRequestRow};

const REQUEST_ID: u128 = 8;

fn at(seconds: i64) -> Timestamp {
    Timestamp::from(
        instant()
            .checked_add(TimeDuration::seconds(seconds))
            .unwrap(),
    )
}

fn input() -> ArchiveMachineInput {
    ArchiveMachineInput {
        code: MachineCode::parse("M1").unwrap(),
        machine: mid(1),
    }
}

/// A `pending` request of M1 that was made at the time of the fixture clock.
fn pending() -> LoadRequestRow {
    LoadRequestRow {
        id: LoadRequestId::from(uuid(REQUEST_ID)),
        machine: mid(1),
        version: vid(101),
        content_sha256: Sha256::from([0; 32]),
        requested_by: user(4),
        requested_at: at(0),
        claim_deadline: at(60),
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

/// A request in the stored state `state` with the claim data that the state needs.
fn with_state(state: LoadRequestState) -> LoadRequestRow {
    LoadRequestRow {
        state,
        claimed_by: Some(user(7)),
        claimed_at: Some(at(0)),
        result_deadline: Some(at(120)),
        ended_at: matches!(state, LoadRequestState::Released).then(|| at(130)),
        released_by: matches!(state, LoadRequestState::Released).then(|| user(4)),
        released_at: matches!(state, LoadRequestState::Released).then(|| at(130)),
        ..pending()
    }
}

fn world(request: &LoadRequestRow) -> Fixture {
    let fixture = Fixture::new();
    let machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    fixture.seed_retired(&machine, 1, "R-1");
    fixture.store.seed_load_request(request);
    fixture
}

async fn archive(fixture: &Fixture) -> Result<(), AppError> {
    ArchiveMachine::new(fixture.context())
        .execute(&actor(Role::Administrator), &meta(), input())
        .await
        .map(|_| ())
}

fn actions(fixture: &Fixture) -> Vec<AuditAction> {
    fixture
        .store
        .audit_entries()
        .iter()
        .map(AuditEntry::action)
        .collect()
}

fn stored_state(fixture: &Fixture) -> LoadRequestState {
    fixture
        .store
        .state()
        .load_requests
        .get(&LoadRequestId::from(uuid(REQUEST_ID)))
        .unwrap()
        .state
}

#[tokio::test]
async fn a_claimed_request_gives_lnk_003_and_archives_nothing() {
    let fixture = world(&with_state(LoadRequestState::Claimed));

    let error = archive(&fixture).await.unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_003);
    assert!(matches!(
        error,
        AppError::Link(LinkError::LoadRequestActive { .. })
    ));
    assert!(fixture.store.state().machine(mid(1)).unwrap().is_live());
    assert_eq!(stored_state(&fixture), LoadRequestState::Claimed);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn an_unknown_request_gives_lnk_003_and_archives_nothing() {
    let fixture = world(&with_state(LoadRequestState::Claimed));
    // The result deadline at 120 s has passed, so the effective state is `unknown`.
    fixture.clock.advance(TimeDuration::seconds(200));

    let error = archive(&fixture).await.unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_003);
    assert!(fixture.store.state().machine(mid(1)).unwrap().is_live());
    assert_eq!(stored_state(&fixture), LoadRequestState::Claimed);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn a_live_pending_request_is_cancelled_in_the_commit_of_the_archive() {
    let fixture = world(&pending());
    let user = actor(Role::Administrator);

    archive(&fixture).await.unwrap();

    assert!(!fixture.store.state().machine(mid(1)).unwrap().is_live());
    assert_eq!(stored_state(&fixture), LoadRequestState::Cancelled);
    assert_eq!(
        actions(&fixture),
        vec![
            AuditAction::RecipeLoadCancelled,
            AuditAction::MachineArchived
        ]
    );
    let entries = fixture.store.audit_entries();
    let cancelled = entries.first().unwrap();
    assert_eq!(cancelled.target().entity_type(), "load_request");
    assert_eq!(cancelled.actor(), Some(user.user()));
    assert_eq!(cancelled.before().unwrap()["state"], Value::from("pending"));
    assert_eq!(
        cancelled.after().unwrap()["state"],
        Value::from("cancelled")
    );
    let archived = entries.get(1).unwrap();
    assert_eq!(archived.actor(), Some(user.user()));
    assert_eq!(archived.request_id(), cancelled.request_id());
}

#[tokio::test]
async fn an_overdue_pending_request_is_expired_in_the_commit_of_the_archive() {
    let fixture = world(&pending());
    fixture.clock.advance(TimeDuration::seconds(60));
    let user = actor(Role::Administrator);

    archive(&fixture).await.unwrap();

    assert!(!fixture.store.state().machine(mid(1)).unwrap().is_live());
    assert_eq!(stored_state(&fixture), LoadRequestState::Expired);
    assert_eq!(
        actions(&fixture),
        vec![AuditAction::RecipeLoadExpired, AuditAction::MachineArchived]
    );
    let entries = fixture.store.audit_entries();
    let expired = entries.first().unwrap();
    assert_eq!(expired.actor(), Some(user.user()));
    assert_eq!(expired.after().unwrap()["state"], Value::from("expired"));
}

#[tokio::test]
async fn a_released_request_is_not_active_and_stays_unchanged() {
    let fixture = world(&with_state(LoadRequestState::Released));

    archive(&fixture).await.unwrap();

    assert!(!fixture.store.state().machine(mid(1)).unwrap().is_live());
    assert_eq!(stored_state(&fixture), LoadRequestState::Released);
    assert_eq!(actions(&fixture), vec![AuditAction::MachineArchived]);
}

#[tokio::test]
async fn the_journal_takes_the_active_request_lock_after_the_recipe_locks() {
    let fixture = world(&pending());

    archive(&fixture).await.unwrap();

    assert_eq!(
        fixture.store.journal(),
        vec![
            JournalEntry::Begin(Isolation::ReadOnly),
            JournalEntry::Begin(Isolation::ReadCommitted),
            lock_line("machine", LockMode::ForNoKeyUpdate, mid(1).to_string()),
            lock_line(
                "recipe",
                LockMode::ForUpdate,
                crate::memory::fixtures::rid(1).to_string()
            ),
            lock_line(
                "load_request",
                LockMode::ForUpdate,
                uuid(REQUEST_ID).to_string()
            ),
        ]
    );
}

#[tokio::test]
async fn a_live_draft_wins_over_the_request_rule_and_leaves_the_request_unchanged() {
    let fixture = world(&pending());
    let machine = fixture.store.state().machine(mid(1)).unwrap().clone();
    fixture.seed_draft(&machine, 2, "R-2");

    let error = archive(&fixture).await.unwrap_err();

    assert_eq!(error.code(), ErrorCode::PLT_011);
    assert_eq!(stored_state(&fixture), LoadRequestState::Pending);
    assert!(fixture.store.audit_entries().is_empty());
}
