//! The insert, the partial unique rule, the locks, and the journal of the load request methods.

use std::time::Duration;

use recipe_domain::audit::{
    AuditContext, AuditEntry, AuditTarget, RequestId, RowAction, RowChange,
};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::machine_link::LoadRequestState;
use serde_json::{Value, json};

use super::{LoadRequestRow, at, claimed, load_id, mid, pending, user, version_of, world};
use crate::error::{
    LOAD_REQUEST_MACHINE_ID_ACTIVE_UNIQUE as ACTIVE_UNIQUE, LOAD_REQUEST_REQUESTED_BY_FKEY,
    StorageError,
};
use crate::memory::fixtures::{Fixture, lock_line, locks, rid};
use crate::memory::{LockMode, MemoryTransaction};
use crate::ports::{
    InsertedLoad, Isolation, LoadRequestRepository as _, NewLoadRequest, NonEmpty,
    RecipeRepository as _, UnitOfWork,
};

fn begin(fixture: &Fixture) -> MemoryTransaction {
    fixture
        .store
        .begin_memory(Isolation::ReadCommitted)
        .unwrap()
}

/// Commit `tx` with one audit entry, as a command does.
pub(super) async fn commit_for_test(fixture: &Fixture, tx: MemoryTransaction) {
    let entry = AuditEntry::row(
        RowAction::MachineCreated,
        AuditTarget::machine(mid(1)),
        RowChange::Create {
            after: json!({ "n": "1" }),
        },
        AuditContext {
            actor: None,
            request_id: RequestId::from(uuid::Uuid::from_u128(1)),
            client_ip: None,
            session_ref: None,
        },
    );
    let unit_of_work: &dyn UnitOfWork = &fixture.store;
    unit_of_work
        .commit(Box::new(tx), NonEmpty::try_from(vec![entry]).unwrap())
        .await
        .unwrap();
}

pub(super) fn new_request(id: u128, machine: u128) -> NewLoadRequest {
    NewLoadRequest {
        id: load_id(id),
        machine: mid(machine),
        version: version_of(machine),
        content_sha256: Sha256::from([0xab; 32]),
        requested_by: user(90),
        claim_timeout: Duration::from_secs(60),
    }
}

/// The text of an instant, as the row image shows it.
pub(super) fn text_of(seconds: i64) -> Value {
    Value::String(at(seconds).as_offset_date_time().to_string())
}

/// The image of a `pending` request that `new_request(id, 1)` inserts at the start of the test clock.
fn inserted_image(id: u128) -> Value {
    json!({
        "id": load_id(id).to_string(),
        "machine_id": mid(1).to_string(),
        "recipe_version_id": version_of(1).to_string(),
        "content_sha256": "ab".repeat(32),
        "requested_by": user(90).to_string(),
        "requested_at": text_of(0),
        "claim_deadline": text_of(60),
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
        "created_at": text_of(0),
        "updated_at": text_of(0),
    })
}

fn stored(fixture: &Fixture, id: u128) -> Option<LoadRequestRow> {
    fixture
        .store
        .state()
        .load_requests
        .get(&load_id(id))
        .cloned()
}

#[tokio::test]
async fn machine_link_memory_requests_insert_stores_the_request_with_the_given_id() {
    let fixture = world();
    let mut tx = begin(&fixture);

    let inserted = tx.insert_request(&new_request(7, 1)).await.unwrap();

    let (row, after) = match inserted {
        InsertedLoad::Inserted { row, after } => Some((row, after)),
        InsertedLoad::Existing(_) => None,
    }
    .expect("the id was new");
    assert_eq!(row.id, load_id(7));
    assert_eq!(row.state, LoadRequestState::Pending);
    assert_eq!(row.requested_at, at(0));
    assert_eq!(row.claim_deadline, at(60));
    assert_eq!(after.as_value(), &inserted_image(7));
    assert!(stored(&fixture, 7).is_none(), "nothing before the commit");
    assert!(locks(&fixture.store).is_empty());
    commit_for_test(&fixture, tx).await;
    assert_eq!(stored(&fixture, 7), Some(row));
}

#[tokio::test]
async fn machine_link_memory_requests_insert_with_a_known_id_gives_the_stored_row() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(7, 1, 5, at(90)));
    let mut tx = begin(&fixture);

    // The id names an active request of the machine. The id rule comes before the unique rule.
    let same_machine = tx.insert_request(&new_request(7, 1)).await.unwrap();
    assert_eq!(
        same_machine,
        InsertedLoad::Existing(claimed(7, 1, 5, at(90)))
    );

    // The id of another machine is not an error of the store. The use case applies rule 2.
    fixture.store.seed_load_request(&pending(8, 2));
    let mut tx_two = begin(&fixture);
    let other = tx_two.insert_request(&new_request(8, 1)).await.unwrap();
    assert_eq!(other, InsertedLoad::Existing(pending(8, 2)));
    assert_eq!(stored(&fixture, 8), Some(pending(8, 2)));
}

#[tokio::test]
async fn machine_link_memory_requests_insert_writes_nothing_for_a_known_id() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7, 1));
    let mut tx = begin(&fixture);
    tx.insert_request(&new_request(7, 1)).await.unwrap();
    // A transaction that wrote cannot lock again in the test store. A known id wrote nothing.
    tx.lock_active_request(mid(1)).await.unwrap();
}

#[tokio::test]
async fn machine_link_memory_requests_second_active_request_gives_the_unique_violation() {
    let fixture = world();
    for (n, active) in [(1, pending(7, 1)), (2, claimed(7, 1, 5, at(90)))] {
        fixture.store.seed_load_request(&active);
        let mut tx = begin(&fixture);

        let error = tx
            .insert_request(&new_request(20 + n, 1))
            .await
            .unwrap_err();

        assert!(
            matches!(&error, StorageError::Duplicate { constraint } if constraint == ACTIVE_UNIQUE),
            "{error:?}"
        );
        assert_eq!(error.code(), ErrorCode::DB_006);
    }
    assert!(stored(&fixture, 21).is_none() && stored(&fixture, 22).is_none());
}

#[tokio::test]
async fn machine_link_memory_requests_insert_refuses_an_unknown_requester() {
    let fixture = world();
    let mut tx = begin(&fixture);
    let mut request = new_request(7, 1);
    request.requested_by = user(99);

    let error = tx.insert_request(&request).await.unwrap_err();

    assert!(
        matches!(&error, StorageError::MissingReference { constraint }
            if constraint == LOAD_REQUEST_REQUESTED_BY_FKEY),
        "{error:?}"
    );
    assert_eq!(error.code(), ErrorCode::DB_007);
    assert!(stored(&fixture, 7).is_none());
}

#[tokio::test]
async fn machine_link_memory_requests_the_unique_index_comes_before_the_requester_key() {
    // PostgreSQL checks the unique index while it inserts the row and the foreign key after
    // the statement. A known id inserts nothing, so it checks no key.
    let fixture = world();
    fixture.store.seed_load_request(&pending(7, 1));
    let mut tx = begin(&fixture);
    let mut second = new_request(8, 1);
    second.requested_by = user(99);
    let mut known = new_request(7, 1);
    known.requested_by = user(99);

    let error = tx.insert_request(&second).await.unwrap_err();
    let existing = tx.insert_request(&known).await.unwrap();

    assert!(
        matches!(&error, StorageError::Duplicate { constraint } if constraint == ACTIVE_UNIQUE),
        "{error:?}"
    );
    assert!(matches!(existing, InsertedLoad::Existing(_)));
}

#[tokio::test]
async fn machine_link_memory_requests_finished_or_foreign_requests_do_not_block_an_insert() {
    let fixture = world();
    for (id, state) in [
        (10, LoadRequestState::Cancelled),
        (11, LoadRequestState::Expired),
        (12, LoadRequestState::Failed),
    ] {
        fixture.store.seed_load_request(&LoadRequestRow {
            state,
            ..pending(id, 1)
        });
    }
    fixture.store.seed_load_request(&pending(13, 2));
    let mut tx = begin(&fixture);

    let inserted = tx.insert_request(&new_request(7, 1)).await.unwrap();

    assert!(matches!(inserted, InsertedLoad::Inserted { .. }));
}

#[tokio::test]
async fn machine_link_memory_requests_insert_refuses_a_version_of_another_machine() {
    let fixture = world();
    let mut tx = begin(&fixture);
    let mut foreign = new_request(7, 1);
    foreign.version = version_of(2);
    let mut missing = new_request(8, 1);
    missing.version = version_of(9);

    for request in [foreign, missing] {
        let error = tx.insert_request(&request).await.unwrap_err();
        assert!(
            matches!(&error, StorageError::Constraint { code, .. } if *code == ErrorCode::LNK_032),
            "{error:?}"
        );
    }
}

#[tokio::test]
async fn machine_link_memory_requests_insert_checks_the_version_also_for_a_known_id() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7, 1));
    let mut tx = begin(&fixture);
    let mut foreign = new_request(7, 1);
    foreign.version = version_of(2);

    let error = tx.insert_request(&foreign).await.unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_032);
}

#[tokio::test]
async fn machine_link_memory_requests_a_failed_insert_changes_nothing() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7, 1));
    let before = fixture.store.state().load_requests.clone();
    let mut tx = begin(&fixture);
    tx.insert_request(&new_request(8, 1)).await.unwrap_err();

    commit_for_test(&fixture, tx).await;

    assert_eq!(fixture.store.state().load_requests, before);
}

#[tokio::test]
async fn machine_link_memory_requests_lock_active_request_takes_for_update_and_returns_the_row() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7, 1));
    fixture.store.seed_load_request(&pending(8, 2));
    fixture.store.seed_load_request(&LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ..pending(9, 1)
    });
    let mut tx = begin(&fixture);

    let locked = tx.lock_active_request(mid(1)).await.unwrap().unwrap();

    assert_eq!(locked.state, pending(7, 1));
    assert_eq!(
        locked.before.as_value()["id"],
        json!(load_id(7).to_string())
    );
    assert_eq!(locked.before.as_value()["state"], json!("pending"));
    assert_eq!(
        locks(&fixture.store),
        vec![lock_line(
            "load_request",
            LockMode::ForUpdate,
            load_id(7).to_string()
        )]
    );
}

#[tokio::test]
async fn machine_link_memory_requests_lock_request_finds_any_stored_state() {
    let fixture = world();
    let done = LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(at(-1)),
        ..pending(9, 1)
    };
    fixture.store.seed_load_request(&done);
    let mut tx = begin(&fixture);

    let locked = tx.lock_request(load_id(9)).await.unwrap().unwrap();

    assert_eq!(locked.state, done);
    assert_eq!(locked.before.as_value()["ended_at"], text_of(-1));
    assert_eq!(locked.before.as_value()["updated_at"], text_of(-10));
    assert_eq!(
        locks(&fixture.store),
        vec![lock_line(
            "load_request",
            LockMode::ForUpdate,
            load_id(9).to_string()
        )]
    );
}

#[tokio::test]
async fn machine_link_memory_requests_a_lock_without_a_row_gives_none_and_no_journal_line() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(8, 2));
    let mut tx = begin(&fixture);

    assert!(tx.lock_active_request(mid(1)).await.unwrap().is_none());
    assert!(tx.lock_request(load_id(99)).await.unwrap().is_none());
    assert!(!tx.lock_recipe_key_share(rid(99)).await.unwrap());

    assert!(locks(&fixture.store).is_empty());
}

#[tokio::test]
async fn machine_link_memory_requests_recipe_key_share_lock_journals_the_recipe() {
    let fixture = world();
    let mut tx = begin(&fixture);

    assert!(tx.lock_recipe_key_share(rid(1)).await.unwrap());
    tx.lock_active_request(mid(1)).await.unwrap();

    assert_eq!(
        locks(&fixture.store),
        vec![lock_line(
            "recipe",
            LockMode::ForKeyShare,
            rid(1).to_string()
        )]
    );
}

#[tokio::test]
async fn machine_link_memory_requests_a_row_lock_in_a_read_only_transaction_gives_25006() {
    let fixture = world();
    fixture.store.seed_load_request(&pending(7, 1));
    let mut tx = fixture.store.begin_memory(Isolation::ReadOnly).unwrap();

    let errors = [
        tx.lock_active_request(mid(1)).await.unwrap_err(),
        tx.lock_request(load_id(7)).await.unwrap_err(),
        tx.lock_recipe_key_share(rid(1)).await.unwrap_err(),
        tx.insert_request(&new_request(8, 2)).await.unwrap_err(),
        tx.cancel_request(load_id(7)).await.unwrap_err(),
    ];

    for error in errors {
        assert!(
            matches!(&error, StorageError::Other { sqlstate: Some(code), .. } if code == "25006"),
            "{error:?}"
        );
    }
    assert!(locks(&fixture.store).is_empty());
}

#[tokio::test]
async fn machine_link_memory_requests_a_lock_sees_a_row_that_committed_after_begin() {
    let fixture = world();
    let mut tx = begin(&fixture);
    fixture.store.seed_load_request(&pending(7, 1));

    let locked = tx.lock_active_request(mid(1)).await.unwrap();

    assert_eq!(locked.map(|row| row.state.id), Some(load_id(7)));
}

#[tokio::test]
async fn machine_link_memory_requests_a_dropped_transaction_keeps_no_insert() {
    let fixture = world();
    let mut tx = begin(&fixture);
    tx.insert_request(&new_request(7, 1)).await.unwrap();
    drop(tx);

    assert!(stored(&fixture, 7).is_none());
}
