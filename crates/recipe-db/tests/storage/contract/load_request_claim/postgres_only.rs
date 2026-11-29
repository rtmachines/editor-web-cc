//! Postgres only: row locks, audit rollback, and races of the claim (task 5.6).
//!
//! The audit rollback case installs a test trigger on `audit_log`. The race cases hold a lock in a
//! first transaction and prove with `pg_stat_activity` that the claim waits for it.

use std::time::{Duration, Instant};

use recipe_app::error::AppError;
use recipe_app::ports::{NonEmpty, Transaction};
use recipe_domain::audit::{
    AuditContext, AuditEntry, AuditTarget, RequestId, RowAction, RowChange,
};
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::VersionState;
use recipe_domain::timestamp::Timestamp;
use sqlx::Connection as _;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::contract::harness::{Harness, begin, commit};
use crate::contract::load_request_request::fixtures::{new_request, read, seed_request, world};
use crate::contract::locks::{LOCK_NOT_AVAILABLE, try_row_lock};
use crate::contract::postgres_harness::PgHarness;
use crate::support::fault::FAULT;
use crate::support::gate;
use crate::support::{Role, hold, probe};

/// The result timeout of the cases.
const RESULT_TIMEOUT: Duration = Duration::from_secs(600);
/// The claim timeout of the deadline case, in seconds.
const SHORT_CLAIM_TIMEOUT: Duration = Duration::from_secs(1);
/// The distance of the claim start from the claim deadline, and of the lock release after it.
const DEADLINE_MARGIN: Duration = Duration::from_millis(500);
/// The pause between two polls of the clock of the database.
const POLL: Duration = Duration::from_millis(20);
/// The state of a request.
const STATE_OF: &str = "SELECT state FROM load_request WHERE id = $1";
/// Counts the audit rows of an action.
const ENTRIES: &str = "SELECT count(*) FROM audit_log WHERE action = $1";
/// The seconds from the clock of the database to the claim deadline of a request.
const SECONDS_TO_DEADLINE: &str = "\
SELECT extract(epoch FROM claim_deadline - clock_timestamp())::float8 \
FROM load_request WHERE id = $1";
/// Tells whether the clock of the database passed the claim deadline plus a margin in milliseconds.
const PAST_DEADLINE: &str = "\
SELECT clock_timestamp() > claim_deadline + $2 * interval '1 millisecond' \
FROM load_request WHERE id = $1";
/// The lock modes that a probe tries.
const MODES: [&str; 4] = ["UPDATE", "NO KEY UPDATE", "SHARE", "KEY SHARE"];

/// The entry of the claim. The test passes the images of the port.
fn claimed_entry(
    h: &dyn Harness,
    machine: MachineId,
    id: LoadRequestId,
    before: &recipe_app::ports::RowImage,
    after: recipe_app::ports::RowImage,
) -> NonEmpty<AuditEntry> {
    NonEmpty::new(AuditEntry::row(
        RowAction::RecipeLoadClaimed,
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

/// What the claim sequence of the use case read and wrote in its transaction.
struct Claimed {
    tx: Box<dyn Transaction>,
    version_state: VersionState,
    now: Timestamp,
    before: recipe_app::ports::RowImage,
    after: recipe_app::ports::RowImage,
}

/// Run the statements of `ClaimLoadRequest` in the order of D7 on a new transaction.
///
/// The sequence reads the machine of the request, takes `machine FOR SHARE`, takes
/// `recipe_version FOR SHARE`, locks the request, and then claims it.
async fn claim_sequence(
    mut tx: Box<dyn Transaction>,
    id: LoadRequestId,
    version: recipe_domain::recipe::RecipeVersionId,
    by: recipe_domain::identity::UserId,
) -> Claimed {
    let machine = tx
        .load_requests()
        .request_machine(id)
        .await
        .unwrap()
        .expect("the request exists");
    tx.plant()
        .lock_machine_shared(machine)
        .await
        .unwrap()
        .expect("the machine exists");
    let shared = tx
        .recipes()
        .lock_version_shared(version)
        .await
        .unwrap()
        .expect("the version exists");
    let locked = tx
        .load_requests()
        .lock_request(id)
        .await
        .unwrap()
        .expect("the request exists");
    let now = tx.load_requests().transaction_time().await.unwrap();
    let after = tx
        .load_requests()
        .claim_request(id, by, RESULT_TIMEOUT)
        .await
        .unwrap();
    Claimed {
        tx,
        version_state: shared.state,
        now,
        before: locked.before,
        after,
    }
}

async fn scalar_i64(session: &mut PgConnection, statement: &str, action: &str) -> i64 {
    sqlx::query_scalar(statement)
        .bind(action)
        .fetch_one(session)
        .await
        .unwrap()
}

#[tokio::test]
async fn postgres_only_load_request_store_claim_request_machine_takes_no_row_lock() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let stored = seed_request(&h, &new_request(&h, &world, 1)).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let mut tx = begin(&h).await;

    let machine = tx.load_requests().request_machine(stored.id).await;

    assert_eq!(machine.unwrap(), Some(world.machine));
    for mode in MODES {
        assert_eq!(
            try_row_lock(&mut session, "load_request", mode, *stored.id.as_uuid()).await,
            None,
            "FOR {mode}"
        );
    }
}

#[tokio::test]
async fn postgres_only_load_request_store_claim_request_machine_does_not_wait_for_a_row_lock() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let stored = seed_request(&h, &new_request(&h, &world, 1)).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let mut holder = session.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM load_request WHERE id = $1 FOR UPDATE")
        .bind(*stored.id.as_uuid())
        .execute(&mut *holder)
        .await
        .unwrap();
    let mut tx = begin(&h).await;

    let machine = hold::bounded(tx.load_requests().request_machine(stored.id)).await;

    assert_eq!(machine.unwrap(), Some(world.machine));
}

#[tokio::test]
async fn postgres_only_load_request_store_claim_a_failed_audit_insert_keeps_a_pending_request() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let stored = seed_request(&h, &new_request(&h, &world, 1)).await;
    probe::install(&h.database, "audit_log", "BEFORE", "INSERT", FAULT).await;
    let mut admin = h.database.connect(Role::Superuser).await;
    let claimed = claim_sequence(begin(&h).await, stored.id, world.version, h.user()).await;
    let entry = claimed_entry(&h, world.machine, stored.id, &claimed.before, claimed.after);

    let result = h.unit_of_work().commit(claimed.tx, entry).await;

    assert!(
        matches!(result, Err(AppError::AuditWriteFailed { .. })),
        "{result:?}"
    );
    let state: String = sqlx::query_scalar(STATE_OF)
        .bind(*stored.id.as_uuid())
        .fetch_one(&mut admin)
        .await
        .unwrap();
    assert_eq!(state, "pending");
    assert_eq!(read(&h, stored.id).await, Some(stored));
    assert_eq!(
        scalar_i64(&mut admin, ENTRIES, "RecipeLoadClaimed").await,
        0
    );
}

#[tokio::test]
async fn postgres_only_load_request_store_claim_holds_the_locks_of_d7_until_the_commit() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let stored = seed_request(&h, &new_request(&h, &world, 1)).await;
    let mut session = h.database.connect(Role::Migrator).await;

    let claimed = claim_sequence(begin(&h).await, stored.id, world.version, h.user()).await;

    let machine = *world.machine.as_uuid();
    let version = *world.version.as_uuid();
    assert_eq!(
        try_row_lock(&mut session, "machine", "NO KEY UPDATE", machine)
            .await
            .as_deref(),
        Some(LOCK_NOT_AVAILABLE)
    );
    assert_eq!(
        try_row_lock(&mut session, "machine", "SHARE", machine).await,
        None
    );
    assert_eq!(
        try_row_lock(&mut session, "recipe_version", "UPDATE", version)
            .await
            .as_deref(),
        Some(LOCK_NOT_AVAILABLE)
    );
    assert_eq!(
        try_row_lock(&mut session, "recipe_version", "SHARE", version).await,
        None
    );
    assert_eq!(
        try_row_lock(
            &mut session,
            "load_request",
            "KEY SHARE",
            *stored.id.as_uuid()
        )
        .await
        .as_deref(),
        Some(LOCK_NOT_AVAILABLE)
    );
    drop(claimed);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_only_load_request_store_claim_waits_for_a_retire_version_and_sees_the_new_state()
{
    let h = PgHarness::create_with(&gate::pool()).await;
    let world = world(&h, 1).await;
    let stored = seed_request(&h, &new_request(&h, &world, 1)).await;
    let mut admin = h.database.connect(Role::Superuser).await;
    let mut retire = begin(&h).await;
    retire.recipes().lock_version(world.version).await.unwrap();
    retire
        .recipes()
        .retire_version(world.version)
        .await
        .unwrap();
    let uow = h.unit_of_work();
    let (id, version, by) = (stored.id, world.version, h.user());
    let claim = tokio::spawn(async move {
        let tx = uow
            .begin(recipe_app::ports::Isolation::ReadCommitted)
            .await
            .unwrap();
        claim_sequence(tx, id, version, by).await
    });
    hold::wait_until_app_session_waits(&mut admin).await;

    commit(&h, retire, world.machine).await;
    let claimed = hold::bounded(claim).await.unwrap();

    assert_eq!(claimed.version_state, VersionState::Retired);
}

/// Wait until the clock of the database passes the claim deadline of `id` plus `margin`.
async fn wait_past_deadline(admin: &mut PgConnection, id: LoadRequestId, margin: Duration) {
    let millis = i64::try_from(margin.as_millis()).unwrap();
    loop {
        let past: bool = sqlx::query_scalar(PAST_DEADLINE)
            .bind(*id.as_uuid())
            .bind(millis)
            .fetch_one(&mut *admin)
            .await
            .unwrap();
        if past {
            return;
        }
        tokio::time::sleep(POLL).await;
    }
}

/// Sleep until the clock of the database is `margin` before the claim deadline of `id`.
async fn sleep_until_before_deadline(
    admin: &mut PgConnection,
    id: LoadRequestId,
    margin: Duration,
) {
    let seconds: f64 = sqlx::query_scalar(SECONDS_TO_DEADLINE)
        .bind(*id.as_uuid())
        .fetch_one(admin)
        .await
        .unwrap();
    let wait = Duration::from_secs_f64(seconds.max(0.0)).saturating_sub(margin);
    tokio::time::sleep(wait).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_only_load_request_store_claim_that_waits_past_the_claim_deadline_stores_claimed()
{
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let mut new = new_request(&h, &world, 1);
    new.claim_timeout = SHORT_CLAIM_TIMEOUT;
    let stored = seed_request(&h, &new).await;
    let mut admin = h.database.connect(Role::Superuser).await;
    let mut holder_session = h.database.connect(Role::Migrator).await;
    let mut holder = holder_session.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM machine WHERE id = $1 FOR NO KEY UPDATE")
        .bind(*world.machine.as_uuid())
        .execute(&mut *holder)
        .await
        .unwrap();
    sleep_until_before_deadline(&mut admin, stored.id, DEADLINE_MARGIN).await;
    let uow = h.unit_of_work();
    let (id, version, by) = (stored.id, world.version, h.user());
    let started = Instant::now();
    let claim = tokio::spawn(async move {
        let tx = uow
            .begin(recipe_app::ports::Isolation::ReadCommitted)
            .await
            .unwrap();
        claim_sequence(tx, id, version, by).await
    });
    hold::wait_until_app_session_waits(&mut admin).await;

    wait_past_deadline(&mut admin, stored.id, DEADLINE_MARGIN).await;
    holder.commit().await.unwrap();
    let claimed = hold::bounded(claim).await.unwrap();
    let waited = started.elapsed();

    let lock_timeout = recipe_db::settings::PoolSettings::default().lock_timeout;
    assert!(waited < lock_timeout, "{waited:?} against {lock_timeout:?}");
    let claimed_at = claimed.now;
    commit_claim(&h, claimed, world.machine, stored.id).await;
    let row = read(&h, stored.id).await.expect("the row stays");
    assert_eq!(row.state, LoadRequestState::Claimed);
    assert_eq!(row.claimed_at, Some(claimed_at));
    assert!(claimed_at < stored.claim_deadline);
}

/// Commit a claim with its audit entry.
async fn commit_claim(h: &PgHarness, claimed: Claimed, machine: MachineId, id: LoadRequestId) {
    let entry = claimed_entry(h, machine, id, &claimed.before, claimed.after);
    h.unit_of_work().commit(claimed.tx, entry).await.unwrap();
}
