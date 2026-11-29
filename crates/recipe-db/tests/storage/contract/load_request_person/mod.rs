//! Contract cases of the person commands of the load request store, task 5.5 of `machine-link`
//! (ADR-0227, design D6 and D7).
//!
//! The methods are `lock_request`, `lock_machine_request`, `active_request`, `cancel_request`, and `release_request`. Each
//! case runs on `MemoryStore` and on `Database` with the same assertions. The cases in
//! `postgres_only` check the row locks, the audit rollback, and the races, and run on `Database` only.

mod fixtures;
mod postgres_only;

use recipe_app::error::{LOAD_REQUEST_RELEASED_BY_FKEY, StorageError};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::LoadRequestState;
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::ReferenceNumber;
use uuid::Uuid;

use super::harness::{Harness, begin, commit};
use super::images::{assert_shape, field, text};
use super::load_request_request::fixtures::{pending_shape, read, request_id};
use fixtures::{claimed_request, pending_request};

fn is_transition_refused(error: &StorageError) -> bool {
    matches!(error, StorageError::Constraint { code, .. } if *code == ErrorCode::LNK_030)
}

async fn lock_request_gives_the_row_in_any_state_with_its_image(h: &dyn Harness) {
    let (_, stored) = pending_request(h, 1).await;
    let mut tx = begin(h).await;
    let unknown = tx.load_requests().lock_request(request_id(2)).await;
    let locked = tx
        .load_requests()
        .lock_request(stored.id)
        .await
        .unwrap()
        .expect("the request exists");
    tx.load_requests().cancel_request(stored.id).await.unwrap();
    commit(h, tx, stored.machine).await;
    let mut tx = begin(h).await;

    let ended = tx
        .load_requests()
        .lock_request(stored.id)
        .await
        .unwrap()
        .expect("a cancelled request stays");

    assert_eq!(unknown.unwrap(), None);
    assert_eq!(locked.state, stored);
    assert_shape(&locked.before, &pending_shape());
    assert_eq!(text(&locked.before, "state"), "pending");
    assert_eq!(ended.state.state, LoadRequestState::Cancelled);
    assert_eq!(text(&ended.before, "state"), "cancelled");
}

contract_case!(
    lock_request_gives_the_row_in_any_state_with_its_image,
    load_request_store_person_lock_request_gives_the_row_memory,
    load_request_store_person_lock_request_gives_the_row_postgres
);

async fn lock_machine_request_gives_no_row_for_the_request_of_another_machine(h: &dyn Harness) {
    let (world_a, _) = pending_request(h, 1).await;
    let (world_b, request_b) = pending_request(h, 2).await;
    let mut tx = begin(h).await;

    let under_a = tx
        .load_requests()
        .lock_machine_request(world_a.machine, request_b.id)
        .await;
    let under_b = tx
        .load_requests()
        .lock_machine_request(world_b.machine, request_b.id)
        .await;

    assert_eq!(under_a.unwrap(), None);
    assert_eq!(under_b.unwrap().map(|locked| locked.state), Some(request_b));
}

contract_case!(
    lock_machine_request_gives_no_row_for_the_request_of_another_machine,
    load_request_store_person_lock_machine_request_other_machine_memory,
    load_request_store_person_lock_machine_request_other_machine_postgres
);

async fn active_request_gives_the_pending_row_and_none_after_a_cancel(h: &dyn Harness) {
    let (world, stored) = pending_request(h, 1).await;
    let mut tx = begin(h).await;
    let pending = tx.load_requests().active_request(world.machine).await;
    let other = tx
        .load_requests()
        .active_request(MachineId::from(Uuid::from_u128(0xdead)))
        .await;
    tx.load_requests().lock_request(stored.id).await.unwrap();
    tx.load_requests().cancel_request(stored.id).await.unwrap();
    let cancelled = tx.load_requests().active_request(world.machine).await;

    let linked = pending.unwrap().expect("the pending request is active");
    assert_eq!(linked.row, stored);
    assert_eq!(linked.reference, ReferenceNumber::parse("REF1").unwrap());
    assert_eq!(linked.version_number, 1);
    assert_eq!(other.unwrap(), None);
    assert_eq!(cancelled.unwrap(), None);
}

contract_case!(
    active_request_gives_the_pending_row_and_none_after_a_cancel,
    load_request_store_person_active_request_gives_the_row_memory,
    load_request_store_person_active_request_gives_the_row_postgres
);

async fn active_request_gives_a_claimed_row(h: &dyn Harness) {
    let (world, claimed) = claimed_request(h, 1).await;
    let mut tx = begin(h).await;

    let active = tx.load_requests().active_request(world.machine).await;

    assert_eq!(claimed.state, LoadRequestState::Claimed);
    assert_eq!(active.unwrap().map(|linked| linked.row), Some(claimed));
}

contract_case!(
    active_request_gives_a_claimed_row,
    load_request_store_person_active_request_gives_a_claimed_row_memory,
    load_request_store_person_active_request_gives_a_claimed_row_postgres
);

async fn cancel_request_sets_the_state_and_the_end_time(h: &dyn Harness) {
    let (world, stored) = pending_request(h, 1).await;
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(stored.id).await.unwrap();
    let now = tx.load_requests().transaction_time().await.unwrap();

    let after = tx.load_requests().cancel_request(stored.id).await.unwrap();
    let during = tx.load_requests().active_request(world.machine).await;
    commit(h, tx, world.machine).await;

    assert_eq!(text(&after, "state"), "cancelled");
    assert!(!field(&after, "ended_at").is_null());
    assert!(field(&after, "released_at").is_null());
    assert_eq!(during.unwrap(), None);
    let row = read(h, stored.id).await.expect("the row stays");
    assert_eq!(row.state, LoadRequestState::Cancelled);
    assert_eq!(row.ended_at, Some(now));
    assert_eq!(row.claim_deadline, stored.claim_deadline);
    assert_eq!(row.released_at, None);
}

contract_case!(
    cancel_request_sets_the_state_and_the_end_time,
    load_request_store_person_cancel_sets_state_and_end_time_memory,
    load_request_store_person_cancel_sets_state_and_end_time_postgres
);

async fn cancel_of_a_cancelled_request_gives_e_lnk_030(h: &dyn Harness) {
    let (world, stored) = pending_request(h, 1).await;
    let mut tx = begin(h).await;
    tx.load_requests().cancel_request(stored.id).await.unwrap();
    commit(h, tx, world.machine).await;
    let mut tx = begin(h).await;

    let error = tx
        .load_requests()
        .cancel_request(stored.id)
        .await
        .unwrap_err();

    assert!(is_transition_refused(&error), "{error:?}");
}

contract_case!(
    cancel_of_a_cancelled_request_gives_e_lnk_030,
    load_request_store_person_cancel_twice_gives_e_lnk_030_memory,
    load_request_store_person_cancel_twice_gives_e_lnk_030_postgres
);

async fn cancel_of_a_claimed_request_gives_e_lnk_030(h: &dyn Harness) {
    let (_, claimed) = claimed_request(h, 1).await;
    let mut tx = begin(h).await;

    let error = tx
        .load_requests()
        .cancel_request(claimed.id)
        .await
        .unwrap_err();

    assert!(is_transition_refused(&error), "{error:?}");
    assert_eq!(read(h, claimed.id).await, Some(claimed));
}

contract_case!(
    cancel_of_a_claimed_request_gives_e_lnk_030,
    load_request_store_person_cancel_claimed_gives_e_lnk_030_memory,
    load_request_store_person_cancel_claimed_gives_e_lnk_030_postgres
);

async fn release_request_sets_the_state_and_the_release_columns(h: &dyn Harness) {
    let (world, claimed) = claimed_request(h, 1).await;
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(claimed.id).await.unwrap();
    let now = tx.load_requests().transaction_time().await.unwrap();

    let after = tx
        .load_requests()
        .release_request(claimed.id, h.user())
        .await
        .unwrap();
    let during = tx.load_requests().active_request(world.machine).await;
    commit(h, tx, world.machine).await;

    assert_eq!(text(&after, "state"), "released");
    assert_eq!(text(&after, "released_by"), h.user().to_string());
    assert!(!field(&after, "released_at").is_null());
    assert!(field(&after, "ended_at").is_null());
    assert_eq!(during.unwrap(), None);
    let row = read(h, claimed.id).await.expect("the row stays");
    assert_eq!(row.state, LoadRequestState::Released);
    assert_eq!(row.released_by, Some(h.user()));
    assert_eq!(row.released_at, Some(now));
    assert_eq!(row.ended_at, None);
    assert_eq!(row.claimed_by, claimed.claimed_by);
    assert_eq!(row.result_deadline, claimed.result_deadline);
}

contract_case!(
    release_request_sets_the_state_and_the_release_columns,
    load_request_store_person_release_sets_state_and_release_columns_memory,
    load_request_store_person_release_sets_state_and_release_columns_postgres
);

async fn release_of_a_pending_request_gives_e_lnk_030(h: &dyn Harness) {
    let (_, stored) = pending_request(h, 1).await;
    let mut tx = begin(h).await;

    let error = tx
        .load_requests()
        .release_request(stored.id, h.user())
        .await
        .unwrap_err();

    assert!(is_transition_refused(&error), "{error:?}");
    assert_eq!(read(h, stored.id).await, Some(stored));
}

contract_case!(
    release_of_a_pending_request_gives_e_lnk_030,
    load_request_store_person_release_pending_gives_e_lnk_030_memory,
    load_request_store_person_release_pending_gives_e_lnk_030_postgres
);

async fn release_of_a_released_request_gives_e_lnk_030(h: &dyn Harness) {
    let (world, claimed) = claimed_request(h, 1).await;
    let mut tx = begin(h).await;
    tx.load_requests()
        .release_request(claimed.id, h.user())
        .await
        .unwrap();
    commit(h, tx, world.machine).await;
    let released = read(h, claimed.id).await.expect("the row stays");
    let mut tx = begin(h).await;

    let error = tx
        .load_requests()
        .release_request(claimed.id, h.user())
        .await
        .unwrap_err();

    assert!(is_transition_refused(&error), "{error:?}");
    assert_eq!(read(h, claimed.id).await, Some(released));
}

contract_case!(
    release_of_a_released_request_gives_e_lnk_030,
    load_request_store_person_release_twice_gives_e_lnk_030_memory,
    load_request_store_person_release_twice_gives_e_lnk_030_postgres
);

async fn release_by_an_unknown_user_gives_a_missing_reference(h: &dyn Harness) {
    let (_, claimed) = claimed_request(h, 1).await;
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(claimed.id).await.unwrap();

    let error = tx
        .load_requests()
        .release_request(claimed.id, UserId::from(Uuid::from_u128(0xdead)))
        .await
        .unwrap_err();

    assert!(
        matches!(&error, StorageError::MissingReference { constraint }
            if constraint == LOAD_REQUEST_RELEASED_BY_FKEY),
        "{error:?}"
    );
    drop(tx);
    assert_eq!(read(h, claimed.id).await, Some(claimed));
}

contract_case!(
    release_by_an_unknown_user_gives_a_missing_reference,
    load_request_store_person_release_unknown_user_gives_a_missing_reference_memory,
    load_request_store_person_release_unknown_user_gives_a_missing_reference_postgres
);
