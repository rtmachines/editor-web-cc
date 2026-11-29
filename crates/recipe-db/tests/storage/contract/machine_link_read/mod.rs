//! Contract cases of `MachineLinkReads::machine_link`, task 5.9 of `machine-link` (ADR-0227,
//! design D6 and D10).
//!
//! Each case runs on `MemoryStore` and on `Database` with the same assertions. The seeds go
//! through the ports. A read opens a `READ ONLY` transaction, as the use case `GetMachineLink` does.
//! A zero claim timeout makes a `pending` request overdue at once, because a deadline is reached
//! when `now()` is equal to or later than it.

use std::time::Duration;

use recipe_app::ports::{Isolation, NewLoadRequest};
use recipe_app::ports::{
    LinkPolicy, LoadRequestRow, LoadResultBody, LoadedLookup, LoadedRecipe, MachineLinkView,
    StatusEntry, StatusReport, StoredOutcome,
};
use recipe_domain::machine_link::{
    AdapterRunId, LoadRequestId, LoadRequestState, MachineState, ReportSeq,
};
use recipe_domain::plant::{MachineCode, MachineId};
use recipe_domain::recipe::ReferenceNumber;
use uuid::Uuid;

use super::harness::{Harness, begin, commit, fixture_hash};
use super::load_request_request::fixtures::{World, new_request, seed_request, world};
use super::recipe_seed::retire;

/// The result timeout of the claims, in seconds.
const RESULT_TIMEOUT_SECONDS: u64 = 600;
/// The version number that the link reports as loaded.
const LOADED_VERSION: u32 = 1;
/// The number of the approved version that `world` seeds.
const SEEDED_VERSION_NUMBER: u32 = 1;

/// The code that `world` gives to the machine number `n`.
fn code(n: u128) -> MachineCode {
    MachineCode::parse(&format!("M{n}")).unwrap()
}

/// The reference number that `world` gives to the recipe number `n`.
fn reference(n: u128) -> ReferenceNumber {
    ReferenceNumber::parse(&format!("REF{n}")).unwrap()
}

/// Apply one status report of the harness user for the machine number `n`.
async fn report(h: &dyn Harness, n: u128, loaded: Option<LoadedRecipe>) {
    let report = StatusReport {
        account: h.user(),
        run_id: AdapterRunId::from(Uuid::from_u128(0x77)),
        seq: ReportSeq::parse(1).unwrap(),
        entries: vec![StatusEntry {
            machine: code(n),
            state: MachineState::Running,
            loaded,
            claim: None,
        }],
    };
    let outcomes = h
        .machine_link_store()
        .record(&report, &LinkPolicy::default())
        .await
        .unwrap();
    assert_eq!(outcomes.len(), 1);
}

/// The loaded recipe of the machine number `n` with the hash of the approval seed.
fn loaded(n: u128) -> LoadedRecipe {
    LoadedRecipe {
        reference: reference(n),
        version: LOADED_VERSION,
        content_sha256: fixture_hash(),
    }
}

/// Read the view in a `READ ONLY` transaction. Return it with `now()` of that transaction.
async fn view(
    h: &dyn Harness,
    machine: MachineId,
) -> (MachineLinkView, recipe_domain::timestamp::Timestamp) {
    let mut tx = h.unit_of_work().begin(Isolation::ReadOnly).await.unwrap();
    let now = tx.load_requests().transaction_time().await.unwrap();
    let view = tx.machine_link_reads().machine_link(machine).await.unwrap();
    (view, now)
}

/// Insert the request `new` and claim it by the harness user.
async fn claimed(h: &dyn Harness, world: &World, new: &NewLoadRequest) -> LoadRequestRow {
    let stored = seed_request(h, new).await;
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(stored.id).await.unwrap();
    tx.load_requests()
        .claim_request(
            stored.id,
            h.user(),
            Duration::from_secs(RESULT_TIMEOUT_SECONDS),
        )
        .await
        .unwrap();
    commit(h, tx, world.machine).await;
    reread(h, stored.id).await
}

/// Store the first result `succeeded` of the claimed or released request `id`.
async fn succeed(h: &dyn Harness, world: &World, id: LoadRequestId) -> LoadRequestRow {
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(id).await.unwrap();
    let body = LoadResultBody::Succeeded {
        content_sha256: fixture_hash(),
    };
    tx.load_requests()
        .record_result(id, &body, &StoredOutcome::Succeeded)
        .await
        .unwrap();
    commit(h, tx, world.machine).await;
    reread(h, id).await
}

/// Move the claimed request `id` to `released` by the harness user.
pub(super) async fn release(h: &dyn Harness, world: &World, id: LoadRequestId) -> LoadRequestRow {
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(id).await.unwrap();
    tx.load_requests()
        .release_request(id, h.user())
        .await
        .unwrap();
    commit(h, tx, world.machine).await;
    reread(h, id).await
}

/// Move the pending request `id` to `cancelled`.
async fn cancel(h: &dyn Harness, world: &World, id: LoadRequestId) -> LoadRequestRow {
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(id).await.unwrap();
    tx.load_requests().cancel_request(id).await.unwrap();
    commit(h, tx, world.machine).await;
    reread(h, id).await
}

/// Read the stored row of the request `id`.
async fn reread(h: &dyn Harness, id: LoadRequestId) -> LoadRequestRow {
    super::load_request_request::fixtures::read(h, id)
        .await
        .expect("the row stays")
}

async fn the_read_gives_the_row_the_active_request_the_last_finished_request_and_the_approved_hash(
    h: &dyn Harness,
) {
    let world = world(h, 1).await;
    report(h, 1, Some(loaded(1))).await;
    let first = claimed(h, &world, &new_request(h, &world, 1)).await;
    let finished = succeed(h, &world, first.id).await;
    let active = seed_request(h, &new_request(h, &world, 2)).await;

    let (view, now) = view(h, world.machine).await;

    assert_eq!(view.read_at, now);
    let link = view.link.expect("the machine has a link row");
    assert_eq!(link.machine, world.machine);
    assert_eq!(link.state, MachineState::Running);
    assert_eq!(link.loaded, Some(loaded(1)));
    assert_eq!(link.reported_by, h.user());
    let linked_active = view.active.expect("the pending request is active");
    assert_eq!(linked_active.row, active);
    assert_eq!(linked_active.reference, reference(1));
    assert_eq!(linked_active.version_number, SEEDED_VERSION_NUMBER);
    let linked_finished = view.last_finished.expect("the result finished a request");
    assert_eq!(linked_finished.row, finished);
    assert_eq!(linked_finished.reference, reference(1));
    assert_eq!(linked_finished.version_number, SEEDED_VERSION_NUMBER);
    assert_eq!(
        view.loaded_lookup,
        LoadedLookup::Known {
            approved_sha256: Some(fixture_hash())
        }
    );
}

contract_case!(
    the_read_gives_the_row_the_active_request_the_last_finished_request_and_the_approved_hash,
    machine_link_read_gives_the_row_the_requests_and_the_hash_memory,
    machine_link_read_gives_the_row_the_requests_and_the_hash_postgres
);

async fn a_late_result_of_an_older_request_after_a_newer_active_request_gives_both(
    h: &dyn Harness,
) {
    let world = world(h, 1).await;
    let older = claimed(h, &world, &new_request(h, &world, 1)).await;
    release(h, &world, older.id).await;
    let newer = seed_request(h, &new_request(h, &world, 2)).await;
    let late = succeed(h, &world, older.id).await;

    let (view, _) = view(h, world.machine).await;

    assert_eq!(late.state, LoadRequestState::Succeeded);
    assert!(
        late.released_at.is_some(),
        "the release stays after the late result"
    );
    assert_eq!(view.active.map(|linked| linked.row), Some(newer));
    assert_eq!(view.last_finished.map(|linked| linked.row), Some(late));
}

contract_case!(
    a_late_result_of_an_older_request_after_a_newer_active_request_gives_both,
    machine_link_read_late_result_gives_both_requests_memory,
    machine_link_read_late_result_gives_both_requests_postgres
);

async fn an_overdue_pending_request_is_the_last_finished_request_after_two_finished_ones(
    h: &dyn Harness,
) {
    let world = world(h, 1).await;
    let first = claimed(h, &world, &new_request(h, &world, 1)).await;
    succeed(h, &world, first.id).await;
    let second = seed_request(h, &new_request(h, &world, 2)).await;
    cancel(h, &world, second.id).await;
    let mut overdue = new_request(h, &world, 3);
    overdue.claim_timeout = Duration::ZERO;
    let expiry = seed_request(h, &overdue).await;

    let (view, _) = view(h, world.machine).await;

    assert_eq!(expiry.state, LoadRequestState::Pending);
    let linked = view.last_finished.expect("an overdue request is finished");
    assert_eq!(linked.reference, reference(1));
    assert_eq!(linked.version_number, SEEDED_VERSION_NUMBER);
    assert_eq!(view.active.map(|linked| linked.row), Some(expiry.clone()));
    assert_eq!(linked.row, expiry);
}

contract_case!(
    an_overdue_pending_request_is_the_last_finished_request_after_two_finished_ones,
    machine_link_read_lazy_expiry_is_the_last_finished_request_memory,
    machine_link_read_lazy_expiry_is_the_last_finished_request_postgres
);

async fn a_machine_without_a_link_row_and_without_a_request_gives_an_empty_view(h: &dyn Harness) {
    let world = world(h, 1).await;
    let other = super::load_request_request::fixtures::world(h, 2).await;
    seed_request(h, &new_request(h, &other, 2)).await;

    let (view, now) = view(h, world.machine).await;

    assert_eq!(view.read_at, now);
    assert_eq!(view.link, None);
    assert_eq!(view.active, None);
    assert_eq!(view.last_finished, None);
    assert_eq!(view.loaded_lookup, LoadedLookup::UnknownRecipe);
}

contract_case!(
    a_machine_without_a_link_row_and_without_a_request_gives_an_empty_view,
    machine_link_read_empty_machine_gives_an_empty_view_memory,
    machine_link_read_empty_machine_gives_an_empty_view_postgres
);

async fn a_loaded_reference_that_no_recipe_of_the_machine_has_is_an_unknown_recipe(
    h: &dyn Harness,
) {
    let world = world(h, 1).await;
    let _other = super::load_request_request::fixtures::world(h, 2).await;
    report(h, 1, Some(loaded(2))).await;

    let (view, _) = view(h, world.machine).await;

    assert_eq!(view.link.expect("the link row").loaded, Some(loaded(2)));
    assert_eq!(view.loaded_lookup, LoadedLookup::UnknownRecipe);
}

contract_case!(
    a_loaded_reference_that_no_recipe_of_the_machine_has_is_an_unknown_recipe,
    machine_link_read_reference_of_another_machine_is_unknown_memory,
    machine_link_read_reference_of_another_machine_is_unknown_postgres
);

async fn a_report_without_a_loaded_recipe_is_an_unknown_recipe(h: &dyn Harness) {
    let world = world(h, 1).await;
    report(h, 1, None).await;

    let (view, _) = view(h, world.machine).await;

    assert_eq!(view.link.expect("the link row").loaded, None);
    assert_eq!(view.loaded_lookup, LoadedLookup::UnknownRecipe);
}

contract_case!(
    a_report_without_a_loaded_recipe_is_an_unknown_recipe,
    machine_link_read_report_without_loaded_recipe_is_unknown_memory,
    machine_link_read_report_without_loaded_recipe_is_unknown_postgres
);

async fn a_known_recipe_without_an_approved_version_gives_no_hash(h: &dyn Harness) {
    let world = world(h, 1).await;
    retire(h, world.version).await;
    report(h, 1, Some(loaded(1))).await;

    let (view, _) = view(h, world.machine).await;

    assert_eq!(
        view.loaded_lookup,
        LoadedLookup::Known {
            approved_sha256: None
        }
    );
}

contract_case!(
    a_known_recipe_without_an_approved_version_gives_no_hash,
    machine_link_read_known_recipe_without_approved_version_memory,
    machine_link_read_known_recipe_without_approved_version_postgres
);
