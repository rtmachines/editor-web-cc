//! Route tests of a reused machine code on the unit forms (task 12.2 of `machine-form-reuse-guard`,
//! ADR-0239 (a), (d), (m), design D4). An old form names the archived machine `M7`. A new live
//! machine has the same code. Each answer is `409 E-PLT-059`. It holds no unit form and no value of
//! the new machine, also when the form has a fault of a field. The save writes nothing.

use axum::http::StatusCode;
use recipe_app::memory::{JournalEntry, ReplaceTrigger};
use recipe_domain::plant::MachineId;
use recipe_domain::timestamp::Timestamp;
use time::OffsetDateTime;

use super::test_world::{M7_ID_TEXT, replacement_of_m7, world};
use crate::i18n::Lang;
use crate::pages::test_helpers::{assert_error, assert_htmx_error, assert_refusal_headers};
use crate::test_support::plant::{M7_ID, World};
use crate::test_support::text;

/// The instant of the archive of the old machine, in Unix seconds.
const ARCHIVED_AT_SECONDS: i64 = 1_700_000_000;
/// The name of the replacement machine. No answer may show it.
const NEW_NAME: &str = "Replacement line";
/// The `id` of each unit form that an answer may show or swap out of band.
const FORM_IDS: [&str; 2] = ["id=\"unit-add-form\"", "id=\"unit-rename-form\""];
/// The add route and the old add form with the segment `x` (a fault of the web layer).
const ADD: (&str, &str) = ("/machines/M7/units", "parent_path=&segment=x&name=Added");
/// The rename route and the old rename form with an empty name (a fault of the web layer).
const RENAME: (&str, &str) = ("/machines/M7/units/U1.2/rename", "name=");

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
    for form in FORM_IDS {
        assert!(!reply.body.contains(form), "{what}: {}", reply.body);
    }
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

/// Send the old form `(path, fields)` after a reuse of the code, with and without HTMX.
async fn assert_old_form_refused((path, fields): (&str, &str), what: &str) {
    for htmx in [true, false] {
        let world = world();
        let new_id = replace_m7(&world);
        let before = world.fixture.snapshot();
        let body = format!("{fields}&machine_id={M7_ID_TEXT}");
        let reply = world.post(&world.engineer, path, &body, htmx).await;
        assert_refused(&reply, htmx, (new_id, &format!("{what}, htmx {htmx}")));
        assert_eq!(world.fixture.snapshot(), before, "{what}: no write");
    }
}

/// Send the old form `(path, fields)` while the hook replaces `M7` after the first read of it.
async fn assert_refused_after_the_first_read((path, fields): (&str, &str), what: &str) {
    for htmx in [true, false] {
        let world = world();
        let replacement = replacement_of_m7();
        let new_id = replacement.id();
        // The first form query of the route makes the first read of the machine by code. The
        // refused form then reads the machine again and finds the replacement.
        world
            .fixture
            .store
            .replace_machine_at(ReplaceTrigger::MachineRead(1), replacement);
        let body = format!("{fields}&machine_id={M7_ID_TEXT}");
        let reply = world.post(&world.engineer, path, &body, htmx).await;
        assert_refused(&reply, htmx, (new_id, &format!("{what}, htmx {htmx}")));
    }
}

#[tokio::test]
async fn an_old_add_form_after_a_reuse_of_the_code_gives_409_e_plt_059_and_no_unit_form() {
    assert_old_form_refused(ADD, "add, segment x").await;
}

#[tokio::test]
async fn an_old_rename_form_after_a_reuse_of_the_code_gives_409_e_plt_059_and_no_unit_form() {
    assert_old_form_refused(RENAME, "rename, empty name").await;
}

#[tokio::test]
async fn a_reuse_of_the_code_between_the_first_read_and_the_refused_add_form_gives_409_and_no_unit_form()
 {
    assert_refused_after_the_first_read(ADD, "add, hook").await;
}

/// The valid add form of a main unit of the old machine `M7`. The new machine has no parent to miss.
const VALID_ADD: &str = "parent_path=&segment=9&name=Added";
/// The count of machine reads by code that the route makes up to the read of `GetUnitTree`.
///
/// The reads are the first form query, `AddUnit`, and `GetUnitTree`. The hook replaces the machine
/// just after the last of them, so the read of `GetUnitForm` finds the new machine.
const READS_UP_TO_THE_TREE: u32 = 3;

/// Count the transactions that the store opened.
fn begins(world: &World) -> usize {
    world
        .fixture
        .store
        .journal()
        .iter()
        .filter(|entry| matches!(entry, JournalEntry::Begin(_)))
        .count()
}

/// Send the valid add form as HTMX and return the reply and the count of transactions.
async fn add_valid(world: &World) -> (crate::test_support::Reply, usize) {
    let body = format!("{VALID_ADD}&machine_id={M7_ID_TEXT}");
    let reply = world.post(&world.engineer, ADD.0, &body, true).await;
    (reply, begins(world))
}

/// Count the transactions of an add without a reuse of the code. It is the baseline of the tests.
async fn begins_of_a_clean_add() -> usize {
    let world = world();
    let (reply, count) = add_valid(&world).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.contains("id=\"unit-add-form\""),
        "{}",
        reply.body
    );
    count
}

/// Assert the notice answer of ADR-0163: a saved change, no unit form, and nothing of `new_id`.
fn assert_saved_notice(reply: &crate::test_support::Reply, (new_id, what): (MachineId, &str)) {
    assert_eq!(reply.status, StatusCode::OK, "{what}: {}", reply.body);
    assert_eq!(reply.header("hx-retarget"), "#toast", "{what}");
    assert!(
        reply.body.contains(&text(Lang::En, "saved-notice")),
        "{what}: {}",
        reply.body
    );
    for form in FORM_IDS.into_iter().chain(["id=\"unit-tree\""]) {
        assert!(!reply.body.contains(form), "{what}: {}", reply.body);
    }
    assert!(!reply.body.contains(NEW_NAME), "{what}: {}", reply.body);
    assert!(
        !reply.body.contains(&new_id.to_string()),
        "{what}: {}",
        reply.body
    );
}

#[tokio::test]
async fn a_reuse_of_the_code_after_the_commit_of_add_unit_gives_the_saved_notice_and_runs_no_unit_form_query()
 {
    let clean = begins_of_a_clean_add().await;
    let world = world();
    let replacement = replacement_of_m7();
    let new_id = replacement.id();
    // The first form query only reads. `AddUnit` makes the first commit of the route.
    world
        .fixture
        .store
        .replace_machine_at(ReplaceTrigger::Commit(1), replacement);
    let (reply, count) = add_valid(&world).await;
    assert_saved_notice(&reply, (new_id, "after the commit"));
    // The route stops at the compare of `GetUnitTree`, so it opens one transaction less.
    assert_eq!(count, clean.checked_sub(1).unwrap(), "no GetUnitForm");
}

#[tokio::test]
async fn a_reuse_of_the_code_between_the_tree_and_the_renewed_form_gives_the_saved_notice_and_no_unit_form()
 {
    let clean = begins_of_a_clean_add().await;
    let world = world();
    let replacement = replacement_of_m7();
    let new_id = replacement.id();
    world.fixture.store.replace_machine_at(
        ReplaceTrigger::MachineRead(READS_UP_TO_THE_TREE),
        replacement,
    );
    let (reply, count) = add_valid(&world).await;
    assert_saved_notice(&reply, (new_id, "between the tree and the form"));
    // `GetUnitForm` runs and refuses the machine, so the count equals the clean count.
    assert_eq!(count, clean, "GetUnitForm ran and refused");
}
