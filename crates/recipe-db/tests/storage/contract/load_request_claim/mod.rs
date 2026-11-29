//! Contract cases of the claim of the load request store, task 5.6 of `machine-link` (ADR-0227,
//! design D7).
//!
//! The method is `claim_request`. Each case runs on `MemoryStore` and on
//! `Database` with the same assertions. The cases in `postgres_only` check the row locks, the audit
//! rollback, and the races, and run on `Database` only.

mod postgres_only;

use std::time::Duration;

use recipe_app::error::{LOAD_REQUEST_CLAIMED_BY_FKEY, StorageError};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::LoadRequestState;
use time::Duration as SignedDuration;
use uuid::Uuid;

use super::harness::{Harness, begin, commit};
use super::images::{Kind, assert_shape, field, text};
use super::load_request_request::fixtures::{new_request, seed_request, world};
use super::load_request_request::fixtures::{pending_shape, read};

/// The result timeout of the cases, in seconds.
const RESULT_TIMEOUT_SECONDS: u64 = 600;

fn is_transition_refused(error: &StorageError) -> bool {
    matches!(error, StorageError::Constraint { code, .. } if *code == ErrorCode::LNK_030)
}

async fn claim_sets_the_claimant_columns_and_the_result_deadline(h: &dyn Harness) {
    let world = world(h, 1).await;
    let stored = seed_request(h, &new_request(h, &world, 1)).await;
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(stored.id).await.unwrap();
    let now = tx.load_requests().transaction_time().await.unwrap();

    let claimed = tx
        .load_requests()
        .claim_request(
            stored.id,
            h.user(),
            Duration::from_secs(RESULT_TIMEOUT_SECONDS),
        )
        .await
        .unwrap();
    let after = &claimed.after;
    let during = tx.load_requests().active_request(world.machine).await;
    commit(h, tx, world.machine).await;

    assert_eq!(text(after, "state"), "claimed");
    assert_eq!(text(after, "claimed_by"), h.user().to_string());
    assert!(!field(after, "claimed_at").is_null());
    assert!(!field(after, "result_deadline").is_null());
    assert!(field(after, "ended_at").is_null());
    assert!(field(after, "released_at").is_null());
    assert_eq!(
        during.unwrap().map(|linked| linked.row.state),
        Some(LoadRequestState::Claimed)
    );
    let row = read(h, stored.id).await.expect("the row stays");
    assert_eq!(claimed.row, row, "the answer holds the written row");
    assert_eq!(row.state, LoadRequestState::Claimed);
    assert_eq!(row.claimed_by, Some(h.user()));
    assert_eq!(row.claimed_at, Some(now));
    assert_eq!(
        row.result_deadline.map(|at| *at.as_offset_date_time()),
        now.as_offset_date_time()
            .checked_add(SignedDuration::seconds(
                i64::try_from(RESULT_TIMEOUT_SECONDS).unwrap()
            ))
    );
    assert_eq!(row.claim_deadline, stored.claim_deadline);
    assert_eq!(row.requested_at, stored.requested_at);
    assert_eq!(row.ended_at, None);
}

contract_case!(
    claim_sets_the_claimant_columns_and_the_result_deadline,
    load_request_store_claim_sets_the_claimant_columns_memory,
    load_request_store_claim_sets_the_claimant_columns_postgres
);

async fn claim_image_keeps_the_shape_of_a_request_row(h: &dyn Harness) {
    let world = world(h, 1).await;
    let stored = seed_request(h, &new_request(h, &world, 1)).await;
    let mut tx = begin(h).await;
    let locked = tx
        .load_requests()
        .lock_request(stored.id)
        .await
        .unwrap()
        .expect("the request exists");

    let claimed = tx
        .load_requests()
        .claim_request(
            stored.id,
            h.user(),
            Duration::from_secs(RESULT_TIMEOUT_SECONDS),
        )
        .await
        .unwrap();

    assert_shape(&locked.before, &pending_shape());
    let mut expected = pending_shape();
    for (key, kind) in &mut expected {
        if ["claimed_by", "claimed_at", "result_deadline"].contains(key) {
            *kind = Kind::String;
        }
    }
    assert_shape(&claimed.after, &expected);
}

contract_case!(
    claim_image_keeps_the_shape_of_a_request_row,
    load_request_store_claim_image_keeps_the_shape_memory,
    load_request_store_claim_image_keeps_the_shape_postgres
);

async fn claim_of_a_cancelled_request_gives_e_lnk_030(h: &dyn Harness) {
    let world = world(h, 1).await;
    let stored = seed_request(h, &new_request(h, &world, 1)).await;
    let mut tx = begin(h).await;
    tx.load_requests().cancel_request(stored.id).await.unwrap();
    commit(h, tx, world.machine).await;
    let cancelled = read(h, stored.id).await.expect("the row stays");
    let mut tx = begin(h).await;

    let error = tx
        .load_requests()
        .claim_request(
            stored.id,
            h.user(),
            Duration::from_secs(RESULT_TIMEOUT_SECONDS),
        )
        .await
        .unwrap_err();

    assert!(is_transition_refused(&error), "{error:?}");
    assert_eq!(read(h, stored.id).await, Some(cancelled));
}

contract_case!(
    claim_of_a_cancelled_request_gives_e_lnk_030,
    load_request_store_claim_of_a_cancelled_request_gives_e_lnk_030_memory,
    load_request_store_claim_of_a_cancelled_request_gives_e_lnk_030_postgres
);

async fn claim_by_an_unknown_user_gives_a_missing_reference(h: &dyn Harness) {
    let world = world(h, 1).await;
    let stored = seed_request(h, &new_request(h, &world, 1)).await;
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(stored.id).await.unwrap();

    let error = tx
        .load_requests()
        .claim_request(
            stored.id,
            UserId::from(Uuid::from_u128(0xdead)),
            Duration::from_secs(RESULT_TIMEOUT_SECONDS),
        )
        .await
        .unwrap_err();

    assert!(
        matches!(&error, StorageError::MissingReference { constraint }
            if constraint == LOAD_REQUEST_CLAIMED_BY_FKEY),
        "{error:?}"
    );
    drop(tx);
    assert_eq!(read(h, stored.id).await, Some(stored));
}

contract_case!(
    claim_by_an_unknown_user_gives_a_missing_reference,
    load_request_store_claim_unknown_user_gives_a_missing_reference_memory,
    load_request_store_claim_unknown_user_gives_a_missing_reference_postgres
);
