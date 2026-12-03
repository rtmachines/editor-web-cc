//! Readers of a stored `OpcUa` record with a login and a stored password (task 3.3, design D2).
//!
//! Each reader passes the connection target of its own row. So a read gives no `E-DB-008` and the
//! password state "stored".

use super::*;

/// Insert an `OpcUa` record with a login and a sealed password for the machine 2.
async fn seeded_with_opc_ua_record() -> MemoryStore {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    tx.plc_connections()
        .insert_connection(mid(2), &iec(CommMode::OpcUa, Some("op")), Some(&sealed(7)))
        .await
        .unwrap();
    let unit_of_work: &dyn UnitOfWork = &store;
    unit_of_work
        .commit(Box::new(tx), audit_entry())
        .await
        .unwrap();
    store
}

#[tokio::test]
async fn the_form_reader_of_a_stored_opc_ua_record_gives_the_state_stored() {
    let store = seeded_with_opc_ua_record().await;
    let mut tx = begin(&store, Isolation::ReadCommitted);

    let stored = tx.plc_connections().connection_by_machine(mid(2)).await;

    assert_eq!(stored.unwrap().unwrap().password, PasswordState::Stored);
}

#[tokio::test]
async fn the_update_reader_of_a_stored_opc_ua_record_gives_the_state_stored() {
    let store = seeded_with_opc_ua_record().await;
    let mut tx = begin(&store, Isolation::ReadCommitted);

    let locked = tx
        .plc_connections()
        .lock_connection_for_update(mid(2))
        .await;

    assert_eq!(
        locked.unwrap().unwrap().state.password,
        PasswordState::Stored
    );
}

#[tokio::test]
async fn the_document_reader_of_a_stored_opc_ua_record_gives_the_state_stored() {
    let store = seeded_with_opc_ua_record().await;
    let mut tx = begin(&store, Isolation::ReadCommitted);

    let shared = tx.plc_connections().lock_connection_shared(mid(2)).await;

    assert_eq!(
        shared.unwrap().unwrap().stored.password,
        PasswordState::Stored
    );
}
