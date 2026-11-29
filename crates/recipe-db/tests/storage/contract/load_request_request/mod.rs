//! Contract cases of the load request store, task 5.4 of `machine-link` (ADR-0227, design D6 and D7).
//!
//! The methods are `transaction_time`, `link_state`, `lock_active_request`, `insert_request`,
//! `expire_request`, and the read `load_request`. The method `lock_recipe_key_share` belongs to
//! `RecipeRepository`. Each case runs on `MemoryStore` and on `Database` with the same assertions.
//! The cases in `postgres_only` check the row locks, the audit rollback, and the races, and run on
//! `Database` only.

pub(super) mod fixtures;
mod postgres_only;

use recipe_app::error::{LOAD_REQUEST_REQUESTED_BY_FKEY, StorageError};
use recipe_app::ports::InsertedLoad;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::LoadRequestState;
use recipe_domain::recipe::RecipeId;
use time::Duration as SignedDuration;
use uuid::Uuid;

use super::harness::{Harness, begin, commit};
use super::images::{assert_shape, text};
use fixtures::{
    ACTIVE_UNIQUE, CLAIM_TIMEOUT_SECONDS, into_inserted, new_request, pending_shape, read,
    request_id, seed_request, world,
};
use recipe_domain::plant::MachineId;

async fn insert_stores_a_pending_request_with_the_claim_deadline(h: &dyn Harness) {
    let world = world(h, 1).await;
    let new = new_request(h, &world, 1);
    let mut tx = begin(h).await;
    let now = tx.load_requests().transaction_time().await.unwrap();

    let inserted = tx.load_requests().insert_request(&new).await.unwrap();
    commit(h, tx, world.machine).await;

    let (row, after) = into_inserted(inserted).expect("the id is new");
    assert_eq!(row.id, new.id);
    assert_eq!(row.machine, world.machine);
    assert_eq!(row.version, world.version);
    assert_eq!(row.requested_by, h.user());
    assert_eq!(row.state, LoadRequestState::Pending);
    assert_eq!(row.requested_at, now);
    assert_eq!(
        *row.claim_deadline.as_offset_date_time(),
        now.as_offset_date_time()
            .checked_add(SignedDuration::seconds(
                i64::try_from(CLAIM_TIMEOUT_SECONDS).unwrap()
            ))
            .unwrap()
    );
    assert_eq!(row.claimed_by, None);
    assert_eq!(row.received, None);
    assert_eq!(row.outcome, None);
    assert_shape(&after, &pending_shape());
    assert_eq!(text(&after, "id"), new.id.to_string());
    assert_eq!(text(&after, "state"), "pending");
    assert_eq!(read(h, new.id).await, Some(row));
}

contract_case!(
    insert_stores_a_pending_request_with_the_claim_deadline,
    load_request_store_request_insert_stores_a_pending_request_memory,
    load_request_store_request_insert_stores_a_pending_request_postgres
);

async fn read_by_id_gives_none_for_an_unknown_id(h: &dyn Harness) {
    let world = world(h, 1).await;
    seed_request(h, &new_request(h, &world, 1)).await;

    assert_eq!(read(h, request_id(2)).await, None);
}

contract_case!(
    read_by_id_gives_none_for_an_unknown_id,
    load_request_store_request_read_gives_none_for_an_unknown_id_memory,
    load_request_store_request_read_gives_none_for_an_unknown_id_postgres
);

async fn insert_with_a_known_id_gives_the_stored_row_and_writes_nothing(h: &dyn Harness) {
    let first = world(h, 1).await;
    let second = world(h, 2).await;
    let stored = seed_request(h, &new_request(h, &first, 1)).await;
    let other_machine = new_request(h, &second, 1);
    let mut tx = begin(h).await;

    let again = tx
        .load_requests()
        .insert_request(&new_request(h, &first, 1))
        .await;
    let on_other = tx.load_requests().insert_request(&other_machine).await;
    drop(tx);

    assert_eq!(again.unwrap(), InsertedLoad::Existing(stored.clone()));
    assert_eq!(on_other.unwrap(), InsertedLoad::Existing(stored.clone()));
    assert_eq!(read(h, stored.id).await, Some(stored));
}

contract_case!(
    insert_with_a_known_id_gives_the_stored_row_and_writes_nothing,
    load_request_store_request_known_id_gives_the_stored_row_memory,
    load_request_store_request_known_id_gives_the_stored_row_postgres
);

async fn insert_of_a_second_active_request_is_a_duplicate(h: &dyn Harness) {
    let world = world(h, 1).await;
    seed_request(h, &new_request(h, &world, 1)).await;
    let mut tx = begin(h).await;

    let error = tx
        .load_requests()
        .insert_request(&new_request(h, &world, 2))
        .await
        .unwrap_err();

    assert!(
        matches!(&error, StorageError::Duplicate { constraint } if constraint == ACTIVE_UNIQUE),
        "{error:?}"
    );
}

contract_case!(
    insert_of_a_second_active_request_is_a_duplicate,
    load_request_store_request_second_active_request_is_a_duplicate_memory,
    load_request_store_request_second_active_request_is_a_duplicate_postgres
);

async fn insert_of_a_version_of_another_machine_gives_e_lnk_032(h: &dyn Harness) {
    let first = world(h, 1).await;
    let second = world(h, 2).await;
    let mut new = new_request(h, &first, 1);
    new.version = second.version;
    let mut tx = begin(h).await;

    let error = tx.load_requests().insert_request(&new).await.unwrap_err();

    assert!(
        matches!(&error, StorageError::Constraint { code, .. } if *code == ErrorCode::LNK_032),
        "{error:?}"
    );
}

contract_case!(
    insert_of_a_version_of_another_machine_gives_e_lnk_032,
    load_request_store_request_foreign_version_gives_e_lnk_032_memory,
    load_request_store_request_foreign_version_gives_e_lnk_032_postgres
);

async fn insert_of_an_unknown_requester_gives_a_missing_reference(h: &dyn Harness) {
    let world = world(h, 1).await;
    let mut new = new_request(h, &world, 1);
    new.requested_by = UserId::from(Uuid::from_u128(0xdead));
    let mut tx = begin(h).await;

    let error = tx.load_requests().insert_request(&new).await.unwrap_err();

    assert!(
        matches!(&error, StorageError::MissingReference { constraint }
            if constraint == LOAD_REQUEST_REQUESTED_BY_FKEY),
        "{error:?}"
    );
}

contract_case!(
    insert_of_an_unknown_requester_gives_a_missing_reference,
    load_request_store_request_unknown_requester_gives_a_missing_reference_memory,
    load_request_store_request_unknown_requester_gives_a_missing_reference_postgres
);

async fn lock_active_request_gives_the_pending_row_with_its_image(h: &dyn Harness) {
    let world = world(h, 1).await;
    let mut tx = begin(h).await;
    let none = tx.load_requests().lock_active_request(world.machine).await;
    drop(tx);
    let stored = seed_request(h, &new_request(h, &world, 1)).await;
    let mut tx = begin(h).await;

    let locked = tx
        .load_requests()
        .lock_active_request(world.machine)
        .await
        .unwrap()
        .expect("the request is active");

    assert_eq!(none.unwrap(), None);
    assert_eq!(locked.state, stored);
    assert_shape(&locked.before, &pending_shape());
    assert_eq!(text(&locked.before, "state"), "pending");
}

contract_case!(
    lock_active_request_gives_the_pending_row_with_its_image,
    load_request_store_request_lock_active_gives_the_row_memory,
    load_request_store_request_lock_active_gives_the_row_postgres
);

async fn expire_request_sets_the_state_and_the_end_time(h: &dyn Harness) {
    let world = world(h, 1).await;
    let stored = seed_request(h, &new_request(h, &world, 1)).await;
    let mut tx = begin(h).await;
    tx.load_requests()
        .lock_active_request(world.machine)
        .await
        .unwrap()
        .expect("the request is active");
    let now = tx.load_requests().transaction_time().await.unwrap();

    let after = tx.load_requests().expire_request(stored.id).await.unwrap();
    commit(h, tx, world.machine).await;
    let mut tx = begin(h).await;
    let active_after = tx.load_requests().lock_active_request(world.machine).await;

    assert_eq!(text(&after, "state"), "expired");
    assert!(!super::images::field(&after, "ended_at").is_null());
    assert_eq!(active_after.unwrap(), None);
    let row = read(h, stored.id).await.expect("the row stays");
    assert_eq!(row.state, LoadRequestState::Expired);
    assert_eq!(row.ended_at, Some(now));
    assert_eq!(row.claim_deadline, stored.claim_deadline);
}

contract_case!(
    expire_request_sets_the_state_and_the_end_time,
    load_request_store_request_expire_sets_state_and_end_time_memory,
    load_request_store_request_expire_sets_state_and_end_time_postgres
);

async fn expire_of_an_expired_request_gives_e_lnk_030(h: &dyn Harness) {
    let world = world(h, 1).await;
    let stored = seed_request(h, &new_request(h, &world, 1)).await;
    let mut tx = begin(h).await;
    tx.load_requests().expire_request(stored.id).await.unwrap();
    commit(h, tx, world.machine).await;
    let mut tx = begin(h).await;

    let error = tx
        .load_requests()
        .expire_request(stored.id)
        .await
        .unwrap_err();

    assert!(
        matches!(&error, StorageError::Constraint { code, .. } if *code == ErrorCode::LNK_030),
        "{error:?}"
    );
}

contract_case!(
    expire_of_an_expired_request_gives_e_lnk_030,
    load_request_store_request_expire_twice_gives_e_lnk_030_memory,
    load_request_store_request_expire_twice_gives_e_lnk_030_postgres
);

async fn lock_recipe_key_share_tells_whether_the_recipe_exists(h: &dyn Harness) {
    let world = world(h, 1).await;
    let mut tx = begin(h).await;

    let found = tx.recipes().lock_recipe_key_share(world.recipe).await;
    let missing = tx
        .recipes()
        .lock_recipe_key_share(RecipeId::from(Uuid::from_u128(0xdead)))
        .await;

    assert!(found.unwrap());
    assert!(!missing.unwrap());
}

contract_case!(
    lock_recipe_key_share_tells_whether_the_recipe_exists,
    load_request_store_request_recipe_key_share_memory,
    load_request_store_request_recipe_key_share_postgres
);

async fn transaction_time_and_link_state_of_a_new_machine(h: &dyn Harness) {
    let world = world(h, 1).await;
    let mut tx = begin(h).await;

    let first = tx.load_requests().transaction_time().await.unwrap();
    let second = tx.load_requests().transaction_time().await.unwrap();
    let link = tx.load_requests().link_state(world.machine).await.unwrap();
    let unknown = tx
        .load_requests()
        .link_state(MachineId::from(Uuid::from_u128(0xdead)))
        .await
        .unwrap();

    assert_eq!(first, second);
    assert_eq!(link, None);
    assert_eq!(unknown, None);
}

contract_case!(
    transaction_time_and_link_state_of_a_new_machine,
    load_request_store_request_time_and_link_state_memory,
    load_request_store_request_time_and_link_state_postgres
);
