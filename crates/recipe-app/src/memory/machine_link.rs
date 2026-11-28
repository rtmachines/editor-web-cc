//! Placeholder in-memory adapters of the load request ports (task 3.1 of `machine-link`).
//!
//! Every method returns a storage error until the task that the doc line names writes the real
//! adapter. No test uses these methods yet.

mod seed;
mod store;
#[cfg(test)]
mod tests;

use std::time::Duration;

use async_trait::async_trait;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeId;
use recipe_domain::timestamp::Timestamp;

use super::core::MemoryTransaction;
use crate::error::StorageError;
use crate::ports::{
    InsertedLoad, LinkStateRow, LoadRequestRepository, LoadRequestRow, LoadResultBody, Locked,
    MachineLinkReads, MachineLinkView, NewLoadRequest, RowImage, StoredOutcome,
};

/// Build the error of a method that no task has written yet.
fn not_written() -> StorageError {
    StorageError::invariant("the in-memory load request adapter is not written yet")
}

#[async_trait]
impl LoadRequestRepository for MemoryTransaction {
    /// Placeholder until task 3.3.
    async fn transaction_time(&mut self) -> Result<Timestamp, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn link_state(
        &mut self,
        _machine: MachineId,
    ) -> Result<Option<LinkStateRow>, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn lock_recipe_key_share(&mut self, _recipe: RecipeId) -> Result<bool, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn lock_active_request(
        &mut self,
        _machine: MachineId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn lock_request(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn request_machine(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<MachineId>, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn active_request(
        &mut self,
        _machine: MachineId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn insert_request(
        &mut self,
        _new: &NewLoadRequest,
    ) -> Result<InsertedLoad, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn expire_request(&mut self, _id: LoadRequestId) -> Result<RowImage, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn cancel_request(&mut self, _id: LoadRequestId) -> Result<RowImage, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn claim_request(
        &mut self,
        _id: LoadRequestId,
        _by: UserId,
        _result_timeout: Duration,
    ) -> Result<RowImage, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn release_request(
        &mut self,
        _id: LoadRequestId,
        _by: UserId,
    ) -> Result<RowImage, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn record_result(
        &mut self,
        _id: LoadRequestId,
        _received: &LoadResultBody,
        _stored: &StoredOutcome,
    ) -> Result<RowImage, StorageError> {
        Err(not_written())
    }
}

#[async_trait]
impl MachineLinkReads for MemoryTransaction {
    /// Placeholder until task 3.3.
    async fn machine_link(&mut self, _machine: MachineId) -> Result<MachineLinkView, StorageError> {
        Err(not_written())
    }

    /// Placeholder until task 3.3.
    async fn load_request(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        Err(not_written())
    }
}
