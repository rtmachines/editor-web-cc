//! Tests of the conflict of the insert of `RequestRecipeLoad` (task 6.5 of `machine-link`, design D7).
//!
//! A parallel request with the same id for another machine commits after the re-read of the id
//! and before the insert. These tests model it: the store inserts a row of that id when the write
//! transaction opens, and the transaction does not see it in its read of the id.

use std::sync::Arc;

use async_trait::async_trait;
use recipe_domain::audit::AuditEntry;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{
    EffectiveLoadRequestState, LoadRequestId, LoadRequestState, MachineState,
};

use super::request_rules_tests::{advance, report_state, rows, run};
use super::request_tests::{input, pending, use_case, world};
use crate::context::AppContext;
use crate::error::StorageError;
use crate::memory::MemoryStore;
use crate::memory::fixtures::{Fixture, actor, meta};
use crate::ports::{
    AttemptRepository, AuditReads, AuditWritten, DiffReads, DraftRepository, Isolation,
    LoadRequestRepository, LoadRequestRow, MachineLinkReads, MachineLinkView, NonEmpty,
    PlantRepository, PlcConnections, RecipeReads, RecipeRepository, SessionRepository,
    SettingRepository, Transaction, TypeCatalog, UnitLookup, UnitOfWork, UserRepository,
};

/// A unit of work that inserts `conflicting` when a `ReadCommitted` transaction opens.
struct ConflictStore {
    inner: MemoryStore,
    conflicting: LoadRequestRow,
}

#[async_trait]
impl UnitOfWork for ConflictStore {
    async fn begin(&self, isolation: Isolation) -> Result<Box<dyn Transaction>, StorageError> {
        if isolation == Isolation::ReadCommitted {
            self.inner.seed_load_request(&self.conflicting);
        }
        let inner = self.inner.begin(isolation).await?;
        Ok(Box::new(BlindTransaction {
            inner,
            reads: BlindReads,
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

/// A transaction that forwards every call, except the read of a load request by id.
struct BlindTransaction {
    inner: Box<dyn Transaction>,
    reads: BlindReads,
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
        self.inner.load_requests()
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
