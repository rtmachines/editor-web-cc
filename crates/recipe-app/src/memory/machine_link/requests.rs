//! In-memory `LoadRequestRepository` (task 3.3 of `machine-link`, design D6 and D7).
//!
//! The adapter works on the copy of the state that the transaction holds. The statements of
//! `data-model.md` section 6 give the order of the checks and the lock journal. A lock method
//! journals a lock only when it finds a row, as PostgreSQL does.

use std::time::Duration;

use async_trait::async_trait;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::MachineId;
use recipe_domain::timestamp::Timestamp;

use super::image::request_image;
use super::reads::linked;
use super::store::after;
use super::triggers::check_transition;
use crate::error::{
    LOAD_REQUEST_CLAIMED_BY_FKEY, LOAD_REQUEST_MACHINE_ID_ACTIVE_UNIQUE,
    LOAD_REQUEST_RELEASED_BY_FKEY, LOAD_REQUEST_REQUESTED_BY_FKEY, StorageError,
};
use crate::memory::rows::{duplicate, missing_reference, missing_row};
use crate::memory::{LockMode, MemoryState, MemoryTransaction};
use crate::ports::{
    ClaimedLoad, InsertedLoad, LinkStateRow, LinkedRequest, LoadRequestRepository, LoadRequestRow,
    LoadResultBody, Locked, NewLoadRequest, RowImage, StoredOutcome,
};

/// The table name that the journal records for a request lock.
const REQUEST_TABLE: &str = "load_request";

/// The trigger error of a version that is missing or belongs to another machine (`E-LNK-032`).
fn version_refused() -> StorageError {
    StorageError::Constraint {
        code: ErrorCode::LNK_032,
        message: "The version does not exist or belongs to a recipe of another machine.".to_owned(),
    }
}

/// Tell whether the partial unique index covers the row: the stored state `pending` or `claimed`.
pub(super) fn is_active(row: &LoadRequestRow) -> bool {
    matches!(
        row.state,
        LoadRequestState::Pending | LoadRequestState::Claimed
    )
}

/// Return the active request of `machine` in `state`.
fn active_of(state: &MemoryState, machine: MachineId) -> Option<&LoadRequestRow> {
    state
        .load_requests
        .values()
        .find(|row| row.machine == machine && is_active(row))
}

/// Tell whether the recipe of `request.version` belongs to `request.machine` (trigger `load_request_insert`).
fn version_fits(state: &MemoryState, request: &NewLoadRequest) -> bool {
    state
        .versions
        .get(&request.version)
        .and_then(|version| state.recipes.get(&version.recipe))
        .is_some_and(|recipe| recipe.machine == request.machine)
}

/// Journal the `FOR UPDATE` lock of a found request and return it with its image.
fn locked(tx: &MemoryTransaction, found: Option<LoadRequestRow>) -> Option<Locked<LoadRequestRow>> {
    let row = found?;
    tx.lock(REQUEST_TABLE, LockMode::ForUpdate, &row.id.to_string());
    Some(Locked {
        before: request_image(tx.state(), &row),
        state: row,
    })
}

/// Check the foreign keys `claimed_by` and `released_by` of a changed row.
///
/// PostgreSQL checks a key of an `UPDATE` only when its column changes, and only after the
/// trigger `load_request_transition`. So the caller runs this check after `check_transition`.
fn check_person_keys(
    state: &MemoryState,
    old: &LoadRequestRow,
    new: &LoadRequestRow,
) -> Result<(), StorageError> {
    let keys = [
        (old.claimed_by, new.claimed_by, LOAD_REQUEST_CLAIMED_BY_FKEY),
        (
            old.released_by,
            new.released_by,
            LOAD_REQUEST_RELEASED_BY_FKEY,
        ),
    ];
    for (before, after, constraint) in keys {
        if after.is_some_and(|user| before != after && !state.users.contains_key(&user)) {
            return Err(missing_reference(constraint));
        }
    }
    Ok(())
}

/// Change the stored row of `id` to `next` and return the image after the change.
///
/// The method runs the checks of the trigger `load_request_transition` on the changed row and sets
/// `updated_at`, as the trigger `load_request_set_updated_at` does. `change` sets the other columns.
/// A refused change leaves the stored row as it is.
fn change(
    tx: &mut MemoryTransaction,
    id: LoadRequestId,
    next: LoadRequestState,
    change: impl FnOnce(&mut LoadRequestRow),
) -> Result<RowImage, StorageError> {
    changed(tx, id, next, change).map(|written| written.after)
}

/// Move a request to `next` as `change` does and return the written row with its image.
fn changed(
    tx: &mut MemoryTransaction,
    id: LoadRequestId,
    next: LoadRequestState,
    change: impl FnOnce(&mut LoadRequestRow),
) -> Result<ClaimedLoad, StorageError> {
    let now = tx.now();
    let state = tx.state_for_write()?;
    let old = state
        .load_requests
        .get(&id)
        .ok_or_else(|| missing_row(REQUEST_TABLE))?;
    let mut row = old.clone();
    row.state = next;
    change(&mut row);
    check_transition(old, &row)?;
    check_person_keys(state, old, &row)?;
    state.load_requests.insert(id, row.clone());
    state.load_request_updated.insert(id, now);
    let after = request_image(state, &row);
    Ok(ClaimedLoad { row, after })
}

/// Move a request to `next` and set `ended_at` (`expire_request` and `cancel_request`).
fn end(
    tx: &mut MemoryTransaction,
    id: LoadRequestId,
    next: LoadRequestState,
) -> Result<RowImage, StorageError> {
    let now = tx.now();
    change(tx, id, next, |row| row.ended_at = Some(now))
}

#[async_trait]
impl LoadRequestRepository for MemoryTransaction {
    async fn transaction_time(&mut self) -> Result<Timestamp, StorageError> {
        Ok(self.now())
    }

    async fn link_state(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<LinkStateRow>, StorageError> {
        Ok(self.state().link_states.get(&machine).cloned())
    }

    async fn lock_active_request(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        self.refuse_row_lock_for_update()?;
        self.refresh_after_lock()?;
        let found = active_of(self.state(), machine).cloned();
        Ok(locked(self, found))
    }

    async fn lock_request(
        &mut self,
        id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        self.refuse_row_lock_for_update()?;
        self.refresh_after_lock()?;
        let found = self.state().load_requests.get(&id).cloned();
        Ok(locked(self, found))
    }

    async fn lock_machine_request(
        &mut self,
        machine: MachineId,
        id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        self.refuse_row_lock_for_update()?;
        self.refresh_after_lock()?;
        let found = self
            .state()
            .load_requests
            .get(&id)
            .filter(|row| row.machine == machine)
            .cloned();
        Ok(locked(self, found))
    }

    async fn active_request(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<LinkedRequest>, StorageError> {
        let state = self.state();
        active_of(state, machine)
            .map(|row| linked(state, row))
            .transpose()
    }

    async fn insert_request(&mut self, new: &NewLoadRequest) -> Result<InsertedLoad, StorageError> {
        self.refuse_read_only_write()?;
        let state = self.state();
        // The trigger fires before the arbiter of the conflict, also for a known id (data-model 4.15).
        if !version_fits(state, new) {
            return Err(version_refused());
        }
        if let Some(stored) = state.load_requests.get(&new.id) {
            return Ok(InsertedLoad::Existing(stored.clone()));
        }
        if active_of(state, new.machine).is_some() {
            return Err(duplicate(LOAD_REQUEST_MACHINE_ID_ACTIVE_UNIQUE));
        }
        // PostgreSQL checks the foreign key after the statement, so the unique index comes first.
        if !state.users.contains_key(&new.requested_by) {
            return Err(missing_reference(LOAD_REQUEST_REQUESTED_BY_FKEY));
        }
        let now = self.now();
        let row = LoadRequestRow {
            id: new.id,
            machine: new.machine,
            version: new.version,
            content_sha256: new.content_sha256,
            requested_by: new.requested_by,
            requested_at: now,
            claim_deadline: after(now, new.claim_timeout),
            state: LoadRequestState::Pending,
            claimed_by: None,
            claimed_at: None,
            result_deadline: None,
            ended_at: None,
            released_by: None,
            released_at: None,
            reported_at: None,
            received: None,
            outcome: None,
        };
        let state = self.state_for_write()?;
        state.load_requests.insert(row.id, row.clone());
        state.load_request_updated.insert(row.id, now);
        let after = request_image(state, &row);
        Ok(InsertedLoad::Inserted { row, after })
    }

    async fn expire_request(&mut self, id: LoadRequestId) -> Result<RowImage, StorageError> {
        end(self, id, LoadRequestState::Expired)
    }

    async fn cancel_request(&mut self, id: LoadRequestId) -> Result<RowImage, StorageError> {
        end(self, id, LoadRequestState::Cancelled)
    }

    async fn claim_request(
        &mut self,
        id: LoadRequestId,
        by: UserId,
        result_timeout: Duration,
    ) -> Result<ClaimedLoad, StorageError> {
        let now = self.now();
        changed(self, id, LoadRequestState::Claimed, |row| {
            row.claimed_by = Some(by);
            row.claimed_at = Some(now);
            row.result_deadline = Some(after(now, result_timeout));
        })
    }

    async fn release_request(
        &mut self,
        id: LoadRequestId,
        by: UserId,
    ) -> Result<RowImage, StorageError> {
        let now = self.now();
        change(self, id, LoadRequestState::Released, |row| {
            row.released_by = Some(by);
            row.released_at = Some(now);
        })
    }

    async fn record_result(
        &mut self,
        id: LoadRequestId,
        received: &LoadResultBody,
        stored: &StoredOutcome,
    ) -> Result<RowImage, StorageError> {
        let now = self.now();
        let next = match stored {
            StoredOutcome::Succeeded => LoadRequestState::Succeeded,
            StoredOutcome::Failed { .. } => LoadRequestState::Failed,
        };
        change(self, id, next, |row| {
            row.reported_at = Some(now);
            row.received = Some(*received);
            row.outcome = Some(*stored);
        })
    }
}
