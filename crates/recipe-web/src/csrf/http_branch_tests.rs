//! Tests of the token check in plain HTTP mode (task 6.1, design D10, ADR-0220, ADR-0171).
//!
//! Each request uses `session.secure=false`, a matching `Host` and `Origin` of plain HTTP, and no
//! `Sec-Fetch-Site`. The origin check passes by the plain HTTP branch, so only the token check can
//! refuse the request.

use axum::http::StatusCode;
use recipe_domain::identity::Role;

use super::issue_pre_session;
use super::tests::{assert_rejected, post, session_headers};
use crate::settings::WebSettings;
use crate::test_support::{CSRF_KEY_NEW, Fixture, REACHED, cookie_pair};

const HOST: &str = "192.168.1.20:8080";
const ORIGIN: &str = "http://192.168.1.20:8080";
const PLAIN_ORIGIN: [(&str, &str); 2] = [("host", HOST), ("origin", ORIGIN)];

fn plain_http_fixture() -> Fixture {
    let web = WebSettings {
        secure: false,
        ..WebSettings::default()
    };
    Fixture::with_settings(web, CSRF_KEY_NEW)
}

/// A mutating request with a bad token or without a token gets `403 E-WEB-007` in plain HTTP mode.
#[tokio::test]
async fn csrf_plain_http_refuses_a_bad_token_and_a_missing_token() {
    let cases: [(&str, Option<&str>); 3] = [
        ("bad header token", Some("0123456789abcdef")),
        ("empty header token", Some("")),
        ("no token", None),
    ];
    for (what, header) in cases {
        let fixture = plain_http_fixture();
        let session = fixture.seed_session(1, Role::Administrator, false);
        let mut extra = PLAIN_ORIGIN.to_vec();
        if let Some(token) = header {
            extra.push(("x-csrf-token", token));
        }
        let headers = session_headers(&session, &extra);
        let reply = post(&fixture.router(), "/test/users", &headers, "a=b").await;
        assert_rejected(&fixture, &reply, what);
    }
    let fixture = plain_http_fixture();
    let session = fixture.seed_session(1, Role::Administrator, false);
    let headers = session_headers(&session, &PLAIN_ORIGIN);
    let reply = post(
        &fixture.router(),
        "/test/users",
        &headers,
        "a=b&csrf_token=bad",
    )
    .await;
    assert_rejected(&fixture, &reply, "bad form field token");
}

/// The same request with the right token passes, so the refusals above come from the token check.
#[tokio::test]
async fn csrf_plain_http_accepts_the_session_token() {
    let fixture = plain_http_fixture();
    let session = fixture.seed_session(1, Role::Administrator, false);
    let mut extra = PLAIN_ORIGIN.to_vec();
    extra.push(("x-csrf-token", &session.csrf));
    let headers = session_headers(&session, &extra);
    let reply = post(&fixture.router(), "/test/users", &headers, "a=b").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, REACHED);
    assert!(fixture.sink.events().is_empty());
}

/// `POST /login` with `csrf_pre` and its cookie `recipe_csrf` passes. A cookie of another nonce
/// gets `403 E-WEB-007`.
#[tokio::test]
async fn csrf_plain_http_login_checks_the_pre_session_token_against_its_cookie() {
    let fixture = plain_http_fixture();
    let secure = fixture.state.settings().secure;
    let token = issue_pre_session(fixture.state.csrf_keys(), secure).unwrap();
    let cookie = cookie_pair(token.set_cookie().to_str().unwrap());
    assert!(cookie.starts_with("recipe_csrf="), "{cookie}");
    let mut headers = PLAIN_ORIGIN.to_vec();
    headers.push(("cookie", &cookie));
    let body = format!("login=anna&csrf_pre={}", token.nonce());
    let reply = post(&fixture.router(), "/test/login", &headers, &body).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, REACHED);
    assert!(fixture.sink.events().is_empty());

    let other = issue_pre_session(fixture.state.csrf_keys(), secure).unwrap();
    assert_ne!(other.nonce(), token.nonce());
    let body = format!("login=anna&csrf_pre={}", other.nonce());
    let fixture = plain_http_fixture();
    let reply = post(&fixture.router(), "/test/login", &headers, &body).await;
    assert_rejected(
        &fixture,
        &reply,
        "valid csrf_pre with the cookie of another nonce",
    );
}
