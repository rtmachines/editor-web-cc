//! `ArchiveMachine` with a load request on the database (task 5.8 of `machine-link`, design D7).
//!
//! The use case locks the machine, the recipes, and then the active `load_request`. A `claimed` or
//! `unknown` request gives `E-LNK-003`. A live `pending` request becomes `cancelled`, and an
//! overdue one becomes `expired`. Each end is one commit with `MachineArchived`. A test seeds a
//! request through the ports `insert_request` and `claim_request`, and moves the clock with a
//! one-second timeout and a poll of the clock of the database.

use std::time::Duration;

use recipe_app::error::AppError;
use recipe_app::plant::{ArchiveMachine, ArchiveMachineInput};
use recipe_app::ports::{InsertedLoad, Isolation, NewLoadRequest, NonEmpty};
use recipe_domain::audit::{
    AuditContext, AuditEntry, AuditTarget, RequestId, RowAction, RowChange,
};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeVersionId;
use sqlx::{Connection as _, PgConnection};
use uuid::Uuid;

use crate::support::Role;
use crate::support::app::{App, ChainHead, Seeded};
use crate::support::fault::{FAULT, assert_audit_fault};
use crate::support::fixtures::{self, TWIN_CAT};
use crate::support::hold::{bounded, wait_until_app_session_waits};

/// The timeout of a request or a claim that ends during the test.
const SHORT_TIMEOUT: Duration = Duration::from_secs(1);
/// The timeout of a request or a claim that stays live during the test.
const LONG_TIMEOUT: Duration = Duration::from_secs(600);
/// The pause between two polls of the clock of the database.
const POLL: Duration = Duration::from_millis(20);
/// The stored state of a request.
const STATE_OF: &str = "SELECT state FROM load_request WHERE id = $1";
/// Tells whether a request has `ended_at`.
const HAS_ENDED_AT: &str = "SELECT ended_at IS NOT NULL FROM load_request WHERE id = $1";
/// Tells whether the machine is archived.
const IS_ARCHIVED: &str = "SELECT archived_at IS NOT NULL FROM machine WHERE id = $1";
/// The columns of the audit entry of a request.
const REQUEST_ENTRY: &str = "\
SELECT entity_type, entity_id, aggregate_type, aggregate_id, actor_user_id, \
       before_state->>'state', after_state->>'state' \
FROM audit_log WHERE action = $1";

/// A machine with one approved version and one load request.
struct Seed {
    machine: Seeded,
    request: LoadRequestId,
}

/// Which time column the test waits for.
#[derive(Clone, Copy)]
enum Deadline {
    Claim,
    Result,
}

impl Deadline {
    /// The column of `load_request`. The value is a constant of the test, never input.
    const fn column(self) -> &'static str {
        match self {
            Self::Claim => "claim_deadline",
            Self::Result => "result_deadline",
        }
    }
}

/// SQLSTATE `lock_not_available`. `NOWAIT` raises it when a conflicting row lock exists.
const LOCK_NOT_AVAILABLE: &str = "55P03";

/// Tell whether another session holds a row lock that conflicts with `FOR UPDATE` on a row.
///
/// `table` is a constant of the test. The probe tries `FOR UPDATE NOWAIT` in its own transaction.
async fn is_locked(session: &mut PgConnection, table: &'static str, id: Uuid) -> bool {
    let mut tx = session.begin().await.unwrap();
    let result = sqlx::query(&format!(
        "SELECT 1 FROM {table} WHERE id = $1 FOR UPDATE NOWAIT"
    ))
    .bind(id)
    .fetch_optional(&mut *tx)
    .await;
    tx.rollback().await.unwrap();
    matches!(result, Err(sqlx::Error::Database(error))
        if error.code().as_deref() == Some(LOCK_NOT_AVAILABLE))
}

/// The audit context of a seed entry.
fn context(app: &App) -> AuditContext {
    AuditContext {
        actor: Some(app.user.user()),
        request_id: RequestId::from(Uuid::new_v4()),
        client_ip: None,
        session_ref: None,
    }
}

/// Insert a `TwinCat3` machine, an approved version, and a `pending` request through the port.
async fn seed_pending(app: &mut App, claim_timeout: Duration) -> Seed {
    let machine = app.seed_machine(TWIN_CAT, &["U1"]).await;
    let user = *app.user.user().as_uuid();
    let recipe = fixtures::recipe(app.migrator(), machine.id, TWIN_CAT, user).await;
    let version = fixtures::draft_version(app.migrator(), recipe, TWIN_CAT, 1, user).await;
    fixtures::approve(app.migrator(), version, user).await;
    let request = LoadRequestId::from(Uuid::new_v4());
    let new = NewLoadRequest {
        id: request,
        machine: MachineId::from(machine.id),
        version: RecipeVersionId::from(version),
        content_sha256: Sha256::from([0xaa_u8; 32]),
        requested_by: app.user.user(),
        claim_timeout,
    };
    let uow = app.database().unit_of_work();
    let mut tx = uow.begin(Isolation::ReadCommitted).await.unwrap();
    let answer = tx.load_requests().insert_request(&new).await.unwrap();
    let after = match answer {
        InsertedLoad::Inserted { after, .. } => Some(after),
        InsertedLoad::Existing(_) => None,
    }
    .expect("the seed id is new");
    let entry = AuditEntry::row(
        RowAction::RecipeLoadRequested,
        AuditTarget::load_request(new.machine, request),
        RowChange::Create {
            after: after.into_value(),
        },
        context(app),
    );
    uow.commit(tx, NonEmpty::new(entry)).await.unwrap();
    Seed { machine, request }
}

/// Move the request of `seed` to `claimed` through the ports.
async fn claim(app: &App, seed: &Seed, result_timeout: Duration) {
    let uow = app.database().unit_of_work();
    let mut tx = uow.begin(Isolation::ReadCommitted).await.unwrap();
    let locked = tx
        .load_requests()
        .lock_request(seed.request)
        .await
        .unwrap()
        .expect("the request exists");
    let claimed = tx
        .load_requests()
        .claim_request(seed.request, app.user.user(), result_timeout)
        .await
        .unwrap();
    let entry = AuditEntry::row(
        RowAction::RecipeLoadClaimed,
        AuditTarget::load_request(MachineId::from(seed.machine.id), seed.request),
        RowChange::Update {
            before: locked.before.into_value(),
            after: claimed.after.into_value(),
        },
        context(app),
    );
    uow.commit(tx, NonEmpty::new(entry)).await.unwrap();
}

/// Wait until the clock of the database passes a deadline of the request.
async fn wait_past(app: &mut App, seed: &Seed, deadline: Deadline) {
    let statement = format!(
        "SELECT clock_timestamp() > {} FROM load_request WHERE id = $1",
        deadline.column()
    );
    loop {
        let past: bool = sqlx::query_scalar(&statement)
            .bind(*seed.request.as_uuid())
            .fetch_one(app.admin())
            .await
            .unwrap();
        if past {
            return;
        }
        tokio::time::sleep(POLL).await;
    }
}

/// Run `ArchiveMachine` for the machine of `seed`.
async fn archive(app: &App, seed: &Seed) -> Result<(), AppError> {
    ArchiveMachine::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            ArchiveMachineInput {
                code: seed.machine.code,
                machine: MachineId::from(seed.machine.id),
            },
        )
        .await
        .map(|_| ())
}

async fn state_of(app: &mut App, seed: &Seed) -> String {
    sqlx::query_scalar(STATE_OF)
        .bind(*seed.request.as_uuid())
        .fetch_one(app.admin())
        .await
        .unwrap()
}

async fn flag(app: &mut App, statement: &str, id: Uuid) -> bool {
    sqlx::query_scalar(statement)
        .bind(id)
        .fetch_one(app.admin())
        .await
        .unwrap()
}

/// Assert that the command wrote nothing: the machine is live, the request keeps its state, and
/// the chain did not move.
async fn assert_nothing_changed(app: &mut App, seed: &Seed, state: &str, before: &ChainHead) {
    assert!(!flag(app, IS_ARCHIVED, seed.machine.id).await);
    assert_eq!(state_of(app, seed).await, state);
    assert!(!flag(app, HAS_ENDED_AT, *seed.request.as_uuid()).await);
    app.assert_chain_unchanged(before).await;
}

/// Assert the audit entry of the ended request: its entity, its aggregate, its actor, and its states.
async fn assert_request_entry(app: &mut App, seed: &Seed, action: &str, after_state: &str) {
    let actor = *app.user.user().as_uuid();
    let row: (
        String,
        Uuid,
        String,
        Uuid,
        Option<Uuid>,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(REQUEST_ENTRY)
        .bind(action)
        .fetch_one(app.admin())
        .await
        .unwrap();
    assert_eq!(
        row,
        (
            "load_request".to_owned(),
            *seed.request.as_uuid(),
            "machine".to_owned(),
            seed.machine.id,
            Some(actor),
            Some("pending".to_owned()),
            Some(after_state.to_owned()),
        )
    );
}

fn assert_request_active(error: &AppError) {
    assert_eq!(error.code(), ErrorCode::LNK_003, "{error:?}");
}

#[tokio::test]
async fn archive_machine_with_a_claimed_request_gives_e_lnk_003_and_changes_nothing() {
    let mut app = App::create().await;
    let seed = seed_pending(&mut app, LONG_TIMEOUT).await;
    claim(&app, &seed, LONG_TIMEOUT).await;
    let before = app.head().await;

    let error = archive(&app, &seed).await.unwrap_err();

    assert_request_active(&error);
    assert_nothing_changed(&mut app, &seed, "claimed", &before).await;
}

#[tokio::test]
async fn archive_machine_with_an_unknown_request_gives_e_lnk_003_and_changes_nothing() {
    let mut app = App::create().await;
    let seed = seed_pending(&mut app, LONG_TIMEOUT).await;
    claim(&app, &seed, SHORT_TIMEOUT).await;
    wait_past(&mut app, &seed, Deadline::Result).await;
    let before = app.head().await;

    let error = archive(&app, &seed).await.unwrap_err();

    assert_request_active(&error);
    assert_nothing_changed(&mut app, &seed, "claimed", &before).await;
}

#[tokio::test]
async fn archive_machine_with_a_live_pending_request_cancels_it_in_one_commit() {
    let mut app = App::create().await;
    let seed = seed_pending(&mut app, LONG_TIMEOUT).await;
    let before = app.head().await;

    archive(&app, &seed).await.unwrap();

    assert!(flag(&mut app, IS_ARCHIVED, seed.machine.id).await);
    assert_eq!(state_of(&mut app, &seed).await, "cancelled");
    assert!(flag(&mut app, HAS_ENDED_AT, *seed.request.as_uuid()).await);
    app.assert_chain_moved(&before, &["RecipeLoadCancelled", "MachineArchived"])
        .await;
    assert_request_entry(&mut app, &seed, "RecipeLoadCancelled", "cancelled").await;
}

#[tokio::test]
async fn archive_machine_with_an_overdue_pending_request_expires_it_in_one_commit() {
    let mut app = App::create().await;
    let seed = seed_pending(&mut app, SHORT_TIMEOUT).await;
    wait_past(&mut app, &seed, Deadline::Claim).await;
    let before = app.head().await;

    archive(&app, &seed).await.unwrap();

    assert!(flag(&mut app, IS_ARCHIVED, seed.machine.id).await);
    assert_eq!(state_of(&mut app, &seed).await, "expired");
    assert!(flag(&mut app, HAS_ENDED_AT, *seed.request.as_uuid()).await);
    app.assert_chain_moved(&before, &["RecipeLoadExpired", "MachineArchived"])
        .await;
    assert_request_entry(&mut app, &seed, "RecipeLoadExpired", "expired").await;
}

#[tokio::test]
async fn archive_machine_fails_in_the_audit_insert_and_keeps_a_live_pending_request() {
    let mut app = App::create().await;
    let seed = seed_pending(&mut app, LONG_TIMEOUT).await;
    let before = app.head().await;
    app.install_probe("audit_log", "BEFORE", "INSERT", FAULT)
        .await;

    let error = archive(&app, &seed).await.unwrap_err();

    assert_audit_fault(&error);
    assert_nothing_changed(&mut app, &seed, "pending", &before).await;
}

#[tokio::test]
async fn archive_machine_fails_in_the_audit_insert_and_keeps_an_overdue_pending_request() {
    let mut app = App::create().await;
    let seed = seed_pending(&mut app, SHORT_TIMEOUT).await;
    wait_past(&mut app, &seed, Deadline::Claim).await;
    let before = app.head().await;
    app.install_probe("audit_log", "BEFORE", "INSERT", FAULT)
        .await;

    let error = archive(&app, &seed).await.unwrap_err();

    assert_audit_fault(&error);
    assert_nothing_changed(&mut app, &seed, "pending", &before).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archive_machine_holds_the_machine_and_recipe_locks_while_it_waits_for_the_request() {
    let mut app = App::create().await;
    let seed = seed_pending(&mut app, LONG_TIMEOUT).await;
    let recipe: Uuid = sqlx::query_scalar("SELECT id FROM recipe WHERE machine_id = $1")
        .bind(seed.machine.id)
        .fetch_one(app.admin())
        .await
        .unwrap();
    let mut holder_session = app.session(Role::Migrator).await;
    let mut probe_session = app.session(Role::Migrator).await;
    let mut holder = holder_session.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM load_request WHERE id = $1 FOR UPDATE")
        .bind(*seed.request.as_uuid())
        .execute(&mut *holder)
        .await
        .unwrap();
    let before = app.head().await;
    let (context, user, meta, code, machine) = (
        app.context(),
        app.user.clone(),
        app.meta.clone(),
        seed.machine.code,
        MachineId::from(seed.machine.id),
    );
    let archive = tokio::spawn(async move {
        ArchiveMachine::new(context)
            .execute(&user, &meta, ArchiveMachineInput { code, machine })
            .await
    });
    wait_until_app_session_waits(app.admin()).await;

    assert!(is_locked(&mut probe_session, "machine", seed.machine.id).await);
    assert!(is_locked(&mut probe_session, "recipe", recipe).await);
    holder.commit().await.unwrap();
    bounded(archive).await.unwrap().unwrap();

    assert_eq!(state_of(&mut app, &seed).await, "cancelled");
    app.assert_chain_moved(&before, &["RecipeLoadCancelled", "MachineArchived"])
        .await;
}
