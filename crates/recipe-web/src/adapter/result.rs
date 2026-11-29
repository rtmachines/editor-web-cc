//! `POST /adapter/v1/load-requests/{request_id}/result`: the result of a load request (design D4,
//! D7, and D8, ADR-0227, `api.md` section 10.7).
//!
//! The row has the class `Access::Adapter`. The layers have already run the guard of ADR-0055 and
//! the Basic check when the handler runs, so the handler takes the account from the extractor
//! `BasicUser`. The use case `ReportLoadResult` checks the permission and applies the rules of D7
//! and D8. The answer is the stored outcome and never holds `content_sha256` or `vendor_code`.

use std::fmt;

use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use recipe_app::auth::Operation;
use recipe_app::machine_link::{ReportLoadResult, ReportLoadResultInput};
use recipe_app::ports::{LoadRequestRow, LoadResultBody, StoredOutcome};
use recipe_domain::audit::RequestId;
use recipe_domain::export::Sha256;
use recipe_domain::machine_link::{LoadFailureReason, VendorCode, WrittenExtent};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use super::claim::path_request_id;
use super::reports::{BAD_VALUE, content_sha256, integer, parsed_text};
use crate::adapter_json_body::AdapterJson;
use crate::basic_auth::BasicUser;
use crate::error::WebError;
use crate::routes::{Access, RouteEntry};
use crate::state::WebState;

/// The pattern of the result route.
const RESULT_PATH: &str = "/adapter/v1/load-requests/{request_id}/result";

/// Return the row of the result route.
pub(super) fn rows() -> Vec<RouteEntry> {
    vec![RouteEntry {
        method: Method::POST,
        path: RESULT_PATH,
        access: Access::Adapter(Operation::ReportLoadResult),
        handler: post(result),
    }]
}

/// The value of the field `outcome`.
#[derive(Clone, Copy)]
enum Outcome {
    Succeeded,
    Failed,
}

fn outcome<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Outcome, D::Error> {
    parsed_text(deserializer, |text| match text {
        "succeeded" => Ok(Outcome::Succeeded),
        "failed" => Ok(Outcome::Failed),
        _unknown => Err(()),
    })
}

fn reason<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<LoadFailureReason>, D::Error> {
    parsed_text(deserializer, LoadFailureReason::parse).map(Some)
}

fn written<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<WrittenExtent>, D::Error> {
    parsed_text(deserializer, WrittenExtent::parse).map(Some)
}

fn hash<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Sha256>, D::Error> {
    content_sha256(deserializer).map(Some)
}

/// Read `vendor_code` as an integer from 0 to 4294967295. A `null` is no integer.
fn vendor_code<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<VendorCode>, D::Error> {
    let value = integer(deserializer)?;
    VendorCode::parse(value)
        .map(Some)
        .map_err(|_refusal| D::Error::custom(BAD_VALUE))
}

/// The fields of a result body before the rules of the two outcomes apply.
///
/// The type solves one problem: the field set depends on `outcome`, and the path of a fault must
/// name the field. The derive reads each field with its own path, and `ResultRequest` then
/// applies the rules of the outcome.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawResult {
    #[serde(deserialize_with = "outcome")]
    outcome: Outcome,
    #[serde(default, deserialize_with = "hash")]
    content_sha256: Option<Sha256>,
    #[serde(default, deserialize_with = "reason")]
    reason: Option<LoadFailureReason>,
    #[serde(default, deserialize_with = "written")]
    written: Option<WrittenExtent>,
    #[serde(default, deserialize_with = "vendor_code")]
    vendor_code: Option<VendorCode>,
}

/// A fault of the field set of one outcome. The text follows the messages that the extractor
/// `AdapterJson` reads: a missing field gets the path of that field, any other text gets `$`.
#[derive(Debug)]
enum FieldSetFault {
    /// A field that the outcome requires is absent.
    Missing(&'static str),
    /// A field that the outcome refuses is present.
    Refused,
}

impl fmt::Display for FieldSetFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(name) => write!(f, "missing field `{name}`"),
            Self::Refused => f.write_str(BAD_VALUE),
        }
    }
}

/// The body of a result (`api.md` section 10.7).
struct ResultRequest(LoadResultBody);

impl<'de> Deserialize<'de> for ResultRequest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        RawResult::deserialize(deserializer)?
            .try_into()
            .map_err(D::Error::custom)
    }
}

impl TryFrom<RawResult> for ResultRequest {
    type Error = FieldSetFault;

    fn try_from(raw: RawResult) -> Result<Self, Self::Error> {
        let body = match raw.outcome {
            Outcome::Succeeded => {
                if raw.reason.is_some() || raw.written.is_some() || raw.vendor_code.is_some() {
                    return Err(FieldSetFault::Refused);
                }
                LoadResultBody::Succeeded {
                    content_sha256: raw
                        .content_sha256
                        .ok_or(FieldSetFault::Missing("content_sha256"))?,
                }
            }
            Outcome::Failed => {
                if raw.content_sha256.is_some() {
                    return Err(FieldSetFault::Refused);
                }
                LoadResultBody::Failed {
                    reason: raw.reason.ok_or(FieldSetFault::Missing("reason"))?,
                    written: raw.written.ok_or(FieldSetFault::Missing("written"))?,
                    vendor_code: raw.vendor_code,
                }
            }
        };
        Ok(Self(body))
    }
}

/// The stored outcome in an answer (`api.md` section 10.7).
#[derive(Serialize)]
struct ResultAnswer {
    outcome: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    written: Option<&'static str>,
}

impl From<StoredOutcome> for ResultAnswer {
    fn from(stored: StoredOutcome) -> Self {
        match stored {
            StoredOutcome::Succeeded => Self {
                outcome: "succeeded",
                reason: None,
                written: None,
            },
            StoredOutcome::Failed { reason, written } => Self {
                outcome: "failed",
                reason: Some(reason.as_str()),
                written: Some(written.as_str()),
            },
        }
    }
}

/// `POST /adapter/v1/load-requests/{request_id}/result`: store a result and answer the stored
/// outcome.
///
/// # Errors
///
/// Returns `404 E-LNK-004` for a bad `{request_id}`. Returns the errors of the extractor
/// `AdapterJson` and of the use case `ReportLoadResult`.
async fn result(
    State(state): State<WebState>,
    account: BasicUser,
    path: Result<Path<String>, PathRejection>,
    AdapterJson(ResultRequest(body)): AdapterJson<ResultRequest>,
) -> Result<Response, WebError> {
    let request_id = path_request_id(path)?;
    let reported = ReportLoadResult::new(state.identity().app().clone())
        .execute(
            account.user(),
            account.meta(),
            ReportLoadResultInput { request_id, body },
        )
        .await?;
    answer(&reported, account.meta().request_id())
}

/// Write the answer. A request with a result always holds its stored outcome, so a missing value
/// or a fault of the text is a defect.
fn answer(reported: &LoadRequestRow, request_id: RequestId) -> Result<Response, WebError> {
    let internal = || WebError::Internal { request_id };
    let stored = reported.outcome.ok_or_else(internal)?;
    let text = serde_json::to_string(&ResultAnswer::from(stored)).map_err(|_fault| internal())?;
    let headers = [
        (CONTENT_TYPE, HeaderValue::from_static("application/json")),
        (CACHE_CONTROL, HeaderValue::from_static("no-store")),
    ];
    Ok((StatusCode::OK, headers, text).into_response())
}
