//! Tests of the fresh `load_request_id` of the load route (finding W-06, design D2).
//!
//! The tests replace the function of the state that gives the id of the fresh form. The replacement
//! fails like a system that gives no random bytes. The tests use the approved version 1 of `R-400`
//! on the live `S7_1500` machine `M30` with a fresh link state `ready_for_changeover`.

use axum::http::StatusCode;
use recipe_app::error::{AppError, TaskStage};
use recipe_app::ports::{
    Isolation, LinkPolicy, LoadRequestRow, MachineLinkStore as _, StatusEntry, StatusReport,
    Transaction as _,
};
use recipe_domain::audit::AuditAction;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{
    AdapterRunId, LoadRequestId, LoadRequestState, MachineState, ReportSeq,
};
use recipe_domain::plant::{MachineCode, MachineId};
use recipe_domain::recipe::{RecipeVersionId, VersionState};
use uuid::Uuid;

use super::export_notice_tests::CURRENT_DATE_END;
use super::parameter_table_value_tests::seed_date_world;
use crate::pages::test_helpers::assert_htmx_error;
use crate::test_support::plant::{World, world};
use crate::test_support::recipes::date_world::{MACHINE_ID, VERSION_ID};

/// The address of the load route of version 1 of `R-400`.
const LOAD_PATH: &str = "/recipes/R-400/versions/1/load";
/// The id of the load form that the test sends.
const FORM_ID: u128 = 0x7357_00a0_0000_0000_0000_0000_0000_0011;
/// The id of the account that sends the seeded report. The in-memory store checks no user row.
const ADAPTER_NUMBER: u128 = 77;

/// The function that replaces `new_load_request_id`. It fails like a system without random bytes.
fn failing_id() -> Result<LoadRequestId, AppError> {
    Err(AppError::TaskFailed {
        stage: TaskStage::Token,
    })
}

/// Build the world with a fresh link state `ready_for_changeover` and the failing id function.
async fn world_without_random_bytes() -> World {
    let mut world = world();
    seed_date_world(&world, CURRENT_DATE_END, VersionState::Approved);
    let entry = StatusEntry {
        machine: MachineCode::parse("M30").unwrap(),
        state: MachineState::ReadyForChangeover,
        loaded: None,
        claim: None,
    };
    let report = StatusReport {
        account: UserId::from(Uuid::from_u128(ADAPTER_NUMBER)),
        run_id: AdapterRunId::from(Uuid::from_u128(1)),
        seq: ReportSeq::parse(1).unwrap(),
        entries: vec![entry],
    };
    let outcomes = world
        .fixture
        .store
        .record(&report, &LinkPolicy::default())
        .await
        .unwrap();
    assert_eq!(outcomes.len(), 1);
    world.fixture.state = world
        .fixture
        .state
        .clone()
        .with_load_request_ids(failing_id);
    world
}

/// Send the load form as the Operator. `htmx` adds `HX-Request`.
async fn send(world: &World, htmx: bool) -> crate::test_support::Reply {
    let session = &world.operator;
    let body = format!(
        "csrf_token={}&load_request_id={}",
        session.csrf,
        Uuid::from_u128(FORM_ID)
    );
    world.post(session, LOAD_PATH, &body, htmx).await
}

/// Return the actions of the audit entries of the store.
fn audit_actions(world: &World) -> Vec<AuditAction> {
    world
        .fixture
        .store
        .audit_entries()
        .iter()
        .map(|entry| entry.action())
        .collect()
}

#[tokio::test]
async fn load_id_failure_before_the_command_gives_500_and_stores_no_request() {
    let world = world_without_random_bytes().await;
    let before = world.fixture.snapshot();

    let reply = send(&world, true).await;

    assert_htmx_error(&reply, StatusCode::INTERNAL_SERVER_ERROR, "E-WEB-011");
    assert!(audit_actions(&world).is_empty());
    assert_eq!(world.fixture.snapshot(), before);
}

/// Count the rows of `load_request` in the committed state of the store.
fn stored_request_count(world: &World) -> usize {
    format!("{:?}", world.fixture.store.state())
        .matches("LoadRequestRow {")
        .count()
}

/// Read the request `FORM_ID` through the port, like the contract cases of `recipe-db`.
async fn stored_form_request(world: &World) -> Option<LoadRequestRow> {
    let mut tx = world
        .fixture
        .store
        .begin_memory(Isolation::ReadOnly)
        .unwrap();
    tx.machine_link_reads()
        .load_request(LoadRequestId::from(Uuid::from_u128(FORM_ID)))
        .await
        .unwrap()
}

#[tokio::test]
async fn load_id_function_is_not_called_for_a_request_without_htmx() {
    let world = world_without_random_bytes().await;

    assert_eq!(stored_request_count(&world), 0);

    let reply = send(&world, false).await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    assert_eq!(reply.header("location"), "/machines/M30");
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadRequested]);
    assert_eq!(stored_request_count(&world), 1);
    let stored = stored_form_request(&world).await.unwrap();
    assert_eq!(stored.id, LoadRequestId::from(Uuid::from_u128(FORM_ID)));
    assert_eq!(stored.machine, MachineId::from(MACHINE_ID));
    assert_eq!(stored.version, RecipeVersionId::from(VERSION_ID));
    assert_eq!(stored.state, LoadRequestState::Pending);
}
