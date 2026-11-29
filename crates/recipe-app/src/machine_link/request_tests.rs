//! Tests of `RequestRecipeLoad`: the pre-check (task 6.4) and the rule order (task 6.5).

use std::time::Duration;

use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{EffectiveLoadRequestState, LoadRequestId, LoadRequestState};
use recipe_domain::plant::{MachineCode, PlcPlatform, UnitPath};
use recipe_domain::recipe::VersionState;
use time::Duration as TimeDuration;

use super::{
    Loadability, RequestCheck, RequestPolicy, RequestRecipeLoad, RequestRecipeLoadInput,
    VersionCheck,
};
use crate::auth::Operation;
use crate::blocking::{AppSettings, Blocking, ExportSettings};
use crate::context::{AppContext, UseCase};
use crate::error::{AppError, TimeoutStage};
use crate::memory::JournalEntry;
use crate::memory::fixtures::{
    Fixture, actor, instant, meta, mid, recipe_with, reference, user, utf8_machine, uuid, vid,
};
use crate::ports::{Isolation, LinkPolicy, LoadRequestRow};
use recipe_domain::timestamp::Timestamp;

/// Bound of a wait for an export permit. The clock is paused, so the bound is virtual time.
const PERMIT_WAIT_BOUND: Duration = Duration::from_secs(10);

/// A fixture with the live machine M1 and its recipe R1: version 1 approved, version 2 a draft.
pub(super) fn world() -> Fixture {
    let fixture = Fixture::new();
    let machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    fixture.seed_approved_and_draft(&machine, 1, "R1");
    fixture
}

/// The context with one export permit and the given `timeout.export`.
fn one_permit(fixture: &Fixture, export: Duration) -> AppContext {
    fixture.context_with(AppSettings {
        blocking: Blocking::new(Duration::from_secs(10), export),
        export: ExportSettings { permits: 1 },
        ..AppSettings::default()
    })
}

pub(super) fn input(number: u32, id: u128) -> RequestRecipeLoadInput {
    RequestRecipeLoadInput {
        reference: reference("R1"),
        number,
        request_id: LoadRequestId::from(uuid(id)),
    }
}

/// A `pending` request of M1 for the version `version`, made now.
pub(super) fn pending(id: u128, version: u128) -> LoadRequestRow {
    let now = Timestamp::from(instant());
    LoadRequestRow {
        id: LoadRequestId::from(uuid(id)),
        machine: mid(1),
        version: vid(version),
        content_sha256: Sha256::from([0; 32]),
        requested_by: user(4),
        requested_at: now,
        claim_deadline: Timestamp::from(instant().checked_add(TimeDuration::seconds(60)).unwrap()),
        state: LoadRequestState::Pending,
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

async fn check(
    context: AppContext,
    role: Role,
    input: RequestRecipeLoadInput,
) -> Result<RequestCheck, AppError> {
    use_case(context).check(&actor(role), &meta(), input).await
}

pub(super) fn use_case(context: AppContext) -> RequestRecipeLoad {
    RequestRecipeLoad::new(context, LinkPolicy::default(), RequestPolicy::default())
}

fn journal_since(fixture: &Fixture, own_lines: usize) -> Vec<JournalEntry> {
    fixture
        .store
        .journal()
        .into_iter()
        .skip(own_lines)
        .collect()
}

fn new_check(result: Result<RequestCheck, AppError>) -> VersionCheck {
    match result.unwrap() {
        RequestCheck::New(version) => Some(version),
        RequestCheck::Stored(_) => None,
    }
    .expect("the id must be new")
}

#[test]
fn request_recipe_load_check_is_a_command_of_the_recipe_load_request_permission() {
    assert_eq!(
        <RequestRecipeLoad as UseCase>::OPERATION,
        Operation::RequestRecipeLoad
    );
}

#[tokio::test]
async fn request_recipe_load_check_checks_the_permission_before_a_read() {
    let fixture = world();
    fixture.seed_actors();
    let own_lines = fixture.store.journal().len();

    let result = check(fixture.context(), Role::ExportClient, input(1, 9)).await;

    assert!(matches!(result, Err(AppError::Forbidden { .. })));
    assert!(journal_since(&fixture, own_lines).is_empty());
}

#[tokio::test]
async fn request_recipe_load_check_runs_the_loadable_check_before_the_transaction() {
    let fixture = world();
    let own_lines = fixture.store.journal().len();

    let version = new_check(check(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(version.loadability, Loadability::Loadable);
    assert_eq!(version.version, vid(101));
    assert_eq!(version.machine, mid(1));
    assert_eq!(
        journal_since(&fixture, own_lines),
        vec![
            JournalEntry::Begin(Isolation::ReadOnly),
            JournalEntry::Begin(Isolation::RepeatableRead),
        ]
    );
    assert!(fixture.store.state().load_requests.is_empty());
}

#[tokio::test(start_paused = true)]
async fn request_recipe_load_check_gives_web_009_for_a_busy_gate_and_starts_no_transaction() {
    let fixture = world();
    let own_lines = fixture.store.journal().len();
    let context = one_permit(&fixture, Duration::from_secs(1));
    let held = context.export_gate.acquire().await.unwrap();

    let error = tokio::time::timeout(
        PERMIT_WAIT_BOUND,
        check(context, Role::Operator, input(1, 9)),
    )
    .await
    .expect("the wait for the permit did not end inside timeout.export")
    .unwrap_err();

    assert_eq!(error.code(), ErrorCode::WEB_009);
    assert!(matches!(
        error,
        AppError::Timeout {
            stage: TimeoutStage::Export
        }
    ));
    assert_eq!(
        journal_since(&fixture, own_lines),
        vec![JournalEntry::Begin(Isolation::ReadOnly)]
    );
    assert!(fixture.store.state().load_requests.is_empty());
    assert!(fixture.store.audit_entries().is_empty());
    drop(held);
}

#[tokio::test]
async fn request_recipe_load_check_gives_lnk_015_for_a_version_of_a_utf8_machine() {
    let fixture = Fixture::new();
    let machine = utf8_machine(1, "M1");
    fixture.store.seed_machine(&machine);
    let recipe = recipe_with((1, 1), "R1", &[(101, VersionState::Approved)]);
    fixture
        .store
        .seed_recipe(&recipe, machine.platform(), user(2));

    let version = new_check(check(fixture.context(), Role::Operator, input(1, 9)).await);

    assert_eq!(version.loadability, Loadability::NotLoadable);
    let error = version.require_loadable().unwrap_err();
    assert_eq!(error.code(), ErrorCode::LNK_015);
    assert!(fixture.store.state().load_requests.is_empty());
}

#[tokio::test]
async fn request_recipe_load_check_takes_no_permit_for_a_draft_version() {
    let fixture = world();
    let own_lines = fixture.store.journal().len();

    let version = new_check(check(fixture.context(), Role::Operator, input(2, 9)).await);

    assert_eq!(version.loadability, Loadability::NotApproved);
    assert_eq!(version.version, vid(102));
    assert_eq!(
        journal_since(&fixture, own_lines),
        vec![JournalEntry::Begin(Isolation::ReadOnly)]
    );
}

#[tokio::test]
async fn request_recipe_load_check_reads_the_whole_machine_only_for_an_approved_new_id() {
    let fixture = world();
    fixture
        .store
        .seed_orphan_unit(mid(1), UnitPath::parse("U9.1").unwrap());
    fixture.store.seed_load_request(&pending(9, 101));

    let approved_new = check(fixture.context(), Role::Operator, input(1, 10)).await;
    let draft_new = new_check(check(fixture.context(), Role::Operator, input(2, 11)).await);
    let known = check(fixture.context(), Role::Operator, input(1, 9)).await;

    assert!(matches!(approved_new, Err(AppError::Storage(_))));
    assert_eq!(draft_new.loadability, Loadability::NotApproved);
    let stored = match known.unwrap() {
        RequestCheck::Stored(stored) => Some(stored),
        RequestCheck::New(_) => None,
    }
    .expect("a known id must give the stored request");
    assert_eq!(stored.machine, MachineCode::parse("M1").unwrap());
}

#[tokio::test(start_paused = true)]
async fn request_recipe_load_check_gives_the_stored_request_of_a_known_id_without_a_permit() {
    let fixture = world();
    let stored = pending(9, 101);
    fixture.store.seed_load_request(&stored);
    let own_lines = fixture.store.journal().len();
    let context = one_permit(&fixture, Duration::from_secs(1));
    let held = context.export_gate.acquire().await.unwrap();

    let answer = tokio::time::timeout(
        PERMIT_WAIT_BOUND,
        check(context.clone(), Role::Operator, input(1, 9)),
    )
    .await
    .expect("a known id waited for a permit")
    .unwrap();

    let effective = match answer {
        RequestCheck::Stored(effective) => Some(effective),
        RequestCheck::New(_) => None,
    }
    .expect("a known id must give the stored request");
    assert_eq!(effective.request.row, stored);
    assert_eq!(effective.request.state, EffectiveLoadRequestState::Pending);
    assert_eq!(effective.machine, MachineCode::parse("M1").unwrap());
    assert_eq!(context.export_gate.available(), 0);
    assert_eq!(
        journal_since(&fixture, own_lines),
        vec![JournalEntry::Begin(Isolation::ReadOnly)]
    );
    drop(held);
}

#[tokio::test]
async fn request_recipe_load_check_gives_lnk_018_for_a_known_id_with_another_version() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 102));

    let error = check(fixture.context(), Role::Operator, input(1, 9))
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_018);
    assert_eq!(fixture.store.state().load_requests.len(), 1);
}

#[tokio::test]
async fn request_recipe_load_check_gives_lnk_018_for_a_known_id_of_another_machine() {
    let fixture = world();
    let mut other = pending(9, 101);
    other.machine = mid(2);
    fixture.store.seed_load_request(&other);

    let error = check(fixture.context(), Role::Operator, input(1, 9))
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_018);
}

#[tokio::test]
async fn request_recipe_load_check_gives_web_005_for_an_unknown_version_number() {
    let fixture = world();

    let error = check(fixture.context(), Role::Operator, input(7, 9))
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::WEB_005);
}

#[tokio::test]
async fn request_recipe_load_check_takes_no_lock() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(8, 101));

    new_check(check(fixture.context(), Role::Operator, input(1, 9)).await);

    assert!(
        !fixture
            .store
            .journal()
            .iter()
            .any(|line| matches!(line, JournalEntry::Lock(_)))
    );
}

#[tokio::test]
async fn request_recipe_load_check_gives_lnk_018_for_a_known_id_with_an_unknown_version_number() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));

    let error = check(fixture.context(), Role::Operator, input(7, 9))
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_018);
}

#[tokio::test]
async fn request_recipe_load_check_gives_lnk_018_for_a_known_id_with_an_unknown_reference() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(9, 101));
    let mut other = input(1, 9);
    other.reference = reference("R2");

    let error = check(fixture.context(), Role::Operator, other)
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_018);
}
