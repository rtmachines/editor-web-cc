use recipe_domain::audit::{
    AuditContext, AuditEntry, AuditTarget, RequestId, RowAction, RowChange,
};
use recipe_domain::plant::{
    CommMode, DataBlockNumber, MachineId, PasswordState, PlcAddress, PlcConnection, PlcHost,
    PlcLogin, PlcPlatform, Rack, Slot, TcpPort,
};
use serde_json::{Value, json};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::{PLC_CONNECTION_MACHINE_PLATFORM, PLC_CONNECTION_MACHINE_UNIQUE, StorageError};
use crate::memory::fixtures::machine_on;
use crate::memory::{JournalEntry, Lock, LockMode, MemoryClock, MemoryStore, MemoryTransaction};
use crate::ports::{Isolation, NonEmpty, PasswordWrite, SealedSecret, Transaction, UnitOfWork};
use recipe_domain::error_codes::ErrorCode;

const NOW_SECONDS: i64 = 1_000;

fn store() -> MemoryStore {
    MemoryStore::with_clock(MemoryClock::new(
        OffsetDateTime::from_unix_timestamp(NOW_SECONDS).unwrap(),
    ))
}

fn mid(n: u128) -> MachineId {
    MachineId::from(Uuid::from_u128(n))
}

fn begin(store: &MemoryStore, isolation: Isolation) -> MemoryTransaction {
    store.begin_memory(isolation).unwrap()
}

/// A store with the machine 1 on `S7_1500`, the machine 2 on `TwinCat3`, and the machine 3 on `CodesysIec`.
fn seeded() -> MemoryStore {
    let store = store();
    store.seed_machine(&machine_on(PlcPlatform::S7_1500, 1, "M1"));
    store.seed_machine(&machine_on(PlcPlatform::TwinCat3, 2, "M2"));
    store.seed_machine(&machine_on(PlcPlatform::CodesysIec, 3, "M3"));
    store
}

fn s7() -> PlcConnection {
    PlcConnection::S7Comm {
        host: PlcHost::parse("10.0.0.5").unwrap(),
        rack: Rack::parse("0").unwrap(),
        slot: Slot::parse("2").unwrap(),
    }
}

/// An `Ads` address must be an AMS Net ID, like the table check `plc_connection_ams_net_id`
/// demands.
fn iec(mode: CommMode, login: Option<&str>) -> PlcConnection {
    let address = if mode == CommMode::Ads {
        "5.12.34.56.1.1"
    } else {
        "opc.tcp://plc.local:4840"
    };
    PlcConnection::Endpoint {
        host: PlcHost::parse("plc.local").unwrap(),
        port: TcpPort::parse("4840").unwrap(),
        address: PlcAddress::parse(address).unwrap(),
        mode,
        login: login.map(|text| PlcLogin::parse(text).unwrap()),
    }
}

fn sealed(byte: u8) -> SealedSecret {
    SealedSecret::from_bytes(vec![1, byte, byte])
}

fn now_text() -> String {
    OffsetDateTime::from_unix_timestamp(NOW_SECONDS)
        .unwrap()
        .to_string()
}

fn audit_entry() -> NonEmpty<AuditEntry> {
    NonEmpty::new(AuditEntry::row(
        RowAction::MachineCreated,
        AuditTarget::machine(mid(1)),
        RowChange::Create {
            after: json!({ "n": 1 }),
        },
        AuditContext {
            actor: None,
            request_id: RequestId::from(Uuid::from_u128(1)),
            client_ip: None,
            session_ref: None,
        },
    ))
}

fn locks(store: &MemoryStore) -> Vec<JournalEntry> {
    store
        .journal()
        .into_iter()
        .filter(|line| matches!(line, JournalEntry::Lock(_)))
        .collect()
}

#[tokio::test]
async fn a_machine_without_a_record_gives_none_and_takes_no_lock() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    assert!(port.connection_by_machine(mid(1)).await.unwrap().is_none());
    assert!(
        port.lock_connection_for_update(mid(1))
            .await
            .unwrap()
            .is_none()
    );
    assert!(port.lock_connection_shared(mid(1)).await.unwrap().is_none());
    assert!(locks(&store).is_empty());
}

#[tokio::test]
async fn an_insert_starts_at_row_version_1_and_returns_the_image_without_the_password() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let image = tx
        .plc_connections()
        .insert_connection(
            mid(2),
            &iec(CommMode::OpcUa, Some("operator")),
            Some(&sealed(7)),
        )
        .await
        .unwrap();
    let value = image.into_value();
    let object = value.as_object().unwrap();
    assert_eq!(object.get("row_version"), Some(&json!(1)));
    assert_eq!(object.get("machine_id"), Some(&json!(mid(2).to_string())));
    assert_eq!(object.get("plc_platform"), Some(&json!("TwinCat3")));
    assert_eq!(object.get("host"), Some(&json!("plc.local")));
    assert_eq!(object.get("port"), Some(&json!(4840)));
    assert_eq!(object.get("comm_mode"), Some(&json!("OpcUa")));
    assert_eq!(object.get("login"), Some(&json!("operator")));
    assert_eq!(object.get("rack"), Some(&Value::Null));
    assert_eq!(object.get("created_at"), Some(&json!(now_text())));
    assert!(!object.contains_key("password_sealed"));
}

#[tokio::test]
async fn an_s7_insert_stores_the_s7_columns_and_no_iec_column() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let image = tx
        .plc_connections()
        .insert_connection(mid(1), &s7(), None)
        .await
        .unwrap()
        .into_value();
    let object = image.as_object().unwrap();
    assert_eq!(object.get("rack"), Some(&json!(0)));
    assert_eq!(object.get("slot"), Some(&json!(2)));
    // The copy comes from the machine (design D7), which `machine_on` gives the number 1.
    assert_eq!(object.get("db_number"), Some(&json!(1)));
    assert_eq!(object.get("port"), Some(&Value::Null));
    assert_eq!(object.get("address"), Some(&Value::Null));
    assert_eq!(object.get("comm_mode"), Some(&Value::Null));
    assert_eq!(object.get("login"), Some(&Value::Null));
}

#[tokio::test]
async fn a_read_gives_the_record_and_the_password_state_and_never_the_sealed_bytes() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(2), &iec(CommMode::OpcUa, Some("op")), Some(&sealed(7)))
        .await
        .unwrap();
    let stored = port.connection_by_machine(mid(2)).await.unwrap().unwrap();
    assert_eq!(stored.row_version, 1);
    assert_eq!(stored.password, PasswordState::Stored);
    assert!(matches!(
        stored.connection,
        PlcConnection::Endpoint { mode: CommMode::OpcUa, ref login, .. }
            if login.as_ref().map(PlcLogin::as_str) == Some("op")
    ));
    assert!(!format!("{stored:?}").contains("password_sealed"));
}

#[tokio::test]
async fn a_record_without_a_password_reads_as_absent() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(1), &s7(), None).await.unwrap();
    let stored = port.connection_by_machine(mid(1)).await.unwrap().unwrap();
    assert_eq!(stored.password, PasswordState::Absent);
    assert!(matches!(stored.connection, PlcConnection::S7Comm { .. }));
}

#[tokio::test]
async fn the_update_lock_returns_the_record_and_the_image_before_the_change() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(1), &s7(), None).await.unwrap();
    let locked = port
        .lock_connection_for_update(mid(1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(locked.state.row_version, 1);
    assert_eq!(locked.before.as_value().get("row_version"), Some(&json!(1)));
    assert_eq!(
        locks(&store),
        vec![JournalEntry::Lock(Lock {
            table: "plc_connection",
            mode: LockMode::ForUpdate,
            key: mid(1).to_string(),
        })]
    );
}

#[tokio::test]
async fn the_shared_lock_returns_the_sealed_password_and_journals_for_share() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(2), &iec(CommMode::OpcUa, Some("op")), Some(&sealed(9)))
        .await
        .unwrap();
    let shared = port.lock_connection_shared(mid(2)).await.unwrap().unwrap();
    assert_eq!(shared.sealed, Some(sealed(9)));
    assert_eq!(shared.stored.password, PasswordState::Stored);
    assert_eq!(
        locks(&store),
        vec![JournalEntry::Lock(Lock {
            table: "plc_connection",
            mode: LockMode::ForShare,
            key: mid(2).to_string(),
        })]
    );
}

#[tokio::test]
async fn an_update_adds_1_to_row_version_and_keeps_the_sealed_password_on_keep() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(2), &iec(CommMode::OpcUa, Some("op")), Some(&sealed(7)))
        .await
        .unwrap();
    let image = port
        .update_connection(
            mid(2),
            &iec(CommMode::OpcUa, Some("other")),
            &PasswordWrite::Keep,
        )
        .await
        .unwrap()
        .into_value();
    assert_eq!(image.get("row_version"), Some(&json!(2)));
    assert_eq!(image.get("login"), Some(&json!("other")));
    let shared = port.lock_connection_shared(mid(2)).await.unwrap().unwrap();
    assert_eq!(shared.sealed, Some(sealed(7)));
}

#[tokio::test]
async fn an_update_with_set_replaces_the_sealed_password() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(2), &iec(CommMode::OpcUa, Some("op")), Some(&sealed(7)))
        .await
        .unwrap();
    port.update_connection(
        mid(2),
        &iec(CommMode::OpcUa, Some("op")),
        &PasswordWrite::Set(sealed(8)),
    )
    .await
    .unwrap();
    let shared = port.lock_connection_shared(mid(2)).await.unwrap().unwrap();
    assert_eq!(shared.sealed, Some(sealed(8)));
}

#[tokio::test]
async fn an_update_with_clear_removes_the_sealed_password() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(2), &iec(CommMode::Ads, Some("op")), Some(&sealed(7)))
        .await
        .unwrap();
    port.update_connection(mid(2), &iec(CommMode::Ads, None), &PasswordWrite::Clear)
        .await
        .unwrap();
    let shared = port.lock_connection_shared(mid(2)).await.unwrap().unwrap();
    assert_eq!(shared.sealed, None);
    assert_eq!(shared.stored.password, PasswordState::Absent);
    assert_eq!(shared.stored.row_version, 2);
}

#[tokio::test]
async fn an_update_without_a_row_is_a_defect_of_the_caller() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let error = tx
        .plc_connections()
        .update_connection(mid(1), &s7(), &PasswordWrite::Keep)
        .await
        .unwrap_err();
    assert!(matches!(error, StorageError::Other { .. }));
}

#[tokio::test]
async fn a_second_record_for_a_machine_gives_a_duplicate() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(1), &s7(), None).await.unwrap();
    let error = port
        .insert_connection(mid(1), &s7(), None)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        StorageError::Duplicate { ref constraint } if constraint == PLC_CONNECTION_MACHINE_UNIQUE
    ));
}

#[tokio::test]
async fn a_record_for_a_missing_machine_gives_a_missing_reference() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let error = tx
        .plc_connections()
        .insert_connection(mid(99), &s7(), None)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        StorageError::MissingReference { ref constraint }
            if constraint == PLC_CONNECTION_MACHINE_PLATFORM
    ));
}

#[tokio::test]
async fn a_shape_of_another_platform_violates_the_check() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    let on_s7 = port
        .insert_connection(mid(1), &iec(CommMode::ModbusTcp, None), None)
        .await
        .unwrap_err();
    let on_iec = port
        .insert_connection(mid(2), &s7(), None)
        .await
        .unwrap_err();
    assert_eq!(on_s7.code(), ErrorCode::DB_003);
    assert_eq!(on_iec.code(), ErrorCode::DB_003);
}

#[tokio::test]
async fn the_credentials_of_the_mode_are_checked_like_the_table() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    // A login without a ciphertext.
    let login_only = port
        .insert_connection(mid(2), &iec(CommMode::Ads, Some("op")), None)
        .await
        .unwrap_err();
    // OpcUa without a login.
    let opcua = port
        .insert_connection(mid(2), &iec(CommMode::OpcUa, None), None)
        .await
        .unwrap_err();
    // ModbusTcp with a login.
    let modbus = port
        .insert_connection(
            mid(2),
            &iec(CommMode::ModbusTcp, Some("op")),
            Some(&sealed(1)),
        )
        .await
        .unwrap_err();
    // An S7 row with a ciphertext.
    let s7_password = port
        .insert_connection(mid(1), &s7(), Some(&sealed(1)))
        .await
        .unwrap_err();
    for error in [login_only, opcua, modbus, s7_password] {
        assert_eq!(error.code(), ErrorCode::DB_003);
    }
    assert!(port.connection_by_machine(mid(2)).await.unwrap().is_none());
}

#[tokio::test]
async fn an_update_that_leaves_a_login_without_a_ciphertext_violates_the_check() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(2), &iec(CommMode::Ads, None), None)
        .await
        .unwrap();
    let error = port
        .update_connection(
            mid(2),
            &iec(CommMode::Ads, Some("op")),
            &PasswordWrite::Keep,
        )
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::DB_003);
}

/// A `RestApi` connection with the given address and login.
fn rest(address: &str, login: Option<&str>) -> PlcConnection {
    PlcConnection::Endpoint {
        host: PlcHost::parse("plc.local").unwrap(),
        port: TcpPort::parse("8443").unwrap(),
        address: PlcAddress::parse(address).unwrap(),
        mode: CommMode::RestApi,
        login: login.map(|text| PlcLogin::parse(text).unwrap()),
    }
}

/// Cases of the `RestApi` address grammar of design decision D3.
///
/// The table is a copy of `REST_ADDRESS_CASES` in `recipe-domain` (task 2.4).
/// The domain, this store, and the check `plc_connection_rest_address` give the same answers.
const REST_ADDRESS_CASES: &[(&str, bool)] = &[
    ("https://10.0.0.9:8443/api", true),
    ("https://10.0.0.8/api", true),
    ("http://plc-8.local", true),
    ("http://10.0.0.8", true),
    ("https://plc-8.local:1", true),
    ("https://plc-8.local:65535/", true),
    ("https://10.0.0.8/api/v1.2/a_b~c-d", true),
    ("https://10.0.0.8/api%2Fv1", true),
    ("https://10.0.0.8/a%2fb%2F", true),
    ("10.0.0.8/api", false),
    ("HTTPS://10.0.0.8/api", false),
    ("HTTP://10.0.0.8/api", false),
    ("Https://10.0.0.8/api", false),
    ("ftp://10.0.0.8/api", false),
    ("opc.tcp://10.0.0.8:4840", false),
    ("https:/10.0.0.8", false),
    ("https://adapter:secret@10.0.0.8/api", false),
    ("https://adapter@10.0.0.8/api", false),
    ("https://10.0.0.8/api?token=abc", false),
    ("https://10.0.0.8?token=abc", false),
    ("https://10.0.0.8/api#main", false),
    ("https://10.0.0.8#main", false),
    ("https://10.0.0.8/api@x", false),
    ("https://10.0.0.8:0/api", false),
    ("https://10.0.0.8:65536/api", false),
    ("https://10.0.0.8:080/api", false),
    ("https://10.0.0.8:99999/api", false),
    ("https://10.0.0.8:/api", false),
    ("https://10.0.0.8:80a/api", false),
    ("https://[::1]/api", false),
    ("https://[::1]:8443/api", false),
    ("https://999.1.1.1/", false),
    ("https://10.0.0/", false),
    ("https://010.0.0.8/", false),
    ("https://plc..local/", false),
    ("https://plc.local./", false),
    ("https://-plc.local/", false),
    ("https:///api", false),
    ("https://", false),
    ("https://10.0.0.8/a b", false),
    ("https://10.0.0.8/a%2", false),
    ("https://10.0.0.8/a%zz", false),
    ("https://10.0.0.8/a%", false),
    ("https://10.0.0.8/a\\b", false),
    ("https://10.0.0.8/a;b", false),
    ("https://10.0.0.8/a:b", false),
    ("https://10.0.0.8/\u{105}", false),
    ("https://plc-\u{105}.local/", false),
];

#[tokio::test]
async fn an_s7_platform_keeps_an_opc_ua_record_with_the_same_fields() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    let image = port
        .insert_connection(mid(1), &iec(CommMode::OpcUa, Some("op")), Some(&sealed(7)))
        .await
        .unwrap()
        .into_value();
    // The copy comes from the machine (design D7). The rack and the slot stay empty.
    assert_eq!(image.get("plc_platform"), Some(&json!("S7_1500")));
    assert_eq!(image.get("db_number"), Some(&json!(1)));
    assert_eq!(image.get("rack"), Some(&Value::Null));
    assert_eq!(image.get("slot"), Some(&Value::Null));
    assert_eq!(image.get("port"), Some(&json!(4840)));
    assert_eq!(
        image.get("address"),
        Some(&json!("opc.tcp://plc.local:4840"))
    );
    assert_eq!(image.get("comm_mode"), Some(&json!("OpcUa")));
    assert_eq!(image.get("login"), Some(&json!("op")));
    let stored = port.connection_by_machine(mid(1)).await.unwrap().unwrap();
    assert_eq!(stored.password, PasswordState::Stored);
    assert!(matches!(
        stored.connection,
        PlcConnection::Endpoint { mode: CommMode::OpcUa, ref host, port, ref address, ref login }
            if host.as_str() == "plc.local"
                && port.value() == 4840
                && address.as_str() == "opc.tcp://plc.local:4840"
                && login.as_ref().map(PlcLogin::as_str) == Some("op")
    ));
}

#[tokio::test]
async fn an_s7_platform_refuses_an_endpoint_in_a_mode_other_than_opc_ua() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    for mode in [CommMode::S7Comm, CommMode::ModbusTcp, CommMode::RestApi] {
        let error = port
            .insert_connection(mid(1), &iec(mode, None), None)
            .await
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::DB_003, "{mode:?}");
    }
}

#[tokio::test]
async fn an_s7_opc_ua_record_needs_a_login_and_a_password() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    let without = port
        .insert_connection(mid(1), &iec(CommMode::OpcUa, None), None)
        .await
        .unwrap_err();
    assert_eq!(without.code(), ErrorCode::DB_003);
    assert!(port.connection_by_machine(mid(1)).await.unwrap().is_none());
}

#[tokio::test]
async fn an_s7_record_changes_between_the_modes_and_keeps_its_data_block_copy() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(mid(1), &s7(), None).await.unwrap();
    let to_opc_ua = port
        .update_connection(
            mid(1),
            &iec(CommMode::OpcUa, Some("op")),
            &PasswordWrite::Set(sealed(3)),
        )
        .await
        .unwrap()
        .into_value();
    assert_eq!(to_opc_ua.get("db_number"), Some(&json!(1)));
    assert_eq!(to_opc_ua.get("rack"), Some(&Value::Null));
    let to_s7_comm = port
        .update_connection(mid(1), &s7(), &PasswordWrite::Clear)
        .await
        .unwrap()
        .into_value();
    assert_eq!(to_s7_comm.get("comm_mode"), Some(&Value::Null));
    assert_eq!(to_s7_comm.get("port"), Some(&Value::Null));
    assert_eq!(to_s7_comm.get("rack"), Some(&json!(0)));
    assert_eq!(to_s7_comm.get("db_number"), Some(&json!(1)));
}

#[tokio::test]
async fn set_machine_data_block_changes_the_copy_of_an_s7_opc_ua_record() {
    let store = seeded();
    store.seed_connection(mid(1), &iec(CommMode::OpcUa, Some("op")), Some(sealed(7)));
    let mut tx = begin(&store, Isolation::ReadCommitted);
    tx.plant()
        .set_machine_data_block(mid(1), number("42"))
        .await
        .unwrap();
    let locked = tx
        .plc_connections()
        .lock_connection_for_update(mid(1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(locked.state.row_version, 2);
    assert_eq!(locked.before.as_value().get("db_number"), Some(&json!(42)));
}

#[tokio::test]
async fn an_iec_platform_refuses_an_endpoint_in_a_mode_that_it_does_not_permit() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    let on_twin_cat = port
        .insert_connection(
            mid(2),
            &iec(CommMode::CodesysV3, Some("op")),
            Some(&sealed(1)),
        )
        .await
        .unwrap_err();
    let on_codesys = port
        .insert_connection(mid(3), &iec(CommMode::Ads, None), None)
        .await
        .unwrap_err();
    assert_eq!(on_twin_cat.code(), ErrorCode::DB_003);
    assert_eq!(on_codesys.code(), ErrorCode::DB_003);
}

#[tokio::test]
async fn a_rest_api_record_with_a_login_and_no_password_is_refused() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let error = tx
        .plc_connections()
        .insert_connection(
            mid(3),
            &rest("https://plc.local:8443/api", Some("op")),
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::DB_003);
}

#[tokio::test]
async fn a_rest_api_record_with_a_password_and_no_login_is_refused() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let error = tx
        .plc_connections()
        .insert_connection(
            mid(3),
            &rest("https://plc.local:8443/api", None),
            Some(&sealed(1)),
        )
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::DB_003);
}

#[tokio::test]
async fn a_rest_api_record_keeps_both_credentials_or_none() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    port.insert_connection(
        mid(3),
        &rest("https://plc.local:8443/api", Some("op")),
        Some(&sealed(1)),
    )
    .await
    .unwrap();
    port.update_connection(
        mid(3),
        &rest("https://plc.local:8443/api", None),
        &PasswordWrite::Clear,
    )
    .await
    .unwrap();
    let stored = port.connection_by_machine(mid(3)).await.unwrap().unwrap();
    assert_eq!(stored.password, PasswordState::Absent);
}

#[tokio::test]
async fn the_rest_api_address_cases_give_the_answers_of_the_grammar() {
    for platform_machine in [mid(2), mid(3)] {
        for (text, is_accepted) in REST_ADDRESS_CASES {
            let store = seeded();
            let mut tx = begin(&store, Isolation::ReadCommitted);
            let result = tx
                .plc_connections()
                .insert_connection(platform_machine, &rest(text, None), None)
                .await;
            assert_eq!(result.is_ok(), *is_accepted, "{text}");
            if let Err(error) = result {
                assert_eq!(error.code(), ErrorCode::DB_003, "{text}");
            }
        }
    }
}

#[tokio::test]
async fn another_mode_keeps_an_address_that_the_rest_api_grammar_refuses() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    tx.plc_connections()
        .insert_connection(mid(3), &iec(CommMode::ModbusTcp, None), None)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_drop_without_finish_discards_the_record() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    tx.plc_connections()
        .insert_connection(mid(1), &s7(), None)
        .await
        .unwrap();
    drop(tx);
    let mut next = begin(&store, Isolation::ReadCommitted);
    assert!(
        next.plc_connections()
            .connection_by_machine(mid(1))
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn a_commit_keeps_the_record() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    tx.plc_connections()
        .insert_connection(mid(1), &s7(), None)
        .await
        .unwrap();
    let unit_of_work: &dyn UnitOfWork = &store;
    unit_of_work
        .commit(Box::new(tx), audit_entry())
        .await
        .unwrap();
    let mut next = begin(&store, Isolation::ReadCommitted);
    let stored = next
        .plc_connections()
        .connection_by_machine(mid(1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.row_version, 1);
}

#[tokio::test]
async fn every_read_of_one_record_gives_the_id_of_its_row_image() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let port = tx.plc_connections();
    let image = port.insert_connection(mid(1), &s7(), None).await.unwrap();
    let image_id = image.as_value().get("id").cloned();
    let read = port.connection_by_machine(mid(1)).await.unwrap().unwrap();
    let locked = port
        .lock_connection_for_update(mid(1))
        .await
        .unwrap()
        .unwrap();
    let shared = port.lock_connection_shared(mid(1)).await.unwrap().unwrap();
    let expected = image_id.and_then(|value| value.as_str().map(str::to_owned));
    assert!(expected.is_some());
    assert_eq!(Some(read.id.to_string()), expected);
    assert_eq!(Some(locked.state.id.to_string()), expected);
    assert_eq!(Some(shared.stored.id.to_string()), expected);
}

fn number(text: &str) -> DataBlockNumber {
    DataBlockNumber::parse(text).unwrap()
}

#[tokio::test]
async fn set_machine_data_block_changes_the_machine_and_the_copy_of_the_record() {
    let store = seeded();
    store.seed_connection(mid(1), &s7(), None);
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let after = tx
        .plant()
        .set_machine_data_block(mid(1), number("42"))
        .await
        .unwrap();
    assert_eq!(after.as_value().get("db_number"), Some(&json!(42)));
    let machine = tx.plant().machine_by_id(mid(1)).await.unwrap().unwrap();
    assert_eq!(machine.db_number(), Some(number("42")));
    let stored = tx
        .plc_connections()
        .connection_by_machine(mid(1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.row_version, 2);
    let locked = tx
        .plc_connections()
        .lock_connection_for_update(mid(1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(locked.before.as_value().get("db_number"), Some(&json!(42)));
}

#[tokio::test]
async fn set_machine_data_block_without_a_record_changes_only_the_machine() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let after = tx
        .plant()
        .set_machine_data_block(mid(1), number("42"))
        .await
        .unwrap();
    assert_eq!(after.as_value().get("db_number"), Some(&json!(42)));
    let machine = tx.plant().machine_by_id(mid(1)).await.unwrap().unwrap();
    assert_eq!(machine.db_number(), Some(number("42")));
    assert!(
        tx.plc_connections()
            .connection_by_machine(mid(1))
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn set_machine_data_block_of_a_missing_machine_is_a_defect_of_the_caller() {
    let store = seeded();
    let mut tx = begin(&store, Isolation::ReadCommitted);
    let error = tx
        .plant()
        .set_machine_data_block(mid(99), number("42"))
        .await
        .unwrap_err();
    assert!(matches!(error, StorageError::Other { .. }));
}

#[tokio::test]
async fn a_drop_without_finish_discards_the_data_block_change() {
    let store = seeded();
    store.seed_connection(mid(1), &s7(), None);
    let mut tx = begin(&store, Isolation::ReadCommitted);
    tx.plant()
        .set_machine_data_block(mid(1), number("42"))
        .await
        .unwrap();
    drop(tx);
    let mut next = begin(&store, Isolation::ReadCommitted);
    let machine = next.plant().machine_by_id(mid(1)).await.unwrap().unwrap();
    assert_eq!(machine.db_number(), Some(number("1")));
    let stored = next
        .plc_connections()
        .connection_by_machine(mid(1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.row_version, 1);
}

#[test]
fn a_stored_row_with_a_mode_that_the_platform_refuses_is_corrupt() {
    let now = recipe_domain::timestamp::Timestamp::from(OffsetDateTime::UNIX_EPOCH);
    let row = super::ConnectionRow {
        id: Uuid::from_u128(1),
        platform: PlcPlatform::TwinCat3,
        shape: super::ShapeRow::Endpoint {
            host: PlcHost::parse("plc.local").unwrap(),
            port: TcpPort::parse("4840").unwrap(),
            address: PlcAddress::parse("opc.tcp://plc.local:4840").unwrap(),
            mode: CommMode::CodesysV3,
            login: Some(PlcLogin::parse("operator").unwrap()),
            db_number: None,
        },
        sealed: Some(sealed(1)),
        row_version: 1,
        created_at: now,
        updated_at: now,
    };

    let error = row
        .stored(recipe_domain::plant::MachineCode::parse("M2").unwrap())
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::DB_008);
}
