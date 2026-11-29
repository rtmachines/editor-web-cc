//! The trigger `load_request_transition` for the in-memory rows (`data-model.md` section 4.16).
//!
//! The function solves one problem: the database refuses a change of a `load_request` row that
//! breaks a rule of the table, so the memory adapter must refuse the same change with the same
//! code. The checks run in the order of the trigger, and the first failed check gives the error.
//! The insert trigger needs no copy for `E-LNK-031`, because `NewLoadRequest` has no later column.

use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::machine_link::{LoadFailureReason, LoadRequestState, WrittenExtent};

use crate::error::StorageError;
use crate::ports::{LoadRequestRow, LoadResultBody, StoredOutcome};

/// The error of a trigger code. The text is the message of `recipe-db` for that code.
fn refused(code: ErrorCode, message: &str) -> StorageError {
    StorageError::Constraint {
        code,
        message: message.to_owned(),
    }
}

/// Tell whether the columns that identify the request are equal.
fn same_identity(old: &LoadRequestRow, new: &LoadRequestRow) -> bool {
    old.id == new.id
        && old.machine == new.machine
        && old.version == new.version
        && old.content_sha256 == new.content_sha256
        && old.requested_by == new.requested_by
        && old.requested_at == new.requested_at
        && old.claim_deadline == new.claim_deadline
}

/// Tell whether a claim or a release column that was set stays as it is.
fn keeps_set_columns(old: &LoadRequestRow, new: &LoadRequestRow) -> bool {
    (old.claimed_by.is_none() || new.claimed_by == old.claimed_by)
        && (old.claimed_at.is_none() || new.claimed_at == old.claimed_at)
        && (old.released_by.is_none() || new.released_by == old.released_by)
        && (old.released_at.is_none() || new.released_at == old.released_at)
}

/// Tell whether the claim columns and the release columns fit the new state.
fn fits_claim_and_release(old: &LoadRequestRow, new: &LoadRequestRow) -> bool {
    let claimant_set =
        new.claimed_by.is_some() && new.claimed_at.is_some() && new.result_deadline.is_some();
    let claimant_empty =
        new.claimed_by.is_none() && new.claimed_at.is_none() && new.result_deadline.is_none();
    let release_set = new.released_by.is_some() && new.released_at.is_some();
    let release_empty = new.released_by.is_none() && new.released_at.is_none();
    let fits_state = match new.state {
        LoadRequestState::Claimed => claimant_set && release_empty,
        LoadRequestState::Released => claimant_set && release_set,
        LoadRequestState::Succeeded | LoadRequestState::Failed => {
            claimant_set && (release_set || release_empty)
        }
        LoadRequestState::Pending | LoadRequestState::Cancelled | LoadRequestState::Expired => {
            claimant_empty && release_empty
        }
    };
    let release_moves_only_on_release = (old.state == LoadRequestState::Claimed
        && new.state == LoadRequestState::Released)
        || (new.released_by == old.released_by && new.released_at == old.released_at);
    fits_state && release_moves_only_on_release
}

/// Tell whether a succeeded request has a result with the hash of the request and no failure column.
fn fits_succeeded(new: &LoadRequestRow) -> bool {
    new.ended_at.is_none()
        && new.reported_at.is_some()
        && matches!(
            new.received,
            Some(LoadResultBody::Succeeded { content_sha256 }) if content_sha256 == new.content_sha256
        )
        && matches!(new.outcome, None | Some(StoredOutcome::Succeeded))
}

/// Tell whether a failed request has a failed body with its own outcome, or a hash mismatch.
fn fits_failed(new: &LoadRequestRow) -> bool {
    if new.ended_at.is_some() || new.reported_at.is_none() {
        return false;
    }
    match (new.received, new.outcome) {
        (
            Some(LoadResultBody::Failed {
                reason, written, ..
            }),
            Some(StoredOutcome::Failed {
                reason: stored_reason,
                written: stored_written,
            }),
        ) => reason == stored_reason && written == stored_written,
        (
            Some(LoadResultBody::Succeeded { content_sha256 }),
            Some(StoredOutcome::Failed { reason, written }),
        ) => is_mismatch(content_sha256, new.content_sha256, reason, written),
        _ => false,
    }
}

/// Tell whether the pair is the stored outcome of a result with another hash.
fn is_mismatch(
    received: Sha256,
    expected: Sha256,
    reason: LoadFailureReason,
    written: WrittenExtent,
) -> bool {
    received != expected
        && reason == LoadFailureReason::HashMismatch
        && written == WrittenExtent::All
}

/// Tell whether the result columns and `ended_at` fit the new state.
fn fits_result_and_end(new: &LoadRequestRow) -> bool {
    let result_empty = new.reported_at.is_none() && new.received.is_none() && new.outcome.is_none();
    match new.state {
        LoadRequestState::Pending | LoadRequestState::Claimed | LoadRequestState::Released => {
            result_empty && new.ended_at.is_none()
        }
        LoadRequestState::Cancelled | LoadRequestState::Expired => {
            result_empty && new.ended_at.is_some()
        }
        LoadRequestState::Succeeded => fits_succeeded(new),
        LoadRequestState::Failed => fits_failed(new),
    }
}

/// Tell whether the result deadline changes in a way that the table allows.
fn keeps_result_deadline(old: &LoadRequestRow, new: &LoadRequestRow) -> bool {
    let is_lease = matches!(
        old.state,
        LoadRequestState::Pending | LoadRequestState::Claimed
    ) && new.state == LoadRequestState::Claimed;
    let moved = new.result_deadline != old.result_deadline;
    let moved_back = old.state == LoadRequestState::Claimed
        && new.state == LoadRequestState::Claimed
        && matches!((new.result_deadline, old.result_deadline), (Some(next), Some(last)) if next < last);
    !(moved && !is_lease) && !moved_back
}

/// Check the change of the stored row `old` to the row `new`.
///
/// # Errors
///
/// Returns `StorageError::Constraint` with the first of `E-LNK-033`, `E-LNK-030`, `E-LNK-037`,
/// `E-LNK-034`, `E-LNK-035`, and `E-LNK-036` that the change breaks.
pub(super) fn check_transition(
    old: &LoadRequestRow,
    new: &LoadRequestRow,
) -> Result<(), StorageError> {
    if !same_identity(old, new) {
        return Err(refused(
            ErrorCode::LNK_033,
            "The identity of a load request cannot change.",
        ));
    }
    if !old.state.can_move_to(new.state) {
        return Err(refused(
            ErrorCode::LNK_030,
            "A load request cannot change to this state.",
        ));
    }
    if !keeps_set_columns(old, new) {
        return Err(refused(
            ErrorCode::LNK_037,
            "The claim or the release of a load request cannot change after it is set.",
        ));
    }
    if !fits_claim_and_release(old, new) {
        return Err(refused(
            ErrorCode::LNK_034,
            "The claim, the result deadline, or the release of the load request does not fit its state.",
        ));
    }
    if !fits_result_and_end(new) {
        return Err(refused(
            ErrorCode::LNK_035,
            "The result or the end time of the load request does not fit its state.",
        ));
    }
    if !keeps_result_deadline(old, new) {
        return Err(refused(
            ErrorCode::LNK_036,
            "The result deadline of a load request cannot change in this way.",
        ));
    }
    Ok(())
}
