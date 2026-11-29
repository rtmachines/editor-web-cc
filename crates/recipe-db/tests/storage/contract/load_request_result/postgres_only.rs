//! Postgres only: the one row lock, the audit rollback, and the wait of the result (task 5.7).
//!
//! The audit rollback case installs a test trigger on `audit_log`. The lock cases hold a lock in a
//! second session and prove that the result takes no `machine` lock.

use recipe_app::error::AppError;
use recipe_app::ports::{LoadResultBody, NonEmpty, RowImage, StoredOutcome, Transaction};
use recipe_domain::audit::{
    AuditContext, AuditEntry, AuditTarget, RequestId, RowAction, RowChange,
};
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::MachineId;
use sqlx::Connection as _;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{claimed_request, failure_body, failure_outcome};
use crate::contract::harness::{Harness, begin};
use crate::contract::load_request_request::fixtures::read;
use crate::contract::locks::{LOCK_NOT_AVAILABLE, try_row_lock};
use crate::contract::postgres_harness::PgHarness;
use crate::support::fault::FAULT;
use crate::support::{Role, hold, probe};

/// The state of a request.
const STATE_OF: &str = "SELECT state FROM load_request WHERE id = $1";
/// Counts the audit rows of an action.
const ENTRIES: &str = "SELECT count(*) FROM audit_log WHERE action = $1";
/// The lock modes that a probe tries on a row that the result does not lock.
const OPEN_MODES: [&str; 3] = ["NO KEY UPDATE", "SHARE", "KEY SHARE"];

/// The entry of the result. The test passes the images of the port.
fn failed_entry(
    h: &dyn Harness,
    machine: MachineId,
    id: LoadRequestId,
    before: &RowImage,
    after: RowImage,
) -> NonEmpty<AuditEntry> {
    NonEmpty::new(AuditEntry::row(
        RowAction::RecipeLoadFailed,
        AuditTarget::load_request(machine, id),
        RowChange::Update {
            before: before.as_value().clone(),
            after: after.into_value(),
        },
        AuditContext {
            actor: Some(h.user()),
            request_id: RequestId::from(Uuid::new_v4()),
            client_ip: None,
            session_ref: None,
        },
    ))
}

/// What the result sequence of the use case read and wrote in its transaction.
struct Reported {
    tx: Box<dyn Transaction>,
    before: RowImage,
    after: RowImage,
}

/// Run the statements of `ReportLoadResult` in the order of D7 on a new transaction.
///
/// The sequence locks the request and stores a received failure. It reads no `machine` row.
async fn result_sequence(mut tx: Box<dyn Transaction>, id: LoadRequestId) -> Reported {
    let locked = tx
        .load_requests()
        .lock_request(id)
        .await
        .unwrap()
        .expect("the request exists");
    let body: LoadResultBody = failure_body();
    let stored: StoredOutcome = failure_outcome();
    let after = tx
        .load_requests()
        .record_result(id, &body, &stored)
        .await
        .unwrap();
    Reported {
        tx,
        before: locked.before,
        after,
    }
}

async fn scalar_i64(session: &mut PgConnection, action: &str) -> i64 {
    sqlx::query_scalar(ENTRIES)
        .bind(action)
        .fetch_one(session)
        .await
        .unwrap()
}

#[tokio::test]
async fn postgres_only_load_request_store_result_a_failed_audit_insert_keeps_the_claimed_request() {
    let h = PgHarness::create().await;
    let (world, claimed) = claimed_request(&h, 1).await;
    probe::install(&h.database, "audit_log", "BEFORE", "INSERT", FAULT).await;
    let mut admin = h.database.connect(Role::Superuser).await;
    let reported = result_sequence(begin(&h).await, claimed.id).await;
    let entry = failed_entry(
        &h,
        world.machine,
        claimed.id,
        &reported.before,
        reported.after,
    );

    let result = h.unit_of_work().commit(reported.tx, entry).await;

    assert!(
        matches!(result, Err(AppError::AuditWriteFailed { .. })),
        "{result:?}"
    );
    let state: String = sqlx::query_scalar(STATE_OF)
        .bind(*claimed.id.as_uuid())
        .fetch_one(&mut admin)
        .await
        .unwrap();
    assert_eq!(state, "claimed");
    assert_eq!(read(&h, claimed.id).await, Some(claimed));
    assert_eq!(scalar_i64(&mut admin, "RecipeLoadFailed").await, 0);
}

#[tokio::test]
async fn postgres_only_load_request_store_result_holds_only_the_request_lock_until_the_commit() {
    let h = PgHarness::create().await;
    let (world, claimed) = claimed_request(&h, 1).await;
    let mut session = h.database.connect(Role::Migrator).await;

    let reported = result_sequence(begin(&h).await, claimed.id).await;

    assert_eq!(
        try_row_lock(
            &mut session,
            "load_request",
            "KEY SHARE",
            *claimed.id.as_uuid()
        )
        .await
        .as_deref(),
        Some(LOCK_NOT_AVAILABLE)
    );
    for mode in OPEN_MODES {
        assert_eq!(
            try_row_lock(&mut session, "machine", mode, *world.machine.as_uuid()).await,
            None,
            "machine FOR {mode}"
        );
        assert_eq!(
            try_row_lock(
                &mut session,
                "recipe_version",
                mode,
                *world.version.as_uuid()
            )
            .await,
            None,
            "recipe_version FOR {mode}"
        );
    }
    drop(reported);
}

#[tokio::test]
async fn postgres_only_load_request_store_result_does_not_wait_for_a_held_machine_lock() {
    let h = PgHarness::create().await;
    let (world, claimed) = claimed_request(&h, 1).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let mut holder = session.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM machine WHERE id = $1 FOR UPDATE")
        .bind(*world.machine.as_uuid())
        .execute(&mut *holder)
        .await
        .unwrap();

    let reported = hold::bounded(result_sequence(begin(&h).await, claimed.id)).await;
    let entry = failed_entry(
        &h,
        world.machine,
        claimed.id,
        &reported.before,
        reported.after,
    );
    hold::bounded(h.unit_of_work().commit(reported.tx, entry))
        .await
        .unwrap();

    let row = read(&h, claimed.id).await.expect("the row stays");
    assert_eq!(row.state, LoadRequestState::Failed);
    assert_eq!(row.received, Some(failure_body()));
    assert_eq!(row.outcome, Some(failure_outcome()));
}
