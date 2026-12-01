//! The two connection routes of the transfer client (`api.md` sections 2.7 and 6.5, ADR-0154 (j),
//! ADR-0232, design D8).
//!
//! The route v1 and the route v2 share one use case and one body writer. The schema decides the
//! `schema_version`, the field `comm_mode`, and the S7 fields. Each route gives the PLC connection record of one machine with its plain password. It is the only
//! answer that holds the password (ADR-0154 (h)). The use case commits the audit entry first, so
//! the handler builds the body only after the commit. Every error goes to the error layer, which
//! answers JSON on these paths (ADR-0053) and never holds the password.

use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use recipe_app::error::{AppError, Missing};
use recipe_app::export::{
    ConnectionSchema, ExportPlcConnection, ExportPlcConnectionInput, ExportedPlcConnection,
};
use recipe_domain::export::ExportError;
use recipe_domain::plant::{CommMode, DataBlockNumber, PlcConnection};
use recipe_domain::recipe::ReferenceNumber;
use serde::{Deserialize, Serialize};

use super::super::path_values::{path_code, reference};
use crate::basic_auth::BasicUser;
use crate::error::WebError;
use crate::state::WebState;

/// The query string of the route. The route needs only the value `recipe`.
///
/// The struct keeps the value as text, so a missing value, a malformed value, and an unknown key
/// give the same answer (`404 E-WEB-005`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ConnectionQuery {
    recipe: Option<String>,
}

/// The body of the connection document, in the field order of `api.md` sections 6.5 and 6.5.1.
///
/// The type solves one problem: the document must carry the password and must still never reach
/// `Debug` or a log line. It borrows the password text from the use case result, has no `Debug`,
/// and lives only inside [`write_document`]. The parameter `C` is the object `connection` of the
/// version, because v1 and v2 differ in the field order of that object.
#[derive(Serialize)]
struct Document<'a, C> {
    schema_version: &'static str,
    machine: MachineBody,
    recipe: RecipeBody<'a>,
    row_version: i64,
    connection: C,
}

/// The object `machine` of the document.
#[derive(Serialize)]
struct MachineBody {
    code: String,
    plc_platform: String,
}

/// The object `recipe` of the document.
#[derive(Serialize)]
struct RecipeBody<'a> {
    reference_number: &'a str,
}

/// The object `connection` of the document v1.
///
/// A field that belongs to another platform or to credentials is absent and never `null`
/// (`api.md` section 6.5).
#[derive(Serialize)]
struct ConnectionBody<'a> {
    host: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    rack: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slot: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    db_number: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    comm_mode: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    login: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    password: Option<&'a str>,
}

/// The object `connection` of the document v2, in the field order of `api.md` section 6.5.1.
///
/// The field `comm_mode` is always present and comes second. Every other optional field is absent
/// and never `null`.
#[derive(Serialize)]
struct ConnectionBodyV2<'a> {
    host: &'a str,
    comm_mode: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    rack: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slot: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    db_number: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    login: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    password: Option<&'a str>,
}

/// Build the object `connection` of the document v1 from the record and the opened password.
///
/// An S7 record holds the rack, the slot, and the data block number. Any other record holds the
/// port, the address, and the mode. The document v1 never holds a record in a new mode, because
/// the use case refuses it first.
fn connection_body_v1<'a>(
    exported: &'a ExportedPlcConnection,
    password: Option<&'a str>,
) -> ConnectionBody<'a> {
    match &exported.connection {
        PlcConnection::S7Comm { host, rack, slot } => ConnectionBody {
            host: host.as_str(),
            rack: Some(rack.value()),
            slot: Some(slot.value()),
            db_number: exported.db_number.map(DataBlockNumber::value),
            port: None,
            address: None,
            comm_mode: None,
            login: None,
            password: None,
        },
        PlcConnection::Endpoint {
            host,
            port,
            address,
            mode,
            login,
        } => ConnectionBody {
            host: host.as_str(),
            rack: None,
            slot: None,
            db_number: None,
            port: Some(port.value()),
            address: Some(address.as_str()),
            comm_mode: Some(mode.as_str()),
            login: login.as_ref().map(|login| login.as_str()),
            password,
        },
    }
}

/// Build the object `connection` of the document v2 from the record and the opened password.
///
/// The field `comm_mode` is always present. The data block number is present on every S7
/// record, in every mode (design D8, owner decision 14). The rack and the slot are present only
/// with `S7Comm`. The port and the address are present with every other mode.
fn connection_body_v2<'a>(
    exported: &'a ExportedPlcConnection,
    password: Option<&'a str>,
) -> ConnectionBodyV2<'a> {
    let db_number = exported.db_number.map(DataBlockNumber::value);
    match &exported.connection {
        PlcConnection::S7Comm { host, rack, slot } => ConnectionBodyV2 {
            host: host.as_str(),
            comm_mode: CommMode::S7Comm.as_str(),
            rack: Some(rack.value()),
            slot: Some(slot.value()),
            db_number,
            port: None,
            address: None,
            login: None,
            password: None,
        },
        PlcConnection::Endpoint {
            host,
            port,
            address,
            mode,
            login,
        } => ConnectionBodyV2 {
            host: host.as_str(),
            comm_mode: mode.as_str(),
            rack: None,
            slot: None,
            db_number,
            port: Some(port.value()),
            address: Some(address.as_str()),
            login: login.as_ref().map(|login| login.as_str()),
            password,
        },
    }
}

/// Write the document of `schema` around the object `connection` as pretty JSON.
///
/// # Errors
///
/// Returns `E-EXP-004` (`ExportError::Serialize`) when `serde_json` fails.
fn write_with<C: Serialize>(
    exported: &ExportedPlcConnection,
    schema: ConnectionSchema,
    connection: C,
) -> Result<Vec<u8>, ExportError> {
    let document = Document {
        schema_version: schema.as_str(),
        machine: MachineBody {
            code: exported.code.to_string(),
            plc_platform: exported.platform.to_string(),
        },
        recipe: RecipeBody {
            reference_number: exported.recipe.as_str(),
        },
        row_version: exported.row_version,
        connection,
    };
    Ok(serde_json::to_vec_pretty(&document)?)
}

/// Write the connection document of `exported` as pretty JSON, in the version of `schema`.
///
/// # Errors
///
/// Returns `E-EXP-004` (`ExportError::Serialize`) when `serde_json` fails.
fn write_document(
    exported: &ExportedPlcConnection,
    schema: ConnectionSchema,
) -> Result<Vec<u8>, ExportError> {
    let password = exported.password.as_ref().map(|password| password.expose());
    match schema {
        ConnectionSchema::V1 => {
            write_with(exported, schema, connection_body_v1(exported, password))
        }
        ConnectionSchema::V2 => {
            write_with(exported, schema, connection_body_v2(exported, password))
        }
    }
}

/// Read the query value `recipe`.
///
/// # Errors
///
/// Returns `404 E-WEB-005` when the query string is bad, the value is missing, or the value is not
/// a reference number. The answer holds no typed text.
fn recipe_value(
    query: Result<Query<ConnectionQuery>, QueryRejection>,
) -> Result<ReferenceNumber, WebError> {
    let malformed = || {
        WebError::App(AppError::NotFound {
            entity: Missing::MalformedRecipe,
        })
    };
    let Query(values) = query.map_err(|_rejection| malformed())?;
    let text = values.recipe.ok_or_else(malformed)?;
    reference(&text)
}

/// Serve the connection document of `schema`: run the use case and write the body.
async fn serve(
    state: WebState,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<ConnectionQuery>, QueryRejection>,
    account: BasicUser,
    schema: ConnectionSchema,
) -> Result<Response, WebError> {
    let code = path_code(path)?;
    let recipe = recipe_value(query)?;
    let cipher = state.credential_cipher().ok_or(WebError::Internal {
        request_id: account.meta().request_id(),
    })?;
    let exported = ExportPlcConnection::new(state.identity().app().clone(), cipher)
        .execute_with_schema(
            schema,
            account.user(),
            account.meta(),
            ExportPlcConnectionInput { code, recipe },
        )
        .await?;
    let body = write_document(&exported, schema).map_err(AppError::from)?;
    let headers = [
        (CONTENT_TYPE, HeaderValue::from_static("application/json")),
        (CACHE_CONTROL, HeaderValue::from_static("no-store")),
    ];
    Ok((StatusCode::OK, headers, body).into_response())
}

/// `GET /export/v1/machines/{code}/connection?recipe={ref}`: send the connection record of the
/// machine with its password, as the document v1.
///
/// A record in a mode that only the document v2 holds gives `409 E-PLT-056`.
pub(super) async fn connection(
    State(state): State<WebState>,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<ConnectionQuery>, QueryRejection>,
    account: BasicUser,
) -> Result<Response, WebError> {
    serve(state, path, query, account, ConnectionSchema::V1).await
}

/// `GET /export/v2/machines/{code}/connection?recipe={ref}`: send the connection record of the
/// machine with its password, as the document v2. The document v2 holds every record.
pub(super) async fn connection_v2(
    State(state): State<WebState>,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<ConnectionQuery>, QueryRejection>,
    account: BasicUser,
) -> Result<Response, WebError> {
    serve(state, path, query, account, ConnectionSchema::V2).await
}
