//! Route tests of a reused machine code on `POST /machines/{code}/connection` (task 2.4 of
//! `fix-review-2026-12-02`, ADR-0235 (a) to (e), design D1). An old form names the archived machine
//! `M3`. A new live machine has the same code. Each answer is `409 E-PLT-057`. It holds no form and
//! no field of the new machine, and the save writes nothing.

use axum::http::StatusCode;
use recipe_domain::plant::{
    CommMode, DataBlockNumber, Machine, MachineCode, MachineId, PlcAddress, PlcConnection, PlcHost,
    PlcPlatform, StringEncoding, TcpPort, UnitId,
};
use recipe_domain::text::Text;
use recipe_domain::timestamp::Timestamp;
use time::OffsetDateTime;
use uuid::Uuid;

use super::connection_tests::{ads_record, id_text_of, seed};
use crate::pages::test_helpers::{assert_error, assert_htmx_error, assert_refusal_headers};
use crate::test_support::plant::World;
use crate::test_support::plant::world;

/// The path of the connection route of the code `M3`.
const PATH: &str = "/machines/M3/connection";
/// The host of the new machine. No answer may show it.
const NEW_HOST: &str = "10.9.9.9";
/// The first field of the identifier of the new machine.
const NEW_MACHINE_TAG: u32 = 0x7357_0040;
/// The first field of the identifier of the unit of the new machine.
const NEW_UNIT_TAG: u32 = 0x7357_0041;
/// The instant of the archive of the old machine, in Unix seconds.
const ARCHIVED_AT_SECONDS: i64 = 1_700_000_000;

/// Return the old form of the archived machine `M3` with the port text `port`.
fn old_form(port: &str) -> String {
    format!(
        "row_version=1&host=10.0.0.6&port={port}&address=192.168.1.10.1.1&comm_mode=Ads&login=&password=&machine_id={}",
        id_text_of("M3")
    )
}

/// Make the archived machine `M3` and a new live machine `M3` with another id and host.
fn seed_reused_code(world: &World) {
    let old = seed(world, 3, PlcPlatform::TwinCat3);
    world
        .fixture
        .store
        .seed_connection(old, &ads_record(), None);
    let mut archived = world.fixture.store.state().machine(old).unwrap();
    let at = Timestamp::from(OffsetDateTime::from_unix_timestamp(ARCHIVED_AT_SECONDS).unwrap());
    archived.archive(at, None).unwrap();
    world.fixture.store.seed_machine(&archived);
    let new_id = MachineId::from(Uuid::from_fields(
        NEW_MACHINE_TAG,
        0,
        0,
        &[0, 0, 0, 0, 0, 0, 0, 3],
    ));
    let unit = UnitId::from(Uuid::from_fields(
        NEW_UNIT_TAG,
        0,
        0,
        &[0, 0, 0, 0, 0, 0, 0, 3],
    ));
    let fresh = Machine::create(
        new_id,
        MachineCode::parse("M3").unwrap(),
        Text::parse("Spare line").unwrap(),
        PlcPlatform::TwinCat3,
        None::<DataBlockNumber>,
        StringEncoding::Latin1,
        (unit, Text::parse("Infeed").unwrap()),
    )
    .unwrap();
    world.fixture.store.seed_machine(&fresh);
    let record = PlcConnection::Endpoint {
        host: PlcHost::parse(NEW_HOST).unwrap(),
        port: TcpPort::parse("48898").unwrap(),
        address: PlcAddress::parse("10.9.9.9.1.1").unwrap(),
        mode: CommMode::Ads,
        login: None,
    };
    world.fixture.store.seed_connection(new_id, &record, None);
}

#[tokio::test]
async fn an_old_form_after_a_reuse_of_the_code_gives_409_e_plt_057_and_no_form() {
    for (port, case) in [("48898", "valid form"), ("0", "port 0")] {
        for htmx in [true, false] {
            let world = world();
            seed_reused_code(&world);
            let before = world.fixture.snapshot();
            let reply = world
                .post(&world.engineer, PATH, &old_form(port), htmx)
                .await;
            let what = format!("{case}, htmx {htmx}");
            assert_error(&reply, StatusCode::CONFLICT, "E-PLT-057", &what);
            assert_refusal_headers(&reply, htmx, &what);
            if htmx {
                assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-057");
            }
            assert!(
                !reply.body.contains("connection-form"),
                "{what}: {}",
                reply.body
            );
            assert!(!reply.body.contains(NEW_HOST), "{what}: {}", reply.body);
            assert!(
                !reply.body.contains(&id_text_of("M3")),
                "{what}: {}",
                reply.body
            );
            assert_eq!(world.fixture.snapshot(), before, "{what}: no write");
        }
    }
}
