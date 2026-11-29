//! The `seq` rule, the run rule, and the `received_at` rule of `MachineLinkStore::record` on
//! PostgreSQL (task 5.2 of `machine-link`, design D5, ADR-0227 item (cj), `data-model.md`
//! sections 3.19 and 6).
//!
//! The memory adapter of task 3.2 follows the same rules. The tests here prove that the SQL
//! statement gives the same entry results.

use std::sync::Arc;

use recipe_app::ports::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, MachineLinkStore, StatusEntry,
    StatusReport,
};
use recipe_domain::machine_link::{AdapterRunId, MachineState, ReportSeq};
use recipe_domain::plant::MachineCode;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::support::app::{App, Seeded};
use crate::support::fixtures::TWIN_CAT;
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
async fn machine_link_store_rules_another_run_within_stale_after_is_refused_as_other_run() {
    let mut app = App::create().await;
    let machine = app.seed_machine(TWIN_CAT, &[]).await;
    let run_a = AdapterRunId::from(Uuid::new_v4());
    let run_b = AdapterRunId::from(Uuid::new_v4());

    let first = send(
        &app,
        &report(&app, (run_a, 50), machine.code, MachineState::Running),
    )
    .await;
    let second = send(
        &app,
        &report(&app, (run_b, 0), machine.code, MachineState::Stopped),
    )
    .await;

    assert_eq!(reason(&first), None);
    assert_eq!(reason(&second), Some(EntryRefusal::OtherRun));
    assert_eq!(
        stored(&mut app, &machine).await,
        (*run_a.as_uuid(), 50, "running".to_owned())
    );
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
async fn machine_link_store_rules_the_same_run_needs_a_higher_seq() {
    let mut app = App::create().await;
    let machine = app.seed_machine(TWIN_CAT, &[]).await;
    let run = AdapterRunId::from(Uuid::new_v4());
    send(
        &app,
        &report(&app, (run, 5), machine.code, MachineState::Running),
    )
    .await;
    let before = received_at(&mut app, &machine).await;

    let same = send(
        &app,
        &report(&app, (run, 5), machine.code, MachineState::Stopped),
    )
    .await;
    let lower = send(
        &app,
        &report(&app, (run, 4), machine.code, MachineState::Fault),
    )
    .await;
    let higher = send(
        &app,
        &report(&app, (run, 6), machine.code, MachineState::Stopped),
    )
    .await;

    assert_eq!(reason(&same), Some(EntryRefusal::StaleSeq));
    assert_eq!(reason(&lower), Some(EntryRefusal::StaleSeq));
    assert_eq!(reason(&higher), None);
    assert_eq!(
        stored(&mut app, &machine).await,
        (*run.as_uuid(), 6, "stopped".to_owned())
    );
    assert!(received_at(&mut app, &machine).await >= before);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_rules_a_refused_entry_changes_nothing_and_the_others_apply() {
    let mut app = App::create().await;
    let first = app.seed_machine(TWIN_CAT, &[]).await;
    let second = app.seed_machine(TWIN_CAT, &[]).await;
    let run_a = AdapterRunId::from(Uuid::new_v4());
    let run_b = AdapterRunId::from(Uuid::new_v4());
    send(
        &app,
        &report(&app, (run_a, 9), first.code, MachineState::Running),
    )
    .await;
    let before = received_at(&mut app, &first).await;
    let mut both = report(&app, (run_b, 0), first.code, MachineState::Stopped);
    both.entries.push(StatusEntry {
        machine: second.code,
        state: MachineState::Fault,
        loaded: None,
        claim: None,
    });

    let outcomes = store(&app)
        .record(&both, &LinkPolicy::default())
        .await
        .unwrap();

    let reasons: Vec<Option<EntryRefusal>> = outcomes.iter().map(|o| reason(&o.result)).collect();
    assert_eq!(reasons, [Some(EntryRefusal::OtherRun), None]);
    assert_eq!(
        stored(&mut app, &first).await,
        (*run_a.as_uuid(), 9, "running".to_owned())
    );
    assert_eq!(received_at(&mut app, &first).await, before);
    assert_eq!(
        stored(&mut app, &second).await,
        (*run_b.as_uuid(), 0, "fault".to_owned())
    );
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
