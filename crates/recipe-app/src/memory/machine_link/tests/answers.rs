//! The fields `pending` and `claimed` of an applied entry, and the failure of a report.

use recipe_domain::export::Sha256;
use recipe_domain::plant::MachineCode;
use recipe_domain::recipe::ReferenceNumber;

use super::{
    applied, at, claimed, claiming, entry, load_id, mid, pending, report, send_one, world,
};
use crate::error::StorageError;
use crate::memory::Fault;
use crate::ports::{LoadRequestRow, MachineLinkStore as _, OpenRequest};

fn open(row: &LoadRequestRow, code: &str) -> OpenRequest {
    OpenRequest {
        id: row.id,
        machine: MachineCode::parse(code).unwrap(),
        reference: ReferenceNumber::parse(if code == "M1" { "R1" } else { "R2" }).unwrap(),
        version: 1,
        content_sha256: Sha256::from([0xab; 32]),
        result_deadline: row.result_deadline,
    }
}

#[tokio::test]
async fn machine_link_memory_store_returns_the_request_in_the_effective_state_pending() {
    let fixture = world();
    let row = pending(30, 1);
    fixture.store.seed_load_request(&row);

    let result = send_one(&fixture, &report(7, 1, 0, vec![entry("M1")])).await;

    let (pending_request, claimed_request, claim_lost) = applied(result);
    assert_eq!(pending_request, Some(open(&row, "M1")));
    assert_eq!(claimed_request, None);
    assert_eq!(claim_lost, None);
}

#[tokio::test]
async fn machine_link_memory_store_hides_a_pending_request_from_its_claim_deadline() {
    let fixture = world();
    fixture.store.seed_load_request(&LoadRequestRow {
        claim_deadline: at(0),
        ..pending(30, 1)
    });

    let result = send_one(&fixture, &report(7, 1, 0, vec![entry("M1")])).await;

    assert_eq!(applied(result).0, None);
}

#[tokio::test]
async fn machine_link_memory_store_returns_the_claimed_request_of_the_account_also_when_unknown() {
    let fixture = world();
    let row = claimed(31, 2, 7, at(-60));
    fixture.store.seed_load_request(&row);

    let result = send_one(&fixture, &report(7, 1, 0, vec![entry("M2")])).await;

    let (pending_request, claimed_request, claim_lost) = applied(result);
    assert_eq!(pending_request, None);
    assert_eq!(claimed_request, Some(open(&row, "M2")));
    assert_eq!(claim_lost, None);
}

#[tokio::test]
async fn machine_link_memory_store_hides_the_claimed_request_of_another_account() {
    let fixture = world();
    fixture.store.seed_load_request(&claimed(31, 1, 8, at(60)));

    let result = send_one(&fixture, &report(7, 1, 0, vec![entry("M1")])).await;

    assert_eq!(applied(result).1, None);
}

#[tokio::test]
async fn machine_link_memory_store_writes_nothing_when_a_request_has_no_version_row() {
    let fixture = world();
    let orphan = LoadRequestRow {
        version: crate::memory::fixtures::vid(9_999),
        ..pending(30, 1)
    };
    fixture.store.seed_load_request(&orphan);
    fixture.store.seed_load_request(&claimed(40, 2, 7, at(10)));
    let both = vec![claiming("M2", 40), entry("M1")];

    let outcome = fixture
        .store
        .record(&report(7, 1, 0, both), &super::policy())
        .await;

    assert!(matches!(outcome, Err(StorageError::Other { .. })));
    let state = fixture.store.state();
    assert!(state.link_states.is_empty());
    assert_eq!(
        state
            .load_requests
            .get(&load_id(40))
            .unwrap()
            .result_deadline,
        Some(at(10))
    );
}

#[tokio::test]
async fn machine_link_memory_store_writes_nothing_when_the_transaction_cannot_begin() {
    let fixture = world();
    fixture.store.fail_begin(Fault::Unavailable);

    let outcome = fixture
        .store
        .record(&report(7, 1, 0, vec![entry("M1")]), &super::policy())
        .await;

    assert!(outcome.is_err());
    assert!(fixture.store.state().link_states.is_empty());
    assert!(fixture.store.state().machines.contains_key(&mid(1)));
}
