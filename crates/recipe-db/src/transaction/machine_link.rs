//! Placeholder adapters of the load request ports (task 3.1 of `machine-link`).
//!
//! Every method returns a storage error until the task that its doc line names writes the SQL.

use std::time::Duration;

use async_trait::async_trait;
use recipe_app::error::StorageError;
use recipe_app::ports::{
    InsertedLoad, LinkStateRow, LoadRequestRepository, LoadRequestRow, LoadResultBody, Locked,
    MachineLinkReads, MachineLinkView, NewLoadRequest, RowImage, StoredOutcome,
};
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeId;
use recipe_domain::timestamp::Timestamp;

use super::PgTransaction;

/// The cause of a storage error for a method that no task has written yet.
///
/// The type solves one problem: a placeholder must fail with a cause that names the task.
#[derive(Debug, thiserror::Error)]
#[error("the adapter method is not written yet: task {task} of machine-link")]
pub(crate) struct NotWritten {
    /// The number of the task in `tasks.md` that writes the method.
    pub(crate) task: &'static str,
}

/// Build the storage error of a method that no task has written yet.
pub(crate) fn not_written(task: &'static str) -> StorageError {
    StorageError::Other {
        sqlstate: None,
        source: Box::new(NotWritten { task }),
    }
}

#[async_trait]
impl LoadRequestRepository for PgTransaction {
    /// Placeholder until task 5.4.
    async fn transaction_time(&mut self) -> Result<Timestamp, StorageError> {
        Err(not_written("5.4"))
    }

    /// Placeholder until task 5.4.
    async fn link_state(
        &mut self,
        _machine: MachineId,
    ) -> Result<Option<LinkStateRow>, StorageError> {
        Err(not_written("5.4"))
    }

    /// Placeholder until task 5.4.
    async fn lock_recipe_key_share(&mut self, _recipe: RecipeId) -> Result<bool, StorageError> {
        Err(not_written("5.4"))
    }

    /// Placeholder until task 5.4.
    async fn lock_active_request(
        &mut self,
        _machine: MachineId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        Err(not_written("5.4"))
    }

    /// Placeholder until task 5.5.
    async fn lock_request(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        Err(not_written("5.5"))
    }

    /// Placeholder until task 5.6.
    async fn request_machine(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<MachineId>, StorageError> {
        Err(not_written("5.6"))
    }

    /// Placeholder until task 5.5.
    async fn active_request(
        &mut self,
        _machine: MachineId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        Err(not_written("5.5"))
    }

    /// Placeholder until task 5.4.
    async fn insert_request(
        &mut self,
        _new: &NewLoadRequest,
    ) -> Result<InsertedLoad, StorageError> {
        Err(not_written("5.4"))
    }

    /// Placeholder until task 5.4.
    async fn expire_request(&mut self, _id: LoadRequestId) -> Result<RowImage, StorageError> {
        Err(not_written("5.4"))
    }

    /// Placeholder until task 5.5.
    async fn cancel_request(&mut self, _id: LoadRequestId) -> Result<RowImage, StorageError> {
        Err(not_written("5.5"))
    }

    /// Placeholder until task 5.6.
    async fn claim_request(
        &mut self,
        _id: LoadRequestId,
        _by: UserId,
        _result_timeout: Duration,
    ) -> Result<RowImage, StorageError> {
        Err(not_written("5.6"))
    }

    /// Placeholder until task 5.5.
    async fn release_request(
        &mut self,
        _id: LoadRequestId,
        _by: UserId,
    ) -> Result<RowImage, StorageError> {
        Err(not_written("5.5"))
    }

    /// Placeholder until task 5.7.
    async fn record_result(
        &mut self,
        _id: LoadRequestId,
        _received: &LoadResultBody,
        _stored: &StoredOutcome,
    ) -> Result<RowImage, StorageError> {
        Err(not_written("5.7"))
    }
}

#[async_trait]
impl MachineLinkReads for PgTransaction {
    /// Placeholder until task 5.9.
    async fn machine_link(&mut self, _machine: MachineId) -> Result<MachineLinkView, StorageError> {
        Err(not_written("5.9"))
    }

    /// Placeholder until task 5.4.
    async fn load_request(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        Err(not_written("5.4"))
    }
}
