//! Postgres only: row locks, audit rollback, and races of the person commands (task 5.5).
//!
//! The audit rollback cases install a test trigger on `audit_log`. The race case holds the cancel
//! open and proves with `pg_stat_activity` that the second session waits for it. The claim of task
//! 5.6 starts with `lock_request`, so the second session runs that lock and then `claim_request`.

use std::time::Duration;

use recipe_app::error::AppError;
use recipe_app::ports::{Isolation, LoadResultBody, NonEmpty, RowImage, StoredOutcome};
use recipe_domain::audit::{
    AuditContext, AuditEntry, AuditTarget, RequestId, RowAction, RowChange,
};
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::MachineId;
use sqlx::PgConnection;
use uuid::Uuid;

use super::fixtures::{claimed_request, pending_request};
use super::is_transition_refused;
use crate::contract::harness::{Harness, begin, commit, fixture_hash};
use crate::contract::load_request_request::fixtures::read;
use crate::contract::locks::{LOCK_NOT_AVAILABLE, try_row_lock};
use crate::contract::postgres_harness::PgHarness;
use crate::support::fault::FAULT;
use crate::support::gate;
use crate::support::{Role, hold, probe};

/// The state and the end of a request.
const STATE_OF: &str = "SELECT state FROM load_request WHERE id = $1";
/// Counts the audit rows of an action.
const ENTRIES: &str = "SELECT count(*) FROM audit_log WHERE action = $1";
/// The result timeout of the claim of the race case, in seconds.
const RESULT_TIMEOUT_SECONDS: u64 = 600;
/// The lock modes that a probe tries.
const MODES: [&str; 4] = ["UPDATE", "NO KEY UPDATE", "SHARE", "KEY SHARE"];

/// The entry of a change of a request. The test passes the images of the port.
fn change_entry(
    h: &dyn Harness,
    action: RowAction,
    machine: MachineId,
    id: LoadRequestId,
    images: (&RowImage, RowImage),
) -> NonEmpty<AuditEntry> {
    NonEmpty::new(AuditEntry::row(
        action,
        AuditTarget::load_request(machine, id),
        RowChange::Update {
            before: images.0.as_value().clone(),
            after: images.1.into_value(),
        },
        AuditContext {
            actor: Some(h.user()),
            request_id: RequestId::from(Uuid::new_v4()),
            client_ip: None,
            session_ref: None,
        },
    ))
}

async fn state_of(session: &mut PgConnection, id: LoadRequestId) -> String {
    sqlx::query_scalar(STATE_OF)
        .bind(*id.as_uuid())
        .fetch_one(session)
        .await
        .unwrap()
}

async fn entries(session: &mut PgConnection, action: &str) -> i64 {
    sqlx::query_scalar(ENTRIES)
        .bind(action)
        .fetch_one(session)
        .await
        .unwrap()
}

#[tokio::test]
async fn postgres_only_load_request_store_person_lock_request_holds_for_update_on_the_row() {
    let h = PgHarness::create().await;
    let (_, stored) = pending_request(&h, 1).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let mut tx = begin(&h).await;

    tx.load_requests()
        .lock_request(stored.id)
        .await
        .unwrap()
        .expect("the request exists");

    for mode in MODES {
        assert_eq!(
            try_row_lock(&mut session, "load_request", mode, *stored.id.as_uuid())
                .await
                .as_deref(),
            Some(LOCK_NOT_AVAILABLE),
            "FOR {mode}"
        );
    }
}

#[tokio::test]
async fn postgres_only_load_request_store_person_lock_machine_request_locks_no_row_of_another_machine()
 {
    let h = PgHarness::create().await;
    let (world_a, _) = pending_request(&h, 1).await;
    let (_, request_b) = pending_request(&h, 2).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let mut tx = begin(&h).await;

    let locked = tx
        .load_requests()
        .lock_machine_request(world_a.machine, request_b.id)
        .await;

    assert_eq!(locked.unwrap(), None);
    for mode in MODES {
        assert_eq!(
            try_row_lock(&mut session, "load_request", mode, *request_b.id.as_uuid()).await,
            None,
            "FOR {mode}"
        );
    }
}

#[tokio::test]
async fn postgres_only_load_request_store_person_active_request_takes_no_row_lock() {
    let h = PgHarness::create().await;
    let (world, stored) = pending_request(&h, 1).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let mut tx = begin(&h).await;

    let active = tx.load_requests().active_request(world.machine).await;

    assert_eq!(
        active.unwrap().map(|linked| linked.row),
        Some(stored.clone())
    );
    for mode in MODES {
        assert_eq!(
            try_row_lock(&mut session, "load_request", mode, *stored.id.as_uuid()).await,
            None,
            "FOR {mode}"
        );
    }
}

#[tokio::test]
async fn postgres_only_load_request_store_person_a_failed_audit_insert_keeps_a_pending_request() {
    let h = PgHarness::create().await;
    let (world, stored) = pending_request(&h, 1).await;
    probe::install(&h.database, "audit_log", "BEFORE", "INSERT", FAULT).await;
    let mut admin = h.database.connect(Role::Superuser).await;
    let mut tx = begin(&h).await;
    let locked = tx
        .load_requests()
        .lock_request(stored.id)
        .await
        .unwrap()
        .expect("the request exists");
    let after = tx.load_requests().cancel_request(stored.id).await.unwrap();
    let entry = change_entry(
        &h,
        RowAction::RecipeLoadCancelled,
        world.machine,
        stored.id,
        (&locked.before, after),
    );

    let result = h.unit_of_work().commit(tx, entry).await;

    assert!(
        matches!(result, Err(AppError::AuditWriteFailed { .. })),
        "{result:?}"
    );
    assert_eq!(state_of(&mut admin, stored.id).await, "pending");
    assert_eq!(read(&h, stored.id).await, Some(stored));
    assert_eq!(entries(&mut admin, "RecipeLoadCancelled").await, 0);
}

#[tokio::test]
async fn postgres_only_load_request_store_person_a_failed_audit_insert_keeps_a_claimed_request() {
    let h = PgHarness::create().await;
    let (world, claimed) = claimed_request(&h, 1).await;
    probe::install(&h.database, "audit_log", "BEFORE", "INSERT", FAULT).await;
    let mut admin = h.database.connect(Role::Superuser).await;
    let mut tx = begin(&h).await;
    let locked = tx
        .load_requests()
        .lock_request(claimed.id)
        .await
        .unwrap()
        .expect("the request exists");
    let after = tx
        .load_requests()
        .release_request(claimed.id, h.user())
        .await
        .unwrap();
    let entry = change_entry(
        &h,
        RowAction::RecipeLoadReleased,
        world.machine,
        claimed.id,
        (&locked.before, after),
    );

    let result = h.unit_of_work().commit(tx, entry).await;

    assert!(
        matches!(result, Err(AppError::AuditWriteFailed { .. })),
        "{result:?}"
    );
    assert_eq!(state_of(&mut admin, claimed.id).await, "claimed");
    assert_eq!(read(&h, claimed.id).await, Some(claimed));
    assert_eq!(entries(&mut admin, "RecipeLoadReleased").await, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_only_load_request_store_person_a_cancel_and_a_claim_change_the_row_once() {
    let h = PgHarness::create_with(&gate::pool()).await;
    let (world, stored) = pending_request(&h, 1).await;
    let mut admin = h.database.connect(Role::Superuser).await;
    let mut cancel = begin(&h).await;
    let locked = cancel
        .load_requests()
        .lock_request(stored.id)
        .await
        .unwrap()
        .expect("the request exists");
    let after = cancel
        .load_requests()
        .cancel_request(stored.id)
        .await
        .unwrap();
    let uow = h.unit_of_work();
    let id = stored.id;
    let user = h.user();
    let claim = tokio::spawn(async move {
        let mut tx = uow.begin(Isolation::ReadCommitted).await.unwrap();
        let seen = tx.load_requests().lock_request(id).await;
        let claimed = tx
            .load_requests()
            .claim_request(id, user, Duration::from_secs(RESULT_TIMEOUT_SECONDS))
            .await;
        (tx, seen, claimed)
    });
    hold::wait_until_app_session_waits(&mut admin).await;

    let entry = change_entry(
        &h,
        RowAction::RecipeLoadCancelled,
        world.machine,
        stored.id,
        (&locked.before, after),
    );
    h.unit_of_work().commit(cancel, entry).await.unwrap();
    let (_claim_tx, seen, claimed) = hold::bounded(claim).await.unwrap();

    let seen = seen.unwrap().expect("the request exists");
    assert_eq!(seen.state.state, LoadRequestState::Cancelled);
    assert_eq!(seen.state.claimed_by, None);
    assert!(is_transition_refused(&claimed.unwrap_err()));
    assert_eq!(state_of(&mut admin, stored.id).await, "cancelled");
    assert_eq!(entries(&mut admin, "RecipeLoadCancelled").await, 1);
    let row = read(&h, stored.id).await.expect("the row stays");
    assert_eq!(row.claimed_by, None);
    assert_eq!(row.released_at, None);
}

#[tokio::test]
async fn postgres_only_load_request_store_person_a_late_result_after_a_release_keeps_the_release() {
    let h = PgHarness::create().await;
    let (world, claimed) = claimed_request(&h, 1).await;
    let mut tx = begin(&h).await;
    tx.load_requests().lock_request(claimed.id).await.unwrap();
    tx.load_requests()
        .release_request(claimed.id, h.user())
        .await
        .unwrap();
    commit(&h, tx, world.machine).await;
    let released = read(&h, claimed.id).await.expect("the row stays");
    let mut tx = begin(&h).await;
    tx.load_requests().lock_request(claimed.id).await.unwrap();
    let body = LoadResultBody::Succeeded {
        content_sha256: fixture_hash(),
    };

    tx.load_requests()
        .record_result(claimed.id, &body, &StoredOutcome::Succeeded)
        .await
        .unwrap();
    commit(&h, tx, world.machine).await;

    let row = read(&h, claimed.id).await.expect("the row stays");
    assert_eq!(released.state, LoadRequestState::Released);
    assert_eq!(row.state, LoadRequestState::Succeeded);
    assert_eq!(row.released_by, Some(h.user()));
    assert_eq!(row.released_by, released.released_by);
    assert_eq!(row.released_at, released.released_at);
    assert!(row.released_at.is_some());
    assert!(row.reported_at.is_some());
}
