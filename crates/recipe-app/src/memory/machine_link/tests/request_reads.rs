//! The plain reads, the last finished request of design D6, and the read by id.

use recipe_domain::export::Sha256;
use recipe_domain::machine_link::LoadRequestState;

use super::{
    LoadRequestRow, StatusEntry, at, claimed, entry, load_id, mid, pending, report, send, world,
};
use crate::memory::fixtures::{Fixture, reference, user};
use crate::ports::{
    Isolation, LoadRequestRepository as _, LoadedLookup, LoadedRecipe, MachineLinkReads as _,
};

/// A finished request of machine `machine` with its finish time and its request time.
fn finished(
    id: u128,
    machine: u128,
    state: LoadRequestState,
    finish: i64,
    made: i64,
) -> LoadRequestRow {
    let base = LoadRequestRow {
        state,
        requested_at: at(made),
        claim_deadline: at(made.checked_add(60).unwrap()),
        ..pending(id, machine)
    };
    match state {
        LoadRequestState::Cancelled | LoadRequestState::Expired => LoadRequestRow {
            ended_at: Some(at(finish)),
            ..base
        },
        LoadRequestState::Succeeded | LoadRequestState::Failed => LoadRequestRow {
            claimed_by: Some(user(5)),
            claimed_at: Some(at(made)),
            result_deadline: Some(at(made.checked_add(60).unwrap())),
            reported_at: Some(at(finish)),
            ..base
        },
        _ => LoadRequestRow {
            claimed_by: Some(user(5)),
            claimed_at: Some(at(made)),
            result_deadline: Some(at(made.checked_add(60).unwrap())),
            released_by: Some(user(9)),
            released_at: Some(at(finish)),
            ..base
        },
    }
}

async fn last_finished_id(
    fixture: &Fixture,
    machine: u128,
) -> Option<recipe_domain::machine_link::LoadRequestId> {
    let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();
    tx.machine_link(mid(machine))
        .await
        .unwrap()
        .last_finished
        .map(|linked| linked.row.id)
}

#[tokio::test]
async fn machine_link_memory_requests_plain_reads_see_the_working_copy_and_take_no_lock() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7, 1));
    send(&fixture, &report(7, 1, 0, vec![entry("M1")])).await;
    let journal = crate::memory::fixtures::locks(&fixture.store);
    let mut tx = fixture
        .store
        .begin_memory(Isolation::ReadCommitted)
        .unwrap();

    assert_eq!(tx.transaction_time().await.unwrap(), at(0));
    let link = tx.link_state(mid(1)).await.unwrap().unwrap();
    assert_eq!(link.machine, mid(1));
    assert!(tx.link_state(mid(2)).await.unwrap().is_none());
    assert_eq!(tx.request_machine(load_id(7)).await.unwrap(), Some(mid(1)));
    assert_eq!(tx.request_machine(load_id(99)).await.unwrap(), None);
    assert_eq!(
        tx.active_request(mid(1)).await.unwrap(),
        Some(pending(7, 1))
    );
    assert_eq!(tx.active_request(mid(2)).await.unwrap(), None);
    assert_eq!(crate::memory::fixtures::locks(&fixture.store), journal);
}

#[tokio::test]
async fn machine_link_memory_requests_the_view_of_an_empty_machine_has_no_rows() {
    let fixture = world();
    fixture.clock.advance(time::Duration::seconds(5));
    let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();

    let view = tx.machine_link(mid(1)).await.unwrap();

    assert_eq!(view.read_at, at(5));
    assert_eq!(view.link, None);
    assert_eq!(view.active, None);
    assert_eq!(view.last_finished, None);
    assert_eq!(view.loaded_lookup, LoadedLookup::UnknownRecipe);
}

#[tokio::test]
async fn machine_link_memory_requests_the_view_names_the_active_and_the_last_finished_request() {
    let fixture = world();
    send(&fixture, &report(7, 1, 0, vec![entry("M1")])).await;
    let live = pending(7, 1);
    fixture.store.seed_load_request(&live);
    fixture
        .store
        .seed_load_request(&finished(8, 1, LoadRequestState::Cancelled, -20, -30));
    fixture
        .store
        .seed_load_request(&finished(9, 2, LoadRequestState::Cancelled, -1, -2));
    let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();

    let view = tx.machine_link(mid(1)).await.unwrap();

    assert_eq!(view.link.map(|row| row.machine), Some(mid(1)));
    let active = view.active.expect("the pending request is active");
    assert_eq!(active.row, live);
    assert_eq!(active.reference, reference("R1"));
    assert_eq!(active.version_number, 1);
    let finished = view
        .last_finished
        .expect("the cancelled request is finished");
    assert_eq!(finished.row.id, load_id(8));
    assert_eq!(finished.reference, reference("R1"));
    assert_eq!(finished.version_number, 1);
}

#[tokio::test]
async fn machine_link_memory_requests_an_overdue_pending_request_is_active_and_last_finished() {
    let fixture = world();
    let overdue = LoadRequestRow {
        claim_deadline: at(-1),
        ..pending(7, 1)
    };
    fixture.store.seed_load_request(&overdue);
    fixture
        .store
        .seed_load_request(&finished(8, 1, LoadRequestState::Failed, -30, -40));
    let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();

    let view = tx.machine_link(mid(1)).await.unwrap();

    assert_eq!(view.active.map(|linked| linked.row), Some(overdue.clone()));
    assert_eq!(view.last_finished.map(|linked| linked.row), Some(overdue));
}

#[tokio::test]
async fn machine_link_memory_requests_a_claimed_request_without_a_result_is_never_finished() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(7, 1, 5, at(-100)));

    assert_eq!(last_finished_id(&fixture, 1).await, None);
}

#[tokio::test]
async fn machine_link_memory_requests_the_last_finished_request_has_the_latest_finish_time() {
    let fixture = world();
    fixture
        .store
        .seed_load_request(&finished(7, 1, LoadRequestState::Succeeded, -10, -50));
    fixture
        .store
        .seed_load_request(&finished(8, 1, LoadRequestState::Released, -5, -90));
    fixture
        .store
        .seed_load_request(&finished(9, 1, LoadRequestState::Cancelled, -20, -15));

    assert_eq!(last_finished_id(&fixture, 1).await, Some(load_id(8)));
}

#[tokio::test]
async fn machine_link_memory_requests_a_tie_takes_the_later_request_then_the_higher_id() {
    let fixture = world();
    fixture
        .store
        .seed_load_request(&finished(9, 1, LoadRequestState::Failed, -5, -50));
    fixture
        .store
        .seed_load_request(&finished(7, 1, LoadRequestState::Cancelled, -5, -40));
    assert_eq!(last_finished_id(&fixture, 1).await, Some(load_id(7)));

    fixture
        .store
        .seed_load_request(&finished(8, 1, LoadRequestState::Released, -5, -40));
    assert_eq!(last_finished_id(&fixture, 1).await, Some(load_id(8)));
}

fn loaded(reference_text: &str) -> StatusEntry {
    StatusEntry {
        loaded: Some(LoadedRecipe {
            reference: reference(reference_text),
            version: 1,
            content_sha256: Sha256::from([0_u8; 32]),
        }),
        ..entry("M1")
    }
}

#[tokio::test]
async fn machine_link_memory_requests_the_view_tells_a_known_recipe_from_an_unknown_one() {
    let fixture = world();
    let mut lookups = Vec::new();
    for text in ["R1", "R2", "R9"] {
        send(
            &fixture,
            &report(
                7,
                1,
                i128::try_from(lookups.len()).unwrap(),
                vec![loaded(text)],
            ),
        )
        .await;
        let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();
        lookups.push(tx.machine_link(mid(1)).await.unwrap().loaded_lookup);
    }

    // R1 is a recipe of M1 with an approved version. R2 belongs to M2. R9 does not exist.
    assert_eq!(
        lookups,
        vec![
            LoadedLookup::Known {
                approved_sha256: Some(Sha256::from([0_u8; 32]))
            },
            LoadedLookup::UnknownRecipe,
            LoadedLookup::UnknownRecipe,
        ]
    );
}

#[tokio::test]
async fn machine_link_memory_requests_the_read_by_id_gives_the_stored_row_or_none() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7, 1));
    let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();

    assert_eq!(
        tx.load_request(load_id(7)).await.unwrap(),
        Some(pending(7, 1))
    );
    assert_eq!(tx.load_request(load_id(8)).await.unwrap(), None);
    assert!(crate::memory::fixtures::locks(&fixture.store).is_empty());
}
