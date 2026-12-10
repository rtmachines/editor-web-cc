//! The `seq` rule, the run rule, and the `received_at` rule of `MachineLinkStore::record` on
//! PostgreSQL (task 5.2 of `machine-link`, design D5, ADR-0227 item (cj), `data-model.md`
//! sections 3.19 and 6).
//!
//! The memory adapter of task 3.2 follows the same rules. The cases that both adapters must
//! answer alike are in `contract/machine_link_record`. The tests here keep the cases that need the
//! clock or a lock wait of PostgreSQL.

use std::sync::Arc;

use recipe_app::ports::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, MachineLinkStore, StatusEntry,
    StatusReport,
};
use recipe_domain::machine_link::{AdapterRunId, MachineState, ReportSeq};
use recipe_domain::plant::MachineCode;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::support::Role;
use crate::support::app::{App, Seeded};
use crate::support::fixtures::{self, TWIN_CAT};
use crate::support::hold::{bounded, wait_until_app_session_waits};

/// The run, the number, and the state that the row of a machine holds.
const LINK_ROW: &str = "SELECT run_id, seq, state FROM machine_link_state WHERE machine_id = $1";
/// Move the time of the last report of a machine into the past.
const AGE_ROW: &str = "UPDATE machine_link_state \
    SET received_at = received_at - make_interval(secs => $2) WHERE machine_id = $1";
/// Read the time of the last report of a machine.
const RECEIVED_AT: &str = "SELECT received_at FROM machine_link_state WHERE machine_id = $1";

/// The store of the app over its pool.
fn store(app: &App) -> Arc<dyn MachineLinkStore> {
    app.database().machine_link()
}

/// A report of the administrator of the app with one entry of `state` for `code`.
fn report(
    app: &App,
    (run, seq): (AdapterRunId, i128),
    code: MachineCode,
    state: MachineState,
) -> StatusReport {
    StatusReport {
        account: app.user.user(),
        run_id: run,
        seq: ReportSeq::parse(seq).unwrap(),
        entries: vec![StatusEntry {
            machine: code,
            state,
            loaded: None,
            claim: None,
        }],
    }
}

/// Send a report and return the result of its only entry.
async fn send(app: &App, report: &StatusReport) -> EntryResult {
    let outcomes = store(app)
        .record(report, &LinkPolicy::default())
        .await
        .unwrap();
    single(outcomes)
}

/// Return the result of the only outcome.
fn single(mut outcomes: Vec<EntryOutcome>) -> EntryResult {
    assert_eq!(outcomes.len(), 1);
    outcomes.remove(0).result
}

/// The reason of a refused result, or `None` for an applied result.
fn reason(result: &EntryResult) -> Option<EntryRefusal> {
    match result {
        EntryResult::Refused { reason, .. } => Some(*reason),
        EntryResult::Applied { .. } => None,
    }
}

/// Read the run, the number, and the state that the row of `machine` holds.
async fn stored(app: &mut App, machine: &Seeded) -> (Uuid, i64, String) {
    sqlx::query_as(LINK_ROW)
        .bind(machine.id)
        .fetch_one(app.admin())
        .await
        .unwrap()
}

/// Read the time of the last report of `machine`.
async fn received_at(app: &mut App, machine: &Seeded) -> OffsetDateTime {
    sqlx::query_scalar(RECEIVED_AT)
        .bind(machine.id)
        .fetch_one(app.admin())
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_rules_a_stale_row_gives_way_to_another_run_and_keeps_it() {
    let mut app = App::create().await;
    let machine = app.seed_machine(TWIN_CAT, &[]).await;
    let run_a = AdapterRunId::from(Uuid::new_v4());
    let run_b = AdapterRunId::from(Uuid::new_v4());
    send(
        &app,
        &report(&app, (run_a, 50), machine.code, MachineState::Running),
    )
    .await;
    sqlx::query(AGE_ROW)
        .bind(machine.id)
        .bind(30.0_f64)
        .execute(app.migrator())
        .await
        .unwrap();

    let takeover = send(
        &app,
        &report(&app, (run_b, 0), machine.code, MachineState::Stopped),
    )
    .await;
    let late = send(
        &app,
        &report(&app, (run_a, 51), machine.code, MachineState::Fault),
    )
    .await;

    assert_eq!(reason(&takeover), None);
    assert_eq!(reason(&late), Some(EntryRefusal::OtherRun));
    assert_eq!(
        stored(&mut app, &machine).await,
        (*run_b.as_uuid(), 0, "stopped".to_owned())
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_rules_a_row_just_inside_stale_after_stays_fresh() {
    let mut app = App::create().await;
    let machine = app.seed_machine(TWIN_CAT, &[]).await;
    let run_a = AdapterRunId::from(Uuid::new_v4());
    let run_b = AdapterRunId::from(Uuid::new_v4());
    send(
        &app,
        &report(&app, (run_a, 1), machine.code, MachineState::Running),
    )
    .await;
    sqlx::query(AGE_ROW)
        .bind(machine.id)
        .bind(25.0_f64)
        .execute(app.migrator())
        .await
        .unwrap();

    let result = send(
        &app,
        &report(&app, (run_b, 0), machine.code, MachineState::Stopped),
    )
    .await;

    assert_eq!(reason(&result), Some(EntryRefusal::OtherRun));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_rules_a_report_that_waits_for_a_lock_does_not_move_received_at_back() {
    let mut app = App::create().await;
    let machine = app.seed_machine(TWIN_CAT, &[]).await;
    let run = AdapterRunId::from(Uuid::new_v4());
    // The lock of the machine holds the report. The report takes its `now()` before it waits.
    sqlx::query("BEGIN").execute(app.admin()).await.unwrap();
    sqlx::query("SELECT 1 FROM machine WHERE id = $1 FOR UPDATE")
        .bind(machine.id)
        .execute(app.admin())
        .await
        .unwrap();
    let waiting_report = report(&app, (run, 2), machine.code, MachineState::Stopped);
    let waiting_store = store(&app);
    let waiting = tokio::spawn(async move {
        waiting_store
            .record(&waiting_report, &LinkPolicy::default())
            .await
    });
    wait_until_app_session_waits(app.admin()).await;
    // A later report of the same run has written its row while the first report waits.
    let later: OffsetDateTime = sqlx::query_scalar(
        "INSERT INTO machine_link_state \
         (machine_id, state, run_id, seq, reported_by, received_at) \
         VALUES ($1, 'running', $2, 1, $3, clock_timestamp()) RETURNING received_at",
    )
    .bind(machine.id)
    .bind(*run.as_uuid())
    .bind(*app.user.user().as_uuid())
    .fetch_one(app.admin())
    .await
    .unwrap();
    sqlx::query("COMMIT").execute(app.admin()).await.unwrap();

    let outcomes = bounded(waiting).await.unwrap().unwrap();

    assert_eq!(reason(&single(outcomes)), None);
    assert_eq!(
        stored(&mut app, &machine).await,
        (*run.as_uuid(), 2, "stopped".to_owned())
    );
    assert_eq!(received_at(&mut app, &machine).await, later);
}

/// Insert an approved version for `machine` and a request of it that `account` claimed.
async fn seed_claimed(app: &mut App, machine: &Seeded, account: Uuid) -> Uuid {
    let user = *app.user.user().as_uuid();
    let recipe = fixtures::recipe(app.migrator(), machine.id, TWIN_CAT, user).await;
    let version = fixtures::draft_version(app.migrator(), recipe, TWIN_CAT, 1, user).await;
    fixtures::approve(app.migrator(), version, user).await;
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO load_request \
             (id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
              claim_deadline, state) \
         VALUES ($1, $2, $3, repeat('a', 64), $4, now(), now() + interval '60 seconds', 'pending')",
    )
    .bind(id)
    .bind(machine.id)
    .bind(version)
    .bind(user)
    .execute(app.migrator())
    .await
    .unwrap();
    let mut session = app.session(Role::App).await;
    sqlx::query(
        "UPDATE load_request SET state = 'claimed', claimed_by = $2, claimed_at = now(), \
             result_deadline = now() + interval '60 seconds' WHERE id = $1",
    )
    .bind(id)
    .bind(account)
    .execute(&mut session)
    .await
    .unwrap();
    id
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_rules_a_claim_on_another_machine_of_the_account_is_not_shown() {
    let mut app = App::create().await;
    let reported = app.seed_machine(TWIN_CAT, &[]).await;
    let other = app.seed_machine(TWIN_CAT, &[]).await;
    let account = *app.user.user().as_uuid();
    seed_claimed(&mut app, &other, account).await;

    let result = send(
        &app,
        &report(
            &app,
            (AdapterRunId::from(Uuid::new_v4()), 1),
            reported.code,
            MachineState::Running,
        ),
    )
    .await;

    assert!(
        matches!(
            result,
            EntryResult::Applied {
                pending: None,
                claimed: None,
                ..
            }
        ),
        "the claim of the other machine is not shown: {result:?}"
    );
}
