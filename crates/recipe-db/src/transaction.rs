//! The open transaction (design D3).
//!
//! One struct implements the sub-ports of `recipe-app`. Each accessor returns `self`, and each
//! port has its own module with its `impl`. The read port `RecipeReads` of the recipe pages has
//! its `impl` here, and its SQL lives in `recipe_list`, `version_reads`, `parameter_reads`, and
//! `exportable`.

mod audit_reads;
mod diff_reads;
mod draft_rows;
mod draft_writes;
mod drafts;
mod exportable;
mod identity;
pub(crate) mod machine_link;
mod machine_list;
mod machines;
pub(crate) mod parameter_reads;
mod parameter_rows;
mod plant;
mod plc_connection;
mod recipe_list;
mod recipe_rows;
mod recipe_writes;
mod recipes;
mod security_event_reads;
mod settings;
pub(crate) mod type_rows;
mod type_usage;
mod types;
mod unit_rows;
mod units;
mod version_reads;
mod version_rows;
mod version_writes;
mod window;

use std::collections::BTreeMap;

use async_trait::async_trait;
use recipe_app::error::StorageError;
use recipe_app::ports::{
    AggregateId, AttemptRepository, AuditEntryId, AuditFilter, AuditReads, AuditRecord, AuditRow,
    AuditScope, AuditWritten, ChangeFlags, CursorPage, DiffReads, DiffSides, DraftRepository,
    EntityLabel, ExportableRecipes, LoadRequestRepository, MachineLinkReads, NonEmpty,
    ParameterRow, PlantRepository, PlcConnections, RecipeFilter, RecipeReads, RecipeRepository,
    RecipeSummary, SecurityEventFilter, SecurityEventId, SecurityEventRow, SessionRepository,
    SettingRepository, Transaction, TypeCatalog, UnitCount, UnitLookup, UserRepository,
    VersionDetail, VersionSummary,
};
use recipe_domain::audit::{AggregateType, AuditEntry};
use recipe_domain::identity::Login;
use recipe_domain::plant::{MachineCode, UnitId};
use recipe_domain::recipe::{
    LangCode, ParameterKey, RecipeId, RecipeVersionId, StoredParameter, StoredValue,
};
use recipe_domain::timestamp::Timestamp;
use sqlx::Postgres;

use crate::audit_insert::insert_entries;
use crate::error::map_error;

/// A transaction on one pooled connection.
///
/// The type solves one problem: a command must see one connection from `BEGIN` to the commit,
/// and a transaction that nobody finishes must roll back. The `sqlx` transaction rolls back when
/// the value is dropped without `finish`.
pub(crate) struct PgTransaction {
    tx: sqlx::Transaction<'static, Postgres>,
    /// The `row_version` that each version lock read (ADR-0030). Both `RecipeRepository` and
    /// `DraftRepository` write it, and a status write reads it as its guard.
    locked_versions: BTreeMap<RecipeVersionId, i64>,
}

impl PgTransaction {
    pub(crate) const fn new(tx: sqlx::Transaction<'static, Postgres>) -> Self {
        Self {
            tx,
            locked_versions: BTreeMap::new(),
        }
    }

    /// Record the `row_version` that a lock or a status write left on a version.
    fn record_row_version(&mut self, version: RecipeVersionId, row_version: i64) {
        self.locked_versions.insert(version, row_version);
    }

    /// Return the `row_version` that the last lock or status write of this transaction recorded.
    fn recorded_row_version(&self, version: RecipeVersionId) -> Option<i64> {
        self.locked_versions.get(&version).copied()
    }
}

#[async_trait]
impl Transaction for PgTransaction {
    fn recipes(&mut self) -> &mut dyn RecipeRepository {
        self
    }

    fn recipe_reads(&mut self) -> &mut dyn RecipeReads {
        self
    }

    fn audit_reads(&mut self) -> &mut dyn AuditReads {
        self
    }

    fn diff_reads(&mut self) -> &mut dyn DiffReads {
        self
    }

    fn drafts(&mut self) -> &mut dyn DraftRepository {
        self
    }

    fn plant(&mut self) -> &mut dyn PlantRepository {
        self
    }

    fn plc_connections(&mut self) -> &mut dyn PlcConnections {
        self
    }

    fn units(&mut self) -> &mut dyn UnitLookup {
        self
    }

    fn types(&mut self) -> &mut dyn TypeCatalog {
        self
    }

    fn users(&mut self) -> &mut dyn UserRepository {
        self
    }

    fn sessions(&mut self) -> &mut dyn SessionRepository {
        self
    }

    fn attempts(&mut self) -> &mut dyn AttemptRepository {
        self
    }

    fn settings(&mut self) -> &mut dyn SettingRepository {
        self
    }

    fn load_requests(&mut self) -> &mut dyn LoadRequestRepository {
        self
    }

    fn machine_link_reads(&mut self) -> &mut dyn MachineLinkReads {
        self
    }

    async fn append_audit(&mut self, entries: &NonEmpty<AuditEntry>) -> Result<(), StorageError> {
        insert_entries(&mut self.tx, entries)
            .await
            .map_err(map_error)
    }

    /// Commit. A deferred trigger can fail here, so the error goes through the same map.
    async fn finish(self: Box<Self>, _written: AuditWritten) -> Result<(), StorageError> {
        self.tx.commit().await.map_err(map_error)
    }
}

/// The read port of the recipe pages (design D5). No method takes a lock.
#[async_trait]
impl RecipeReads for PgTransaction {
    async fn list_recipes(
        &mut self,
        filter: &RecipeFilter,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<RecipeSummary>, StorageError> {
        recipe_list::list(&mut self.tx, filter, offset, limit).await
    }

    async fn version_page(
        &mut self,
        recipe: RecipeId,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<VersionSummary>, StorageError> {
        version_reads::page(&mut self.tx, recipe, offset, limit).await
    }

    async fn version_detail(
        &mut self,
        version: RecipeVersionId,
    ) -> Result<Option<VersionDetail>, StorageError> {
        version_reads::by_id(&mut self.tx, version).await
    }

    async fn last_change(
        &mut self,
        recipe: RecipeId,
        at: Timestamp,
    ) -> Result<Option<Login>, StorageError> {
        version_reads::last_actor(&mut self.tx, recipe, at).await
    }

    async fn parameter_page(
        &mut self,
        version: RecipeVersionId,
        unit: Option<UnitId>,
        lang: Option<&LangCode>,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<ParameterRow>, StorageError> {
        parameter_reads::page(&mut self.tx, version, unit, lang, offset, limit).await
    }

    async fn parameter_values(
        &mut self,
        version: RecipeVersionId,
        keys: &[ParameterKey],
    ) -> Result<BTreeMap<ParameterKey, StoredValue>, StorageError> {
        parameter_reads::values(&mut self.tx, version, keys).await
    }

    async fn unit_counts(
        &mut self,
        version: RecipeVersionId,
    ) -> Result<Vec<UnitCount>, StorageError> {
        parameter_reads::counts(&mut self.tx, version).await
    }

    async fn parameter_by_key(
        &mut self,
        version: RecipeVersionId,
        key: ParameterKey,
    ) -> Result<Option<StoredParameter>, StorageError> {
        parameter_reads::by_key(&mut self.tx, version, key).await
    }

    async fn exportable_recipes(
        &mut self,
        machine: MachineCode,
    ) -> Result<Option<ExportableRecipes>, StorageError> {
        exportable::by_machine_code(&mut self.tx, machine).await
    }
}

/// The read port of the audit views (ADR-0051). No method takes a lock.
///
/// The SQL of the audit entries lives in `audit_reads`, and the SQL of the security events lives
/// in `security_event_reads`. The caller opens the transaction with `Isolation::ReadOnly`.
#[async_trait]
impl AuditReads for PgTransaction {
    async fn entries(
        &mut self,
        filter: &AuditFilter,
        scope: AuditScope,
        before: Option<AuditEntryId>,
        limit: u32,
    ) -> Result<CursorPage<AuditRow>, StorageError> {
        audit_reads::entries(&mut self.tx, filter, scope, before, limit).await
    }

    async fn entry(
        &mut self,
        id: AuditEntryId,
        scope: AuditScope,
    ) -> Result<Option<AuditRecord>, StorageError> {
        audit_reads::entry(&mut self.tx, id, scope).await
    }

    async fn history(
        &mut self,
        recipe: RecipeId,
        before: Option<AuditEntryId>,
        limit: u32,
    ) -> Result<CursorPage<AuditRow>, StorageError> {
        audit_reads::history(&mut self.tx, recipe, before, limit).await
    }

    async fn security_events(
        &mut self,
        filter: &SecurityEventFilter,
        before: Option<SecurityEventId>,
        limit: u32,
    ) -> Result<CursorPage<SecurityEventRow>, StorageError> {
        security_event_reads::security_events(&mut self.tx, filter, before, limit).await
    }

    async fn aggregate_label(
        &mut self,
        aggregate_type: AggregateType,
        id: AggregateId,
    ) -> Result<EntityLabel, StorageError> {
        audit_reads::aggregate_label(&mut self.tx, aggregate_type, id).await
    }
}

/// The read port of the diff (ADR-0050). No method takes a lock.
///
/// The SQL lives in `diff_reads`. The caller opens the transaction with
/// `Isolation::RepeatableRead`, so the flags and the pairs come from one snapshot.
#[async_trait]
impl DiffReads for PgTransaction {
    async fn change_flags(
        &mut self,
        old: Option<RecipeVersionId>,
        new: RecipeVersionId,
    ) -> Result<Vec<ChangeFlags>, StorageError> {
        diff_reads::change_flags(&mut self.tx, old, new).await
    }

    async fn pairs(
        &mut self,
        old: Option<RecipeVersionId>,
        new: Option<RecipeVersionId>,
        keys: &[ParameterKey],
    ) -> Result<DiffSides, StorageError> {
        diff_reads::pairs(&mut self.tx, old, new, keys).await
    }
}
