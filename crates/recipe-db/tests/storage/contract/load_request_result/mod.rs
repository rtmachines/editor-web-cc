//! Contract cases of the result of the load request store, task 5.7 of `machine-link` (ADR-0227,
//! design D6 and D7).
//!
//! The method is `record_result`. Each case runs on `MemoryStore` and on `Database` with the same
//! assertions. The cases in `postgres_only` check the one lock, the audit rollback, and the late
//! result of a released request, and run on `Database` only.

mod postgres_only;

use std::time::Duration;

use recipe_app::error::StorageError;
use recipe_app::ports::{LoadRequestRow, LoadResultBody, RowImage, StoredOutcome};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::machine_link::{
    LoadFailureReason, LoadRequestId, LoadRequestState, VendorCode, WrittenExtent,
};

use super::harness::{Harness, begin, commit, fixture_hash};
use super::images::{Kind, assert_shape, field, text};
use super::load_request_request::fixtures::{
    World, new_request, pending_shape, read, seed_request, world,
};

/// The result timeout of the claim, in seconds.
const RESULT_TIMEOUT_SECONDS: u64 = 600;
/// The vendor code of the failed cases.
const VENDOR_CODE: i128 = 4_294_967_295;

/// Seed a request number `n` and claim it with the port. Return the world and the claimed row.
async fn claimed_request(h: &dyn Harness, n: u128) -> (World, LoadRequestRow) {
    let world = world(h, n).await;
    let stored = seed_request(h, &new_request(h, &world, n)).await;
    claim(h, &world, stored.id).await;
    let claimed = read(h, stored.id).await.expect("the row stays");
    (world, claimed)
}

/// Move the request `id` to `claimed` by the harness user.
async fn claim(h: &dyn Harness, world: &World, id: LoadRequestId) {
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(id).await.unwrap();
    tx.load_requests()
        .claim_request(id, h.user(), Duration::from_secs(RESULT_TIMEOUT_SECONDS))
        .await
        .unwrap();
    commit(h, tx, world.machine).await;
}

/// Move the claimed request `id` to `released` by the harness user.
async fn release(h: &dyn Harness, world: &World, id: LoadRequestId) {
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(id).await.unwrap();
    tx.load_requests()
        .release_request(id, h.user())
        .await
        .unwrap();
    commit(h, tx, world.machine).await;
}

/// Lock the request `id`, store a result, and commit. Return the image after the change.
async fn report(
    h: &dyn Harness,
    world: &World,
    id: LoadRequestId,
    received: &LoadResultBody,
    stored: &StoredOutcome,
) -> RowImage {
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(id).await.unwrap();
    let after = tx
        .load_requests()
        .record_result(id, received, stored)
        .await
        .unwrap();
    commit(h, tx, world.machine).await;
    after
}

/// A hash that differs from `fixture_hash`.
fn other_hash() -> Sha256 {
    Sha256::parse(&"cd".repeat(32)).unwrap()
}

/// The body of a received failure with a vendor code.
fn failure_body() -> LoadResultBody {
    LoadResultBody::Failed {
        reason: LoadFailureReason::WriteFailed,
        written: WrittenExtent::Partial,
        vendor_code: Some(VendorCode::parse(VENDOR_CODE).unwrap()),
    }
}

/// The stored outcome of `failure_body`.
fn failure_outcome() -> StoredOutcome {
    StoredOutcome::Failed {
        reason: LoadFailureReason::WriteFailed,
        written: WrittenExtent::Partial,
    }
}

/// The body and the stored outcome of a hash that differs from the request.
fn mismatch() -> (LoadResultBody, StoredOutcome) {
    (
        LoadResultBody::Succeeded {
            content_sha256: other_hash(),
        },
        StoredOutcome::Failed {
            reason: LoadFailureReason::HashMismatch,
            written: WrittenExtent::All,
        },
    )
}

fn is_transition_refused(error: &StorageError) -> bool {
    matches!(error, StorageError::Constraint { code, .. } if *code == ErrorCode::LNK_030)
}

async fn a_matching_success_stores_succeeded_and_the_received_hash(h: &dyn Harness) {
    let (world, claimed) = claimed_request(h, 1).await;
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(claimed.id).await.unwrap();
    let now = tx.load_requests().transaction_time().await.unwrap();
    let body = LoadResultBody::Succeeded {
        content_sha256: fixture_hash(),
    };

    let after = tx
        .load_requests()
        .record_result(claimed.id, &body, &StoredOutcome::Succeeded)
        .await
        .unwrap();
    commit(h, tx, world.machine).await;

    assert_eq!(text(&after, "state"), "succeeded");
    assert_eq!(text(&after, "received_outcome"), "succeeded");
    assert_eq!(text(&after, "received_sha256"), fixture_hash().to_string());
    for key in [
        "received_reason",
        "received_written",
        "vendor_code",
        "reason",
        "written",
        "ended_at",
    ] {
        assert!(field(&after, key).is_null(), "{key}");
    }
    let row = read(h, claimed.id).await.expect("the row stays");
    assert_eq!(row.state, LoadRequestState::Succeeded);
    assert_eq!(row.reported_at, Some(now));
    assert_eq!(row.received, Some(body));
    assert_eq!(row.outcome, Some(StoredOutcome::Succeeded));
    assert_eq!(row.claimed_by, claimed.claimed_by);
    assert_eq!(row.result_deadline, claimed.result_deadline);
    assert_eq!(row.released_at, None);
}

contract_case!(
    a_matching_success_stores_succeeded_and_the_received_hash,
    load_request_store_result_success_stores_succeeded_memory,
    load_request_store_result_success_stores_succeeded_postgres
);

async fn a_failure_stores_the_received_reason_the_extent_and_the_vendor_code(h: &dyn Harness) {
    let (world, claimed) = claimed_request(h, 1).await;

    let after = report(h, &world, claimed.id, &failure_body(), &failure_outcome()).await;

    assert_eq!(text(&after, "state"), "failed");
    assert_eq!(text(&after, "received_outcome"), "failed");
    assert!(field(&after, "received_sha256").is_null());
    assert_eq!(text(&after, "received_reason"), "write_failed");
    assert_eq!(text(&after, "received_written"), "partial");
    assert_eq!(field(&after, "vendor_code").as_i64(), Some(4_294_967_295));
    assert_eq!(text(&after, "reason"), "write_failed");
    assert_eq!(text(&after, "written"), "partial");
    let row = read(h, claimed.id).await.expect("the row stays");
    assert_eq!(row.state, LoadRequestState::Failed);
    assert!(row.reported_at.is_some());
    assert_eq!(row.received, Some(failure_body()));
    assert_eq!(row.outcome, Some(failure_outcome()));
}

contract_case!(
    a_failure_stores_the_received_reason_the_extent_and_the_vendor_code,
    load_request_store_result_failure_stores_the_body_memory,
    load_request_store_result_failure_stores_the_body_postgres
);

async fn a_failure_without_a_vendor_code_keeps_the_column_empty(h: &dyn Harness) {
    let (world, claimed) = claimed_request(h, 1).await;
    let body = LoadResultBody::Failed {
        reason: LoadFailureReason::MachineNotReady,
        written: WrittenExtent::None,
        vendor_code: None,
    };
    let stored = StoredOutcome::Failed {
        reason: LoadFailureReason::MachineNotReady,
        written: WrittenExtent::None,
    };

    let after = report(h, &world, claimed.id, &body, &stored).await;

    assert!(field(&after, "vendor_code").is_null());
    let row = read(h, claimed.id).await.expect("the row stays");
    assert_eq!(row.received, Some(body));
    assert_eq!(row.outcome, Some(stored));
}

contract_case!(
    a_failure_without_a_vendor_code_keeps_the_column_empty,
    load_request_store_result_failure_without_vendor_code_memory,
    load_request_store_result_failure_without_vendor_code_postgres
);

async fn another_hash_keeps_the_received_body_next_to_the_hash_mismatch(h: &dyn Harness) {
    let (world, claimed) = claimed_request(h, 1).await;
    let (body, stored) = mismatch();

    let after = report(h, &world, claimed.id, &body, &stored).await;

    assert_eq!(text(&after, "state"), "failed");
    assert_eq!(text(&after, "received_outcome"), "succeeded");
    assert_eq!(text(&after, "received_sha256"), other_hash().to_string());
    assert!(field(&after, "received_reason").is_null());
    assert!(field(&after, "received_written").is_null());
    assert!(field(&after, "vendor_code").is_null());
    assert_eq!(text(&after, "reason"), "hash_mismatch");
    assert_eq!(text(&after, "written"), "all");
    let row = read(h, claimed.id).await.expect("the row stays");
    assert_eq!(row.state, LoadRequestState::Failed);
    assert_eq!(row.received, Some(body));
    assert_eq!(row.outcome, Some(stored));
    assert_eq!(row.content_sha256, claimed.content_sha256);
}

contract_case!(
    another_hash_keeps_the_received_body_next_to_the_hash_mismatch,
    load_request_store_result_another_hash_keeps_the_received_body_memory,
    load_request_store_result_another_hash_keeps_the_received_body_postgres
);

async fn a_late_result_of_a_released_request_keeps_the_release_columns(h: &dyn Harness) {
    let (world, claimed) = claimed_request(h, 1).await;
    release(h, &world, claimed.id).await;
    let released = read(h, claimed.id).await.expect("the row stays");
    let body = LoadResultBody::Succeeded {
        content_sha256: fixture_hash(),
    };

    report(h, &world, claimed.id, &body, &StoredOutcome::Succeeded).await;

    let row = read(h, claimed.id).await.expect("the row stays");
    assert_eq!(released.state, LoadRequestState::Released);
    assert_eq!(row.state, LoadRequestState::Succeeded);
    assert!(released.released_at.is_some());
    assert_eq!(row.released_by, Some(h.user()));
    assert_eq!(row.released_by, released.released_by);
    assert_eq!(row.released_at, released.released_at);
    assert_eq!(row.received, Some(body));
}

contract_case!(
    a_late_result_of_a_released_request_keeps_the_release_columns,
    load_request_store_result_late_result_keeps_the_release_memory,
    load_request_store_result_late_result_keeps_the_release_postgres
);

async fn the_image_keeps_the_shape_of_a_request_row(h: &dyn Harness) {
    let (_, claimed) = claimed_request(h, 1).await;
    let mut tx = begin(h).await;
    let locked = tx
        .load_requests()
        .lock_request(claimed.id)
        .await
        .unwrap()
        .expect("the request exists");
    let (body, stored) = mismatch();

    let after = tx
        .load_requests()
        .record_result(claimed.id, &body, &stored)
        .await
        .unwrap();
    drop(tx);

    let mut before = pending_shape();
    for (key, kind) in &mut before {
        if ["claimed_by", "claimed_at", "result_deadline"].contains(key) {
            *kind = Kind::String;
        }
    }
    assert_shape(&locked.before, &before);
    let mut expected = before.clone();
    for (key, kind) in &mut expected {
        if [
            "reported_at",
            "received_outcome",
            "received_sha256",
            "reason",
            "written",
        ]
        .contains(key)
        {
            *kind = Kind::String;
        }
    }
    assert_shape(&after, &expected);
}

contract_case!(
    the_image_keeps_the_shape_of_a_request_row,
    load_request_store_result_image_keeps_the_shape_memory,
    load_request_store_result_image_keeps_the_shape_postgres
);

async fn a_result_of_a_pending_request_gives_e_lnk_030(h: &dyn Harness) {
    let world = world(h, 1).await;
    let stored = seed_request(h, &new_request(h, &world, 1)).await;
    let mut tx = begin(h).await;
    let body = LoadResultBody::Succeeded {
        content_sha256: fixture_hash(),
    };

    let error = tx
        .load_requests()
        .record_result(stored.id, &body, &StoredOutcome::Succeeded)
        .await
        .unwrap_err();

    assert!(is_transition_refused(&error), "{error:?}");
    assert_eq!(read(h, stored.id).await, Some(stored));
}

contract_case!(
    a_result_of_a_pending_request_gives_e_lnk_030,
    load_request_store_result_pending_gives_e_lnk_030_memory,
    load_request_store_result_pending_gives_e_lnk_030_postgres
);

async fn a_second_result_gives_e_lnk_030_and_keeps_the_first(h: &dyn Harness) {
    let (world, claimed) = claimed_request(h, 1).await;
    report(h, &world, claimed.id, &failure_body(), &failure_outcome()).await;
    let first = read(h, claimed.id).await.expect("the row stays");
    let mut tx = begin(h).await;
    let body = LoadResultBody::Succeeded {
        content_sha256: fixture_hash(),
    };

    let error = tx
        .load_requests()
        .record_result(claimed.id, &body, &StoredOutcome::Succeeded)
        .await
        .unwrap_err();

    assert!(is_transition_refused(&error), "{error:?}");
    assert_eq!(read(h, claimed.id).await, Some(first));
}

contract_case!(
    a_second_result_gives_e_lnk_030_and_keeps_the_first,
    load_request_store_result_second_result_gives_e_lnk_030_memory,
    load_request_store_result_second_result_gives_e_lnk_030_postgres
);

async fn a_result_with_another_hash_stored_as_succeeded_gives_e_lnk_035(h: &dyn Harness) {
    let (_, claimed) = claimed_request(h, 1).await;
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(claimed.id).await.unwrap();
    let body = LoadResultBody::Succeeded {
        content_sha256: other_hash(),
    };

    let error = tx
        .load_requests()
        .record_result(claimed.id, &body, &StoredOutcome::Succeeded)
        .await
        .unwrap_err();
    drop(tx);

    assert!(
        matches!(&error, StorageError::Constraint { code, .. } if *code == ErrorCode::LNK_035),
        "{error:?}"
    );
    assert_eq!(read(h, claimed.id).await, Some(claimed));
}

contract_case!(
    a_result_with_another_hash_stored_as_succeeded_gives_e_lnk_035,
    load_request_store_result_another_hash_as_succeeded_gives_e_lnk_035_memory,
    load_request_store_result_another_hash_as_succeeded_gives_e_lnk_035_postgres
);
