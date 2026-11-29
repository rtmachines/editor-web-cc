//! Tests of `POST /recipes/{ref}/versions/{n}/load` (task 7.17, ADR-0227 (ao), (ap), (bk), design
//! D10, `api.md` section 2.5, specs "Load form of an approved version" and "Answer of the load
//! form").
//!
//! The tests use the approved version 1 of `R-400` on the live `S7_1500` machine `M30`. The link
//! state of `M30` comes from `MachineLinkStore::record`, and a known request comes from
//! `seed_load_request`.

use std::time::Duration;

use axum::http::StatusCode;
use recipe_app::blocking::{AppSettings, Blocking, ExportSettings};
use recipe_app::memory::{Fault, FaultPoint};
use recipe_app::ports::{
    LinkPolicy, LoadRequestRow, MachineLinkStore as _, StatusEntry, StatusReport,
};
use recipe_domain::audit::AuditAction;
use recipe_domain::export::Sha256;
use recipe_domain::identity::{Role, UserId};
use recipe_domain::machine_link::{
    AdapterRunId, LoadRequestId, LoadRequestState, MachineState, ReportSeq,
};
use recipe_domain::plant::{MachineCode, MachineId};
use recipe_domain::recipe::{RecipeVersionId, VersionState};
use recipe_domain::timestamp::Timestamp;
use time::OffsetDateTime;
use uuid::Uuid;

use super::export_notice_tests::CURRENT_DATE_END;
use super::parameter_table_value_tests::seed_date_world;
use crate::pages::test_helpers::{assert_clean_html, assert_htmx_error};
use crate::test_support::plant::{World, world};
use crate::test_support::recipes::date_world::{MACHINE_ID, VERSION_ID};
use crate::test_support::{Fixture, Reply, TestSession};

/// The address of the load route of version 1 of `R-400`.
const LOAD_PATH: &str = "/recipes/R-400/versions/1/load";
/// The address of the machine page of `M30`.
const MACHINE_HREF: &str = "/machines/M30";
/// The id of the first load form.
const FIRST_ID: u128 = 0x7357_00a0_0000_0000_0000_0000_0000_0001;
/// The id of a known request of another version.
const OTHER_VERSION_ID: u128 = 0x7357_00a0_0000_0000_0000_0000_0000_0002;
/// The id of the account that sends the seeded reports. The in-memory store checks no user row.
const ADAPTER_NUMBER: u128 = 77;
/// The clock of the fixture starts at this Unix second (`test_support.rs`).
const NOW_SECONDS: i64 = 1_000_000;
/// The start of the answer of the load route.
const WRAPPER: &str = "<div id=\"version-load\">";
/// The start tag of the fresh load form.
const FORM_START: &str = "<form method=\"post\" action=\"/recipes/R-400/versions/1/load\"";

/// The id `number` as a `LoadRequestId`.
fn request_id(number: u128) -> LoadRequestId {
    LoadRequestId::from(Uuid::from_u128(number))
}

/// Return the instant `seconds` after the start of the clock. A negative value is before it.
fn at(seconds: i64) -> Timestamp {
    let start = NOW_SECONDS.checked_add(seconds).unwrap();
    Timestamp::from(OffsetDateTime::from_unix_timestamp(start).unwrap())
}

/// Build the world of the date recipe with the approved version 1 of `R-400` on `M30`.
fn approved_world() -> World {
    let world = world();
    seed_date_world(&world, CURRENT_DATE_END, VersionState::Approved);
    world
}

/// Apply one report for `M30` with the state `state`.
async fn report(world: &World, state: MachineState) {
    let entry = StatusEntry {
        machine: MachineCode::parse("M30").unwrap(),
        state,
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
}

/// The world of the success rules: a fresh link state `ready_for_changeover`.
async fn ready_world() -> World {
    let world = approved_world();
    report(&world, MachineState::ReadyForChangeover).await;
    world
}

/// Return a request of version 1 of `R-400` in the stored state `state`.
fn known_request(number: u128, state: LoadRequestState) -> LoadRequestRow {
    LoadRequestRow {
        id: request_id(number),
        machine: MachineId::from(MACHINE_ID),
        version: RecipeVersionId::from(VERSION_ID),
        content_sha256: Sha256::from([0_u8; 32]),
        requested_by: UserId::from(Uuid::from_u128(3)),
        requested_at: at(-500),
        claim_deadline: at(-440),
        state,
        claimed_by: None,
        claimed_at: None,
        result_deadline: None,
        ended_at: None,
        released_by: None,
        released_at: None,
        reported_at: None,
        received: None,
        outcome: None,
    }
}

/// Return the form body of a load form with the id `number` for `session`.
fn body_of(session: &TestSession, number: u128) -> String {
    format!(
        "csrf_token={}&load_request_id={}",
        session.csrf,
        Uuid::from_u128(number)
    )
}

/// Send the load form with the id `number` as `session`. `htmx` adds `HX-Request`.
async fn send(world: &World, session: &TestSession, number: u128, htmx: bool) -> Reply {
    world
        .post(session, LOAD_PATH, &body_of(session, number), htmx)
        .await
}

/// Return the value of the hidden field `load_request_id` of the fresh form in `body`.
fn fresh_id_of(body: &str) -> String {
    let (_before, rest) = body
        .split_once("name=\"load_request_id\" value=\"")
        .expect("the answer holds the fresh form");
    rest.split_once('"').unwrap().0.to_owned()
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
async fn load_route_success_answers_the_fragment_with_pending_and_a_fresh_form() {
    let world = ready_world().await;

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(reply.body.starts_with(WRAPPER), "{}", reply.body);
    assert!(reply.body.ends_with("</div>"), "{}", reply.body);
    assert!(
        reply.body.contains("<span>Pending</span>"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("R-400"), "{}", reply.body);
    let link = format!("<a class=\"target-link\" href=\"{MACHINE_HREF}\">Machine page M30</a>");
    assert!(reply.body.contains(&link), "{}", reply.body);
    assert!(reply.body.contains(FORM_START), "{}", reply.body);
    let fresh = fresh_id_of(&reply.body);
    assert!(LoadRequestId::parse(&fresh).is_ok(), "{fresh}");
    assert_ne!(fresh, Uuid::from_u128(FIRST_ID).to_string());
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadRequested]);
    assert_clean_html(&reply.body);
}

/// A fault at the first `Begin` stops the command before it writes. The route answers with the
/// normal error fragment and stores no request. The retry with the same id then succeeds.
#[tokio::test]
async fn load_route_with_a_database_fault_at_the_first_begin_stores_no_request() {
    let world = ready_world().await;
    let before = world.fixture.snapshot();
    world
        .fixture
        .store
        .fail_next(FaultPoint::Begin, Fault::Unavailable, 1);

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert!(reply.status.is_server_error(), "{}", reply.status);
    assert!(reply.body.contains("E-DB-"), "{}", reply.body);
    assert_eq!(reply.header("hx-retarget"), "#error-panel");
    assert!(!reply.body.contains(WRAPPER), "{}", reply.body);
    assert!(audit_actions(&world).is_empty());
    assert_eq!(world.fixture.snapshot(), before);
    let retry = send(&world, &world.operator, FIRST_ID, true).await;
    assert_eq!(retry.status, StatusCode::OK, "{}", retry.body);
    assert!(
        retry.body.contains("<span>Pending</span>"),
        "{}",
        retry.body
    );
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadRequested]);
}

/// A request without HTMX gets the plain error answer for the same fault, with no `Location`.
#[tokio::test]
async fn load_route_with_a_database_fault_at_the_first_begin_without_htmx_stores_no_request() {
    let world = ready_world().await;
    let before = world.fixture.snapshot();
    world
        .fixture
        .store
        .fail_next(FaultPoint::Begin, Fault::Unavailable, 1);

    let reply = send(&world, &world.operator, FIRST_ID, false).await;

    assert!(reply.status.is_server_error(), "{}", reply.status);
    assert_eq!(reply.header("location"), "");
    assert!(audit_actions(&world).is_empty());
    assert_eq!(world.fixture.snapshot(), before);
}

/// A retry of a lost answer finds the stored request and names its machine from the same command.
#[tokio::test]
async fn load_route_retry_of_a_lost_answer_names_the_machine_of_the_stored_request() {
    let world = ready_world().await;
    let first = send(&world, &world.operator, FIRST_ID, true).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);

    let retry = send(&world, &world.operator, FIRST_ID, true).await;

    let link = format!("<a class=\"target-link\" href=\"{MACHINE_HREF}\">Machine page M30</a>");
    assert!(retry.body.contains(&link), "{}", retry.body);
    assert!(retry.body.contains(FORM_START), "{}", retry.body);
}

#[tokio::test]
async fn load_route_success_fragment_comes_before_the_fresh_form() {
    let world = ready_world().await;

    let reply = send(&world, &world.engineer, FIRST_ID, true).await;

    let badge = reply.body.find("<span>Pending</span>").unwrap();
    let form = reply.body.find(FORM_START).unwrap();
    assert!(badge < form, "{}", reply.body);
}

#[tokio::test]
async fn load_route_success_fragment_is_polish_in_the_polish_interface() {
    let world = ready_world().await;
    let headers = [("hx-request", "true"), ("cookie", "recipe_lang=pl")];
    let body = body_of(&world.operator, FIRST_ID);

    let reply = crate::test_support::post_fields(
        &world.fixture.router(),
        LOAD_PATH,
        Some(&world.operator),
        &headers,
        &body,
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.contains("<span>Oczekuje</span>"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("Wgraj do M30"), "{}", reply.body);
}

#[tokio::test]
async fn load_route_without_htmx_gives_303_to_the_machine_page() {
    let world = ready_world().await;

    let reply = send(&world, &world.operator, FIRST_ID, false).await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    assert_eq!(reply.header("location"), MACHINE_HREF);
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadRequested]);
}

#[tokio::test]
async fn load_route_refused_by_a_running_machine_gives_the_error_fragment_of_e_lnk_002() {
    let world = approved_world();
    report(&world, MachineState::Running).await;
    let before = world.fixture.snapshot();

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-LNK-002");
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn load_route_refused_without_a_report_gives_e_lnk_001() {
    let world = approved_world();

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-LNK-001");
}

#[tokio::test]
async fn load_route_refused_by_an_active_request_gives_e_lnk_003() {
    let world = ready_world().await;
    let first = send(&world, &world.operator, FIRST_ID, true).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);

    let second = send(&world, &world.operator, OTHER_VERSION_ID, true).await;

    assert_htmx_error(&second, StatusCode::CONFLICT, "E-LNK-003");
}

#[tokio::test]
async fn load_route_busy_export_gate_gives_503_e_web_009_and_writes_nothing() {
    let settings = AppSettings {
        blocking: Blocking::new(Duration::from_secs(10), Duration::from_millis(50)),
        export: ExportSettings { permits: 0 },
        ..AppSettings::default()
    };
    let world = world_with(settings);
    seed_date_world(&world, CURRENT_DATE_END, VersionState::Approved);
    report(&world, MachineState::ReadyForChangeover).await;
    let before = world.fixture.snapshot();

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert_htmx_error(&reply, StatusCode::SERVICE_UNAVAILABLE, "E-WEB-009");
    assert_eq!(world.fixture.snapshot(), before);
}

/// Build the world of the plant data with the use-case settings `settings`.
fn world_with(settings: AppSettings) -> World {
    let fixture = Fixture::with_app_settings(settings);
    let admin = fixture.seed_session(1, Role::Administrator, false);
    let engineer = fixture.seed_session(2, Role::ProcessEngineer, false);
    let operator = fixture.seed_session(3, Role::Operator, false);
    let ids = fixture.seed_plant();
    World {
        fixture,
        ids,
        admin,
        engineer,
        operator,
    }
}

#[tokio::test]
async fn load_route_known_id_of_a_succeeded_request_names_succeeded() {
    let world = ready_world().await;
    world
        .fixture
        .store
        .seed_load_request(&known_request(FIRST_ID, LoadRequestState::Succeeded));
    let before = world.fixture.snapshot();

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.contains("<span>Succeeded</span>"),
        "{}",
        reply.body
    );
    assert!(
        !reply.body.contains("<span>Pending</span>"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains(FORM_START), "{}", reply.body);
    assert_ne!(
        fresh_id_of(&reply.body),
        Uuid::from_u128(FIRST_ID).to_string()
    );
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn load_route_known_pending_request_past_its_claim_deadline_names_expired() {
    let world = ready_world().await;
    world
        .fixture
        .store
        .seed_load_request(&known_request(FIRST_ID, LoadRequestState::Pending));
    let before = world.fixture.snapshot();

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.contains("<span>Expired</span>"),
        "{}",
        reply.body
    );
    assert!(
        !reply.body.contains("<span>Pending</span>"),
        "{}",
        reply.body
    );
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn load_route_known_claimed_request_past_its_result_deadline_names_unknown_result() {
    let world = ready_world().await;
    let claimed = LoadRequestRow {
        claimed_by: Some(UserId::from(Uuid::from_u128(ADAPTER_NUMBER))),
        claimed_at: Some(at(-480)),
        result_deadline: Some(at(-60)),
        ..known_request(FIRST_ID, LoadRequestState::Claimed)
    };
    world.fixture.store.seed_load_request(&claimed);

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.contains("<span>Unknown result</span>"),
        "{}",
        reply.body
    );
    assert!(
        !reply.body.contains("<span>Claimed</span>"),
        "{}",
        reply.body
    );
}

#[tokio::test]
async fn load_route_retry_of_a_lost_answer_stores_no_second_request() {
    let world = ready_world().await;
    let first = send(&world, &world.operator, FIRST_ID, true).await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    let after_first = world.fixture.snapshot();

    let retry = send(&world, &world.operator, FIRST_ID, true).await;

    assert_eq!(retry.status, StatusCode::OK, "{}", retry.body);
    assert!(
        retry.body.contains("<span>Pending</span>"),
        "{}",
        retry.body
    );
    assert_eq!(world.fixture.snapshot(), after_first);
    assert_eq!(audit_actions(&world), [AuditAction::RecipeLoadRequested]);
}

#[tokio::test]
async fn load_route_known_id_of_another_version_gives_e_lnk_018() {
    let world = ready_world().await;
    let other = LoadRequestRow {
        version: RecipeVersionId::from(Uuid::from_u128(0x7357_0005_0000_0000_0000_0000_0000_0f99)),
        ..known_request(FIRST_ID, LoadRequestState::Succeeded)
    };
    world.fixture.store.seed_load_request(&other);

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-LNK-018");
}

#[tokio::test]
async fn load_route_in_read_only_mode_gives_503_e_web_006_and_writes_nothing() {
    let world = ready_world().await;
    world.fixture.state.read_only().set(true);
    let before = world.fixture.snapshot();

    let reply = send(&world, &world.operator, FIRST_ID, true).await;

    assert_htmx_error(&reply, StatusCode::SERVICE_UNAVAILABLE, "E-WEB-006");
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn load_route_of_an_unknown_version_gives_404_e_web_005() {
    let world = ready_world().await;

    let reply = world
        .post(
            &world.operator,
            "/recipes/R-400/versions/9/load",
            &body_of(&world.operator, FIRST_ID),
            true,
        )
        .await;

    assert_htmx_error(&reply, StatusCode::NOT_FOUND, "E-WEB-005");
}

#[tokio::test]
async fn load_route_of_a_malformed_reference_gives_404_e_web_005() {
    let world = ready_world().await;

    let reply = world
        .post(
            &world.operator,
            "/recipes/x/versions/1/load",
            &body_of(&world.operator, FIRST_ID),
            true,
        )
        .await;

    assert_htmx_error(&reply, StatusCode::NOT_FOUND, "E-WEB-005");
}

#[tokio::test]
async fn load_route_with_a_bad_load_request_id_gives_422_e_web_008() {
    let world = ready_world().await;
    let body = format!(
        "csrf_token={}&load_request_id=not-a-uuid",
        world.operator.csrf
    );
    let before = world.fixture.snapshot();

    let reply = world.post(&world.operator, LOAD_PATH, &body, true).await;

    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn load_route_without_a_load_request_id_gives_422_e_web_008() {
    let world = ready_world().await;
    let body = format!("csrf_token={}", world.operator.csrf);

    let reply = world.post(&world.operator, LOAD_PATH, &body, true).await;

    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
}

#[tokio::test]
async fn load_route_with_an_unknown_field_gives_422_e_web_008() {
    let world = ready_world().await;
    let body = format!("{}&extra=1", body_of(&world.operator, FIRST_ID));
    let before = world.fixture.snapshot();

    let reply = world.post(&world.operator, LOAD_PATH, &body, true).await;

    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    assert_eq!(world.fixture.snapshot(), before);
}
