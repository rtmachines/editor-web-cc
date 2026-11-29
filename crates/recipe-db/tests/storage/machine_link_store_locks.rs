//! Lock order of `MachineLinkStore::record` on PostgreSQL (task 5.1 of `machine-link`, design D7,
//! `data-model.md` section 6, row `ReportMachineState`).
//!
//! The reports run on two pool connections. A gate trigger holds the first report between its two
//! upserts, and the test proves with `pg_stat_activity` that the second report waits for it. No
//! step depends on a sleep. A store that keeps the report order gives a deadlock (`40P01`) and
//! fails the test every time.

use std::sync::Arc;

use recipe_app::error::StorageError;
use recipe_app::ports::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, MachineLinkStore, StatusEntry,
    StatusReport,
};
use recipe_domain::machine_link::{AdapterRunId, MachineState, ReportSeq};
use recipe_domain::plant::MachineCode;
use uuid::Uuid;

use crate::support::app::{App, Seeded};
use crate::support::fixtures::TWIN_CAT;
use crate::support::gate;
use crate::support::hold::{bounded, wait_until_app_session_waits};

/// Count the rows of `machine_link_state`.
const LINK_ROWS: &str = "SELECT count(*) FROM machine_link_state";
/// The state and the number of the report that the row of a machine holds.
const LINK_ROW: &str = "SELECT state, seq FROM machine_link_state WHERE machine_id = $1";

/// The store of the app over its pool.
fn store(app: &App) -> Arc<dyn MachineLinkStore> {
    app.database().machine_link()
}

/// An entry of the state `running` without a loaded recipe and without a claim.
fn entry(code: MachineCode, state: MachineState) -> StatusEntry {
    StatusEntry {
        machine: code,
        state,
        loaded: None,
        claim: None,
    }
}

/// A report of the administrator of the app. The entries keep the order of `codes`.
fn report(app: &App, run: AdapterRunId, seq: i128, codes: &[MachineCode]) -> StatusReport {
    StatusReport {
        account: app.user.user(),
        run_id: run,
        seq: ReportSeq::parse(seq).unwrap(),
        entries: codes
            .iter()
            .map(|code| entry(*code, MachineState::Running))
            .collect(),
    }
}

/// Start a report as a future that owns its data.
async fn record(
    store: Arc<dyn MachineLinkStore>,
    report: StatusReport,
) -> Result<Vec<EntryOutcome>, StorageError> {
    store.record(&report, &LinkPolicy::default()).await
}

/// Seed two live machines and return them, the one with the lower id first.
async fn two_machines(app: &mut App) -> (Seeded, Seeded) {
    let first = app.seed_machine(TWIN_CAT, &[]).await;
    let second = app.seed_machine(TWIN_CAT, &[]).await;
    if first.id < second.id {
        (first, second)
    } else {
        (second, first)
    }
}

async fn rows(app: &mut App) -> i64 {
    sqlx::query_scalar(LINK_ROWS)
        .fetch_one(app.admin())
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_locks_two_reports_in_reverse_order_end_without_a_deadlock() {
    let mut app = App::create_with(&gate::pool()).await;
    let (low, high) = two_machines(&mut app).await;
    let run = AdapterRunId::from(Uuid::new_v4());
    let in_order = report(&app, run, 1, &[low.code, high.code]);
    let reversed = report(&app, run, 2, &[high.code, low.code]);
    // The gate holds only the first report (`seq` 1), after its upsert of the lower id and before
    // its insert of the higher id. A store that sorts makes the second report wait for the lower
    // id, so it holds no row. A store that keeps the report order lets the second report insert
    // the higher id first. Then each report waits for the row of the other one, which is a
    // deadlock after the gate opens.
    app.install_gate(
        "machine_link_state",
        "INSERT",
        &format!("NEW.machine_id = '{}' AND NEW.seq = 1", high.id),
    )
    .await;

    let first = record(store(&app), in_order);
    let second = record(store(&app), reversed);

    let (first, second) = gate::run(&mut app, first, second).await;

    let first = first.unwrap();
    let second = second.unwrap();
    assert_eq!(first.len(), 2);
    assert_eq!(second.len(), 2);
    assert_eq!(
        first[0].machine, low.code,
        "the answer keeps the report order"
    );
    assert_eq!(
        second[0].machine, high.code,
        "the answer keeps the report order"
    );
    assert_eq!(rows(&mut app).await, 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_locks_each_machine_for_share_before_the_first_upsert() {
    let mut app = App::create_with(&gate::pool()).await;
    let (low, high) = two_machines(&mut app).await;
    let run = AdapterRunId::from(Uuid::new_v4());
    // An exclusive lock of the second machine blocks the share lock of the report.
    sqlx::query("BEGIN").execute(app.admin()).await.unwrap();
    sqlx::query("SELECT 1 FROM machine WHERE id = $1 FOR UPDATE")
        .bind(high.id)
        .execute(app.admin())
        .await
        .unwrap();
    let waiting = tokio::spawn(record(
        store(&app),
        report(&app, run, 1, &[high.code, low.code]),
    ));

    wait_until_app_session_waits(app.admin()).await;
    let written_while_waiting = rows(&mut app).await;
    sqlx::query("ROLLBACK").execute(app.admin()).await.unwrap();
    let outcomes = bounded(waiting).await.unwrap().unwrap();

    assert_eq!(
        written_while_waiting, 0,
        "the report locks before it writes"
    );
    assert_eq!(outcomes.len(), 2);
    assert_eq!(rows(&mut app).await, 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_locks_a_second_report_of_the_run_replaces_the_row() {
    let mut app = App::create_with(&gate::pool()).await;
    let (low, _high) = two_machines(&mut app).await;
    let run = AdapterRunId::from(Uuid::new_v4());
    let mut stopped = report(&app, run, 2, &[low.code]);
    stopped.entries = vec![entry(low.code, MachineState::Stopped)];

    store(&app)
        .record(&report(&app, run, 1, &[low.code]), &LinkPolicy::default())
        .await
        .unwrap();
    store(&app)
        .record(&stopped, &LinkPolicy::default())
        .await
        .unwrap();

    let (state, seq): (String, i64) = sqlx::query_as(LINK_ROW)
        .bind(low.id)
        .fetch_one(app.admin())
        .await
        .unwrap();
    assert_eq!((state.as_str(), seq), ("stopped", 2));
    assert_eq!(rows(&mut app).await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_locks_an_unknown_and_an_archived_code_refuse_and_write_nothing() {
    let mut app = App::create_with(&gate::pool()).await;
    let (live, archived) = two_machines(&mut app).await;
    sqlx::query("UPDATE machine SET archived_at = now() WHERE id = $1")
        .bind(archived.id)
        .execute(app.migrator())
        .await
        .unwrap();
    let unknown = MachineCode::parse("M9999999").unwrap();
    let run = AdapterRunId::from(Uuid::new_v4());

    let outcomes = store(&app)
        .record(
            &report(&app, run, 1, &[unknown, archived.code, live.code]),
            &LinkPolicy::default(),
        )
        .await
        .unwrap();

    let reasons: Vec<Option<EntryRefusal>> = outcomes
        .iter()
        .map(|outcome| match &outcome.result {
            EntryResult::Refused { reason, .. } => Some(*reason),
            EntryResult::Applied { .. } => None,
        })
        .collect();
    assert_eq!(
        reasons,
        [
            Some(EntryRefusal::UnknownMachine),
            Some(EntryRefusal::ArchivedMachine),
            None
        ]
    );
    assert_eq!(rows(&mut app).await, 1);
}
