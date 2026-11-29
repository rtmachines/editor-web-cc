//! `POST /adapter/v1/load-requests/{request_id}/claim`: the claim of a load request (design D4
//! and D7, ADR-0227, `api.md` section 10.6).
//!
//! The row has the class `Access::Adapter`. The layers have already run the guard of ADR-0055 and
//! the Basic check when the handler runs, so the handler takes the account from the extractor
//! `BasicUser`. The use case `ClaimLoadRequest` checks the permission and applies the rules of D7.
//! The use case needs no store of the link state.

use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use recipe_app::auth::Operation;
use recipe_app::machine_link::{ClaimLoadRequest, ClaimLoadRequestInput};
use recipe_app::ports::{LinkPolicy, OpenRequest};
use recipe_domain::audit::RequestId;
use recipe_domain::export::utc_text;
use recipe_domain::machine_link::{LinkError, LoadRequestId};
use serde::{Deserialize, Serialize};

use super::reports::LoadRequestAnswer;
use crate::adapter_json_body::AdapterJson;
use crate::basic_auth::BasicUser;
use crate::error::WebError;
use crate::routes::{Access, RouteEntry};
use crate::state::WebState;

/// The pattern of the claim route.
const CLAIM_PATH: &str = "/adapter/v1/load-requests/{request_id}/claim";

/// Return the row of the claim route.
pub(super) fn rows() -> Vec<RouteEntry> {
    vec![RouteEntry {
        method: Method::POST,
        path: CLAIM_PATH,
        access: Access::Adapter(Operation::ClaimLoadRequest),
        handler: post(claim),
    }]
}

/// The body of a claim: the empty object (`api.md` section 10.6). The extractor refuses each key.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClaimBody {}

/// The answer of a claim: the load request and its `result_deadline`.
#[derive(Serialize)]
struct ClaimAnswer {
    #[serde(flatten)]
    request: LoadRequestAnswer,
    result_deadline: String,
}

/// Read the path value `{request_id}`.
///
/// The function solves one problem: a malformed value and an unknown request must give the same
/// `404 E-LNK-004` (`api.md` section 10.2), and axum answers a bad path with its own plain text.
/// The value must be the canonical text of a UUID: lower case and with hyphens. The error holds
/// no text of the path.
pub(super) fn path_request_id(
    path: Result<Path<String>, PathRejection>,
) -> Result<LoadRequestId, WebError> {
    let not_found = || WebError::App(LinkError::LoadRequestNotFound.into());
    let Path(text) = path.map_err(|_rejection| not_found())?;
    LoadRequestId::parse(&text)
        .ok()
        .filter(|id| id.to_string() == text)
        .ok_or_else(not_found)
}

/// `POST /adapter/v1/load-requests/{request_id}/claim`: claim a load request and answer it.
///
/// # Errors
///
/// Returns `404 E-LNK-004` for a bad `{request_id}`. Returns the errors of the extractor
/// `AdapterJson` and of the use case `ClaimLoadRequest`.
async fn claim(
    State(state): State<WebState>,
    account: BasicUser,
    path: Result<Path<String>, PathRejection>,
    AdapterJson(ClaimBody {}): AdapterJson<ClaimBody>,
) -> Result<Response, WebError> {
    let request_id = path_request_id(path)?;
    let claimed = ClaimLoadRequest::new(state.identity().app().clone(), LinkPolicy::default())
        .execute(
            account.user(),
            account.meta(),
            ClaimLoadRequestInput { request_id },
        )
        .await?;
    answer(&claimed, account.meta().request_id())
}

/// Write the answer. A claimed request always has its `result_deadline`, so a missing value or a
/// fault of the text is a defect.
fn answer(claimed: &OpenRequest, request_id: RequestId) -> Result<Response, WebError> {
    let internal = || WebError::Internal { request_id };
    let deadline = claimed.result_deadline.ok_or_else(internal)?;
    let answer = ClaimAnswer {
        request: LoadRequestAnswer::from(claimed),
        result_deadline: utc_text(deadline).map_err(|_fault| internal())?,
    };
    let text = serde_json::to_string(&answer).map_err(|_fault| internal())?;
    let headers = [
        (CONTENT_TYPE, HeaderValue::from_static("application/json")),
        (CACHE_CONTROL, HeaderValue::from_static("no-store")),
    ];
    Ok((StatusCode::OK, headers, text).into_response())
}
