//! Tests of the query `GetMachineLink` (task 6.2 of `machine-link`).

use std::time::Duration;

use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{
    AdapterRunId, EffectiveLinkState, EffectiveLoadRequestState, LoadRequestId, LoadRequestState,
    MachineState, ReportSeq,
};
use recipe_domain::plant::{MachineCode, PlcPlatform};
use recipe_domain::timestamp::Timestamp;
use time::Duration as TimeDuration;

use super::{GetMachineLink, GetMachineLinkInput, LoadedComparison, MachineLinkStatus};
use crate::auth::Operation;
use crate::context::UseCase;
use crate::error::AppError;
use crate::memory::fixtures::{
    Fixture, actor, instant, locks, meta, mid, reference, user, uuid, vid,
};
use crate::ports::{
    LinkPolicy, LoadRequestRow, LoadedRecipe, MachineLinkStore as _, StatusEntry, StatusReport,
};

/// `machine_link.stale_after` of the tests.
const STALE_AFTER: Duration = Duration::from_secs(30);

fn policy() -> LinkPolicy {
    LinkPolicy {
        stale_after: STALE_AFTER,
        result_timeout: Duration::from_secs(120),
    }
}

/// The instant `seconds` after the start of the test clock.
fn at(seconds: i64) -> Timestamp {
    Timestamp::from(
        instant()
            .checked_add(TimeDuration::seconds(seconds))
            .unwrap(),
    )
}

/// A fixture with the live machine M1 and its recipe R1 with an approved version.
///
/// The hash of that approved version is 32 bytes of zero.
fn world() -> Fixture {
    let fixture = Fixture::new();
    let machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    fixture.seed_approved_and_draft(&machine, 1, "R1");
    fixture
}

/// Store a status report of M1 at the current time of the clock.
async fn report(fixture: &Fixture, loaded: Option<LoadedRecipe>) {
    let report = StatusReport {
        account: user(7),
        run_id: AdapterRunId::from(uuid(1)),
        seq: ReportSeq::parse(0).unwrap(),
        entries: vec![StatusEntry {
            machine: MachineCode::parse("M1").unwrap(),
            state: MachineState::Running,
            loaded,
            claim: None,
        }],
    };
    fixture.store.record(&report, &policy()).await.unwrap();
}

fn loaded(reference_text: &str, hash: u8) -> LoadedRecipe {
    LoadedRecipe {
        reference: reference(reference_text),
        version: 1,
        content_sha256: Sha256::from([hash; 32]),
    }
}

/// A `pending` request of M1 made 10 seconds before the start. It expires 50 seconds after it.
fn pending(id: u128) -> LoadRequestRow {
    LoadRequestRow {
        id: LoadRequestId::from(uuid(id)),
        machine: mid(1),
        version: vid(101),
        content_sha256: Sha256::from([0; 32]),
        requested_by: user(90),
        requested_at: at(-10),
        claim_deadline: at(50),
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

/// A request that account 7 claimed 5 seconds before the start.
fn claimed(id: u128, result_deadline: Timestamp) -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Claimed,
        claimed_by: Some(user(7)),
        claimed_at: Some(at(-5)),
        result_deadline: Some(result_deadline),
        ..pending(id)
    }
}

async fn read(fixture: &Fixture) -> MachineLinkStatus {
    GetMachineLink::new(fixture.context(), policy())
        .execute(
            &actor(Role::Operator),
            &meta(),
            GetMachineLinkInput { machine: mid(1) },
        )
        .await
        .unwrap()
}

fn advance(fixture: &Fixture, seconds: i64) {
    fixture.clock.advance(TimeDuration::seconds(seconds));
}

#[tokio::test]
async fn get_machine_link_checks_the_permission_first() {
    let fixture = world();
    let result = GetMachineLink::new(fixture.context(), policy())
        .execute(
            &actor(Role::ExportClient),
            &meta(),
            GetMachineLinkInput { machine: mid(1) },
        )
        .await;

    assert!(matches!(
        result,
        Err(AppError::Forbidden {
            operation: Operation::GetMachineLink
        })
    ));
    assert_eq!(
        result.err().map(|error| error.code()),
        Some(ErrorCode::WEB_002)
    );
    assert_eq!(fixture.sink.events().len(), 1, "one security event");
    assert!(fixture.store.journal().is_empty(), "no transaction opens");
    assert_eq!(GetMachineLink::OPERATION, Operation::GetMachineLink);
}

#[tokio::test]
async fn get_machine_link_a_machine_without_a_row_has_no_link() {
    let fixture = world();
    let status = read(&fixture).await;

    assert_eq!(status.state, EffectiveLinkState::NoLink);
    assert_eq!(status.read_at, at(0));
    assert!(status.link.is_none());
    assert!(status.loaded.is_none());
    assert!(status.active.is_none());
    assert!(status.last_finished.is_none());
    assert!(locks(&fixture.store).is_empty(), "a query takes no lock");
}

#[tokio::test]
async fn get_machine_link_a_row_exactly_stale_after_old_gives_no_link() {
    let fixture = world();
    report(&fixture, None).await;
    advance(&fixture, 30);
    let status = read(&fixture).await;

    assert_eq!(status.state, EffectiveLinkState::NoLink);
    assert!(
        status.loaded.is_none(),
        "a stale row shows no loaded recipe"
    );
    assert!(
        status.link.is_some(),
        "the time of the last report stays known"
    );
}

#[tokio::test]
async fn get_machine_link_a_row_one_second_younger_is_fresh() {
    let fixture = world();
    report(&fixture, None).await;
    advance(&fixture, 29);
    let status = read(&fixture).await;

    assert_eq!(
        status.state,
        EffectiveLinkState::Reported(MachineState::Running)
    );
}

#[tokio::test]
async fn get_machine_link_a_claimed_request_after_its_deadline_gives_unknown() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(7, at(0)));
    let status = read(&fixture).await;

    let active = status.active.expect("an unknown request is active");
    assert_eq!(active.request.state, EffectiveLoadRequestState::Unknown);
    assert_eq!(active.request.row.id, LoadRequestId::from(uuid(7)));
    assert!(status.last_finished.is_none());
}

#[tokio::test]
async fn get_machine_link_a_claimed_request_before_its_deadline_is_claimed() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(7, at(1)));
    let status = read(&fixture).await;

    assert_eq!(
        status.active.map(|active| active.request.state),
        Some(EffectiveLoadRequestState::Claimed)
    );
}

#[tokio::test]
async fn get_machine_link_a_pending_request_before_its_deadline_is_active() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7));
    let status = read(&fixture).await;

    assert_eq!(
        status.active.map(|active| active.request.state),
        Some(EffectiveLoadRequestState::Pending)
    );
    assert!(status.last_finished.is_none());
}

#[tokio::test]
async fn get_machine_link_an_overdue_pending_request_is_finished_and_not_active() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7));
    advance(&fixture, 50);
    let status = read(&fixture).await;

    assert!(status.active.is_none());
    let finished = status
        .last_finished
        .expect("an overdue request is finished");
    assert_eq!(finished.request.state, EffectiveLoadRequestState::Expired);
    assert_eq!(finished.request.row.id, LoadRequestId::from(uuid(7)));
}

#[tokio::test]
async fn get_machine_link_names_the_reference_number_and_the_version_number_of_each_request() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7));
    advance(&fixture, 50);
    let overdue = read(&fixture).await;
    let finished = overdue
        .last_finished
        .expect("an overdue request is finished");
    assert_eq!(finished.reference, reference("R1"));
    assert_eq!(finished.version_number, 1);

    let fixture = world();
    fixture.store.seed_load_request(&claimed(8, at(1)));
    let active = read(&fixture)
        .await
        .active
        .expect("a claimed request is active");
    assert_eq!(active.reference, reference("R1"));
    assert_eq!(active.version_number, 1);
}

#[tokio::test]
async fn get_machine_link_compares_the_loaded_recipe_with_the_approved_version() {
    let mut found = Vec::new();
    for loaded_recipe in [loaded("R1", 0), loaded("R1", 1), loaded("R9", 0)] {
        let fixture = world();
        report(&fixture, Some(loaded_recipe)).await;
        found.push(read(&fixture).await.loaded);
    }

    assert_eq!(
        found,
        vec![
            Some(LoadedComparison::ApprovedVersion),
            Some(LoadedComparison::OtherVersion),
            Some(LoadedComparison::UnknownRecipe),
        ]
    );
}

#[tokio::test]
async fn get_machine_link_a_fresh_row_without_a_loaded_recipe_gives_unknown_recipe() {
    let fixture = world();
    report(&fixture, None).await;

    assert_eq!(
        read(&fixture).await.loaded,
        Some(LoadedComparison::UnknownRecipe)
    );
}
