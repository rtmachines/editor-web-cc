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
use recipe_domain::recipe::RecipeId;
use recipe_domain::timestamp::Timestamp;

use super::image::request_image;
use super::reads::linked;
use super::store::after;
use crate::error::StorageError;
use crate::memory::rows::{duplicate, missing_row};
use crate::memory::{LockMode, MemoryState, MemoryTransaction};
use crate::ports::{
    ClaimedLoad, InsertedLoad, LinkStateRow, LinkedRequest, LoadRequestRepository, LoadRequestRow,
    LoadResultBody, Locked, NewLoadRequest, RowImage, StoredOutcome,
};

/// The table name that the journal records for a request lock.
const REQUEST_TABLE: &str = "load_request";
/// The table name that the journal records for a recipe lock.
const RECIPE_TABLE: &str = "recipe";
/// The partial unique index of `data-model.md` section 3.20: one active request per machine.
const ACTIVE_UNIQUE: &str = "load_request_machine_id_active_unique";

/// The trigger error of a state change outside the transition table (`E-LNK-030`).
fn transition_refused() -> StorageError {
    StorageError::Constraint {
        code: ErrorCode::LNK_030,
        message: "A load request cannot change to this state.".to_owned(),
    }
}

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

/// Change the stored row of `id` to `next` and return the image after the change.
///
/// The method follows the transition table of ADR-0227 and sets `updated_at`, as the trigger of
/// PostgreSQL does. `change` sets the other columns.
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
    let row = state
        .load_requests
        .get_mut(&id)
        .ok_or_else(|| missing_row(REQUEST_TABLE))?;
    if !row.state.can_move_to(next) {
        return Err(transition_refused());
    }
    row.state = next;
    change(row);
    let row = row.clone();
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

    async fn lock_recipe_key_share(&mut self, recipe: RecipeId) -> Result<bool, StorageError> {
        self.refuse_row_lock_for_update()?;
        self.refresh_after_lock()?;
        let exists = self.state().recipes.contains_key(&recipe);
        if exists {
            self.lock(RECIPE_TABLE, LockMode::ForKeyShare, &recipe.to_string());
        }
        Ok(exists)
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
            return Err(duplicate(ACTIVE_UNIQUE));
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
