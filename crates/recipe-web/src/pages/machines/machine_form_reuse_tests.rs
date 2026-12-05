//! Route tests of a reused machine code on the three machine forms with a field (task 12.1 of
//! `machine-form-reuse-guard`, ADR-0239 (a), (d), (m), design D4). An old form names the archived
//! machine `M3`. A new live machine has the same code. Each answer is `409 E-PLT-059`. It holds
//! no form, no out-of-band form, and no value of the new machine, also when the form has a fault
//! of a field. The save writes nothing.

use axum::http::StatusCode;
use recipe_domain::plant::{
    DataBlockNumber, Machine, MachineCode, MachineId, PlcPlatform, StringEncoding, UnitId,
};
use recipe_domain::text::Text;
use recipe_domain::timestamp::Timestamp;
use time::OffsetDateTime;
use uuid::Uuid;

use super::connection_tests::{id_text_of, seed};
use crate::pages::test_helpers::{assert_error, assert_htmx_error, assert_refusal_headers};
use crate::test_support::plant::{World, world};

/// The name of the new machine. No answer may show it.
const NEW_NAME: &str = "Replacement press";
/// The first field of the identifier of the new machine.
const NEW_MACHINE_TAG: u32 = 0x7357_0050;
/// The first field of the identifier of the unit of the new machine.
const NEW_UNIT_TAG: u32 = 0x7357_0051;
/// The instant of the archive of the old machine, in Unix seconds.
const ARCHIVED_AT_SECONDS: i64 = 1_700_000_000;
/// The `id` of each form that an answer may swap out of band.
const FORM_IDS: [&str; 3] = [
    "id=\"machine-rename-form\"",
    "id=\"machine-data-block-form\"",
    "id=\"machine-string-encoding-form\"",
];

/// One route and its two old forms: a valid one and one with a fault of a field.
struct Case {
    /// The path of the route.
    path: &'static str,
    /// The fields of the valid form, without the machine id.
    valid: &'static str,
    /// The fields of the form with a fault that the web layer finds.
    faulty: &'static str,
    /// The platform of the old and the new machine. It accepts the valid form.
    platform: PlcPlatform,
}

/// The three routes. Each fault is one that the web layer finds before the use case runs.
const CASES: [Case; 3] = [
    Case {
        path: "/machines/M3/rename",
        valid: "name=Renamed+line",
        faulty: "name=",
        platform: PlcPlatform::S7_300,
    },
    Case {
        path: "/machines/M3/data-block",
        valid: "db_number=42",
        faulty: "db_number=abc",
        platform: PlcPlatform::S7_300,
    },
    Case {
        path: "/machines/M3/string-encoding",
        valid: "string_encoding=Utf8",
        faulty: "string_encoding=Ascii",
        platform: PlcPlatform::TwinCat3,
    },
];

/// Return the identifier of the new machine.
fn new_machine_id() -> MachineId {
    MachineId::from(Uuid::from_fields(
        NEW_MACHINE_TAG,
        0,
        0,
        &[0, 0, 0, 0, 0, 0, 0, 3],
    ))
}

/// Make the archived machine `M3` and a new live machine `M3` with another id and name.
fn seed_reused_code(world: &World, platform: PlcPlatform) {
    let old = seed(world, 3, platform);
    let mut archived = world.fixture.store.state().machine(old).unwrap();
    let at = Timestamp::from(OffsetDateTime::from_unix_timestamp(ARCHIVED_AT_SECONDS).unwrap());
    archived.archive(at, None).unwrap();
    world.fixture.store.seed_machine(&archived);
    let unit = UnitId::from(Uuid::from_fields(
        NEW_UNIT_TAG,
        0,
        0,
        &[0, 0, 0, 0, 0, 0, 0, 3],
    ));
    let fresh = Machine::create(
        new_machine_id(),
        MachineCode::parse("M3").unwrap(),
        Text::parse(NEW_NAME).unwrap(),
        platform,
        platform
            .max_data_block()
            .map(|_| DataBlockNumber::parse("2").unwrap()),
        StringEncoding::Latin1,
        (unit, Text::parse("Infeed").unwrap()),
    )
    .unwrap();
    world.fixture.store.seed_machine(&fresh);
}

/// Send the old form `fields` to `path` and assert the refusal of ADR-0239 (d).
async fn assert_refused_as_other_machine(case: &Case, fields: &str, what: &str) {
    for htmx in [true, false] {
        let world = world();
        seed_reused_code(&world, case.platform);
        let before = world.fixture.snapshot();
        let body = format!("{fields}&machine_id={}", id_text_of("M3"));
        let reply = world.post(&world.engineer, case.path, &body, htmx).await;
        let what = format!("{what}, htmx {htmx}");
        assert_error(&reply, StatusCode::CONFLICT, "E-PLT-059", &what);
        assert_refusal_headers(&reply, htmx, &what);
        if htmx {
            assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-059");
        }
        for form in FORM_IDS {
            assert!(!reply.body.contains(form), "{what}: {}", reply.body);
        }
        assert!(
            !reply.body.contains("hx-swap-oob=\"true\""),
            "{what}: {}",
            reply.body
        );
        assert!(!reply.body.contains(NEW_NAME), "{what}: {}", reply.body);
        let new_id = new_machine_id().to_string();
        assert!(!reply.body.contains(&new_id), "{what}: {}", reply.body);
        assert_eq!(world.fixture.snapshot(), before, "{what}: no write");
    }
}

#[tokio::test]
async fn an_old_rename_form_after_a_reuse_of_the_code_gives_409_e_plt_059_and_no_form() {
    let case = &CASES[0];
    assert_refused_as_other_machine(case, case.valid, "rename, valid form").await;
    assert_refused_as_other_machine(case, case.faulty, "rename, empty name").await;
}

#[tokio::test]
async fn an_old_data_block_form_after_a_reuse_of_the_code_gives_409_e_plt_059_and_no_form() {
    let case = &CASES[1];
    assert_refused_as_other_machine(case, case.valid, "data block, valid form").await;
    assert_refused_as_other_machine(case, case.faulty, "data block, number abc").await;
}

#[tokio::test]
async fn an_old_string_encoding_form_after_a_reuse_of_the_code_gives_409_e_plt_059_and_no_form() {
    let case = &CASES[2];
    assert_refused_as_other_machine(case, case.valid, "encoding, valid form").await;
    assert_refused_as_other_machine(case, case.faulty, "encoding, Ascii").await;
}
