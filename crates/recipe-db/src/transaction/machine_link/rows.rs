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
