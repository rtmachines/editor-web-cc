//! The seed helper keeps the partial unique rule of `data-model.md` section 3.20.

use recipe_domain::machine_link::LoadRequestState;

use super::{LoadRequestRow, at, claimed, load_id, pending, world};
use crate::memory::fixtures::Fixture;

fn stored(fixture: &Fixture, id: u128) -> Option<LoadRequestRow> {
    fixture
        .store
        .state()
        .load_requests
        .get(&load_id(id))
        .cloned()
}

#[test]
fn machine_link_memory_seed_refuses_a_second_active_request_of_one_machine() {
    let fixture = world();
    assert!(fixture.store.seed_load_request(&pending(7, 1)));

    let refused = fixture.store.seed_load_request(&claimed(8, 1, 5, at(90)));

    assert!(!refused, "the index admits one active request per machine");
    assert!(stored(&fixture, 8).is_none());
    assert_eq!(stored(&fixture, 7), Some(pending(7, 1)));
}

#[test]
fn machine_link_memory_seed_accepts_finished_and_foreign_requests_beside_an_active_one() {
    let fixture = world();
    let finished = LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ..pending(8, 1)
    };

    assert!(fixture.store.seed_load_request(&pending(7, 1)));
    assert!(fixture.store.seed_load_request(&finished));
    assert!(fixture.store.seed_load_request(&pending(9, 2)));
    assert!(stored(&fixture, 8).is_some() && stored(&fixture, 9).is_some());
}

#[test]
fn machine_link_memory_seed_replaces_the_active_request_of_the_same_id() {
    let fixture = world();
    assert!(fixture.store.seed_load_request(&pending(7, 1)));

    assert!(fixture.store.seed_load_request(&claimed(7, 1, 5, at(90))));

    assert_eq!(stored(&fixture, 7), Some(claimed(7, 1, 5, at(90))));
}
