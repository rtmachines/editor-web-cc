//! Adapters of the load request ports (tasks 3.1 and 5.4 to 5.9 of `machine-link`).
//!
//! The methods of tasks 5.4 to 5.6 live in `requests`. The method of task 5.7 lives in `results`.
//! The read of task 5.9 lives in `reads`.

mod reads;
mod requests;
mod results;
mod rows;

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

#[async_trait]
impl LoadRequestRepository for PgTransaction {
    async fn transaction_time(&mut self) -> Result<Timestamp, StorageError> {
        requests::transaction_time(&mut self.tx).await
    }

    async fn link_state(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<LinkStateRow>, StorageError> {
        requests::link_state(&mut self.tx, machine).await
    }

    async fn lock_recipe_key_share(&mut self, recipe: RecipeId) -> Result<bool, StorageError> {
        requests::lock_recipe_key_share(&mut self.tx, recipe).await
    }

    async fn lock_active_request(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        requests::lock_active(&mut self.tx, machine).await
    }

    async fn lock_request(
        &mut self,
        id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        requests::lock_one(&mut self.tx, id).await
    }

    async fn lock_machine_request(
        &mut self,
        machine: MachineId,
        id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        requests::lock_machine_one(&mut self.tx, machine, id).await
    }

    async fn request_machine(
        &mut self,
        id: LoadRequestId,
    ) -> Result<Option<MachineId>, StorageError> {
        requests::request_machine(&mut self.tx, id).await
    }

    async fn active_request(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        requests::active(&mut self.tx, machine).await
    }

    async fn insert_request(&mut self, new: &NewLoadRequest) -> Result<InsertedLoad, StorageError> {
        requests::insert(&mut self.tx, new).await
    }

    async fn expire_request(&mut self, id: LoadRequestId) -> Result<RowImage, StorageError> {
        requests::expire(&mut self.tx, id).await
    }

    async fn cancel_request(&mut self, id: LoadRequestId) -> Result<RowImage, StorageError> {
        requests::cancel(&mut self.tx, id).await
    }

    async fn claim_request(
        &mut self,
        id: LoadRequestId,
        by: UserId,
        result_timeout: Duration,
    ) -> Result<RowImage, StorageError> {
        requests::claim(&mut self.tx, id, by, result_timeout).await
    }

    async fn release_request(
        &mut self,
        id: LoadRequestId,
        by: UserId,
    ) -> Result<RowImage, StorageError> {
        requests::release(&mut self.tx, id, by).await
    }

    async fn record_result(
        &mut self,
        id: LoadRequestId,
        received: &LoadResultBody,
        stored: &StoredOutcome,
    ) -> Result<RowImage, StorageError> {
        results::record(&mut self.tx, id, received, stored).await
    }
}

#[async_trait]
impl MachineLinkReads for PgTransaction {
    async fn machine_link(&mut self, machine: MachineId) -> Result<MachineLinkView, StorageError> {
        reads::machine_link(&mut self.tx, machine).await
    }

    async fn load_request(
        &mut self,
        id: LoadRequestId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        requests::by_id(&mut self.tx, id).await
    }
}
