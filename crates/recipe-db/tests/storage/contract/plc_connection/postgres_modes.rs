//! Postgres only: the record shapes of `plc-comm-driver` (ADR-0230, design D1, task 5.1).
//!
//! An S7 record in `S7Comm` stores `comm_mode` as `NULL`. An S7 record in `OpcUa` stores the
//! endpoint columns, the login, and the sealed password. A `RestApi` record takes the rule of `Ads`.
//! Each case writes through the port and reads back through the port.

use recipe_app::ports::{PasswordWrite, SealedSecret, StoredConnection};
use recipe_domain::plant::{MachineId, PasswordState, PlcConnection, PlcPlatform};

use super::fixtures::{
    connection_text, iec_connection, insert_connection, s7_connection, save_machine, sealed,
};
use crate::contract::harness::{Harness, begin, commit};
use crate::contract::postgres_harness::PgHarness;
use crate::support::Role;

const SEALED_BYTES: [u8; 3] = [4, 5, 6];

/// An OPC UA connection of an S7 record.
fn s7_opc_ua_connection() -> PlcConnection {
    iec_connection(
        "192.168.1.30",
        "4840",
        "opc.tcp://192.168.1.30:4840",
        "OpcUa",
        Some("operator"),
    )
}

/// A REST API connection with a login.
fn rest_api_connection() -> PlcConnection {
    iec_connection(
        "plc-line1.plant.local",
        "8443",
        "https://plc-line1.plant.local:8443/api",
        "RestApi",
        Some("operator"),
    )
}

/// The stored record of a machine, through the port.
async fn read_back(h: &dyn Harness, machine: MachineId) -> StoredConnection {
    let mut tx = begin(h).await;
    tx.plc_connections()
        .connection_by_machine(machine)
        .await
        .unwrap()
        .expect("the record exists")
}

/// The sealed bytes of a machine, through the only statement that reads them.
async fn read_sealed(h: &dyn Harness, machine: MachineId) -> Option<SealedSecret> {
    let mut tx = begin(h).await;
    tx.plc_connections()
        .lock_connection_shared(machine)
        .await
        .unwrap()
        .expect("the record exists")
        .sealed
}

/// The columns `rack`, `slot`, `comm_mode` of the record and the `db_number` of record and machine.
type RawColumns = (
    Option<i16>,
    Option<i16>,
    Option<String>,
    Option<i32>,
    Option<i32>,
);

async fn raw_columns(h: &PgHarness, machine: MachineId) -> RawColumns {
    let mut app = h.database.connect(Role::App).await;
    sqlx::query_as(
        "SELECT c.rack, c.slot, c.comm_mode, c.db_number, m.db_number \
         FROM plc_connection c JOIN machine m ON m.id = c.machine_id WHERE c.machine_id = $1",
    )
    .bind(*machine.as_uuid())
    .fetch_one(&mut app)
    .await
    .unwrap()
}

#[tokio::test]
async fn postgres_only_an_s7_record_in_opc_ua_round_trips_with_its_password() {
    let h = PgHarness::create().await;
    let machine = save_machine(&h, 80, "M80", PlcPlatform::S7_1500).await;
    let built = s7_opc_ua_connection();
    insert_connection(&h, machine, &built, Some(&sealed(&SEALED_BYTES))).await;

    let stored = read_back(&h, machine).await;

    assert_eq!(connection_text(&stored.connection), connection_text(&built));
    assert_eq!(stored.password, PasswordState::Stored);
    assert_eq!(stored.row_version, 1);
    assert_eq!(
        read_sealed(&h, machine).await,
        Some(SealedSecret::from_bytes(SEALED_BYTES.to_vec()))
    );
    let (rack, slot, mode, record_number, machine_number) = raw_columns(&h, machine).await;
    assert_eq!((rack, slot), (None, None));
    assert_eq!(mode.as_deref(), Some("OpcUa"));
    assert!(machine_number.is_some(), "the machine of S7 has a number");
    assert_eq!(record_number, machine_number);
}

#[tokio::test]
async fn postgres_only_an_s7_comm_record_stores_a_null_mode_and_round_trips() {
    let h = PgHarness::create().await;
    let machine = save_machine(&h, 81, "M81", PlcPlatform::S7_1500).await;
    let built = s7_connection("192.168.1.20", "0", "2");
    insert_connection(&h, machine, &built, None).await;

    let stored = read_back(&h, machine).await;

    assert_eq!(connection_text(&stored.connection), connection_text(&built));
    assert_eq!(stored.password, PasswordState::Absent);
    assert_eq!(read_sealed(&h, machine).await, None);
    let (rack, slot, mode, record_number, machine_number) = raw_columns(&h, machine).await;
    assert_eq!((rack, slot), (Some(0), Some(2)));
    assert_eq!(mode, None);
    assert_eq!(record_number, machine_number);
}

#[tokio::test]
async fn postgres_only_a_rest_api_record_round_trips_with_its_password() {
    let h = PgHarness::create().await;
    let machine = save_machine(&h, 82, "M82", PlcPlatform::TwinCat3).await;
    let built = rest_api_connection();
    insert_connection(&h, machine, &built, Some(&sealed(&SEALED_BYTES))).await;

    let stored = read_back(&h, machine).await;

    assert_eq!(connection_text(&stored.connection), connection_text(&built));
    assert_eq!(stored.password, PasswordState::Stored);
    assert_eq!(
        read_sealed(&h, machine).await,
        Some(SealedSecret::from_bytes(SEALED_BYTES.to_vec()))
    );
}

#[tokio::test]
async fn postgres_only_a_change_of_an_s7_record_to_s7_comm_clears_the_password() {
    let h = PgHarness::create().await;
    let machine = save_machine(&h, 83, "M83", PlcPlatform::S7_300).await;
    insert_connection(
        &h,
        machine,
        &s7_opc_ua_connection(),
        Some(&sealed(&SEALED_BYTES)),
    )
    .await;
    let target = s7_connection("192.168.1.20", "0", "2");

    let mut tx = begin(&h).await;
    tx.plc_connections()
        .update_connection(machine, &target, &PasswordWrite::Clear)
        .await
        .unwrap();
    commit(&h, tx, machine).await;

    let stored = read_back(&h, machine).await;
    assert_eq!(
        connection_text(&stored.connection),
        connection_text(&target)
    );
    assert_eq!(stored.password, PasswordState::Absent);
    assert_eq!(stored.row_version, 2);
    assert_eq!(read_sealed(&h, machine).await, None);
}

/// Insert an `OpcUa` record with a login and a stored password (task 3.3, design D2).
async fn insert_stored_opc_ua_record(h: &PgHarness, n: u128, code: &str) -> MachineId {
    let machine = save_machine(h, n, code, PlcPlatform::CodesysIec).await;
    insert_connection(
        h,
        machine,
        &s7_opc_ua_connection(),
        Some(&sealed(&SEALED_BYTES)),
    )
    .await;
    machine
}

#[tokio::test]
async fn postgres_only_the_form_reader_of_a_stored_opc_ua_record_gives_the_state_stored() {
    let h = PgHarness::create().await;
    let machine = insert_stored_opc_ua_record(&h, 84, "M84").await;

    let stored = read_back(&h, machine).await;

    assert_eq!(stored.password, PasswordState::Stored);
}

#[tokio::test]
async fn postgres_only_the_document_reader_of_a_stored_opc_ua_record_gives_the_state_stored() {
    let h = PgHarness::create().await;
    let machine = insert_stored_opc_ua_record(&h, 85, "M85").await;
    let mut tx = begin(&h).await;

    let shared = tx.plc_connections().lock_connection_shared(machine).await;

    let shared = shared.unwrap().expect("the record exists");
    assert_eq!(shared.stored.password, PasswordState::Stored);
    assert_eq!(shared.sealed, Some(sealed(&SEALED_BYTES)));
}
