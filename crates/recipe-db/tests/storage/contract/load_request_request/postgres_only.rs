//! Postgres only: row locks, audit rollback, and races of the load request store (task 5.4).
//!
//! A probe tries one row lock with `NOWAIT` from a second session. The audit rollback cases
//! install a test trigger on `audit_log`. The race cases hold the first insert open and prove with
//! `pg_stat_activity` that the second insert waits for it.

use recipe_app::error::AppError;
use recipe_app::ports::{InsertedLoad, Isolation, NonEmpty};
use recipe_domain::audit::{
    AuditContext, AuditEntry, AuditTarget, RequestId, RowAction, RowChange,
};
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::MachineId;
use sqlx::PgConnection;
use uuid::Uuid;

use super::fixtures::{
    World, into_existing, into_inserted, new_request, request_id, seed_request, world,
};
use crate::contract::harness::{Harness, begin};
use crate::contract::locks::{LOCK_NOT_AVAILABLE, try_row_lock};
use crate::contract::postgres_harness::PgHarness;
use crate::support::fault::FAULT;
use crate::support::gate;
use crate::support::{Role, hold, probe};
use sqlx::Connection as _;

/// The state of a request, or `None` when no row exists.
const STATE_OF: &str = "SELECT state FROM load_request WHERE id = $1";
/// Counts the rows of `load_request`.
const REQUESTS: &str = "SELECT count(*) FROM load_request";
/// Counts the audit rows of the action `RecipeLoadRequested`.
const REQUESTED_ENTRIES: &str =
    "SELECT count(*) FROM audit_log WHERE action = 'RecipeLoadRequested'";

/// The entry of a request that the command writes with its insert.
fn requested_entry(
    h: &dyn Harness,
    machine: MachineId,
    id: LoadRequestId,
    after: serde_json::Value,
) -> NonEmpty<AuditEntry> {
    NonEmpty::new(AuditEntry::row(
        RowAction::RecipeLoadRequested,
        AuditTarget::load_request(machine, id),
        RowChange::Create { after },
        AuditContext {
            actor: Some(h.user()),
            request_id: RequestId::from(Uuid::new_v4()),
            client_ip: None,
            session_ref: None,
        },
    ))
}

async fn count(session: &mut PgConnection, query: &str) -> i64 {
    sqlx::query_scalar(query).fetch_one(session).await.unwrap()
}

async fn state_of(session: &mut PgConnection, id: LoadRequestId) -> Option<String> {
    sqlx::query_scalar(STATE_OF)
        .bind(*id.as_uuid())
        .fetch_optional(session)
        .await
        .unwrap()
}

#[tokio::test]
async fn postgres_only_load_request_store_request_read_by_id_takes_no_row_lock() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let stored = seed_request(&h, &new_request(&h, &world, 1)).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let mut reader = h.unit_of_work().begin(Isolation::ReadOnly).await.unwrap();

    let read = reader
        .machine_link_reads()
        .load_request(stored.id)
        .await
        .unwrap();

    assert_eq!(read, Some(stored.clone()));
    for mode in ["UPDATE", "NO KEY UPDATE", "SHARE", "KEY SHARE"] {
        assert_eq!(
            try_row_lock(&mut session, "load_request", mode, *stored.id.as_uuid()).await,
            None,
            "FOR {mode}"
        );
    }
}

#[tokio::test]
async fn postgres_only_load_request_store_request_read_by_id_does_not_wait_for_a_row_lock() {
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
    let mut reader = h.unit_of_work().begin(Isolation::ReadOnly).await.unwrap();

    let read = hold::bounded(reader.machine_link_reads().load_request(stored.id)).await;

    assert_eq!(read.unwrap(), Some(stored));
}

#[tokio::test]
async fn postgres_only_load_request_store_request_lock_active_holds_for_update_on_the_row() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let stored = seed_request(&h, &new_request(&h, &world, 1)).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let mut tx = begin(&h).await;

    tx.load_requests()
        .lock_active_request(world.machine)
        .await
        .unwrap()
        .expect("the request is active");

    for mode in ["UPDATE", "NO KEY UPDATE", "SHARE", "KEY SHARE"] {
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
async fn postgres_only_load_request_store_request_recipe_lock_is_for_key_share() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let mut tx = begin(&h).await;

    tx.load_requests()
        .lock_recipe_key_share(world.recipe)
        .await
        .unwrap();

    let recipe = *world.recipe.as_uuid();
    assert_eq!(
        try_row_lock(&mut session, "recipe", "UPDATE", recipe)
            .await
            .as_deref(),
        Some(LOCK_NOT_AVAILABLE)
    );
    for mode in ["NO KEY UPDATE", "SHARE", "KEY SHARE"] {
        assert_eq!(
            try_row_lock(&mut session, "recipe", mode, recipe).await,
            None,
            "FOR {mode}"
        );
    }
}

#[tokio::test]
async fn postgres_only_load_request_store_request_link_state_reads_the_stored_row() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let mut migrator = h.database.connect(Role::Migrator).await;
    sqlx::query(
        "INSERT INTO machine_link_state \
         (machine_id, state, run_id, seq, loaded_reference, loaded_version, loaded_sha256, \
          reported_by, received_at) \
         VALUES ($1, 'running', $2, 7, 'REF1', 3, repeat('ab', 32), $3, now())",
    )
    .bind(*world.machine.as_uuid())
    .bind(Uuid::from_u128(0x77))
    .bind(*h.user().as_uuid())
    .execute(&mut migrator)
    .await
    .unwrap();
    let mut tx = begin(&h).await;

    let row = tx
        .load_requests()
        .link_state(world.machine)
        .await
        .unwrap()
        .expect("the row exists");

    assert_eq!(row.machine, world.machine);
    assert_eq!(row.state.as_str(), "running");
    assert_eq!(row.run_id.as_uuid(), &Uuid::from_u128(0x77));
    assert_eq!(row.seq.as_i64(), 7);
    assert_eq!(row.reported_by, h.user());
    let loaded = row.loaded.expect("the report names a recipe");
    assert_eq!(loaded.reference.as_str(), "REF1");
    assert_eq!(loaded.version, 3);
    assert_eq!(loaded.content_sha256.to_string(), "ab".repeat(32));
}

#[tokio::test]
async fn postgres_only_load_request_store_request_a_failed_audit_insert_leaves_no_new_row() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    probe::install(&h.database, "audit_log", "BEFORE", "INSERT", FAULT).await;
    let mut admin = h.database.connect(Role::Superuser).await;
    let new = new_request(&h, &world, 1);
    let mut tx = begin(&h).await;
    let answer = tx.load_requests().insert_request(&new).await.unwrap();
    let (_, after) = into_inserted(answer).expect("the id is new");

    let result = h
        .unit_of_work()
        .commit(
            tx,
            requested_entry(&h, world.machine, new.id, after.into_value()),
        )
        .await;

    assert!(
        matches!(result, Err(AppError::AuditWriteFailed { .. })),
        "{result:?}"
    );
    assert_eq!(count(&mut admin, REQUESTS).await, 0);
    assert_eq!(count(&mut admin, REQUESTED_ENTRIES).await, 0);
}

#[tokio::test]
async fn postgres_only_load_request_store_request_a_failed_audit_insert_keeps_a_pending_request() {
    let h = PgHarness::create().await;
    let world = world(&h, 1).await;
    let stored = seed_request(&h, &new_request(&h, &world, 1)).await;
    probe::install(&h.database, "audit_log", "BEFORE", "INSERT", FAULT).await;
    let mut admin = h.database.connect(Role::Superuser).await;
    let mut tx = begin(&h).await;
    tx.load_requests()
        .lock_active_request(world.machine)
        .await
        .unwrap()
        .expect("the request is active");
    let after = tx.load_requests().expire_request(stored.id).await.unwrap();

    let result = h
        .unit_of_work()
        .commit(
            tx,
            requested_entry(&h, world.machine, stored.id, after.into_value()),
        )
        .await;

    assert!(
        matches!(result, Err(AppError::AuditWriteFailed { .. })),
        "{result:?}"
    );
    assert_eq!(
        state_of(&mut admin, stored.id).await.as_deref(),
        Some("pending")
    );
    let ended: Option<time::OffsetDateTime> =
        sqlx::query_scalar("SELECT ended_at FROM load_request WHERE id = $1")
            .bind(*stored.id.as_uuid())
            .fetch_one(&mut admin)
            .await
            .unwrap();
    assert_eq!(ended, None);
}

/// Run two inserts with one id. The second insert waits for the first and then finds its row.
///
/// `second` is the world of the second insert. The race test passes the world of the first insert
/// for one machine and another world for two machines. The function returns the answer of the
/// second insert.
async fn race_two_inserts(h: &PgHarness, first: &World, second: &World) -> InsertedLoad {
    let mut admin = h.database.connect(Role::Superuser).await;
    let first_new = new_request(h, first, 1);
    let second_new = new_request(h, second, 1);
    let mut winner = begin(h).await;
    let answer = winner
        .load_requests()
        .insert_request(&first_new)
        .await
        .unwrap();
    let (_, after) = into_inserted(answer).expect("the id is new");
    let uow = h.unit_of_work();
    let loser = tokio::spawn(async move {
        let mut tx = uow.begin(Isolation::ReadCommitted).await.unwrap();
        tx.load_requests().insert_request(&second_new).await
    });
    hold::wait_until_app_session_waits(&mut admin).await;

    h.unit_of_work()
        .commit(
            winner,
            requested_entry(h, first.machine, first_new.id, after.into_value()),
        )
        .await
        .unwrap();

    hold::bounded(loser).await.unwrap().unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_only_load_request_store_request_two_inserts_of_one_id_for_one_machine_give_one_row()
 {
    let h = PgHarness::create_with(&gate::pool()).await;
    let world = world(&h, 1).await;
    let mut admin = h.database.connect(Role::Superuser).await;

    let answer = race_two_inserts(&h, &world, &world).await;

    let stored = into_existing(answer).expect("the second insert finds the row");
    assert_eq!(stored.id, request_id(1));
    assert_eq!(stored.machine, world.machine);
    assert_eq!(count(&mut admin, REQUESTS).await, 1);
    assert_eq!(count(&mut admin, REQUESTED_ENTRIES).await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_only_load_request_store_request_two_inserts_of_one_id_for_two_machines_give_one_row()
 {
    let h = PgHarness::create_with(&gate::pool()).await;
    let first = world(&h, 1).await;
    let second = world(&h, 2).await;
    let mut admin = h.database.connect(Role::Superuser).await;

    let answer = race_two_inserts(&h, &first, &second).await;

    // The stored row names the machine of the first insert. The use case maps this to `E-LNK-018`.
    let stored = into_existing(answer).expect("the second insert finds the row");
    assert_eq!(stored.machine, first.machine);
    assert_ne!(stored.machine, second.machine);
    assert_eq!(count(&mut admin, REQUESTS).await, 1);
    assert_eq!(count(&mut admin, REQUESTED_ENTRIES).await, 1);
}
