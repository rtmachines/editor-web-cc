//! Test of the scenario "Store error during a report" of `POST /adapter/v1/reports` (task 7.6 of
//! `machine-link`, ADR-0227, `api.md` sections 5 and 10.2).
//!
//! A store that fails the write gives a generic storage fault. The route maps it to `500
//! E-DB-008` with the JSON error body and no detail of the fault.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, StatusCode};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use recipe_app::error::StorageError;
use recipe_app::ports::{EntryOutcome, LinkPolicy, MachineLinkStore, StatusReport};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::Role;
use serde_json::{Value, json};

use crate::routes::{assemble, table};
use crate::test_support::{Fixture, PEER, call, request};

/// The path of the report route.
const REPORTS: &str = "/adapter/v1/reports";
/// The password of the adapter account.
const PASSWORD: &str = "adapt3r-s3cret";
/// The number of the adapter account `plc-m12`.
const ADAPTER_NUMBER: u8 = 9;
/// The run of the adapter.
const RUN_ID: &str = "0193a1f0-5b2c-7d4e-8a61-3c9d2e1f4b70";
/// The text of the source error. The answer must not show it.
const SECRET_DETAIL: &str = "secret internal text";

/// A store whose write fails with a generic database error.
///
/// The type solves one problem: the scenario needs a fault at the write of the second entry, and
/// the in-memory store never fails.
struct FailingStore;

/// The `async_trait` macro is not a dependency of this crate, so the trait method has the
/// signature that the macro generates.
impl MachineLinkStore for FailingStore {
    fn record<'life0, 'life1, 'life2, 'async_trait>(
        &'life0 self,
        _report: &'life1 StatusReport,
        _policy: &'life2 LinkPolicy,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<EntryOutcome>, StorageError>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        'life2: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(std::future::ready(Err(StorageError::Other {
            sqlstate: Some("XX000".to_owned()),
            source: Box::new(std::io::Error::other(SECRET_DETAIL)),
        })))
    }
}

/// The router over the real table and a state that holds the failing store.
fn router_with_failing_store() -> Router {
    let fixture = Fixture::new();
    fixture.seed_plant();
    fixture.seed_account_as(
        "plc-m12",
        ADAPTER_NUMBER,
        (Role::ExportClient, PASSWORD),
        false,
    );
    let state = fixture
        .state
        .clone()
        .with_machine_link_store(Arc::new(FailingStore));
    assemble(state, table(), Router::new()).layer(MockConnectInfo(PEER))
}

fn entry(code: &str) -> Value {
    json!({ "code": code, "state": "running", "loaded": null, "claim": null })
}

#[tokio::test]
async fn adapter_reports_a_failed_write_gives_500_e_db_008_with_the_json_error_body() {
    let router = router_with_failing_store();
    let header = format!("Basic {}", STANDARD.encode(format!("plc-m12:{PASSWORD}")));
    let body = json!({ "run_id": RUN_ID, "seq": 1, "machines": [entry("M12"), entry("M13")] });
    let builder = request(Method::POST, REPORTS)
        .header("content-type", "application/json")
        .header("authorization", header);

    let reply = call(&router, builder.body(Body::from(body.to_string())).unwrap()).await;

    assert_eq!(
        reply.status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "{}",
        reply.body
    );
    assert!(reply.header("content-type").starts_with("application/json"));
    assert!(
        reply
            .headers
            .keys()
            .all(|name| !name.as_str().starts_with("hx-"))
    );
    let answer: Value = serde_json::from_str(&reply.body).expect("the body is JSON");
    assert_eq!(answer["code"], ErrorCode::DB_008.as_str());
    assert!(
        answer["message"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
    assert!(
        answer["request_id"]
            .as_str()
            .is_some_and(|id| !id.is_empty())
    );
    assert!(!reply.body.contains(SECRET_DETAIL), "{}", reply.body);
    assert!(answer.get("path").is_none(), "{}", reply.body);
}
