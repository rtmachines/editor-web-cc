//! Route tests of a reused machine code on the UDT forms (task 12.3 of `machine-form-reuse-guard`,
//! ADR-0239 (a), (d), design D4). An old form names the archived machine `M7`. A new live machine
//! has the same code. Each answer is `409 E-PLT-059`. It holds no UDT form and no value of the new
//! machine, also when the form has a fault of a field. The save writes nothing.

use axum::http::StatusCode;
use recipe_app::memory::ReplaceTrigger;
use recipe_domain::plant::{
    DataBlockNumber, Machine, MachineCode, MachineId, PlcPlatform, StringEncoding, UnitId,
};
use recipe_domain::text::Text;
use recipe_domain::timestamp::Timestamp;
use time::OffsetDateTime;
use uuid::Uuid;

use super::test_kit::{M7_ID_TEXT, form_body};
use crate::pages::test_helpers::{assert_error, assert_htmx_error, assert_refusal_headers};
use crate::test_support::plant::{M7_ID, World, world};

/// The instant of the archive of the old machine, in Unix seconds.
const ARCHIVED_AT_SECONDS: i64 = 1_700_000_000;
/// The name of the replacement machine. No answer may show it.
const NEW_NAME: &str = "Replacement line";
/// The identifier of the replacement machine.
const REPLACEMENT_ID: u128 = 0x7357_0f10_0000_0000_0000_0000_0000_0007;
/// The identifier of the main unit of the replacement machine.
const REPLACEMENT_UNIT_ID: u128 = 0x7357_0f11_0000_0000_0000_0000_0000_0007;
/// The route of a new struct.
const NEW: &str = "/machines/M7/types";
/// The route of a new revision of the struct `ST_Zone`. Only the old machine has this struct.
const REVISION: &str = "/machines/M7/types/ST_Zone/revisions";
/// The rows of a good body of a new struct.
const GOOD_ROWS: [(&str, &str); 1] = [("speed", "INT")];
/// The rows with a type that no platform holds (a fault of the domain of the member).
const BAD_TYPE_ROWS: [(&str, &str); 1] = [("speed", "NOT A TYPE")];

/// Build the live machine `M7` with another id than the seeded `M7`.
fn replacement_of_m7() -> Machine {
    let platform = PlcPlatform::S7_300;
    Machine::create(
        MachineId::from(Uuid::from_u128(REPLACEMENT_ID)),
        MachineCode::parse("M7").unwrap(),
        Text::parse(NEW_NAME).unwrap(),
        platform,
        platform
            .max_data_block()
            .map(|_| DataBlockNumber::parse("1").unwrap()),
        StringEncoding::Latin1,
        (
            UnitId::from(Uuid::from_u128(REPLACEMENT_UNIT_ID)),
            Text::parse("Infeed").unwrap(),
        ),
    )
    .unwrap()
}

/// Archive the machine `M7` and make a live machine `M7` with another id.
fn replace_m7(world: &World) -> MachineId {
    let mut old = world
        .fixture
        .store
        .state()
        .machine(MachineId::from(M7_ID))
        .unwrap();
    let at = Timestamp::from(OffsetDateTime::from_unix_timestamp(ARCHIVED_AT_SECONDS).unwrap());
    old.archive(at, None).unwrap();
    world.fixture.store.seed_machine(&old);
    let fresh = replacement_of_m7();
    let id = fresh.id();
    world.fixture.store.seed_machine(&fresh);
    id
}

/// Assert that `reply` is the refusal of ADR-0239 (d) and shows nothing of the machine `new_id`.
fn assert_refused(
    reply: &crate::test_support::Reply,
    htmx: bool,
    (new_id, what): (MachineId, &str),
) {
    assert_error(reply, StatusCode::CONFLICT, "E-PLT-059", what);
    assert_refusal_headers(reply, htmx, what);
    if htmx {
        assert_htmx_error(reply, StatusCode::CONFLICT, "E-PLT-059");
    }
    assert!(
        !reply.body.contains("id=\"udt-form\""),
        "{what}: {}",
        reply.body
    );
    assert!(
        !reply.body.contains("hx-swap-oob=\"true\""),
        "{what}: {}",
        reply.body
    );
    assert!(!reply.body.contains(NEW_NAME), "{what}: {}", reply.body);
    assert!(
        !reply.body.contains(&new_id.to_string()),
        "{what}: {}",
        reply.body
    );
}

/// Send the old form `body` to `path` after a reuse of the code, with and without HTMX.
async fn assert_old_form_refused((path, body): (&str, &str), what: &str) {
    for htmx in [true, false] {
        let world = world();
        let new_id = replace_m7(&world);
        let before = world.fixture.snapshot();
        let reply = world.post(&world.engineer, path, body, htmx).await;
        assert_refused(&reply, htmx, (new_id, &format!("{what}, htmx {htmx}")));
        assert_eq!(world.fixture.snapshot(), before, "{what}: no write");
    }
}

/// Send the old form `body` to `path` while the hook replaces `M7` after the first read of it.
async fn assert_refused_after_the_first_read((path, body): (&str, &str), what: &str) {
    for htmx in [true, false] {
        let world = world();
        let replacement = replacement_of_m7();
        let new_id = replacement.id();
        // The first form query of the route makes the first read of the machine by code. The
        // add-row query and the refused form then read the machine again and find the replacement.
        world
            .fixture
            .store
            .replace_machine_at(ReplaceTrigger::MachineRead(1), replacement);
        let reply = world.post(&world.engineer, path, body, htmx).await;
        assert_refused(&reply, htmx, (new_id, &format!("{what}, htmx {htmx}")));
    }
}

/// The old form of a new struct, with a good name.
fn new_body(rows: &[(&str, &str)], extra: &[(&str, &str)]) -> String {
    form_body(Some("ST_Press"), rows, extra)
}

/// The old form of a new revision.
fn revision_body(rows: &[(&str, &str)], extra: &[(&str, &str)]) -> String {
    form_body(None, rows, extra)
}

#[test]
fn the_old_machine_id_text_is_the_id_of_the_seeded_m7() {
    assert_eq!(M7_ID.to_string(), M7_ID_TEXT);
}

#[tokio::test]
async fn an_old_new_type_form_with_add_gives_409_e_plt_059_and_no_udt_form() {
    let body = new_body(&GOOD_ROWS, &[("add", "1")]);
    assert_old_form_refused((NEW, &body), "new type, add").await;
}

#[tokio::test]
async fn an_old_revision_form_with_add_gives_409_e_plt_059_and_no_udt_form() {
    let body = revision_body(&GOOD_ROWS, &[("add", "1")]);
    assert_old_form_refused((REVISION, &body), "revision, add").await;
}

#[tokio::test]
async fn an_old_new_type_form_with_a_bad_member_type_gives_409_e_plt_059_and_no_udt_form() {
    let body = new_body(&BAD_TYPE_ROWS, &[]);
    assert_old_form_refused((NEW, &body), "new type, bad member type").await;
}

#[tokio::test]
async fn an_old_revision_form_with_a_bad_member_type_gives_409_e_plt_059_and_no_udt_form() {
    let body = revision_body(&BAD_TYPE_ROWS, &[]);
    assert_old_form_refused((REVISION, &body), "revision, bad member type").await;
}

#[tokio::test]
async fn an_old_revision_form_of_a_type_that_only_the_old_machine_has_gives_409_not_404() {
    // The new machine has no struct `ST_Zone`. The compare comes before the read of the struct.
    let good = revision_body(&[("speed", "REAL")], &[]);
    assert_old_form_refused((REVISION, &good), "revision, good body").await;
    let add = revision_body(&GOOD_ROWS, &[("add", "1")]);
    assert_old_form_refused((REVISION, &add), "revision, add").await;
}

#[tokio::test]
async fn a_bad_add_with_the_id_of_an_old_machine_gives_409_on_both_routes() {
    // The route compares the id before it parses `add`, so no `E-WEB-008` line of `add` comes first.
    let new = new_body(&GOOD_ROWS, &[("add", "yes")]);
    assert_old_form_refused((NEW, &new), "new type, bad add").await;
    let revision = revision_body(&GOOD_ROWS, &[("add", "yes")]);
    assert_old_form_refused((REVISION, &revision), "revision, bad add").await;
}

#[tokio::test]
async fn a_reuse_between_the_first_read_and_the_add_row_gives_409_and_no_udt_form() {
    let new = new_body(&GOOD_ROWS, &[("add", "1")]);
    assert_refused_after_the_first_read((NEW, &new), "new type, hook, add").await;
    let revision = revision_body(&GOOD_ROWS, &[("add", "1")]);
    assert_refused_after_the_first_read((REVISION, &revision), "revision, hook, add").await;
}

#[tokio::test]
async fn a_reuse_between_the_first_read_and_the_refused_form_gives_409_and_no_udt_form() {
    let new = new_body(&BAD_TYPE_ROWS, &[]);
    assert_refused_after_the_first_read((NEW, &new), "new type, hook, refuse").await;
    let revision = revision_body(&BAD_TYPE_ROWS, &[]);
    assert_refused_after_the_first_read((REVISION, &revision), "revision, hook, refuse").await;
}
