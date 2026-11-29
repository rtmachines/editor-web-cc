//! The columns of a `load_request` row and their decoding (`data-model.md` section 3.20).

use recipe_app::error::StorageError;
use recipe_app::ports::{LoadRequestRow, LoadResultBody, StoredOutcome};
use recipe_domain::export::Sha256;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{
    LoadFailureReason, LoadRequestId, LoadRequestState, VendorCode, WrittenExtent,
};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeVersionId;
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use sqlx::Row as _;
use sqlx::postgres::PgRow;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::corrupt;

/// The table of this module, for the errors of a corrupt row.
pub(super) const TABLE: &str = "load_request";

/// Write the columns that `RequestRecord` decodes, without a table alias.
macro_rules! columns {
    () => {
        "id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
         claim_deadline, state, claimed_by, claimed_at, result_deadline, ended_at, released_by, \
         released_at, reported_at, received_outcome, received_sha256, received_reason, \
         received_written, vendor_code, reason, written"
    };
}
pub(super) use columns;

/// Write the columns of `RequestRecord` of the table alias `$alias`, each renamed with `$prefix`.
///
/// A statement that returns several requests in one row needs distinct names. The reader
/// `RequestRecord::from_prefixed` takes them back.
macro_rules! prefixed_columns {
    ($alias:literal, $prefix:literal) => {
        concat!(
            $alias,
            ".id AS ",
            $prefix,
            "id, ",
            $alias,
            ".machine_id AS ",
            $prefix,
            "machine_id, ",
            $alias,
            ".recipe_version_id AS ",
            $prefix,
            "recipe_version_id, ",
            $alias,
            ".content_sha256 AS ",
            $prefix,
            "content_sha256, ",
            $alias,
            ".requested_by AS ",
            $prefix,
            "requested_by, ",
            $alias,
            ".requested_at AS ",
            $prefix,
            "requested_at, ",
            $alias,
            ".claim_deadline AS ",
            $prefix,
            "claim_deadline, ",
            $alias,
            ".state AS ",
            $prefix,
            "state, ",
            $alias,
            ".claimed_by AS ",
            $prefix,
            "claimed_by, ",
            $alias,
            ".claimed_at AS ",
            $prefix,
            "claimed_at, ",
            $alias,
            ".result_deadline AS ",
            $prefix,
            "result_deadline, ",
            $alias,
            ".ended_at AS ",
            $prefix,
            "ended_at, ",
            $alias,
            ".released_by AS ",
            $prefix,
            "released_by, ",
            $alias,
            ".released_at AS ",
            $prefix,
            "released_at, ",
            $alias,
            ".reported_at AS ",
            $prefix,
            "reported_at, ",
            $alias,
            ".received_outcome AS ",
            $prefix,
            "received_outcome, ",
            $alias,
            ".received_sha256 AS ",
            $prefix,
            "received_sha256, ",
            $alias,
            ".received_reason AS ",
            $prefix,
            "received_reason, ",
            $alias,
            ".received_written AS ",
            $prefix,
            "received_written, ",
            $alias,
            ".vendor_code AS ",
            $prefix,
            "vendor_code, ",
            $alias,
            ".reason AS ",
            $prefix,
            "reason, ",
            $alias,
            ".written AS ",
            $prefix,
            "written"
        )
    };
}
pub(super) use prefixed_columns;

/// The stored columns of a request, as the statements return them.
#[derive(sqlx::FromRow)]
pub(super) struct RequestRecord {
    id: Uuid,
    machine_id: Uuid,
    recipe_version_id: Uuid,
    content_sha256: String,
    requested_by: Uuid,
    requested_at: OffsetDateTime,
    claim_deadline: OffsetDateTime,
    state: String,
    claimed_by: Option<Uuid>,
    claimed_at: Option<OffsetDateTime>,
    result_deadline: Option<OffsetDateTime>,
    ended_at: Option<OffsetDateTime>,
    released_by: Option<Uuid>,
    released_at: Option<OffsetDateTime>,
    reported_at: Option<OffsetDateTime>,
    received_outcome: Option<String>,
    received_sha256: Option<String>,
    received_reason: Option<String>,
    received_written: Option<String>,
    vendor_code: Option<i64>,
    reason: Option<String>,
    written: Option<String>,
}

/// A request with the image of its row, from `to_jsonb` (`data-model.md` section 10).
#[derive(sqlx::FromRow)]
pub(super) struct ImageRecord {
    #[sqlx(flatten)]
    pub(super) record: RequestRecord,
    pub(super) image: Value,
}

/// Parse a hash column.
fn sha256(text: &str) -> Result<Sha256, StorageError> {
    Sha256::parse(text).map_err(|error| corrupt(TABLE, error))
}

/// Return the text of a column that the state of the row requires.
fn required<'a>(value: Option<&'a str>, column: &str) -> Result<&'a str, StorageError> {
    value.ok_or_else(|| corrupt(TABLE, format!("the column {column} is empty")))
}

/// Build the parsed body of the first result from the five `received_*` columns.
fn received_body(record: &RequestRecord) -> Result<Option<LoadResultBody>, StorageError> {
    let Some(outcome) = record.received_outcome.as_deref() else {
        return Ok(None);
    };
    match outcome {
        "succeeded" => {
            let hash = required(record.received_sha256.as_deref(), "received_sha256")?;
            Ok(Some(LoadResultBody::Succeeded {
                content_sha256: sha256(hash)?,
            }))
        }
        "failed" => {
            let reason = required(record.received_reason.as_deref(), "received_reason")?;
            let written = required(record.received_written.as_deref(), "received_written")?;
            Ok(Some(LoadResultBody::Failed {
                reason: LoadFailureReason::parse(reason).map_err(|error| corrupt(TABLE, error))?,
                written: WrittenExtent::parse(written).map_err(|error| corrupt(TABLE, error))?,
                vendor_code: record
                    .vendor_code
                    .map(|code| VendorCode::parse(i128::from(code)))
                    .transpose()
                    .map_err(|error| corrupt(TABLE, error))?,
            }))
        }
        other => Err(corrupt(
            TABLE,
            format!("the received outcome {other} is unknown"),
        )),
    }
}

/// Build the stored outcome. Only the states `succeeded` and `failed` have one.
fn stored_outcome(
    state: LoadRequestState,
    record: &RequestRecord,
) -> Result<Option<StoredOutcome>, StorageError> {
    match state {
        LoadRequestState::Succeeded => Ok(Some(StoredOutcome::Succeeded)),
        LoadRequestState::Failed => {
            let reason = required(record.reason.as_deref(), "reason")?;
            let written = required(record.written.as_deref(), "written")?;
            Ok(Some(StoredOutcome::Failed {
                reason: LoadFailureReason::from_stored(reason)
                    .map_err(|error| corrupt(TABLE, error))?,
                written: WrittenExtent::parse(written).map_err(|error| corrupt(TABLE, error))?,
            }))
        }
        _ => Ok(None),
    }
}

impl RequestRecord {
    /// Read the request of the columns that `prefixed_columns!` wrote with `prefix`.
    ///
    /// An outer join that finds no request gives `NULL` in `id`, and the result is `None`.
    pub(super) fn from_prefixed(row: &PgRow, prefix: &str) -> Result<Option<Self>, sqlx::Error> {
        let column = |name: &str| format!("{prefix}{name}");
        let Some(id) = row.try_get::<Option<Uuid>, _>(column("id").as_str())? else {
            return Ok(None);
        };
        Ok(Some(Self {
            id,
            machine_id: row.try_get(column("machine_id").as_str())?,
            recipe_version_id: row.try_get(column("recipe_version_id").as_str())?,
            content_sha256: row.try_get(column("content_sha256").as_str())?,
            requested_by: row.try_get(column("requested_by").as_str())?,
            requested_at: row.try_get(column("requested_at").as_str())?,
            claim_deadline: row.try_get(column("claim_deadline").as_str())?,
            state: row.try_get(column("state").as_str())?,
            claimed_by: row.try_get(column("claimed_by").as_str())?,
            claimed_at: row.try_get(column("claimed_at").as_str())?,
            result_deadline: row.try_get(column("result_deadline").as_str())?,
            ended_at: row.try_get(column("ended_at").as_str())?,
            released_by: row.try_get(column("released_by").as_str())?,
            released_at: row.try_get(column("released_at").as_str())?,
            reported_at: row.try_get(column("reported_at").as_str())?,
            received_outcome: row.try_get(column("received_outcome").as_str())?,
            received_sha256: row.try_get(column("received_sha256").as_str())?,
            received_reason: row.try_get(column("received_reason").as_str())?,
            received_written: row.try_get(column("received_written").as_str())?,
            vendor_code: row.try_get(column("vendor_code").as_str())?,
            reason: row.try_get(column("reason").as_str())?,
            written: row.try_get(column("written").as_str())?,
        }))
    }

    /// Build the row of the port. The domain parsers check each column again.
    pub(super) fn into_row(self) -> Result<LoadRequestRow, StorageError> {
        let state = LoadRequestState::parse(&self.state).map_err(|error| corrupt(TABLE, error))?;
        let received = received_body(&self)?;
        let outcome = stored_outcome(state, &self)?;
        Ok(LoadRequestRow {
            id: LoadRequestId::from(self.id),
            machine: MachineId::from(self.machine_id),
            version: RecipeVersionId::from(self.recipe_version_id),
            content_sha256: sha256(&self.content_sha256)?,
            requested_by: UserId::from(self.requested_by),
            requested_at: Timestamp::from(self.requested_at),
            claim_deadline: Timestamp::from(self.claim_deadline),
            state,
            claimed_by: self.claimed_by.map(UserId::from),
            claimed_at: self.claimed_at.map(Timestamp::from),
            result_deadline: self.result_deadline.map(Timestamp::from),
            ended_at: self.ended_at.map(Timestamp::from),
            released_by: self.released_by.map(UserId::from),
            released_at: self.released_at.map(Timestamp::from),
            reported_at: self.reported_at.map(Timestamp::from),
            received,
            outcome,
        })
    }
}
