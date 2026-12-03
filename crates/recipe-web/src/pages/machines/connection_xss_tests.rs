//! The XSS corpus through the host, address, and login fields of the connection form (task 7.9 of
//! `plc-connection-config`, ADR-0154, design D2 and D8).
//!
//! Each field gets every payload of `tests/web/xss-corpus.txt` and one NUL payload. A text that the
//! domain refuses gives the line `E-WEB-008` and shows again escaped in the refused form. A text that
//! the domain accepts shows escaped in the saved form and on the machine page. No answer holds the
//! raw payload, no `hx-*` attribute holds it, and each `<svg` is a fixed icon tag.
//!
//! The address of the mode `RestApi` is no free text (task 8.5 of `plc-comm-driver`, ADR-0230 (k)).
//! A payload that is no URL gives `E-PLT-055`, and the refused form shows no address. The corpus
//! holds no payload that fits the grammar, so no `RestApi` payload is stored.

use axum::http::StatusCode;
use recipe_domain::plant::{PlcAddress, PlcPlatform};

use super::connection_tests::seed;
use crate::pages::test_helpers::{askama_escape, encode, payloads};
use crate::pages::xss_kit::{assert_error_panel, assert_refused, assert_safe, has_control};
use crate::test_support::Reply;
use crate::test_support::plant::{World, world};

/// The number of the `CodesysIec` machine that the tests use. Its mode `OpcUa` takes a free address.
const IEC_NUMBER: u32 = 102;
/// The longest login (`plc_login.rs` of `recipe-domain`).
const MAX_LOGIN_CHARS: usize = 64;
/// The longest address (`plc_address.rs` of `recipe-domain`).
const MAX_ADDRESS_CHARS: usize = 200;
/// A valid form of the IEC machine. The mode `OpcUa` needs a password. A test replaces one value.
const IEC_FIELDS: [(&str, &str); 8] = [
    ("row_version", "0"),
    ("machine_id", "73570030-0000-0000-0000-000000000066"),
    ("host", "10.0.0.7"),
    ("port", "4840"),
    ("address", "opc.tcp://plc"),
    ("comm_mode", "OpcUa"),
    ("login", "adapter"),
    ("password", "S3cret-PLC"),
];
/// A valid form of the mode `RestApi` on the machine `M102`. A test replaces the address.
const REST_FIELDS: [(&str, &str); 6] = [
    ("row_version", "0"),
    ("machine_id", "73570030-0000-0000-0000-000000000066"),
    ("host", "10.0.0.7"),
    ("port", "443"),
    ("address", "https://adapter.example/api"),
    ("comm_mode", "RestApi"),
];
/// The secret part of `USERINFO_URL`.
const USERINFO_SECRET: &str = "secret";
/// A `RestApi` address with userinfo. It must never come back in a refused form (ADR-0230 (k)).
const USERINFO_URL: &str = "https://adapter:secret@10.0.0.8/api";
/// A valid form of the S7 machine `M7`. A test replaces the host.
const S7_FIELDS: [(&str, &str); 5] = [
    ("row_version", "0"),
    ("machine_id", "73570001-0000-0000-0000-000000000007"),
    ("host", "10.0.0.5"),
    ("rack", "0"),
    ("slot", "2"),
];

/// Return the form body of `fields` with the value of `field` replaced by `value`.
fn body_of(fields: &[(&str, &str)], field: &str, value: &str) -> String {
    fields
        .iter()
        .map(|(name, valid)| {
            let text = if *name == field { value } else { valid };
            format!("{name}={}", encode(text))
        })
        .collect::<Vec<_>>()
        .join("&")
}

/// Return true when the domain refuses the text: a control character or more than `max` characters.
fn is_refused(payload: &str, max: usize) -> bool {
    has_control(payload) || payload.chars().count() > max
}

/// Send the save form `body` for `code` as the Process Engineer, as an HTMX request.
async fn save(world: &World, code: &str, body: &str) -> Reply {
    let path = format!("/machines/{code}/connection");
    world.post(&world.engineer, &path, body, true).await
}

/// Assert the refused answer of a save: `E-WEB-008`, the error panel, and the sent text shown
/// escaped in the form of the answer when `shown_again` is true (ADR-0041 (e)).
fn assert_refused_form(reply: &Reply, field: &str, payload: &str, shown_again: bool) {
    let what = format!("POST connection {field}");
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY, "{what}");
    assert_refused(reply, "E-WEB-008", payload, &what);
    assert_error_panel(reply, &what);
    if shown_again {
        let value = format!("value=\"{}\"", askama_escape(payload));
        assert!(reply.body.contains(&value), "{what}: {}", reply.body);
    }
}

/// Assert that the refused form of the mode `RestApi` shows no address and no part of `payload`.
fn assert_address_cleared(reply: &Reply, payload: &str, what: &str) {
    assert!(!reply.body.contains(payload), "{what}: {}", reply.body);
    let escaped = askama_escape(payload);
    assert!(!reply.body.contains(&escaped), "{what}: {}", reply.body);
    let (_before, rest) = reply.body.split_once("<input id=\"address\"").unwrap();
    let input = rest.split('>').next().unwrap();
    assert!(
        !input.contains("value="),
        "{what}: the address is empty: {input}"
    );
}

/// Send the `RestApi` form with `address` and `port` as the Process Engineer and assert the
/// refusal `E-WEB-008` without any secret of the address in the answer.
async fn assert_userinfo_address_not_echoed(address: &str, port: &str, what: &str) {
    let world = world();
    seed(&world, IEC_NUMBER, PlcPlatform::CodesysIec);
    let before = world.fixture.snapshot();
    let body = body_of(&REST_FIELDS, "address", address);
    let body = body.replace("port=443", &format!("port={port}"));
    let reply = save(&world, "M102", &body).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY, "{what}");
    assert!(reply.body.contains("E-WEB-008"), "{what}: {}", reply.body);
    assert!(
        !reply.body.contains(USERINFO_SECRET),
        "{what}: {}",
        reply.body
    );
    assert_address_cleared(&reply, address, what);
    assert_eq!(world.fixture.snapshot(), before, "{what}: nothing is saved");
}

#[tokio::test]
async fn connection_rest_api_refused_port_does_not_echo_the_address_userinfo() {
    assert_userinfo_address_not_echoed(USERINFO_URL, "abc", "port=abc").await;
}

#[tokio::test]
async fn connection_rest_api_refused_long_address_does_not_echo_the_address_userinfo() {
    let long = format!("{USERINFO_URL}/{}", "a".repeat(MAX_ADDRESS_CHARS));
    assert_userinfo_address_not_echoed(&long, "443", "address over 200 characters").await;
}

#[tokio::test]
async fn connection_rest_api_control_character_address_does_not_echo_the_address_userinfo() {
    let control = format!("{USERINFO_URL}/\u{7}x");
    assert_userinfo_address_not_echoed(&control, "443", "address with a control character").await;
}

#[tokio::test]
async fn connection_xss_host_payloads_are_refused_and_shown_escaped_in_the_form() {
    let cases = [("M7", &S7_FIELDS[..]), ("M102", &IEC_FIELDS[..])];
    for payload in payloads() {
        for (code, fields) in cases {
            let world = world();
            seed(&world, IEC_NUMBER, PlcPlatform::CodesysIec);
            let before = world.fixture.snapshot();
            let reply = save(&world, code, &body_of(fields, "host", &payload)).await;
            // No payload is a host name or an IPv4 address, so every one gives a line.
            assert_refused_form(&reply, "host", &payload, !has_control(&payload));
            assert_eq!(world.fixture.snapshot(), before, "{code}: nothing is saved");
        }
    }
}

#[tokio::test]
async fn connection_xss_address_and_login_are_stored_and_shown_escaped_on_both_pages() {
    let (mut accepted, mut refused) = (0_usize, 0_usize);
    for payload in payloads() {
        for (field, max) in [("address", MAX_ADDRESS_CHARS), ("login", MAX_LOGIN_CHARS)] {
            let world = world();
            seed(&world, IEC_NUMBER, PlcPlatform::CodesysIec);
            let reply = save(&world, "M102", &body_of(&IEC_FIELDS, field, &payload)).await;
            if is_refused(&payload, max) {
                refused = refused.checked_add(1).unwrap();
                assert_refused_form(&reply, field, &payload, !has_control(&payload));
                continue;
            }
            accepted = accepted.checked_add(1).unwrap();
            let what = format!("POST connection {field}");
            assert_eq!(reply.status, StatusCode::OK, "{what}: {}", reply.body);
            assert_safe(&reply, &payload, &what);
            assert_stored_and_shown(&world, field, &payload).await;
        }
    }
    assert!(accepted > 0, "no payload was accepted");
    assert!(refused > 0, "no payload was refused");
}

#[tokio::test]
async fn connection_xss_rest_api_address_payloads_are_refused_and_never_shown_again() {
    let (mut grammar, mut text) = (0_usize, 0_usize);
    for payload in payloads() {
        let world = world();
        seed(&world, IEC_NUMBER, PlcPlatform::CodesysIec);
        let before = world.fixture.snapshot();
        let reply = save(&world, "M102", &body_of(&REST_FIELDS, "address", &payload)).await;
        if is_refused(&payload, MAX_ADDRESS_CHARS) {
            // A control character or a long text fails before the grammar (`E-WEB-008`).
            text = text.checked_add(1).unwrap();
            assert_refused_form(&reply, "address", &payload, false);
            assert_address_cleared(&reply, &payload, "POST connection RestApi address text");
        } else {
            grammar = grammar.checked_add(1).unwrap();
            let fits =
                PlcAddress::parse(&payload).is_ok_and(|address| address.check_rest_url().is_ok());
            assert!(!fits, "the corpus payload is a valid URL: {payload}");
            let what = "POST connection RestApi address";
            assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY, "{what}");
            assert_refused(&reply, "E-PLT-055", &payload, what);
            assert_error_panel(&reply, what);
            assert_address_cleared(&reply, &payload, what);
        }
        assert_eq!(world.fixture.snapshot(), before, "nothing is saved");
    }
    assert!(grammar > 0, "no payload reached the grammar");
    assert!(text > 0, "no payload was refused as text");
}

/// Assert that the edit form and the machine page show the saved text escaped.
async fn assert_stored_and_shown(world: &World, field: &str, payload: &str) {
    let escaped = askama_escape(payload);
    let form = world
        .get_en(&world.engineer, "/machines/M102/connection/edit")
        .await;
    let page = world.get_en(&world.engineer, "/machines/M102").await;
    for (reply, shown) in [
        (&form, format!("value=\"{escaped}\"")),
        (&page, format!("<dd class=\"data\">{escaped}</dd>")),
    ] {
        let what = format!("shows {field}");
        assert_eq!(reply.status, StatusCode::OK, "{what}");
        assert!(reply.body.contains(&shown), "{what}: {}", reply.body);
        assert_safe(reply, payload, &what);
    }
}
