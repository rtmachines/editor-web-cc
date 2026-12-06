//! Route tests of the `machine_id` of the three form requests (task 12.5 of
//! `machine-form-reuse-guard`, ADR-0239 (l), ADR-0046 (a), design D1). `GET .../units/new`,
//! `GET .../types/new`, and `GET .../connection/edit` read `machine_id` of the page that holds the
//! link. An old link names the archived machine `M7`. A new live machine can have the same code.
//! This module is test code.

use axum::http::StatusCode;
use recipe_app::memory::Fault;
use recipe_domain::plant::{
    DataBlockNumber, Machine, MachineCode, MachineId, PlcPlatform, StringEncoding, UnitId,
};
use recipe_domain::text::Text;
use recipe_domain::timestamp::Timestamp;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::i18n::Lang;
use crate::pages::test_helpers::{assert_error, assert_htmx_error, summary_lines};
use crate::test_support::plant::{ENGLISH, HTMX, M7_ID, World, world};
use crate::test_support::{Reply, capture_logs, text};

/// The text of the id of the archived machine `M7`.
const OLD_ID: &str = "73570001-0000-0000-0000-000000000007";
/// The instant of the archive of the old machine, in Unix seconds.
const ARCHIVED_AT_SECONDS: i64 = 1_700_000_000;
/// The name of the replacement machine. No refusal may show it.
const NEW_NAME: &str = "Replacement line";
/// The identifier of the replacement machine.
const REPLACEMENT_ID: u128 = 0x7357_0f20_0000_0000_0000_0000_0000_0007;
/// The identifier of the main unit of the replacement machine.
const REPLACEMENT_UNIT_ID: u128 = 0x7357_0f21_0000_0000_0000_0000_0000_0007;
/// Each form request: its path and the `id` of its form.
const ROUTES: [(&str, &str); 3] = [
    ("/machines/M7/units/new", "id=\"unit-add-form\""),
    ("/machines/M7/types/new", "id=\"udt-form\""),
    ("/machines/M7/connection/edit", "id=\"connection-form\""),
];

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

/// Archive the machine `M7` and keep no successor.
fn archive_m7(world: &World) {
    let mut old = world
        .fixture
        .store
        .state()
        .machine(MachineId::from(M7_ID))
        .unwrap();
    let at = Timestamp::from(OffsetDateTime::from_unix_timestamp(ARCHIVED_AT_SECONDS).unwrap());
    old.archive(at, None).unwrap();
    world.fixture.store.seed_machine(&old);
}

/// Archive the machine `M7` and make a live machine `M7` with another id.
fn replace_m7(world: &World) -> MachineId {
    archive_m7(world);
    let fresh = replacement_of_m7();
    let id = fresh.id();
    world.fixture.store.seed_machine(&fresh);
    id
}

/// Send `GET path` as the ProcessEngineer in English. `htmx` adds `HX-Request`.
async fn get(world: &World, path: &str, htmx: bool) -> Reply {
    let headers: &[(&str, &str)] = if htmx { &[ENGLISH, HTMX] } else { &[ENGLISH] };
    world.get(&world.engineer, path, headers).await
}

/// Assert the one line of a bad `machine_id` of an HTMX answer: the label, the reason reload, and no link.
fn assert_reload_line(reply: &Reply, what: &str) {
    let label = text(Lang::En, "field-machine-id");
    let reason = text(Lang::En, "reason-reload");
    assert!(reply.body.contains(&label), "{what}: {}", reply.body);
    assert!(reply.body.contains(&reason), "{what}: {}", reply.body);
    assert_eq!(summary_lines(&reply.body), 1, "{what}: {}", reply.body);
    assert!(
        !reply.body.contains("target-link"),
        "{what}: the line has no link: {}",
        reply.body
    );
}

#[tokio::test]
async fn form_request_reuse_the_old_id_of_a_reused_code_gives_409_and_no_form() {
    for (path, form) in ROUTES {
        for htmx in [true, false] {
            let world = world();
            let new_id = replace_m7(&world);
            let before = world.fixture.snapshot();
            let what = format!("{path}, htmx {htmx}");
            let reply = get(&world, &format!("{path}?machine_id={OLD_ID}"), htmx).await;
            assert_error(&reply, StatusCode::CONFLICT, "E-PLT-059", &what);
            if htmx {
                assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-059");
            }
            assert!(!reply.body.contains(form), "{what}: {}", reply.body);
            assert!(!reply.body.contains(NEW_NAME), "{what}: {}", reply.body);
            assert!(
                !reply.body.contains(&new_id.to_string()),
                "{what}: {}",
                reply.body
            );
            assert_eq!(world.fixture.snapshot(), before, "{what}: no write");
        }
    }
}

#[tokio::test]
async fn form_request_reuse_a_malformed_id_gives_422_and_a_line_without_a_link() {
    for (path, form) in ROUTES {
        for htmx in [true, false] {
            let world = world();
            let what = format!("{path}, htmx {htmx}");
            let reply = get(&world, &format!("{path}?machine_id=abc"), htmx).await;
            assert_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008", &what);
            assert!(!reply.body.contains(form), "{what}: {}", reply.body);
            if htmx {
                assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
                assert_reload_line(&reply, &what);
            }
        }
    }
}

#[tokio::test]
async fn form_request_reuse_an_htmx_request_without_an_id_gives_422_and_no_form() {
    for (path, form) in ROUTES {
        let world = world();
        let new_id = replace_m7(&world);
        let what = format!("{path}, no id");
        let reply = get(&world, path, true).await;
        assert_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008", &what);
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
        assert_reload_line(&reply, &what);
        assert!(!reply.body.contains(form), "{what}: {}", reply.body);
        assert!(
            !reply.body.contains(&new_id.to_string()),
            "{what}: {}",
            reply.body
        );
    }
}

#[tokio::test]
async fn form_request_reuse_a_plain_request_without_an_id_gets_the_form_of_the_live_machine() {
    for (path, form) in ROUTES {
        let world = world();
        let new_id = replace_m7(&world);
        let what = format!("{path}, no id");
        let reply = get(&world, path, false).await;
        assert_eq!(reply.status, StatusCode::OK, "{what}: {}", reply.body);
        assert!(reply.body.contains(form), "{what}: {}", reply.body);
        assert!(
            reply.body.contains(&new_id.to_string()),
            "{what}: the form names the live machine: {}",
            reply.body
        );
    }
}

#[tokio::test]
async fn form_request_reuse_the_current_id_gets_the_form_with_and_without_htmx() {
    for (path, form) in ROUTES {
        for htmx in [true, false] {
            let world = world();
            let what = format!("{path}, htmx {htmx}");
            let reply = get(&world, &format!("{path}?machine_id={OLD_ID}"), htmx).await;
            assert_eq!(reply.status, StatusCode::OK, "{what}: {}", reply.body);
            assert!(reply.body.contains(form), "{what}: {}", reply.body);
        }
    }
}

#[tokio::test]
async fn form_request_reuse_an_archived_code_without_a_successor_gives_422_or_404() {
    for (path, _form) in ROUTES {
        let world = world();
        archive_m7(&world);
        let what = format!("{path}, archived code");
        let reply = get(&world, path, true).await;
        assert_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008", &what);
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
        assert_reload_line(&reply, &what);
        for htmx in [true, false] {
            let reply = get(&world, &format!("{path}?machine_id={OLD_ID}"), htmx).await;
            let what = format!("{what}, old id, htmx {htmx}");
            assert_error(&reply, StatusCode::NOT_FOUND, "E-WEB-005", &what);
        }
    }
}

#[tokio::test]
async fn form_request_reuse_an_unavailable_event_store_gives_503_and_one_log_line() {
    for (path, _form) in ROUTES {
        let world = world();
        world.fixture.sink.fail_with(Fault::Unavailable);
        let (logs, _guard) = capture_logs();
        let what = format!("{path}, unavailable event store");
        let reply = world.get(&world.operator, path, &[ENGLISH, HTMX]).await;
        assert_htmx_error(&reply, StatusCode::SERVICE_UNAVAILABLE, "E-DB-005");
        let logged = logs.text();
        let lines = logged
            .lines()
            .filter(|line| line.contains("E-DB-005"))
            .count();
        assert_eq!(lines, 1, "{what}: {logged}");
    }
}

#[tokio::test]
async fn form_request_reuse_a_malformed_id_wins_over_a_bad_origin_value() {
    let cases = [
        (
            "/machines/M7/units/new?machine_id=abc&parent_path=x%21",
            "E-PLT-017",
        ),
        (
            "/machines/M7/types/new?machine_id=abc&from=1bad",
            "E-WEB-005",
        ),
    ];
    for (path, other) in cases {
        let world = world();
        let reply = get(&world, path, true).await;
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
        assert_reload_line(&reply, path);
        assert!(!reply.body.contains(other), "{path}: {}", reply.body);
    }
}

#[tokio::test]
async fn form_request_reuse_a_plain_request_keeps_the_origin_of_a_new_revision() {
    let world = world();
    let reply = get(&world, "/machines/M7/types/new?from=ST_Zone", false).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply
            .body
            .contains("action=\"/machines/M7/types/ST_Zone/revisions\""),
        "{}",
        reply.body
    );
}

#[tokio::test]
async fn form_request_reuse_the_connection_query_refuses_an_unknown_key() {
    let world = world();
    let reply = get(&world, "/machines/M7/connection/edit?extra=1", false).await;
    assert_error(
        &reply,
        StatusCode::UNPROCESSABLE_ENTITY,
        "E-WEB-008",
        "extra key",
    );
}

#[tokio::test]
async fn form_request_reuse_an_htmx_request_with_an_unknown_key_gives_422_for_a_code_without_a_machine()
 {
    for (path, form) in ROUTES {
        let world = world();
        archive_m7(&world);
        let what = format!("{path}, extra key, archived code");
        let reply = get(&world, &format!("{path}?extra=1"), true).await;
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
        assert!(!reply.body.contains(form), "{what}: {}", reply.body);
    }
}
