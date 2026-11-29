//! Tests of the conflict of the insert of `RequestRecipeLoad` (task 6.5 of `machine-link`, design D7).
//!
//! A parallel request with the same id for another machine commits after the re-read of the id
//! and before the insert. These tests model it: the transaction does not see the row of that id in
//! its read of the id, and the insert answers with that row, as `ON CONFLICT (id) DO NOTHING` does.
//! The row never enters the store. A stored `pending` rival would be a second active request of
//! the machine, which the partial unique index of PostgreSQL forbids, and the memory store would
//! then pick the active request to expire in the order of a `HashMap`.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use recipe_domain::audit::AuditEntry;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::{Role, UserId};
use recipe_domain::machine_link::{
    EffectiveLoadRequestState, LoadRequestId, LoadRequestState, MachineState,
};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::RecipeId;
use recipe_domain::timestamp::Timestamp;

use super::request_rules_tests::{advance, report_state, rows, run};
use super::request_tests::{input, pending, use_case, world};
use crate::context::AppContext;
use crate::error::StorageError;
use crate::memory::MemoryStore;
use crate::memory::fixtures::{Fixture, actor, meta};
use crate::ports::{
    AttemptRepository, AuditReads, AuditWritten, DiffReads, DraftRepository, InsertedLoad,
    Isolation, LinkStateRow, LoadRequestRepository, LoadRequestRow, LoadResultBody, Locked,
    MachineLinkReads, MachineLinkView, NewLoadRequest, NonEmpty, PlantRepository, PlcConnections,
    RecipeReads, RecipeRepository, RowImage, SessionRepository, SettingRepository, StoredOutcome,
    Transaction, TypeCatalog, UnitLookup, UnitOfWork, UserRepository,
};

/// A unit of work whose write transaction meets `conflicting` at the insert.
struct ConflictStore {
    inner: MemoryStore,
    conflicting: LoadRequestRow,
}

#[async_trait]
impl UnitOfWork for ConflictStore {
    async fn begin(&self, isolation: Isolation) -> Result<Box<dyn Transaction>, StorageError> {
        let inner = self.inner.begin(isolation).await?;
        Ok(Box::new(BlindTransaction {
            inner,
            reads: BlindReads,
            conflicting: self.conflicting.clone(),
        }))
    }
}

/// The read port that finds no load request by id.
struct BlindReads;

#[async_trait]
impl MachineLinkReads for BlindReads {
    async fn machine_link(
        &mut self,
        _machine: recipe_domain::plant::MachineId,
    ) -> Result<MachineLinkView, StorageError> {
        Err(StorageError::invariant("the test does not read the panel"))
    }

    async fn load_request(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        Ok(None)
    }
}

/// A transaction that forwards every call, except the read of a load request by id and the insert.
///
/// The insert answers with `conflicting`, as if a parallel transaction had committed that row.
struct BlindTransaction {
    inner: Box<dyn Transaction>,
    reads: BlindReads,
    conflicting: LoadRequestRow,
}

#[async_trait]
impl Transaction for BlindTransaction {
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
        &mut self.reads
    }

    async fn append_audit(&mut self, entries: &NonEmpty<AuditEntry>) -> Result<(), StorageError> {
        self.inner.append_audit(entries).await
    }

    async fn finish(self: Box<Self>, written: AuditWritten) -> Result<(), StorageError> {
        self.inner.finish(written).await
    }
}

#[async_trait]
impl LoadRequestRepository for BlindTransaction {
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

    async fn request_machine(
        &mut self,
        id: LoadRequestId,
    ) -> Result<Option<MachineId>, StorageError> {
        self.inner.load_requests().request_machine(id).await
    }

    async fn active_request(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        self.inner.load_requests().active_request(machine).await
    }

    async fn insert_request(
        &mut self,
        _new: &NewLoadRequest,
    ) -> Result<InsertedLoad, StorageError> {
        Ok(InsertedLoad::Existing(self.conflicting.clone()))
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
    ) -> Result<RowImage, StorageError> {
        self.inner
            .load_requests()
            .claim_request(id, by, result_timeout)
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

/// Return a context whose write transaction meets a stored `conflicting` request at the insert.
fn conflicting_context(fixture: &Fixture, conflicting: LoadRequestRow) -> AppContext {
    let base = fixture.context();
    AppContext::new(
        Arc::new(ConflictStore {
            inner: fixture.store.clone(),
            conflicting,
        }),
        base.security,
        base.clock,
        base.settings,
    )
}

/// A world with an overdue `pending` request 8, so that the insert follows the write of an expiry.
async fn overdue_world() -> Fixture {
    let fixture = world();
    fixture.store.seed_load_request(&pending(8, 101));
    advance(&fixture, 60);
    report_state(&fixture, MachineState::ReadyForChangeover).await;
    fixture
}

fn finished(id: u128, version: u128) -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(pending(id, version).requested_at),
        ..pending(id, version)
    }
}

#[tokio::test]
async fn request_recipe_load_insert_conflict_gives_rule_1_and_rolls_back_the_expiry() {
    let fixture = overdue_world().await;
    let rival = finished(9, 101);
    let context = conflicting_context(&fixture, rival.clone());

    let answer = run(context, Role::Operator, input(1, 9)).await.unwrap();

    assert_eq!(answer, rival);
    let overdue = rows(&fixture)
        .into_iter()
        .find(|row| row.id == pending(8, 101).id)
        .unwrap();
    assert_eq!(overdue.state, LoadRequestState::Pending);
    assert_eq!(overdue.ended_at, None);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_insert_conflict_gives_rule_2_and_rolls_back_the_expiry() {
    let fixture = overdue_world().await;
    let context = conflicting_context(&fixture, finished(9, 102));

    let error = run(context, Role::Operator, input(1, 9)).await.unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_018);
    let overdue = rows(&fixture)
        .into_iter()
        .find(|row| row.id == pending(8, 101).id)
        .unwrap();
    assert_eq!(overdue.state, LoadRequestState::Pending);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn request_recipe_load_insert_conflict_names_the_effective_state_of_the_rival() {
    let fixture = overdue_world().await;
    let rival = pending(9, 101);
    let context = conflicting_context(&fixture, rival.clone());

    let answer = use_case(context)
        .execute(&actor(Role::Operator), &meta(), input(1, 9))
        .await
        .unwrap();

    assert_eq!(answer.row, rival);
    assert_eq!(answer.state, EffectiveLoadRequestState::Expired);
    assert!(fixture.store.audit_entries().is_empty());
}
