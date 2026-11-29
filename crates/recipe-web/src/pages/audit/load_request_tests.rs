//! Tests of the load request entries on the audit pages (task 7.21, ADR-0227 (by), specs "Load
//! request entries on the audit pages").
//!
//! The audit world holds the approved version 1 of `R-500` on the machine `M7`. The tests seed one
//! load request of that version and its `RecipeLoadClaimed` entry.

use axum::http::StatusCode;
use recipe_app::ports::{Isolation, LoadRequestRow, NonEmpty, UnitOfWork};
use recipe_domain::audit::{
    AuditContext, AuditEntry, AuditTarget, RequestId, RowAction, RowChange,
};
use recipe_domain::export::Sha256;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::timestamp::Timestamp;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

use super::test_world::{AuditWorld, audit_world};
use crate::pages::test_helpers::{assert_clean_html, assert_error};
use crate::test_support::plant::main_of;

/// The id of the seeded load request.
const REQUEST_ID: u128 = 0x7357_00b0_0000_0000_0000_0000_0000_0001;
/// The label of the seeded request: the machine code, the reference, and the version.
const LABEL: &str = "M7 R-500 (1)";

/// Seed the load request and its `RecipeLoadClaimed` entry.
async fn seed_claim_entry(world: &AuditWorld) {
    let machine = world.data.recipes.plant.m7;
    let id = LoadRequestId::from(Uuid::from_u128(REQUEST_ID));
    let at = Timestamp::from(OffsetDateTime::from_unix_timestamp(1_000_000).unwrap());
    let row = LoadRequestRow {
        id,
        machine,
        version: world.data.r500_v1,
        content_sha256: Sha256::from([0_u8; 32]),
        requested_by: world.data.admin_id,
        requested_at: at,
        claim_deadline: at,
        state: LoadRequestState::Claimed,
        claimed_by: Some(UserId::from(Uuid::from_u128(77))),
        claimed_at: Some(at),
        result_deadline: Some(at),
        ended_at: None,
        released_by: None,
        released_at: None,
        reported_at: None,
        received: None,
        outcome: None,
    };
    world.fixture.store.seed_load_request(&row);
    let entry = AuditEntry::row(
        RowAction::RecipeLoadClaimed,
        AuditTarget::load_request(machine, id),
        RowChange::Update {
            before: json!({"state": "pending"}),
            after: json!({"state": "claimed"}),
        },
        AuditContext {
            actor: None,
            request_id: RequestId::from(Uuid::from_u128(0x7357_00b0)),
            client_ip: None,
            session_ref: None,
        },
    );
    let uow: &dyn UnitOfWork = &world.fixture.store;
    let tx = uow.begin(Isolation::ReadCommitted).await.unwrap();
    uow.commit(tx, NonEmpty::new(entry)).await.unwrap();
}

/// Return the number in the first link `href="/audit/N"` of `html`.
fn first_entry_id(html: &str) -> u64 {
    html.split("href=\"/audit/")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .and_then(|text| text.parse().ok())
        .unwrap()
}

#[tokio::test]
async fn audit_pages_administrator_gets_load_request_and_the_claim_action_in_the_selects() {
    let world = audit_world().await;

    let reply = world.get_en(&world.data.admin, "/audit").await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let main = main_of(&reply.body);
    assert!(main.contains("<option value=\"load_request\""), "{main}");
    assert!(
        main.contains("<option value=\"RecipeLoadClaimed\""),
        "{main}"
    );
    assert_clean_html(&reply.body);
}

#[tokio::test]
async fn audit_pages_entry_page_labels_a_load_request_with_code_reference_and_version() {
    let world = audit_world().await;
    seed_claim_entry(&world).await;
    let list = world
        .get_en(&world.data.admin, "/audit?action=RecipeLoadClaimed")
        .await;
    let main = main_of(&list.body);
    assert!(main.contains(LABEL), "{main}");
    let id = first_entry_id(main);

    let reply = world
        .get_en(&world.data.admin, &format!("/audit/{id}"))
        .await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let entry = main_of(&reply.body);
    assert!(entry.contains("Load request"), "{entry}");
    assert!(entry.contains(LABEL), "{entry}");
    assert_clean_html(&reply.body);
}

#[tokio::test]
async fn audit_pages_engineer_gets_no_load_request_in_the_selects_or_the_list() {
    let world = audit_world().await;
    seed_claim_entry(&world).await;

    let reply = world.get_en(&world.data.anowak, "/audit").await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let main = main_of(&reply.body);
    assert!(!main.contains("load_request"), "{main}");
    assert!(!main.contains("RecipeLoad"), "{main}");
    assert!(!main.contains("Load claimed"), "{main}");
    assert!(!main.contains(LABEL), "{main}");
}

#[tokio::test]
async fn audit_pages_engineer_gets_404_for_the_entry_of_a_load_request() {
    let world = audit_world().await;
    seed_claim_entry(&world).await;
    let list = world
        .get_en(&world.data.admin, "/audit?action=RecipeLoadClaimed")
        .await;
    let id = first_entry_id(main_of(&list.body));

    let reply = world
        .get_en(&world.data.anowak, &format!("/audit/{id}"))
        .await;

    assert_error(
        &reply,
        StatusCode::NOT_FOUND,
        "E-WEB-005",
        "entry of a load request",
    );
}
