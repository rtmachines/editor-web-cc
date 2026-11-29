//! The statement of the result of a load request (task 5.7, `data-model.md` sections 3.20 and 6, design D6).
//!
//! The statement runs on the connection of the open transaction. The caller holds `load_request FOR UPDATE`
//! and takes no `machine` lock (ADR-0227).

use recipe_app::error::StorageError;
use recipe_app::ports::{LoadResultBody, RowImage, StoredOutcome};
use recipe_domain::machine_link::LoadRequestId;
use sqlx::PgConnection;

use super::rows::TABLE;
use crate::error::{map_error, missing_row};

/// The first result of a request. The time of the transaction gives `reported_at`.
///
/// The statement writes the received body and the stored outcome. It moves the state from `claimed`
/// or `released` to `succeeded` or `failed`, and it keeps `released_by` and `released_at`. The trigger
/// `load_request_transition` checks the old state and the pairs of columns.
const RECORD_RESULT: &str = "\
UPDATE load_request \
SET state = $2, reported_at = now(), received_outcome = $3, received_sha256 = $4, \
    received_reason = $5, received_written = $6, vendor_code = $7, reason = $8, written = $9 \
WHERE id = $1 RETURNING to_jsonb(load_request)";

/// The columns of the received body, as the statement binds them.
struct ReceivedColumns {
    outcome: &'static str,
    sha256: Option<String>,
    reason: Option<&'static str>,
    written: Option<&'static str>,
    vendor_code: Option<i64>,
}

/// The columns of the stored outcome, as the statement binds them.
struct OutcomeColumns {
    state: &'static str,
    reason: Option<&'static str>,
    written: Option<&'static str>,
}

/// Split the parsed body into the five `received_*` and `vendor_code` columns.
fn received_columns(received: &LoadResultBody) -> ReceivedColumns {
    match received {
        LoadResultBody::Succeeded { content_sha256 } => ReceivedColumns {
            outcome: "succeeded",
            sha256: Some(content_sha256.to_string()),
            reason: None,
            written: None,
            vendor_code: None,
        },
        LoadResultBody::Failed {
            reason,
            written,
            vendor_code,
        } => ReceivedColumns {
            outcome: "failed",
            sha256: None,
            reason: Some(reason.as_str()),
            written: Some(written.as_str()),
            vendor_code: vendor_code.map(|code| code.as_i64()),
        },
    }
}

/// Split the stored outcome into the new state and the columns `reason` and `written`.
fn outcome_columns(stored: &StoredOutcome) -> OutcomeColumns {
    match stored {
        StoredOutcome::Succeeded => OutcomeColumns {
            state: "succeeded",
            reason: None,
            written: None,
        },
        StoredOutcome::Failed { reason, written } => OutcomeColumns {
            state: "failed",
            reason: Some(reason.as_str()),
            written: Some(written.as_str()),
        },
    }
}

/// Store the first result of a request and return the image after the change.
pub(super) async fn record(
    connection: &mut PgConnection,
    id: LoadRequestId,
    received: &LoadResultBody,
    stored: &StoredOutcome,
) -> Result<RowImage, StorageError> {
    let body = received_columns(received);
    let outcome = outcome_columns(stored);
    let image: Option<serde_json::Value> = sqlx::query_scalar(RECORD_RESULT)
        .bind(*id.as_uuid())
        .bind(outcome.state)
        .bind(body.outcome)
        .bind(body.sha256)
        .bind(body.reason)
        .bind(body.written)
        .bind(body.vendor_code)
        .bind(outcome.reason)
        .bind(outcome.written)
        .fetch_optional(connection)
        .await
        .map_err(map_error)?;
    image.map(RowImage::new).ok_or_else(|| missing_row(TABLE))
}
