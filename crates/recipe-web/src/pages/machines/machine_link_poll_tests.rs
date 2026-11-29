//! Tests of the answer to the poll of the status part (task 7.13 of `machine-link`, design D10,
//! `api.md` sections 7.2 and 9, ADR-0227 (bf)).
//!
//! A poll is a `GET` of `/machines/{code}` or `/machines/by-id/{uuid}` with `HX-Request: true`,
//! `HX-Target: machine-link-panel`, and the query key `machine_id`. A live machine with that
//! identifier gives the status part. Every other case gives `200` with the terminal status part.

use axum::http::StatusCode;
use uuid::Uuid;

use crate::i18n::Lang;
use crate::pages::test_helpers::{askama_escape, assert_clean_html, encode, payloads};
use crate::pages::xss_kit::assert_safe;
use crate::test_support::plant::{HTMX, M7_ID, M12_ID, World, cookie_of, main_of, world};
use crate::test_support::{Reply, capture_logs, text};

/// The two headers of a poll of the status part.
const POLL: [(&str, &str); 2] = [HTMX, ("hx-target", "machine-link-panel")];
/// The machine page of the live machine `M7` by its code.
const M7_BY_CODE: &str = "/machines/M7";
/// A code that no machine has.
const MISSING_CODE: &str = "/machines/M99";
/// An identifier that no machine has.
const MISSING_ID: Uuid = Uuid::from_u128(0x7357_0001_0000_0000_0000_0000_0000_0063);

/// Return the path of the machine page of `id`.
fn by_id(id: Uuid) -> String {
    format!("/machines/by-id/{id}")
}

/// Send a poll of `path` as an Operator in `lang`.
async fn poll(world: &World, lang: Lang, path: &str) -> Reply {
    world
        .get(&world.operator, path, &[POLL[0], POLL[1], cookie_of(lang)])
        .await
}

/// Assert that `reply` is the status part of a live machine with the hidden input `machine_id`.
fn assert_status_part(reply: &Reply, machine: Uuid) {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_clean_html(&reply.body);
    let body = &reply.body;
    assert!(body.starts_with("<div id=\"machine-link-panel\""), "{body}");
    assert!(body.contains("hx-trigger=\"every 5s\""), "{body}");
    assert!(body.contains("hx-get=\"\""), "{body}");
    assert!(
        body.contains(&format!(
            "<input type=\"hidden\" name=\"machine_id\" value=\"{machine}\">"
        )),
        "{body}"
    );
    for page_part in ["<html", "<main", "<nav", "<h1"] {
        assert!(!body.contains(page_part), "{page_part}: {body}");
    }
}

/// Assert that `reply` is the terminal status part in `lang` (`design-system.md` 10.15).
fn assert_terminal(reply: &Reply, lang: Lang, what: &str) {
    assert_eq!(reply.status, StatusCode::OK, "{what}: {}", reply.body);
    assert_clean_html(&reply.body);
    let body = &reply.body;
    assert!(
        body.starts_with("<div id=\"machine-link-panel\">"),
        "{what}: {body}"
    );
    assert!(
        body.contains(&text(lang, "link-panel-machine-changed")),
        "{what}: {body}"
    );
    for forbidden in [
        "hx-get",
        "hx-trigger",
        "hx-target",
        "data-passive",
        "machine_id",
        "<dl",
        "<form",
        "<input",
        "role=",
        "aria-live",
    ] {
        assert!(!body.contains(forbidden), "{what}: {forbidden}: {body}");
    }
}

// --- A live machine with its own machine_id gives the status part ------------------------------

#[tokio::test]
async fn machine_link_poll_gives_the_status_part_for_a_live_machine_on_each_route() {
    let world = world();
    let paths = [
        format!("{M7_BY_CODE}?machine_id={M7_ID}"),
        format!("{}?machine_id={M7_ID}", by_id(M7_ID)),
    ];
    for path in &paths {
        let reply = poll(&world, Lang::En, path).await;
        assert_status_part(&reply, M7_ID);
    }
}

#[tokio::test]
async fn machine_link_poll_gives_the_element_of_the_full_page_and_nothing_else() {
    let world = world();
    let page = world.get_en(&world.operator, M7_BY_CODE).await;
    let reply = poll(
        &world,
        Lang::En,
        &format!("{M7_BY_CODE}?machine_id={M7_ID}"),
    )
    .await;
    let main = main_of(&page.body);
    let start = main.find("<div id=\"machine-link-panel\"").unwrap();
    let tail = main.get(start..).unwrap();
    let end = tail.find("</div>").unwrap();
    let panel = tail
        .get(..end.checked_add("</div>".len()).unwrap())
        .unwrap();
    assert_eq!(reply.body, panel);
}

#[tokio::test]
async fn machine_link_poll_ignores_the_archived_key_that_the_page_url_holds() {
    let world = world();
    let path = format!("{M7_BY_CODE}?archived=1.2&machine_id={M7_ID}");
    let reply = poll(&world, Lang::En, &path).await;
    assert_status_part(&reply, M7_ID);
}

// --- Every other case gives the terminal status part --------------------------------------------

#[tokio::test]
async fn machine_link_poll_gives_the_terminal_status_part_for_an_archived_machine() {
    let world = world();
    let by_code = poll(
        &world,
        Lang::En,
        &format!("/machines/M12?machine_id={M12_ID}"),
    )
    .await;
    assert_terminal(&by_code, Lang::En, "archived machine by code");
    let by_id_reply = poll(
        &world,
        Lang::En,
        &format!("{}?machine_id={M12_ID}", by_id(M12_ID)),
    )
    .await;
    assert_terminal(&by_id_reply, Lang::En, "archived machine by id");
}

#[tokio::test]
async fn machine_link_poll_gives_the_terminal_status_part_for_a_missing_machine() {
    let world = world();
    let by_code = poll(
        &world,
        Lang::En,
        &format!("{MISSING_CODE}?machine_id={MISSING_ID}"),
    )
    .await;
    assert_terminal(&by_code, Lang::En, "missing code");
    let by_id_reply = poll(
        &world,
        Lang::En,
        &format!("{}?machine_id={MISSING_ID}", by_id(MISSING_ID)),
    )
    .await;
    assert_terminal(&by_id_reply, Lang::En, "missing id");
}

#[tokio::test]
async fn machine_link_poll_gives_the_terminal_status_part_for_a_bad_machine_id() {
    let world = world();
    let bad = [
        ("none", String::new()),
        ("empty", "?machine_id=".to_owned()),
        ("malformed", "?machine_id=not-a-uuid".to_owned()),
        ("short", format!("?machine_id={}", &M7_ID.to_string()[..8])),
        ("simple form", format!("?machine_id={}", M7_ID.simple())),
        ("other machine", format!("?machine_id={M12_ID}")),
        ("unknown machine", format!("?machine_id={MISSING_ID}")),
        ("twice", format!("?machine_id={M7_ID}&machine_id={M7_ID}")),
    ];
    for path in [M7_BY_CODE.to_owned(), by_id(M7_ID)] {
        for (what, query) in &bad {
            let reply = poll(&world, Lang::En, &format!("{path}{query}")).await;
            assert_terminal(&reply, Lang::En, &format!("{path} {what}"));
        }
    }
}

#[tokio::test]
async fn machine_link_poll_names_the_terminal_text_in_the_language_of_the_request() {
    let world = world();
    for lang in [Lang::En, Lang::Pl] {
        let reply = poll(&world, lang, &format!("{M7_BY_CODE}?machine_id={M12_ID}")).await;
        assert_terminal(&reply, lang, "language");
    }
}

#[test]
fn machine_link_poll_terminal_key_has_a_text_of_its_own_in_both_bundles() {
    let key = "link-panel-machine-changed";
    for lang in [Lang::En, Lang::Pl] {
        let word = text(lang, key);
        assert_ne!(word, key, "{key} is missing in {lang}");
    }
    assert_eq!(text(Lang::En, key), "The machine changed. Reload the page.");
}

// --- Only a poll takes this branch -------------------------------------------------------------

#[tokio::test]
async fn machine_link_poll_key_is_an_unknown_key_for_a_request_without_both_headers() {
    let world = world();
    let terminal = text(Lang::En, "link-panel-machine-changed");
    let heading = text(Lang::En, "link-panel-heading");
    for headers in [
        vec![HTMX],
        vec![("hx-target", "machine-link-panel")],
        vec![HTMX, ("hx-target", "content")],
        vec![],
    ] {
        let mut sent = headers.clone();
        sent.push(cookie_of(Lang::En));
        let by_code = world
            .get(
                &world.operator,
                &format!("{M7_BY_CODE}?machine_id={M12_ID}"),
                &sent,
            )
            .await;
        assert_eq!(
            by_code.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{headers:?}"
        );
        assert!(
            by_code.body.contains("E-WEB-008"),
            "{headers:?}: {}",
            by_code.body
        );
        let path = format!("{}?machine_id={M12_ID}", by_id(M7_ID));
        let by_id_reply = world.get(&world.operator, &path, &sent).await;
        assert_eq!(by_id_reply.status, StatusCode::OK, "{headers:?}");
        assert!(!by_id_reply.body.contains(&terminal), "{headers:?}");
        assert!(by_id_reply.body.contains(&heading), "{headers:?}");
    }
}

// --- The XSS corpus through the key machine_id ---------------------------------------------------

/// The key `machine_id` is read from a raw list of pairs, so `CodeQuery` has no field for it and
/// the registry of `xss_coverage_tests` has no row for it. This test is its corpus test
/// (`web.md`: the HTTP test suite sends the XSS corpus through every text field).
#[tokio::test]
async fn machine_link_poll_xss_corpus_in_machine_id_gives_the_terminal_part_without_echo() {
    let (logs, _guard) = capture_logs();
    let world = world();
    for payload in payloads() {
        for path in [M7_BY_CODE.to_owned(), by_id(M7_ID)] {
            let what = format!("{path} machine_id={payload:?}");
            let reply = poll(
                &world,
                Lang::En,
                &format!("{path}?machine_id={}", encode(&payload)),
            )
            .await;
            assert_terminal(&reply, Lang::En, &what);
            assert_safe(&reply, &payload, &what);
            for shown in [payload.clone(), askama_escape(&payload)] {
                assert!(!reply.body.contains(&shown), "{what}: echo: {}", reply.body);
            }
        }
    }
    let log = logs.text();
    for payload in payloads() {
        assert!(!log.contains(&payload), "the log echoes {payload:?}: {log}");
    }
}
