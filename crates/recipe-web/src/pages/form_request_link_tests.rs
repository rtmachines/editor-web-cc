//! Tests of the links to the three form requests (task 12.6 of `machine-form-reuse-guard`,
//! ADR-0239 (l), design D2). Each link of a page holds the `machine_id` of that page. The tests
//! follow each link before and after a reuse of the machine code. This module is test code.

use axum::http::StatusCode;
use recipe_domain::plant::{
    DataBlockNumber, Machine, MachineCode, MachineId, PlcPlatform, StringEncoding, UnitId,
};
use recipe_domain::text::Text;
use recipe_domain::timestamp::Timestamp;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::pages::test_helpers::{assert_error, assert_htmx_error};
use crate::test_support::plant::{ENGLISH, HTMX, M7_ID, World, world};

/// The instant of the archive of the old machine, in Unix seconds.
const ARCHIVED_AT_SECONDS: i64 = 1_700_000_000;
/// The identifier of the replacement machine.
const REPLACEMENT_ID: u128 = 0x7357_0f30_0000_0000_0000_0000_0000_0007;
/// The identifier of the main unit of the replacement machine.
const REPLACEMENT_UNIT_ID: u128 = 0x7357_0f31_0000_0000_0000_0000_0000_0007;
/// Each page with the start of the addresses of its links to a form request.
const PAGES: [(&str, &str); 6] = [
    ("/machines/M7", "/machines/M7/units/new"),
    ("/machines/M7", "/machines/M7/connection/edit"),
    ("/machines/M7/types", "/machines/M7/types/new"),
    ("/machines/M7/types/ST_Zone", "/machines/M7/types/new"),
    ("/machines/M7/types/ST_Zone?rev=1", "/machines/M7/types/new"),
    ("/machines/M7/types/ST_Zone?rev=2", "/machines/M7/types/new"),
];

/// Return the addresses that start with `prefix` in the `href` attributes of `body`.
///
/// The function decodes the entity `&#38;` of the raw HTML, as a browser does.
fn hrefs_of(body: &str, prefix: &str) -> Vec<String> {
    let start = format!("href=\"{prefix}");
    body.match_indices(&start)
        .filter_map(|(at, _)| {
            let rest = body.get(at.checked_add("href=\"".len())?..)?;
            let end = rest.find('"')?;
            Some(rest.get(..end)?.replace("&#38;", "&"))
        })
        .collect()
}

/// Archive the machine `M7` and make a live machine `M7` with another id.
fn replace_m7(world: &World) {
    let mut old = world
        .fixture
        .store
        .state()
        .machine(MachineId::from(M7_ID))
        .unwrap();
    let at = Timestamp::from(OffsetDateTime::from_unix_timestamp(ARCHIVED_AT_SECONDS).unwrap());
    old.archive(at, None).unwrap();
    world.fixture.store.seed_machine(&old);
    let platform = PlcPlatform::S7_300;
    let fresh = Machine::create(
        MachineId::from(Uuid::from_u128(REPLACEMENT_ID)),
        MachineCode::parse("M7").unwrap(),
        Text::parse("Replacement line").unwrap(),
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
    .unwrap();
    world.fixture.store.seed_machine(&fresh);
}

#[test]
fn form_request_link_hrefs_of_decodes_the_entity_of_the_ampersand() {
    let body = "<a href=\"/x/new?machine_id=1&#38;from=A\">a</a><a href=\"/y\">b</a>";
    assert_eq!(hrefs_of(body, "/x/new"), ["/x/new?machine_id=1&from=A"]);
    assert!(hrefs_of(body, "/z").is_empty());
}

#[tokio::test]
async fn form_request_link_every_link_of_a_page_holds_the_machine_id_of_the_page() {
    let world = world();
    for (page, prefix) in PAGES {
        let reply = world.get(&world.engineer, page, &[ENGLISH]).await;
        assert_eq!(reply.status, StatusCode::OK, "{page}: {}", reply.body);
        let links = hrefs_of(&reply.body, prefix);
        assert!(!links.is_empty(), "{page}, {prefix}: {}", reply.body);
        let key = format!("machine_id={M7_ID}");
        for link in links {
            assert!(
                link.contains(&format!("?{key}")),
                "{page}, {prefix}: {link}"
            );
            assert_eq!(link.matches("machine_id=").count(), 1, "{page}: {link}");
        }
    }
}

#[tokio::test]
async fn form_request_link_a_link_of_the_live_machine_gets_its_form_through_htmx() {
    let world = world();
    for (page, prefix) in PAGES {
        let reply = world.get(&world.engineer, page, &[ENGLISH]).await;
        for link in hrefs_of(&reply.body, prefix) {
            let answer = world.get(&world.engineer, &link, &[ENGLISH, HTMX]).await;
            assert_eq!(answer.status, StatusCode::OK, "{link}: {}", answer.body);
        }
    }
}

#[tokio::test]
async fn form_request_link_an_old_link_after_a_reuse_of_the_code_gives_409() {
    for (page, prefix) in PAGES {
        let world = world();
        let reply = world.get(&world.engineer, page, &[ENGLISH]).await;
        let links = hrefs_of(&reply.body, prefix);
        assert!(!links.is_empty(), "{page}, {prefix}");
        replace_m7(&world);
        let before = world.fixture.snapshot();
        for link in links {
            let answer = world.get(&world.engineer, &link, &[ENGLISH, HTMX]).await;
            assert_error(&answer, StatusCode::CONFLICT, "E-PLT-059", &link);
            assert_htmx_error(&answer, StatusCode::CONFLICT, "E-PLT-059");
            assert_eq!(world.fixture.snapshot(), before, "{link}: no write");
        }
    }
}
