//! Row image of `load_request` (`data-model.md` sections 3.20 and 10, ADR-0005).
//!
//! The keys are the SQL columns, so the image of this adapter equals the image of the database
//! adapter. An empty column is an explicit `null`.

use std::fmt::Display;

use recipe_domain::timestamp::Timestamp;
use serde_json::Value;

use crate::memory::MemoryState;
use crate::memory::images::{object, optional_time, time_value};
use crate::ports::{LoadRequestRow, LoadResultBody, RowImage, StoredOutcome};

/// Return the text of a value, or `null` for no value.
fn optional_text(value: Option<impl Display>) -> Value {
    value.map_or(Value::Null, |value| Value::String(value.to_string()))
}

/// Return the `updated_at` of a row: the stored time, or `requested_at` for a row that no write changed.
pub(super) fn updated_at(state: &MemoryState, row: &LoadRequestRow) -> Timestamp {
    state
        .load_request_updated
        .get(&row.id)
        .copied()
        .unwrap_or(row.requested_at)
}

/// Return the five `received_*` and `vendor_code` columns of the parsed body.
fn received_columns(received: Option<&LoadResultBody>) -> Vec<(&'static str, Value)> {
    let (outcome, sha, reason, written, vendor) = match received {
        None => (None, None, None, None, None),
        Some(LoadResultBody::Succeeded { content_sha256 }) => (
            Some("succeeded"),
            Some(content_sha256.to_string()),
            None,
            None,
            None,
        ),
        Some(LoadResultBody::Failed {
            reason,
            written,
            vendor_code,
        }) => (
            Some("failed"),
            None,
            Some(reason.as_str()),
            Some(written.as_str()),
            vendor_code.map(|code| code.as_i64()),
        ),
    };
    vec![
        ("received_outcome", optional_text(outcome)),
        ("received_sha256", optional_text(sha)),
        ("received_reason", optional_text(reason)),
        ("received_written", optional_text(written)),
        ("vendor_code", vendor.map_or(Value::Null, Value::from)),
    ]
}

/// Return the columns `reason` and `written` of the stored outcome.
fn outcome_columns(outcome: Option<&StoredOutcome>) -> Vec<(&'static str, Value)> {
    let (reason, written) = match outcome {
        Some(StoredOutcome::Failed { reason, written }) => {
            (Some(reason.as_str()), Some(written.as_str()))
        }
        Some(StoredOutcome::Succeeded) | None => (None, None),
    };
    vec![
        ("reason", optional_text(reason)),
        ("written", optional_text(written)),
    ]
}

/// Return the image of a `load_request` row. `created_at` equals `requested_at`, because both come from one `now()`.
pub(super) fn request_image(state: &MemoryState, row: &LoadRequestRow) -> RowImage {
    let mut pairs = vec![
        ("id", Value::String(row.id.to_string())),
        ("machine_id", Value::String(row.machine.to_string())),
        ("recipe_version_id", Value::String(row.version.to_string())),
        (
            "content_sha256",
            Value::String(row.content_sha256.to_string()),
        ),
        ("requested_by", Value::String(row.requested_by.to_string())),
        ("requested_at", time_value(row.requested_at)),
        ("claim_deadline", time_value(row.claim_deadline)),
        ("state", Value::String(row.state.to_string())),
        ("claimed_by", optional_text(row.claimed_by)),
        ("claimed_at", optional_time(row.claimed_at)),
        ("result_deadline", optional_time(row.result_deadline)),
        ("ended_at", optional_time(row.ended_at)),
        ("released_by", optional_text(row.released_by)),
        ("released_at", optional_time(row.released_at)),
        ("reported_at", optional_time(row.reported_at)),
    ];
    pairs.extend(received_columns(row.received.as_ref()));
    pairs.extend(outcome_columns(row.outcome.as_ref()));
    pairs.push(("created_at", time_value(row.requested_at)));
    pairs.push(("updated_at", time_value(updated_at(state, row))));
    RowImage::new(object(pairs))
}
