//! The lease and `claim_lost` of `MachineLinkStore::record` on PostgreSQL (task 5.3 of
//! `machine-link`, design D4 and D6, ADR-0227 items (t), (u), and (ag), `data-model.md` sections
//! 3.20 and 6).
//!
//! The memory adapter of task 3.2 follows the same rules. The cases that both adapters must
//! answer alike are in `contract/machine_link_record`. The tests here keep the cases that need a
//! lock wait, a rollback, or a second account. The claim store of task 5.6 runs in parallel, so a
//! test moves a seeded request to `claimed` with one `UPDATE` as `recipe_app`.

use recipe_app::ports::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, MachineLinkStore, OpenRequest,
    StatusEntry, StatusReport,
};
use recipe_domain::machine_link::{AdapterRunId, LoadRequestId, MachineState, ReportSeq};
use recipe_domain::plant::MachineCode;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::support::app::{App, Seeded};
use crate::support::fault::assert_storage_fault;
use crate::support::fixtures::{self, TWIN_CAT};
use crate::support::hold::{bounded, wait_until_app_session_waits};
use crate::support::{Role, gate};

/// The hash of every seeded request.
const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// A claim with a deadline 10 seconds ahead. The default lease adds 120 seconds.
const CLAIM_OPEN: &str = "claimed_at = now(), result_deadline = now() + interval '10 seconds'";
/// Read the deadline of a request.
const DEADLINE: &str = "SELECT result_deadline FROM load_request WHERE id = $1";
/// Count the rows of `machine_link_state`.
const LINK_ROWS: &str = "SELECT count(*) FROM machine_link_state";

/// The store of the app over its pool.
fn store(app: &App) -> std::sync::Arc<dyn MachineLinkStore> {
    app.database().machine_link()
}

/// An entry of the state `running` with a `claim`.
fn entry(code: MachineCode, claim: Option<Uuid>) -> StatusEntry {
    StatusEntry {
        machine: code,
        state: MachineState::Running,
        loaded: None,
        claim: claim.map(LoadRequestId::from),
    }
}

/// A report of the administrator of the app.
fn report(app: &App, (run, seq): (AdapterRunId, i128), entries: Vec<StatusEntry>) -> StatusReport {
    StatusReport {
        account: app.user.user(),
        run_id: run,
        seq: ReportSeq::parse(seq).unwrap(),
        entries,
    }
}

/// A fresh run of an adapter.
fn run() -> AdapterRunId {
    AdapterRunId::from(Uuid::new_v4())
}

/// Send a report with the default policy.
async fn send(app: &App, report: &StatusReport) -> Vec<EntryOutcome> {
    store(app)
        .record(report, &LinkPolicy::default())
        .await
        .unwrap()
}

/// Send a report with one entry and return the result of that entry.
async fn send_one(app: &App, (run, seq): (AdapterRunId, i128), entry: StatusEntry) -> EntryResult {
    let mut outcomes = send(app, &report(app, (run, seq), vec![entry])).await;
    assert_eq!(outcomes.len(), 1);
    outcomes.remove(0).result
}

/// The `claim_lost` of a result, for an applied and for a refused entry.
fn claim_lost(result: &EntryResult) -> Option<LoadRequestId> {
    match result {
        EntryResult::Applied { claim_lost, .. } | EntryResult::Refused { claim_lost, .. } => {
            *claim_lost
        }
    }
}

/// The refusal of a result, or `None` for an applied result.
fn refusal(result: &EntryResult) -> Option<EntryRefusal> {
    match result {
        EntryResult::Refused { reason, .. } => Some(*reason),
        EntryResult::Applied { .. } => None,
    }
}

/// The `claimed` request of an applied result.
fn claimed(result: &EntryResult) -> Option<&OpenRequest> {
    match result {
        EntryResult::Applied { claimed, .. } => claimed.as_ref(),
        EntryResult::Refused { .. } => None,
    }
}

/// Insert an approved version of a new recipe for `machine` and a `pending` request of it.
///
/// `claim_deadline` is an SQL expression that the test names, never input.
async fn seed_pending(app: &mut App, machine: &Seeded, claim_deadline: &str) -> Uuid {
    let user = *app.user.user().as_uuid();
    let recipe = fixtures::recipe(app.migrator(), machine.id, TWIN_CAT, user).await;
    let version = fixtures::draft_version(app.migrator(), recipe, TWIN_CAT, 1, user).await;
    fixtures::approve(app.migrator(), version, user).await;
    let id = Uuid::new_v4();
    sqlx::query(&format!(
        "INSERT INTO load_request \
             (id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
              claim_deadline, state) \
         VALUES ($1, $2, $3, '{HASH}', $4, now(), {claim_deadline}, 'pending')"
    ))
    .bind(id)
    .bind(machine.id)
    .bind(version)
    .bind(user)
    .execute(app.migrator())
    .await
    .unwrap();
    id
}

/// Move a request to `claimed` by `account` with one `UPDATE` as `recipe_app`.
///
/// `times` is an SQL text of the two time columns that the test names, never input.
async fn claim(app: &App, id: Uuid, account: Uuid, times: &str) {
    let mut session = app.session(Role::App).await;
    let changed = sqlx::query(&format!(
        "UPDATE load_request SET state = 'claimed', claimed_by = $2, {times} WHERE id = $1"
    ))
    .bind(id)
    .bind(account)
    .execute(&mut session)
    .await
    .unwrap();
    assert_eq!(changed.rows_affected(), 1);
}

/// Seed a request that the administrator of the app claimed with `times`.
async fn seed_claimed(app: &mut App, machine: &Seeded, times: &str) -> Uuid {
    let id = seed_pending(app, machine, "now() + interval '60 seconds'").await;
    claim(app, id, *app.user.user().as_uuid(), times).await;
    id
}

/// Read the result deadline of a request.
async fn deadline(app: &mut App, id: Uuid) -> OffsetDateTime {
    sqlx::query_scalar(DEADLINE)
        .bind(id)
        .fetch_one(app.admin())
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_lease_a_report_that_waits_for_a_parallel_lease_does_not_move_it_back() {
    let mut app = App::create_with(&gate::pool()).await;
    let machine = app.seed_machine(TWIN_CAT, &[]).await;
    let id = seed_claimed(&mut app, &machine, CLAIM_OPEN).await;
    // The lock of the machine holds the report. The report takes its `now()` before it waits.
    sqlx::query("BEGIN").execute(app.admin()).await.unwrap();
    sqlx::query("SELECT 1 FROM machine WHERE id = $1 FOR UPDATE")
        .bind(machine.id)
        .execute(app.admin())
        .await
        .unwrap();
    let waiting_report = report(&app, (run(), 1), vec![entry(machine.code, Some(id))]);
    let waiting_store = store(&app);
    let waiting = tokio::spawn(async move {
        waiting_store
            .record(&waiting_report, &LinkPolicy::default())
            .await
    });
    wait_until_app_session_waits(app.admin()).await;
    // A parallel lease with a later `now()` has moved the deadline while the report waits.
    let later: OffsetDateTime = sqlx::query_scalar(
        "UPDATE load_request SET result_deadline = clock_timestamp() + interval '1 hour' \
         WHERE id = $1 RETURNING result_deadline",
    )
    .bind(id)
    .fetch_one(app.admin())
    .await
    .unwrap();
    sqlx::query("COMMIT").execute(app.admin()).await.unwrap();

    let mut outcomes = bounded(waiting).await.unwrap().unwrap();

    assert_eq!(deadline(&mut app, id).await, later);
    let result = outcomes.remove(0).result;
    assert_eq!(claim_lost(&result), None);
    assert!(refusal(&result).is_none());
    let held = claimed(&result).expect("the entry reads its claimed request");
    assert_eq!(
        held.result_deadline.map(|time| *time.as_offset_date_time()),
        Some(later)
    );
}

/// Name `claim` on a report and assert `claim_lost`, the unchanged deadline, and no lease.
async fn assert_claim_lost(app: &mut App, machine: &Seeded, claim: Uuid, watched: Option<Uuid>) {
    let before = match watched {
        Some(id) => Some(deadline(app, id).await),
        None => None,
    };

    let result = send_one(app, (run(), 1), entry(machine.code, Some(claim))).await;

    assert!(refusal(&result).is_none(), "the report itself applies");
    assert_eq!(claim_lost(&result), Some(LoadRequestId::from(claim)));
    if let (Some(id), Some(before)) = (watched, before) {
        assert_eq!(deadline(app, id).await, before, "no lease");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_lease_a_request_of_another_account_gives_claim_lost_and_no_lease() {
    let mut app = App::create().await;
    let machine = app.seed_machine(TWIN_CAT, &[]).await;
    let other = fixtures::user(app.migrator()).await;
    let id = seed_pending(&mut app, &machine, "now() + interval '60 seconds'").await;
    claim(&app, id, other, CLAIM_OPEN).await;

    assert_claim_lost(&mut app, &machine, id, Some(id)).await;

    let result = send_one(&app, (run(), 2), entry(machine.code, None)).await;
    assert!(
        claimed(&result).is_none(),
        "the claim of another account is not in `claimed`"
    );
}

/// The deadline of a request as text, exactly as PostgreSQL stores it.
async fn deadline_text(app: &mut App, id: Uuid) -> String {
    sqlx::query_scalar("SELECT result_deadline::text FROM load_request WHERE id = $1")
        .bind(id)
        .fetch_one(app.admin())
        .await
        .unwrap()
}

/// The lease of the second machine fails only after the lease of the first machine moved its
/// deadline. Else the probe lets the write pass and the report succeeds.
async fn install_second_lease_fault(
    app: &mut App,
    first_id: Uuid,
    second_id: Uuid,
    before_first_text: &str,
) {
    app.install_probe(
        "load_request",
        "BEFORE",
        "UPDATE",
        &format!(
            "IF NEW.id = '{second_id}' AND (SELECT result_deadline::text FROM load_request \
             WHERE id = '{first_id}') <> '{before_first_text}' \
             THEN RAISE EXCEPTION 'injected fault' USING ERRCODE = 'P0099'; END IF;"
        ),
    )
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn machine_link_store_lease_a_failed_write_leaves_no_entry_applied() {
    let mut app = App::create().await;
    let (first, second) = {
        let a = app.seed_machine(TWIN_CAT, &[]).await;
        let b = app.seed_machine(TWIN_CAT, &[]).await;
        if a.id < b.id { (a, b) } else { (b, a) }
    };
    let first_id = seed_claimed(&mut app, &first, CLAIM_OPEN).await;
    let second_id = seed_claimed(&mut app, &second, CLAIM_OPEN).await;
    let before_first = deadline(&mut app, first_id).await;
    let before_second = deadline(&mut app, second_id).await;
    let chain = app.head().await;
    let before_first_text = deadline_text(&mut app, first_id).await;
    install_second_lease_fault(&mut app, first_id, second_id, &before_first_text).await;
    let failing = report(
        &app,
        (run(), 1),
        vec![
            entry(first.code, Some(first_id)),
            entry(second.code, Some(second_id)),
        ],
    );

    let error = store(&app)
        .record(&failing, &LinkPolicy::default())
        .await
        .expect_err("the lease fails");

    assert_storage_fault(&error, "P0099");
    let rows: i64 = sqlx::query_scalar(LINK_ROWS)
        .fetch_one(app.admin())
        .await
        .unwrap();
    assert_eq!(rows, 0, "no link state row");
    assert_eq!(deadline(&mut app, first_id).await, before_first);
    assert_eq!(deadline(&mut app, second_id).await, before_second);
    app.assert_chain_unchanged(&chain).await;
}
