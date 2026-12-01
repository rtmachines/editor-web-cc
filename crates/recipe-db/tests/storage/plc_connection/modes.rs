//! Scenarios of the spec "Database rule of the communication modes" (ADR-0230 (h), design D9,
//! task 4.2).
//!
//! Each scenario inserts one row as `recipe_app`. A refused row violates one named check.

use super::*;

/// The data block number of the S7 machines of these scenarios.
const DB_NUMBER: i32 = 100;
/// The sealed password of a row with credentials. The table only checks that it exists.
const SEALED_PASSWORD: &[u8] = &[1_u8];

/// The mode columns of one row. The default is an `OpcUa` row of an S7 machine without a rack.
#[derive(Clone, Copy)]
struct Row {
    rack: Option<i16>,
    slot: Option<i16>,
    port: i32,
    address: &'static str,
    mode: &'static str,
    has_credentials: bool,
}

impl Row {
    const OPC_UA: Self = Self {
        rack: None,
        slot: None,
        port: 4840,
        address: "opc.tcp://10.0.0.9:4840",
        mode: "OpcUa",
        has_credentials: true,
    };

    const REST: Self = Self {
        rack: None,
        slot: None,
        port: 8443,
        address: "https://10.0.0.8/api",
        mode: "RestApi",
        has_credentials: false,
    };
}

/// Create a machine of `platform` as the owner. Return the database, the machine, and a session
/// of `recipe_app`.
async fn app_with_machine(platform: &str) -> (TestDatabase, Uuid, PgConnection) {
    let database = TestDatabase::create().await;
    let mut owner = database.connect(Role::Migrator).await;
    let machine = fixtures::machine(&mut owner, platform).await;
    let app = database.connect(Role::App).await;
    (database, machine, app)
}

/// Insert a row as `recipe_app`. An S7 row keeps `db_number`, and an IEC row has none.
async fn insert_row(
    app: &mut PgConnection,
    machine: Uuid,
    platform: &str,
    row: Row,
    address: &str,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    let is_s7 = platform.starts_with("S7");
    sqlx::query(
        "INSERT INTO plc_connection \
             (machine_id, plc_platform, host, rack, slot, db_number, port, address, comm_mode, \
              login, password_sealed) \
         VALUES ($1, $2, '10.0.0.8', $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(machine)
    .bind(platform)
    .bind(row.rack)
    .bind(row.slot)
    .bind(is_s7.then_some(DB_NUMBER))
    .bind(row.port)
    .bind(address)
    .bind(row.mode)
    .bind(row.has_credentials.then_some("operator"))
    .bind(row.has_credentials.then_some(SEALED_PASSWORD))
    .execute(app)
    .await
}

/// Return the stored mode of the row of a machine.
async fn stored_mode(app: &mut PgConnection, machine: Uuid) -> Option<String> {
    sqlx::query_scalar("SELECT comm_mode FROM plc_connection WHERE machine_id = $1")
        .bind(machine)
        .fetch_one(app)
        .await
        .unwrap()
}

#[tokio::test]
async fn plc_connection_scenario_opc_ua_row_of_an_s7_1500_machine_inserts() {
    let (_database, machine, mut app) = app_with_machine(S7_1500).await;

    let result = insert_row(&mut app, machine, S7_1500, Row::OPC_UA, Row::OPC_UA.address).await;

    result.unwrap();
    assert_eq!(
        stored_mode(&mut app, machine).await.as_deref(),
        Some("OpcUa")
    );
}

#[tokio::test]
async fn plc_connection_scenario_opc_ua_row_of_an_s7_300_machine_inserts() {
    let (_database, machine, mut app) = app_with_machine(S7_300).await;

    let result = insert_row(&mut app, machine, S7_300, Row::OPC_UA, Row::OPC_UA.address).await;

    result.unwrap();
    assert_eq!(
        stored_mode(&mut app, machine).await.as_deref(),
        Some("OpcUa")
    );
}

#[tokio::test]
async fn plc_connection_scenario_rest_row_of_an_s7_machine_violates_the_mode_check() {
    let (_database, machine, mut app) = app_with_machine(S7_1500).await;

    let result = insert_row(&mut app, machine, S7_1500, Row::REST, Row::REST.address).await;

    assert_constraint(result, CHECK_VIOLATION, "plc_connection_mode_value");
}

#[tokio::test]
async fn plc_connection_scenario_opc_ua_row_with_a_rack_violates_the_shape_check() {
    let (_database, machine, mut app) = app_with_machine(S7_1500).await;
    let row = Row {
        rack: Some(0),
        ..Row::OPC_UA
    };

    let result = insert_row(&mut app, machine, S7_1500, row, row.address).await;

    assert_constraint(result, CHECK_VIOLATION, "plc_connection_shape");
}

#[tokio::test]
async fn plc_connection_scenario_rest_row_with_an_opc_ua_address_violates_the_address_check() {
    let (_database, machine, mut app) = app_with_machine(TWIN_CAT).await;

    let result = insert_row(
        &mut app,
        machine,
        TWIN_CAT,
        Row::REST,
        "opc.tcp://10.0.0.8:4840",
    )
    .await;

    assert_constraint(result, CHECK_VIOLATION, "plc_connection_rest_address");
}

#[tokio::test]
async fn plc_connection_scenario_rest_row_with_userinfo_in_the_address_violates_the_address_check()
{
    let (_database, machine, mut app) = app_with_machine(TWIN_CAT).await;

    let result = insert_row(
        &mut app,
        machine,
        TWIN_CAT,
        Row::REST,
        "https://adapter:secret@10.0.0.8/api",
    )
    .await;

    assert_constraint(result, CHECK_VIOLATION, "plc_connection_rest_address");
}

#[tokio::test]
async fn plc_connection_scenario_rest_row_with_a_query_in_the_address_violates_the_address_check() {
    let (_database, machine, mut app) = app_with_machine(TWIN_CAT).await;

    let result = insert_row(
        &mut app,
        machine,
        TWIN_CAT,
        Row::REST,
        "https://10.0.0.8/api?token=abc",
    )
    .await;

    assert_constraint(result, CHECK_VIOLATION, "plc_connection_rest_address");
}

#[tokio::test]
async fn plc_connection_rest_row_of_an_iec_machine_with_a_valid_address_inserts() {
    for platform in [CODESYS, TWIN_CAT] {
        let (_database, machine, mut app) = app_with_machine(platform).await;

        let result = insert_row(&mut app, machine, platform, Row::REST, Row::REST.address).await;

        result.unwrap();
        assert_eq!(
            stored_mode(&mut app, machine).await.as_deref(),
            Some("RestApi")
        );
    }
}

#[tokio::test]
async fn plc_connection_row_of_each_old_shape_stays_valid_after_0021() {
    let mut conn = connection().await;
    let s7 = fixtures::machine(&mut conn, S7_1500).await;
    let iec = fixtures::machine(&mut conn, TWIN_CAT).await;

    insert_s7(&mut conn, s7, S7_1500, None).await.unwrap();
    insert_iec(&mut conn, iec, TWIN_CAT, None).await.unwrap();
}
