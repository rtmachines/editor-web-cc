//! The answer of `ClaimLoadRequest` takes `result_deadline` from the written row (review A-R6).
//!
//! The double stores a deadline that differs from `now + result_timeout`: its claim write adds
//! `EXTRA` to the timeout. The answer must carry the stored value.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use recipe_domain::audit::AuditEntry;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeId;
use recipe_domain::timestamp::Timestamp;

use super::{ADAPTER, advance, at, input, open, pending_world, run, stored};
use crate::context::AppContext;
use crate::error::StorageError;
use crate::memory::MemoryStore;
use crate::ports::{
    AttemptRepository, AuditReads, AuditWritten, ClaimedLoad, DiffReads, DraftRepository,
    InsertedLoad, Isolation, LinkStateRow, LinkedRequest, LoadRequestRepository, LoadRequestRow,
    LoadResultBody, Locked, MachineLinkReads, NewLoadRequest, NonEmpty, PlantRepository,
    PlcConnections, RecipeReads, RecipeRepository, RowImage, SessionRepository, SettingRepository,
    StoredOutcome, Transaction, TypeCatalog, UnitLookup, UnitOfWork, UserRepository,
};

/// The seconds that the double adds to the result timeout of each claim write.
const EXTRA: u64 = 7;

/// A unit of work whose claim write stores a longer deadline than the use case asks for.
struct LongerDeadlineStore {
    inner: MemoryStore,
}

#[async_trait]
impl UnitOfWork for LongerDeadlineStore {
    async fn begin(&self, isolation: Isolation) -> Result<Box<dyn Transaction>, StorageError> {
        let inner = self.inner.begin(isolation).await?;
        Ok(Box::new(LongerDeadlineTransaction { inner }))
    }
}

/// A transaction that forwards every call, except that its claim write adds `EXTRA` seconds.
struct LongerDeadlineTransaction {
    inner: Box<dyn Transaction>,
}

#[async_trait]
impl Transaction for LongerDeadlineTransaction {
    fn recipes(&mut self) -> &mut dyn RecipeRepository {
        self.inner.recipes()
    }

    fn recipe_reads(&mut self) -> &mut dyn RecipeReads {
        self.inner.recipe_reads()
    }

    fn audit_reads(&mut self) -> &mut dyn AuditReads {
        self.inner.audit_reads()
    }

    fn diff_reads(&mut self) -> &mut dyn DiffReads {
        self.inner.diff_reads()
    }

    fn drafts(&mut self) -> &mut dyn DraftRepository {
        self.inner.drafts()
    }

    fn plant(&mut self) -> &mut dyn PlantRepository {
        self.inner.plant()
    }

    fn plc_connections(&mut self) -> &mut dyn PlcConnections {
        self.inner.plc_connections()
    }

    fn units(&mut self) -> &mut dyn UnitLookup {
        self.inner.units()
    }

    fn types(&mut self) -> &mut dyn TypeCatalog {
        self.inner.types()
    }

    fn users(&mut self) -> &mut dyn UserRepository {
        self.inner.users()
    }

    fn sessions(&mut self) -> &mut dyn SessionRepository {
        self.inner.sessions()
    }

    fn attempts(&mut self) -> &mut dyn AttemptRepository {
        self.inner.attempts()
    }

    fn settings(&mut self) -> &mut dyn SettingRepository {
        self.inner.settings()
    }

    fn load_requests(&mut self) -> &mut dyn LoadRequestRepository {
        self
    }

    fn machine_link_reads(&mut self) -> &mut dyn MachineLinkReads {
        self.inner.machine_link_reads()
    }

    async fn append_audit(&mut self, entries: &NonEmpty<AuditEntry>) -> Result<(), StorageError> {
        self.inner.append_audit(entries).await
    }

    async fn finish(self: Box<Self>, written: AuditWritten) -> Result<(), StorageError> {
        self.inner.finish(written).await
    }
}

#[async_trait]
impl LoadRequestRepository for LongerDeadlineTransaction {
    async fn transaction_time(&mut self) -> Result<Timestamp, StorageError> {
        self.inner.load_requests().transaction_time().await
    }

    async fn link_state(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<LinkStateRow>, StorageError> {
        self.inner.load_requests().link_state(machine).await
    }

    async fn lock_recipe_key_share(&mut self, recipe: RecipeId) -> Result<bool, StorageError> {
        self.inner
            .load_requests()
            .lock_recipe_key_share(recipe)
            .await
    }

    async fn lock_active_request(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        self.inner
            .load_requests()
            .lock_active_request(machine)
            .await
    }

    async fn lock_request(
        &mut self,
        id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        self.inner.load_requests().lock_request(id).await
    }

    async fn lock_machine_request(
        &mut self,
        machine: MachineId,
        id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        self.inner
            .load_requests()
            .lock_machine_request(machine, id)
            .await
    }

    async fn active_request(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<LinkedRequest>, StorageError> {
        self.inner.load_requests().active_request(machine).await
    }

    async fn insert_request(&mut self, new: &NewLoadRequest) -> Result<InsertedLoad, StorageError> {
        self.inner.load_requests().insert_request(new).await
    }

    async fn expire_request(&mut self, id: LoadRequestId) -> Result<RowImage, StorageError> {
        self.inner.load_requests().expire_request(id).await
    }

    async fn cancel_request(&mut self, id: LoadRequestId) -> Result<RowImage, StorageError> {
        self.inner.load_requests().cancel_request(id).await
    }

    async fn claim_request(
        &mut self,
        id: LoadRequestId,
        by: UserId,
        result_timeout: Duration,
    ) -> Result<ClaimedLoad, StorageError> {
        let longer = result_timeout
            .checked_add(Duration::from_secs(EXTRA))
            .unwrap();
        self.inner
            .load_requests()
            .claim_request(id, by, longer)
            .await
    }

    async fn release_request(
        &mut self,
        id: LoadRequestId,
        by: UserId,
    ) -> Result<RowImage, StorageError> {
        self.inner.load_requests().release_request(id, by).await
    }

    async fn record_result(
        &mut self,
        id: LoadRequestId,
        received: &LoadResultBody,
        stored: &StoredOutcome,
    ) -> Result<RowImage, StorageError> {
        self.inner
            .load_requests()
            .record_result(id, received, stored)
            .await
    }
}

#[tokio::test]
async fn claim_load_request_answers_the_result_deadline_of_the_written_row() {
    let (fixture, _) = pending_world();
    advance(&fixture, 10);
    let base = fixture.context();
    let context = AppContext::new(
        Arc::new(LongerDeadlineStore {
            inner: fixture.store.clone(),
        }),
        base.security,
        base.clock,
        base.settings,
    );
    let stored_deadline = at(10 + 120 + EXTRA.cast_signed());

    let claimed = run(context, ADAPTER, input(9)).await.unwrap();

    assert_eq!(stored(&fixture, 9).result_deadline, Some(stored_deadline));
    assert_eq!(claimed, open(9, stored_deadline));
}
