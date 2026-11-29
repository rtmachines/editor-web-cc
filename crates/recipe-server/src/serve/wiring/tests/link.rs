//! Tests of the machine link wiring of step 6 (task 9.1 of `machine-link`, ADR-0227).
//!
//! The tests build the web state of a plan on the stub host. They read the wiring through the
//! routes of the router and the permit pools of the identity context.

use std::net::{Ipv4Addr, SocketAddr};

use axum::body::{Body, to_bytes};
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode};
use recipe_app::error::{AppError, TimeoutStage};
use recipe_app::identity::BasicPool;
use recipe_app::operations::AlertCounters;
use recipe_app::ports::NewUser;
use recipe_db::settings::PoolSettings;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::{Login, PasswordHash, Role, UserId};
use recipe_web::{WebState, router};
use tower::Service as _;
use uuid::Uuid;

use super::web_state;
use crate::serve::host::Host;
use crate::serve::test_support;
use crate::serve::test_support::stub::StubHost;

/// The Basic header of the account `plc-m12` with the password `adapt3r-s3cret`.
const ADAPTER_BASIC: &str = "Basic cGxjLW0xMjphZGFwdDNyLXMzY3JldA==";
/// A valid PHC string. The hasher of the stub accepts every stored hash.
const STORED_HASH: &str =
    "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHRzYWx0$ZG91YmxlZG91YmxlZG91YmxlZG91Ymxl";
/// The run of the adapter in the report.
const RUN_ID: &str = "0193a1f0-5b2c-7d4e-8a61-3c9d2e1f4b70";
/// The peer of the test requests.
const PEER: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 40_000);
/// The largest answer that a test reads.
const ANSWER_LIMIT: usize = 64 * 1024;

/// The web state of the default plan on a stub host that holds the adapter account `plc-m12`.
async fn state_with_adapter_account() -> WebState {
    let host = StubHost::new();
    host.store.seed_user(&NewUser {
        id: UserId::from(Uuid::from_u128(9)),
        login: Login::parse("plc-m12").unwrap(),
        password_hash: PasswordHash::parse(STORED_HASH).unwrap(),
        role: Role::ExportClient,
        must_change_password: false,
    });
    let main = host.open_main_pool(&PoolSettings::default()).await.unwrap();
    web_state(
        &host,
        &test_support::plan(),
        &main,
        &AlertCounters::default(),
    )
    .await
    .unwrap()
}

/// Send a report of one unknown machine as the adapter account. Return the status and the body.
async fn report_unknown_machine(state: WebState) -> (StatusCode, String) {
    let body = format!(
        r#"{{"run_id":"{RUN_ID}","seq":1,"machines":[{{"code":"M99","state":"running","loaded":null,"claim":null}}]}}"#
    );
    let request = Request::builder()
        .method("POST")
        .uri("/adapter/v1/reports")
        .header("authorization", ADAPTER_BASIC)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let mut app = router(state).layer(MockConnectInfo(PEER));
    let response = app.call(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, ANSWER_LIMIT).await.unwrap();
    (parts.status, String::from_utf8_lossy(&bytes).into_owned())
}

#[tokio::test]
async fn the_web_state_holds_the_machine_link_store_of_the_main_pool() {
    let state = state_with_adapter_account().await;

    let (status, body) = report_unknown_machine(state).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains(ErrorCode::PLT_019.as_str()), "{body}");
}

#[tokio::test(start_paused = true)]
async fn an_export_check_and_an_adapter_check_leave_two_permits_to_the_ui_logins() {
    let state = state_with_adapter_account().await;
    let identity = state.identity();
    let total = identity.settings().argon2_permits;
    let wait = identity.settings().argon2_acquire_timeout;

    let export = identity.acquire_basic(BasicPool::Export).await.unwrap();
    let adapter = identity.acquire_basic(BasicPool::Adapter).await.unwrap();
    let first_login = identity.gate().acquire().await.unwrap();
    let second_login = identity.gate().acquire().await.unwrap();

    assert_eq!(total, 4, "argon2.permits");
    assert_eq!(identity.gate().available_permits(), 0);
    let third = tokio::time::timeout(wait * 2, identity.gate().acquire())
        .await
        .expect("the gate times out by itself")
        .err()
        .expect("a third login gets no permit");
    assert!(matches!(
        third,
        AppError::Timeout {
            stage: TimeoutStage::Argon2Permit
        }
    ));
    drop((export, adapter, first_login, second_login));
}
