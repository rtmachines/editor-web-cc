//! Tests of the connection document v2 and of the refusal on the route v1 (task 8.2 of
//! `plc-comm-driver`, ADR-0232, design D8, owner decisions 9 and 14, `api.md` section 6.5.1).
//!
//! The data is the machine `M8` (`TwinCat3`, recipe `R-300`) and the machine `M9` (`S7_1500`,
//! recipe `R-310`) of `connection_tests::seeded`. A test replaces the record of one machine. The
//! tests of the guard, the Basic check, and the read-only mode loop over both routes in
//! `connection_tests.rs` and `read_only_tests.rs`.

use axum::http::StatusCode;
use recipe_app::ports::CredentialCipher;
use recipe_domain::audit::AuditAction;
use recipe_domain::plant::{
    CommMode, MachineId, PlcAddress, PlcConnection, PlcHost, PlcLogin, PlcPassword, TcpPort,
};

use super::connection_tests::{
    M8_ROUTE, M8_V2_ROUTE, M9_ROUTE, PLC_PASSWORD, connection_entries, id_of, s7_record, seeded,
};
use super::tests::client_get;
use crate::test_support::Fixture;

/// The v2 route of the connection of `M9` for the recipe `R-310`.
const M9_V2_ROUTE: &str = "/export/v2/machines/M9/connection?recipe=R-310";

/// The identifier of the seeded machine `M<number>`.
fn machine_id(number: u32) -> MachineId {
    MachineId::from(id_of(0x7357_0e10, number))
}

/// Parse a response body as JSON.
fn json(body: &str) -> serde_json::Value {
    serde_json::from_str(body).unwrap()
}

/// Return an `OpcUa` record with a login.
fn opc_ua_record() -> PlcConnection {
    PlcConnection::Endpoint {
        host: PlcHost::parse("192.168.1.20").unwrap(),
        port: TcpPort::parse("4840").unwrap(),
        address: PlcAddress::parse("opc.tcp://192.168.1.20:4840").unwrap(),
        mode: CommMode::OpcUa,
        login: Some(PlcLogin::parse("adapter").unwrap()),
    }
}

/// Return a `RestApi` record with a login.
fn rest_api_record() -> PlcConnection {
    PlcConnection::Endpoint {
        host: PlcHost::parse("10.0.0.8").unwrap(),
        port: TcpPort::parse("443").unwrap(),
        address: PlcAddress::parse("https://10.0.0.8/api").unwrap(),
        mode: CommMode::RestApi,
        login: Some(PlcLogin::parse("adapter").unwrap()),
    }
}

/// Replace the record of `M<number>` by `record` with a sealed password.
fn store_record(fixture: &Fixture, number: u32, record: &PlcConnection) {
    let machine = machine_id(number);
    let sealed = fixture
        .cipher
        .seal(machine, &PlcPassword::parse(PLC_PASSWORD).unwrap())
        .unwrap();
    fixture.store.seed_connection(machine, record, Some(sealed));
}

/// Return the `after` value `schema_version` of each `PlcConnectionExported` entry.
fn exported_schema_versions(fixture: &Fixture) -> Vec<String> {
    fixture
        .store
        .audit_entries()
        .iter()
        .filter(|entry| entry.action() == AuditAction::PlcConnectionExported)
        .map(|entry| {
            entry
                .after()
                .and_then(|after| after.get("schema_version"))
                .and_then(|value| value.as_str())
                .unwrap()
                .to_owned()
        })
        .collect()
}

#[tokio::test]
async fn v2_route_gives_an_s7_comm_record_with_comm_mode_rack_slot_and_db_number() {
    let fixture = seeded();

    let reply = client_get(&fixture, M9_V2_ROUTE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.header("content-type"), "application/json");
    assert_eq!(reply.header("cache-control"), "no-store");
    assert_eq!(
        reply.body,
        r#"{
  "schema_version": "2",
  "machine": {
    "code": "M9",
    "plc_platform": "S7_1500"
  },
  "recipe": {
    "reference_number": "R-310"
  },
  "row_version": 1,
  "connection": {
    "host": "plc-1.plant.local",
    "comm_mode": "S7Comm",
    "rack": 0,
    "slot": 2,
    "db_number": 100
  }
}"#
    );
    for absent in ["port", "address", "login", "password"] {
        assert!(
            !reply.body.contains(&format!("\"{absent}\"")),
            "{absent}: {}",
            reply.body
        );
    }
    assert_eq!(exported_schema_versions(&fixture), ["2"]);
}

#[tokio::test]
async fn v2_route_gives_an_opc_ua_record_of_an_s7_machine_without_rack_and_slot() {
    let fixture = seeded();
    store_record(&fixture, 9, &opc_ua_record());

    let reply = client_get(&fixture, M9_V2_ROUTE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        reply.body,
        r#"{
  "schema_version": "2",
  "machine": {
    "code": "M9",
    "plc_platform": "S7_1500"
  },
  "recipe": {
    "reference_number": "R-310"
  },
  "row_version": 1,
  "connection": {
    "host": "192.168.1.20",
    "comm_mode": "OpcUa",
    "db_number": 100,
    "port": 4840,
    "address": "opc.tcp://192.168.1.20:4840",
    "login": "adapter",
    "password": "S3cret-PLC"
  }
}"#
    );
    for absent in ["rack", "slot"] {
        assert!(
            !reply.body.contains(&format!("\"{absent}\"")),
            "{absent}: {}",
            reply.body
        );
    }
}

#[tokio::test]
async fn v2_route_gives_a_rest_record_and_writes_an_entry_without_the_password() {
    let fixture = seeded();
    store_record(&fixture, 8, &rest_api_record());

    let reply = client_get(&fixture, M8_V2_ROUTE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        reply.body,
        r#"{
  "schema_version": "2",
  "machine": {
    "code": "M8",
    "plc_platform": "TwinCat3"
  },
  "recipe": {
    "reference_number": "R-300"
  },
  "row_version": 1,
  "connection": {
    "host": "10.0.0.8",
    "comm_mode": "RestApi",
    "port": 443,
    "address": "https://10.0.0.8/api",
    "login": "adapter",
    "password": "S3cret-PLC"
  }
}"#
    );
    assert!(!reply.body.contains("\"db_number\""), "{}", reply.body);
    assert_eq!(exported_schema_versions(&fixture), ["2"]);
    let entries = format!("{:?}", fixture.store.audit_entries());
    assert!(!entries.contains(PLC_PASSWORD), "{entries}");
}

#[tokio::test]
async fn v2_route_gives_an_iec_ads_record_with_the_same_values_as_the_v1_document() {
    let fixture = seeded();

    let v1 = client_get(&fixture, M8_ROUTE).await;
    let v2 = client_get(&fixture, M8_V2_ROUTE).await;

    assert_eq!(v1.status, StatusCode::OK, "{}", v1.body);
    assert_eq!(v2.status, StatusCode::OK, "{}", v2.body);
    let (v1, v2) = (json(&v1.body), json(&v2.body));
    assert_eq!(v1["schema_version"], "1");
    assert_eq!(v2["schema_version"], "2");
    for key in ["machine", "recipe", "row_version", "connection"] {
        assert_eq!(v1[key], v2[key], "{key}");
    }
    assert_eq!(v2["connection"]["comm_mode"], "Ads");
    assert_eq!(exported_schema_versions(&fixture), ["1", "2"]);
}

#[tokio::test]
async fn v1_route_gives_an_s7_comm_record_without_comm_mode() {
    let fixture = seeded();
    fixture
        .store
        .seed_connection(machine_id(9), &s7_record(), None);

    let reply = client_get(&fixture, M9_ROUTE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.contains("\"schema_version\": \"1\""),
        "{}",
        reply.body
    );
    assert!(!reply.body.contains("\"comm_mode\""), "{}", reply.body);
    assert!(reply.body.contains("\"db_number\": 100"), "{}", reply.body);
}

#[tokio::test]
async fn v1_route_refuses_a_record_in_a_new_mode_with_409_and_no_entry() {
    for (number, route, record) in [
        (9, M9_ROUTE, opc_ua_record()),
        (8, M8_ROUTE, rest_api_record()),
    ] {
        let fixture = seeded();
        store_record(&fixture, number, &record);
        let before = connection_entries(&fixture).len();

        let reply = client_get(&fixture, route).await;

        assert_eq!(
            reply.status,
            StatusCode::CONFLICT,
            "{route}: {}",
            reply.body
        );
        assert!(reply.body.contains("E-PLT-056"), "{route}: {}", reply.body);
        assert_eq!(reply.header("content-type"), "application/json");
        for text in [
            PLC_PASSWORD,
            "adapter",
            "10.0.0.8",
            "192.168.1.20",
            "\"host\"",
            "\"port\"",
            "\"address\"",
            "\"db_number\"",
        ] {
            assert!(
                !reply.body.contains(text),
                "{route}: {text}: {}",
                reply.body
            );
        }
        assert_eq!(connection_entries(&fixture).len(), before, "{route}");
    }
}

#[tokio::test]
async fn v1_route_keeps_an_opc_ua_record_of_an_iec_machine() {
    let fixture = seeded();
    store_record(&fixture, 8, &opc_ua_record());

    let reply = client_get(&fixture, M8_ROUTE).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.contains("\"comm_mode\": \"OpcUa\""),
        "{}",
        reply.body
    );
    assert_eq!(exported_schema_versions(&fixture), ["1"]);
}
