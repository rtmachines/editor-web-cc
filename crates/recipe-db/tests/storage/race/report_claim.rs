//! A claim that commits while a status report reads its open requests (W-05, design D1).
//!
//! The report holds at a gate inside its read of the open requests. The claim of the same request
//! runs to its commit while the report waits. The report then must show the request in one field
//! only. Two reads on two snapshots would show it in `pending` and in `claimed`.
//!
//! The gate lives in the test database only. The function `gate_open_read()` waits for the gate
//! key when the running statement reads `load_request` as the alias `l` and joins
//! `recipe_version`. A policy of row-level security calls the function for each row that
//! `recipe_app` reads. The statements of the claim use other aliases, so the gate never stops
//! the claim. The production code has no seam.

use recipe_app::machine_link::{ClaimLoadRequest, ClaimLoadRequestInput};
use recipe_app::ports::{EntryResult, LinkPolicy, OpenRequest, StatusEntry, StatusReport};
use recipe_domain::machine_link::{AdapterRunId, LoadRequestId, MachineState, ReportSeq};
use uuid::Uuid;

use crate::support::app::App;
use crate::support::fixtures::{self, TWIN_CAT};
use crate::support::gate::{self, gate_statement};
use crate::support::hold::bounded;

/// The hash of the seeded request.
const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// The condition of the gate: the statement of the report reads the open requests.
const OPEN_READ: &str =
    "pg_catalog.strpos(pg_catalog.current_query(), 'FROM load_request l JOIN recipe_version') > 0";

/// The statement that creates the function of the gate.
fn gate_function() -> String {
    format!(
        "CREATE FUNCTION gate_open_read() RETURNS boolean LANGUAGE plpgsql VOLATILE \
         SET search_path = pg_catalog, public, pg_temp AS $$ \
         BEGIN {} RETURN true; END $$",
        gate_statement(OPEN_READ)
    )
}

/// Put the gate on the reads of `recipe_app` from `load_request`.
///
/// The policy is the only one of the table. A second permissive policy with `true` would join
/// the gate with `OR`, and the planner could then skip the call.
async fn install_read_gate(app: &mut App) {
    for statement in [
        gate_function(),
        "ALTER TABLE load_request ENABLE ROW LEVEL SECURITY".to_owned(),
        "CREATE POLICY gate_read ON load_request FOR ALL TO recipe_app \
         USING (gate_open_read()) WITH CHECK (true)"
            .to_owned(),
    ] {
        sqlx::query(&statement).execute(app.admin()).await.unwrap();
    }
}

/// Insert an approved version for `machine` and a `pending` request of it.
async fn seed_pending(app: &mut App, machine: Uuid) -> Uuid {
    let user = *app.user.user().as_uuid();
    let recipe = fixtures::recipe(app.migrator(), machine, TWIN_CAT, user).await;
    let version = fixtures::draft_version(app.migrator(), recipe, TWIN_CAT, 1, user).await;
    fixtures::approve(app.migrator(), version, user).await;
    let id = Uuid::new_v4();
    sqlx::query(&format!(
        "INSERT INTO load_request \
             (id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
              claim_deadline, state) \
         VALUES ($1, $2, $3, '{HASH}', $4, now(), now() + interval '60 seconds', 'pending')"
    ))
    .bind(id)
    .bind(machine)
    .bind(version)
    .bind(user)
    .execute(app.migrator())
    .await
    .unwrap();
    id
}

/// The `pending` and the `claimed` field of an applied result. A refused result gives `None`.
fn open_fields(result: &EntryResult) -> Option<(Option<&OpenRequest>, Option<&OpenRequest>)> {
    match result {
        EntryResult::Applied {
            pending, claimed, ..
        } => Some((pending.as_ref(), claimed.as_ref())),
        EntryResult::Refused { .. } => None,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn report_claim_a_claim_that_commits_during_the_read_shows_the_request_in_one_field() {
    let mut app = App::create_with(&gate::pool()).await;
    let machine = app.seed_machine(TWIN_CAT, &["U1"]).await;
    let request = seed_pending(&mut app, machine.id).await;
    install_read_gate(&mut app).await;
    let report = StatusReport {
        account: app.user.user(),
        run_id: AdapterRunId::from(Uuid::new_v4()),
        seq: ReportSeq::parse(1).unwrap(),
        entries: vec![StatusEntry {
            machine: machine.code,
            state: MachineState::Running,
            loaded: None,
            claim: None,
        }],
    };
    let store = app.database().machine_link();
    app.close_gate().await;
    let reading = tokio::spawn(async move { store.record(&report, &LinkPolicy::default()).await });
    app.wait_until_at_gate().await;

    let claim = ClaimLoadRequest::new(app.context(), LinkPolicy::default());
    let (user, meta) = (app.user.clone(), app.meta.clone());
    let input = ClaimLoadRequestInput {
        request_id: LoadRequestId::from(request),
    };
    let claimed = bounded(tokio::spawn(async move {
        claim.execute(&user, &meta, input).await
    }))
    .await
    .unwrap();
    app.open_gate().await;
    let mut outcomes = bounded(reading).await.unwrap().unwrap();

    claimed.unwrap();
    assert_eq!(outcomes.len(), 1);
    let result = outcomes.remove(0).result;
    let (pending, claimed) = open_fields(&result).expect("the report applies");
    let shown: Vec<_> = [pending, claimed].into_iter().flatten().collect();
    assert_eq!(shown.len(), 1, "one request in one field: {result:?}");
    assert_eq!(*shown[0].id.as_uuid(), request);
}
