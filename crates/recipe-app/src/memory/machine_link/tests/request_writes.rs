//! The state changes of the load request methods and their row images.

use std::time::Duration;

use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::machine_link::{LoadFailureReason, LoadRequestState, VendorCode, WrittenExtent};
use serde_json::{Value, json};

use super::requests::text_of;
use super::{LoadRequestRow, claimed, load_id, mid, pending, user, world};
use crate::error::{LOAD_REQUEST_CLAIMED_BY_FKEY, LOAD_REQUEST_RELEASED_BY_FKEY, StorageError};
use crate::memory::MemoryTransaction;
use crate::memory::fixtures::Fixture;
use crate::ports::{Isolation, LoadRequestRepository as _, LoadResultBody, StoredOutcome};

fn begin(fixture: &Fixture) -> MemoryTransaction {
    fixture
        .store
        .begin_memory(Isolation::ReadCommitted)
        .unwrap()
}

/// The image of `pending(7, 1)` as the table holds it before a change.
fn pending_image() -> Value {
    json!({
        "id": load_id(7).to_string(),
        "machine_id": mid(1).to_string(),
        "recipe_version_id": super::version_of(1).to_string(),
        "content_sha256": "ab".repeat(32),
        "requested_by": user(90).to_string(),
        "requested_at": text_of(-10),
        "claim_deadline": text_of(50),
        "state": "pending",
        "claimed_by": null,
        "claimed_at": null,
        "result_deadline": null,
        "ended_at": null,
        "released_by": null,
        "released_at": null,
        "reported_at": null,
        "received_outcome": null,
        "received_sha256": null,
        "received_reason": null,
        "received_written": null,
        "vendor_code": null,
        "reason": null,
        "written": null,
        "created_at": text_of(-10),
        "updated_at": text_of(-10),
    })
}

/// Return `base` with the given columns replaced.
fn with(mut base: Value, changes: &[(&str, Value)]) -> Value {
    for (key, value) in changes {
        base[*key] = value.clone();
    }
    base
}

fn seeded(row: &LoadRequestRow) -> Fixture {
    let fixture = world();
    fixture.store.seed_load_request(row);
    fixture
}

fn stored(fixture: &Fixture) -> LoadRequestRow {
    fixture
        .store
        .state()
        .load_requests
        .get(&load_id(7))
        .cloned()
        .unwrap()
}

fn is_trigger(error: &StorageError, code: ErrorCode) -> bool {
    matches!(error, StorageError::Constraint { code: found, .. } if *found == code)
}

#[tokio::test]
async fn machine_link_memory_requests_expire_and_cancel_end_a_pending_request() {
    for (expired, state, text) in [
        (true, LoadRequestState::Expired, "expired"),
        (false, LoadRequestState::Cancelled, "cancelled"),
    ] {
        let fixture = seeded(&pending(7, 1));
        let mut tx = begin(&fixture);

        let image = if expired {
            tx.expire_request(load_id(7)).await.unwrap()
        } else {
            tx.cancel_request(load_id(7)).await.unwrap()
        };

        assert_eq!(
            image.as_value(),
            &with(
                pending_image(),
                &[
                    ("state", json!(text)),
                    ("ended_at", text_of(0)),
                    ("updated_at", text_of(0)),
                ]
            ),
            "{text}"
        );
        // The method wrote the working copy only.
        assert_eq!(stored(&fixture).state, LoadRequestState::Pending);
        assert!(tx.active_request(mid(1)).await.unwrap().is_none());
        let row = tx.state().load_requests.get(&load_id(7)).unwrap();
        assert_eq!(row.state, state);
    }
}

#[tokio::test]
async fn machine_link_memory_requests_claim_sets_the_claimant_and_the_result_deadline() {
    let fixture = seeded(&pending(7, 1));
    fixture.seed_operator(5, "claimant");
    let mut tx = begin(&fixture);

    let claimed = tx
        .claim_request(load_id(7), user(5), Duration::from_secs(120))
        .await
        .unwrap();

    assert_eq!(claimed.row.result_deadline, Some(super::at(120)));
    assert_eq!(
        claimed.after.as_value(),
        &with(
            pending_image(),
            &[
                ("state", json!("claimed")),
                ("claimed_by", json!(user(5).to_string())),
                ("claimed_at", text_of(0)),
                ("result_deadline", text_of(120)),
                ("updated_at", text_of(0)),
            ]
        )
    );
    let row = tx.active_request(mid(1)).await.unwrap().unwrap().row;
    assert_eq!(row.state, LoadRequestState::Claimed);
    assert_eq!(row.claimed_by, Some(user(5)));
    assert_eq!(row.result_deadline, Some(super::at(120)));
}

#[tokio::test]
async fn machine_link_memory_requests_release_sets_both_release_columns() {
    let fixture = seeded(&claimed(7, 1, 5, super::at(-30)));
    fixture.seed_operator(9, "releaser");
    let mut tx = begin(&fixture);

    let image = tx.release_request(load_id(7), user(9)).await.unwrap();

    let after = image.as_value();
    assert_eq!(after["state"], json!("released"));
    assert_eq!(after["released_by"], json!(user(9).to_string()));
    assert_eq!(after["released_at"], text_of(0));
    assert_eq!(after["claimed_by"], json!(user(5).to_string()));
    assert_eq!(after["updated_at"], text_of(0));
    assert!(tx.active_request(mid(1)).await.unwrap().is_none());
}

#[tokio::test]
async fn machine_link_memory_requests_a_succeeded_result_stores_the_received_hash() {
    let fixture = seeded(&claimed(7, 1, 5, super::at(50)));
    let mut tx = begin(&fixture);
    let received = LoadResultBody::Succeeded {
        content_sha256: Sha256::from([0xab; 32]),
    };

    let image = tx
        .record_result(load_id(7), &received, &StoredOutcome::Succeeded)
        .await
        .unwrap();

    let after = image.as_value();
    assert_eq!(after["state"], json!("succeeded"));
    assert_eq!(after["reported_at"], text_of(0));
    assert_eq!(after["received_outcome"], json!("succeeded"));
    assert_eq!(after["received_sha256"], json!("ab".repeat(32)));
    for column in [
        "received_reason",
        "received_written",
        "vendor_code",
        "reason",
        "written",
    ] {
        assert_eq!(after[column], Value::Null, "{column}");
    }
}

#[tokio::test]
async fn machine_link_memory_requests_a_failed_result_stores_the_received_body_and_the_outcome() {
    let fixture = seeded(&claimed(7, 1, 5, super::at(50)));
    let mut tx = begin(&fixture);
    let received = LoadResultBody::Failed {
        reason: LoadFailureReason::WriteFailed,
        written: WrittenExtent::Partial,
        vendor_code: Some(VendorCode::parse(4_294_967_295).unwrap()),
    };
    let stored_outcome = StoredOutcome::Failed {
        reason: LoadFailureReason::WriteFailed,
        written: WrittenExtent::Partial,
    };

    let image = tx
        .record_result(load_id(7), &received, &stored_outcome)
        .await
        .unwrap();

    let after = image.as_value();
    assert_eq!(after["state"], json!("failed"));
    assert_eq!(after["received_outcome"], json!("failed"));
    assert_eq!(after["received_sha256"], Value::Null);
    assert_eq!(after["received_reason"], json!("write_failed"));
    assert_eq!(after["received_written"], json!("partial"));
    assert_eq!(after["vendor_code"], json!(4_294_967_295_i64));
    assert_eq!(after["reason"], json!("write_failed"));
    assert_eq!(after["written"], json!("partial"));
    assert_eq!(stored(&fixture).state, LoadRequestState::Claimed);
}

#[tokio::test]
async fn machine_link_memory_requests_a_hash_mismatch_keeps_the_received_body_apart_from_the_outcome()
 {
    let fixture = seeded(&claimed(7, 1, 5, super::at(50)));
    let mut tx = begin(&fixture);
    let received = LoadResultBody::Succeeded {
        content_sha256: Sha256::from([0xcd; 32]),
    };
    let stored_outcome = StoredOutcome::Failed {
        reason: LoadFailureReason::HashMismatch,
        written: WrittenExtent::All,
    };

    let image = tx
        .record_result(load_id(7), &received, &stored_outcome)
        .await
        .unwrap();

    let after = image.as_value();
    assert_eq!(after["state"], json!("failed"));
    assert_eq!(after["received_outcome"], json!("succeeded"));
    assert_eq!(after["received_sha256"], json!("cd".repeat(32)));
    assert_eq!(after["received_reason"], Value::Null);
    assert_eq!(after["received_written"], Value::Null);
    assert_eq!(after["vendor_code"], Value::Null);
    assert_eq!(after["reason"], json!("hash_mismatch"));
    assert_eq!(after["written"], json!("all"));
}

#[tokio::test]
async fn machine_link_memory_requests_a_late_result_keeps_the_release_columns() {
    let released = LoadRequestRow {
        state: LoadRequestState::Released,
        released_by: Some(user(9)),
        released_at: Some(super::at(-1)),
        ..claimed(7, 1, 5, super::at(-30))
    };
    let fixture = seeded(&released);
    let mut tx = begin(&fixture);

    let image = tx
        .record_result(
            load_id(7),
            &LoadResultBody::Succeeded {
                content_sha256: Sha256::from([0xab; 32]),
            },
            &StoredOutcome::Succeeded,
        )
        .await
        .unwrap();

    let after = image.as_value();
    assert_eq!(after["state"], json!("succeeded"));
    assert_eq!(after["released_by"], json!(user(9).to_string()));
    assert_eq!(after["released_at"], text_of(-1));
}

#[tokio::test]
async fn machine_link_memory_requests_a_write_outside_the_transition_table_gives_e_lnk_030() {
    let finished = LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(super::at(-1)),
        ..pending(7, 1)
    };
    let fixture = seeded(&finished);
    let mut tx = begin(&fixture);
    let body = LoadResultBody::Succeeded {
        content_sha256: Sha256::from([0xab; 32]),
    };

    let errors = [
        tx.expire_request(load_id(7)).await.unwrap_err(),
        tx.cancel_request(load_id(7)).await.unwrap_err(),
        tx.claim_request(load_id(7), user(5), Duration::from_secs(1))
            .await
            .unwrap_err(),
        tx.release_request(load_id(7), user(5)).await.unwrap_err(),
        tx.record_result(load_id(7), &body, &StoredOutcome::Succeeded)
            .await
            .unwrap_err(),
    ];

    for error in &errors {
        assert!(is_trigger(error, ErrorCode::LNK_030), "{error:?}");
    }
    assert_eq!(stored(&fixture), finished);
}

#[tokio::test]
async fn machine_link_memory_requests_a_write_of_an_unknown_request_is_a_defect() {
    let fixture = world();
    let mut tx = begin(&fixture);

    let error = tx.cancel_request(load_id(99)).await.unwrap_err();

    assert!(matches!(error, StorageError::Other { .. }), "{error:?}");
}

#[tokio::test]
async fn machine_link_memory_requests_a_committed_change_replaces_the_stored_row() {
    let fixture = seeded(&pending(7, 1));
    let mut tx = begin(&fixture);
    tx.cancel_request(load_id(7)).await.unwrap();
    super::requests::commit_for_test(&fixture, tx).await;

    let row = stored(&fixture);

    assert_eq!(row.state, LoadRequestState::Cancelled);
    assert_eq!(row.ended_at, Some(super::at(0)));
}

#[tokio::test]
async fn machine_link_memory_requests_a_dropped_change_keeps_the_stored_row() {
    let fixture = seeded(&pending(7, 1));
    let mut tx = begin(&fixture);
    tx.cancel_request(load_id(7)).await.unwrap();
    drop(tx);

    assert_eq!(stored(&fixture), pending(7, 1));
}

#[tokio::test]
async fn machine_link_memory_requests_claim_by_an_unknown_user_gives_a_missing_reference() {
    let fixture = seeded(&pending(7, 1));
    let mut tx = begin(&fixture);

    let error = tx
        .claim_request(load_id(7), user(99), Duration::from_secs(120))
        .await
        .unwrap_err();

    assert!(
        matches!(&error, StorageError::MissingReference { constraint }
            if constraint == LOAD_REQUEST_CLAIMED_BY_FKEY),
        "{error:?}"
    );
    assert_eq!(error.code(), ErrorCode::DB_007);
    assert_eq!(
        tx.state().load_requests.get(&load_id(7)),
        Some(&pending(7, 1))
    );
    assert_eq!(stored(&fixture), pending(7, 1));
}

#[tokio::test]
async fn machine_link_memory_requests_release_by_an_unknown_user_gives_a_missing_reference() {
    let held = claimed(7, 1, 5, super::at(-30));
    let fixture = seeded(&held);
    let mut tx = begin(&fixture);

    let error = tx.release_request(load_id(7), user(99)).await.unwrap_err();

    assert!(
        matches!(&error, StorageError::MissingReference { constraint }
            if constraint == LOAD_REQUEST_RELEASED_BY_FKEY),
        "{error:?}"
    );
    assert_eq!(error.code(), ErrorCode::DB_007);
    assert_eq!(tx.state().load_requests.get(&load_id(7)), Some(&held));
    assert_eq!(stored(&fixture), held);
}

#[tokio::test]
async fn machine_link_memory_requests_the_transition_trigger_comes_before_the_user_key() {
    // PostgreSQL runs the BEFORE trigger first and checks the foreign key after the statement.
    let finished = LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(super::at(-1)),
        ..pending(7, 1)
    };
    let fixture = seeded(&finished);
    let mut tx = begin(&fixture);

    let claim = tx
        .claim_request(load_id(7), user(99), Duration::from_secs(1))
        .await
        .unwrap_err();
    let release = tx.release_request(load_id(7), user(99)).await.unwrap_err();

    assert_eq!(claim.code(), ErrorCode::LNK_030, "{claim:?}");
    assert_eq!(release.code(), ErrorCode::LNK_030, "{release:?}");
}
