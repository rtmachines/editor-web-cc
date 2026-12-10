//! `POST /adapter/v1/reports`: the status report of an adapter (design D4 and D5, ADR-0227 (q)
//! to (u), `api.md` section 10.4).
//!
//! The row has the class `Access::Adapter`. The layer `adapter_basic_layer` has already checked
//! the header when the handler runs, so the handler takes the account from the extractor
//! `BasicUser`. The use case `ReportMachineState` checks the permission and the entry list. It
//! writes the link state through `MachineLinkStore` and writes no audit entry.

use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use recipe_app::auth::Operation;
use recipe_app::machine_link::{ReportMachineState, ReportMachineStateInput};
use recipe_app::ports::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, LoadedRecipe, OpenRequest, StatusEntry,
};
use recipe_domain::audit::RequestId;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::machine_link::{AdapterRunId, LoadRequestId, MachineState, ReportSeq};
use recipe_domain::plant::MachineCode;
use recipe_domain::recipe::ReferenceNumber;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

use crate::adapter_json_body::{AdapterJson, Object};
use crate::basic_auth::BasicUser;
use crate::error::WebError;
use crate::routes::{Access, RouteEntry};
use crate::state::WebState;

/// The path of the report route.
const REPORTS_PATH: &str = "/adapter/v1/reports";
/// The length of the canonical text of a UUID: 32 digits and four hyphens.
const UUID_TEXT_LENGTH: usize = 36;
/// The largest version number: `i32::MAX` (`api.md` section 10.4).
const VERSION_MAX: i128 = 2_147_483_647;
/// The message of a value outside its grammar. The path of the fault names the field, so the
/// message holds nothing that the client sent. It starts with neither of the two serde prefixes
/// that `adapter_json_body` reads.
pub(super) const BAD_VALUE: &str = "a value outside its grammar";

/// Return the row of the report route.
pub(super) fn rows() -> Vec<RouteEntry> {
    vec![RouteEntry {
        method: Method::POST,
        path: REPORTS_PATH,
        access: Access::Adapter(Operation::ReportMachineState),
        handler: post(report),
    }]
}

/// The body of a status report (`api.md` section 10.4).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportBody {
    #[serde(deserialize_with = "run_id")]
    run_id: AdapterRunId,
    #[serde(deserialize_with = "seq")]
    seq: ReportSeq,
    /// The list can be empty here. The use case gives `E-LNK-010` for it.
    machines: Vec<Object<EntryBody>>,
}

/// One entry of the report. `loaded` and `claim` are required and can be `null`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryBody {
    #[serde(deserialize_with = "machine_code")]
    code: MachineCode,
    #[serde(deserialize_with = "machine_state")]
    state: MachineState,
    #[serde(deserialize_with = "loaded")]
    loaded: Option<LoadedBody>,
    #[serde(deserialize_with = "claim")]
    claim: Option<LoadRequestId>,
}

/// The recipe that the adapter reports as loaded.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoadedBody {
    #[serde(deserialize_with = "reference_number")]
    reference_number: ReferenceNumber,
    #[serde(deserialize_with = "version")]
    version: u32,
    #[serde(deserialize_with = "content_sha256")]
    content_sha256: Sha256,
}

/// Read a text and parse it into a value object. A refusal is a data fault of the field.
pub(super) fn parsed_text<'de, D, T, E>(
    deserializer: D,
    parse: impl FnOnce(&str) -> Result<T, E>,
) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
{
    let text = String::deserialize(deserializer)?;
    parse(&text).map_err(|_refusal| D::Error::custom(BAD_VALUE))
}

/// Tell whether a text is a UUID in its canonical form: lower case and with hyphens
/// (`api.md` section 10.4). The parser of the UUID also reads other forms.
fn is_canonical_uuid(text: &str) -> bool {
    text.len() == UUID_TEXT_LENGTH && !text.bytes().any(|byte| byte.is_ascii_uppercase())
}

/// Read a canonical UUID text and parse it into a value object.
fn canonical_uuid<'de, D, T, E>(
    deserializer: D,
    parse: impl FnOnce(&str) -> Result<T, E>,
) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
{
    parsed_text(deserializer, |text| {
        if is_canonical_uuid(text) {
            parse(text).map_err(|_refusal| ())
        } else {
            Err(())
        }
    })
}

fn run_id<'de, D: Deserializer<'de>>(deserializer: D) -> Result<AdapterRunId, D::Error> {
    canonical_uuid(deserializer, AdapterRunId::parse)
}

/// Read a JSON number as an integer that can exceed `i64`.
///
/// With the feature `arbitrary_precision`, `serde_json::Number` also reads the object
/// `{"$serde_json::private::Number": "7"}` as a number. The function reads the raw text of the
/// value instead and accepts only a text that starts with `-` or a digit. A number with a
/// fraction or an exponent is no integer and is a value outside its grammar. The refusal is a
/// data fault, so the path of the fault names the field.
pub(super) fn integer<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i128, D::Error> {
    let raw = Box::<RawValue>::deserialize(deserializer)?;
    let text = raw.get();
    if !text.starts_with(|first: char| first == '-' || first.is_ascii_digit()) {
        return Err(D::Error::custom(BAD_VALUE));
    }
    text.parse::<i128>()
        .map_err(|_refusal| D::Error::custom(BAD_VALUE))
}

fn seq<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ReportSeq, D::Error> {
    let value = integer(deserializer)?;
    ReportSeq::parse(value).map_err(|_refusal| D::Error::custom(BAD_VALUE))
}

fn machine_code<'de, D: Deserializer<'de>>(deserializer: D) -> Result<MachineCode, D::Error> {
    parsed_text(deserializer, MachineCode::parse)
}

fn machine_state<'de, D: Deserializer<'de>>(deserializer: D) -> Result<MachineState, D::Error> {
    parsed_text(deserializer, MachineState::parse)
}

fn reference_number<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<ReferenceNumber, D::Error> {
    parsed_text(deserializer, ReferenceNumber::parse)
}

pub(super) fn content_sha256<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Sha256, D::Error> {
    parsed_text(deserializer, Sha256::parse)
}

/// Read a version number from 1 to `i32::MAX`.
fn version<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    let value = integer(deserializer)?;
    if !(1..=VERSION_MAX).contains(&value) {
        return Err(D::Error::custom(BAD_VALUE));
    }
    u32::try_from(value).map_err(|_overflow| D::Error::custom(BAD_VALUE))
}

/// Read `loaded`. The field is required, so the function has no default for a missing key.
fn loaded<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<LoadedBody>, D::Error> {
    Option::<Object<LoadedBody>>::deserialize(deserializer).map(|loaded| loaded.map(|body| body.0))
}

/// Read `claim`. The field is required, so the function has no default for a missing key.
fn claim<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<LoadRequestId>, D::Error> {
    Option::<CanonicalClaim>::deserialize(deserializer).map(|claim| claim.map(|id| id.0))
}

/// The `claim` text of an entry: a canonical UUID of a load request.
struct CanonicalClaim(LoadRequestId);

impl<'de> Deserialize<'de> for CanonicalClaim {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        canonical_uuid(deserializer, LoadRequestId::parse).map(Self)
    }
}

impl From<EntryBody> for StatusEntry {
    fn from(entry: EntryBody) -> Self {
        Self {
            machine: entry.code,
            state: entry.state,
            loaded: entry.loaded.map(|loaded| LoadedRecipe {
                reference: loaded.reference_number,
                version: loaded.version,
                content_sha256: loaded.content_sha256,
            }),
            claim: entry.claim,
        }
    }
}

/// A load request in an answer (`api.md` section 10.5).
#[derive(Serialize)]
pub(super) struct LoadRequestAnswer {
    request_id: String,
    machine_code: String,
    reference_number: String,
    version: u32,
    content_sha256: String,
    document: String,
}

impl From<&OpenRequest> for LoadRequestAnswer {
    fn from(request: &OpenRequest) -> Self {
        Self {
            request_id: request.id.to_string(),
            machine_code: request.machine.to_string(),
            reference_number: request.reference.to_string(),
            version: request.version,
            content_sha256: request.content_sha256.to_string(),
            document: format!(
                "/export/v1/machines/{}/recipes/{}/approved",
                request.machine, request.reference
            ),
        }
    }
}

/// The result of one entry. A field that the entry does not hold is absent, not `null`.
#[derive(Serialize)]
#[serde(untagged)]
enum EntryAnswer {
    /// An applied entry. `entry_result` is `null`.
    Applied {
        machine_code: String,
        entry_result: (),
        pending: Option<Box<LoadRequestAnswer>>,
        claimed: Option<Box<LoadRequestAnswer>>,
        claim_lost: Option<String>,
    },
    /// A refused entry of a live machine. The server read `claim_lost` and wrote nothing.
    Refused {
        machine_code: String,
        entry_result: &'static str,
        claim_lost: Option<String>,
    },
    /// An unknown or archived machine.
    Missing {
        machine_code: String,
        entry_result: &'static str,
    },
}

/// The answer of a status report.
#[derive(Serialize)]
struct ReportAnswer {
    machines: Vec<EntryAnswer>,
}

impl From<&EntryOutcome> for EntryAnswer {
    fn from(outcome: &EntryOutcome) -> Self {
        let machine_code = outcome.machine.to_string();
        match &outcome.result {
            EntryResult::Applied {
                pending,
                claimed,
                claim_lost,
            } => Self::Applied {
                machine_code,
                entry_result: (),
                pending: pending.as_ref().map(|open| Box::new(open.into())),
                claimed: claimed.as_ref().map(|open| Box::new(open.into())),
                claim_lost: claim_lost.map(|id| id.to_string()),
            },
            EntryResult::Refused { reason, claim_lost } => {
                let entry_result = refusal_code(*reason).as_str();
                match reason {
                    EntryRefusal::UnknownMachine | EntryRefusal::ArchivedMachine => Self::Missing {
                        machine_code,
                        entry_result,
                    },
                    EntryRefusal::StaleSeq | EntryRefusal::OtherRun => Self::Refused {
                        machine_code,
                        entry_result,
                        claim_lost: claim_lost.map(|id| id.to_string()),
                    },
                }
            }
        }
    }
}

/// Return the error code that an entry refusal has in the answer (`api.md` section 10.4).
const fn refusal_code(reason: EntryRefusal) -> ErrorCode {
    match reason {
        EntryRefusal::UnknownMachine => ErrorCode::PLT_019,
        EntryRefusal::ArchivedMachine => ErrorCode::PLT_010,
        EntryRefusal::StaleSeq => ErrorCode::LNK_012,
        EntryRefusal::OtherRun => ErrorCode::LNK_016,
    }
}

/// `POST /adapter/v1/reports`: apply a status report and answer one result per entry.
///
/// # Errors
///
/// Returns `E-WEB-010` when the state has no store of the link state. Returns the errors of the
/// extractor `AdapterJson` and of the use case `ReportMachineState`.
async fn report(
    State(state): State<WebState>,
    account: BasicUser,
    AdapterJson(body): AdapterJson<ReportBody>,
) -> Result<Response, WebError> {
    let request_id = account.meta().request_id();
    let store = state
        .machine_link_store()
        .ok_or(WebError::Internal { request_id })?;
    let input = ReportMachineStateInput {
        run_id: body.run_id,
        seq: body.seq,
        entries: body
            .machines
            .into_iter()
            .map(|entry| StatusEntry::from(entry.0))
            .collect(),
    };
    let outcomes =
        ReportMachineState::new(state.identity().app().clone(), store, LinkPolicy::default())
            .execute(account.user(), account.meta(), input)
            .await?;
    answer(&outcomes, request_id)
}

/// Write the answer. The type `ReportAnswer` always serializes, so a fault is a defect.
fn answer(outcomes: &[EntryOutcome], request_id: RequestId) -> Result<Response, WebError> {
    let answer = ReportAnswer {
        machines: outcomes.iter().map(EntryAnswer::from).collect(),
    };
    let text =
        serde_json::to_string(&answer).map_err(|_fault| WebError::Internal { request_id })?;
    let headers = [
        (CONTENT_TYPE, HeaderValue::from_static("application/json")),
        (CACHE_CONTROL, HeaderValue::from_static("no-store")),
    ];
    Ok((StatusCode::OK, headers, text).into_response())
}
