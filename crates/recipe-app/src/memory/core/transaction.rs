//! The in-memory transaction.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use parking_lot::Mutex;
use recipe_domain::audit::AuditEntry;
use recipe_domain::timestamp::Timestamp;

use recipe_domain::recipe::{ParameterKey, RecipeVersionId};

use super::journal::{DraftWrite, JournalEntry, Lock, LockMode, WriteKind};
use super::machine_replacement::ReplaceEvent;
use super::state::MemoryState;
use super::store::{MemoryStore, Shared};
use crate::error::StorageError;
use crate::memory::sink::RecordedEvent;
use crate::memory::{Fault, FaultPoint};
use crate::ports::{
    AttemptRepository, AuditReads, AuditWritten, DiffReads, DraftRepository, Isolation,
    LoadRequestRepository, MachineLinkReads, NonEmpty, PlantRepository, PlcConnections,
    RecipeReads, RecipeRepository, SessionRepository, SettingRepository, Transaction, TypeCatalog,
    UnitLookup, UserRepository,
};

/// The length of the audit log and of the event list of the sink at the `begin` of a transaction.
///
/// The type solves one problem: a read must see one state. It sees the entries and events that
/// were committed when it began, together with the labels and users of its copy of the state.
#[derive(Clone, Copy, Debug)]
pub(super) struct VisibleLogs {
    /// The number of committed audit entries.
    pub(super) audit: usize,
    /// The number of recorded security events.
    pub(super) events: usize,
}

/// The SQLSTATE that PostgreSQL gives for a write in a `READ ONLY` transaction.
const READ_ONLY_SQL_TRANSACTION: &str = "25006";

/// The cause of the storage error for a write in a read-only transaction.
#[derive(Debug, thiserror::Error)]
#[error("cannot execute a write in a read-only transaction")]
struct WriteInReadOnlyTransaction;

/// An open in-memory transaction.
///
/// It works on a copy of the state. `finish` replaces the shared state and appends
/// the audit entries in one step. A drop without `finish` discards the copy.
/// A read-only transaction cannot `finish`, so it never replaces the shared state.
/// Two open transactions do not exclude each other. The journal records the lock
/// order and no lock blocks.
#[derive(Debug)]
pub struct MemoryTransaction {
    shared: Arc<Mutex<Shared>>,
    state: MemoryState,
    pending_audit: Vec<AuditEntry>,
    now: Timestamp,
    isolation: Isolation,
    visible: VisibleLogs,
    has_written: bool,
    /// The `row_version` that each version lock read, as `PgTransaction` keeps it (ADR-0030).
    locked_versions: BTreeMap<RecipeVersionId, i64>,
}

impl MemoryTransaction {
    pub(super) const fn new(
        shared: Arc<Mutex<Shared>>,
        state: MemoryState,
        now: Timestamp,
        isolation: Isolation,
        visible: VisibleLogs,
    ) -> Self {
        Self {
            shared,
            state,
            pending_audit: Vec::new(),
            now,
            isolation,
            visible,
            has_written: false,
            locked_versions: BTreeMap::new(),
        }
    }

    /// Record the `row_version` that a lock or a status write left on a version.
    ///
    /// The record solves one problem: a status write must follow a lock of the same transaction,
    /// as in `PgTransaction` (ADR-0030).
    pub(crate) fn record_row_version(&mut self, version: RecipeVersionId, row_version: i64) {
        self.locked_versions.insert(version, row_version);
    }

    /// Return the `row_version` that the last lock or status write of this transaction recorded.
    pub(crate) fn recorded_row_version(&self, version: RecipeVersionId) -> Option<i64> {
        self.locked_versions.get(&version).copied()
    }

    /// Return the fault that `fail_insert_unit` set, or `None`.
    pub(crate) fn insert_unit_fault(&self) -> Option<crate::memory::Fault> {
        self.shared.lock().faults.insert_unit
    }

    /// Return the fault that `fail_insert_struct` set, or `None`.
    pub(crate) fn insert_struct_fault(&self) -> Option<crate::memory::Fault> {
        self.shared.lock().faults.insert_struct
    }

    /// Return the fault that `fail_insert_version` set, or `None`.
    pub(crate) fn insert_version_fault(&self) -> Option<crate::memory::Fault> {
        self.shared.lock().faults.insert_version
    }

    /// Return the fault that `fail_parameter_write` set, or `None`.
    pub(crate) fn parameter_write_fault(&self) -> Option<crate::memory::Fault> {
        self.shared.lock().faults.parameter_write
    }

    /// Return `true` once for each `MemoryStore::miss_next` of `lookup`, and `false` after that.
    pub(crate) fn take_missing(&self, lookup: crate::memory::MissingRow) -> bool {
        self.shared.lock().take_missing(lookup)
    }

    /// Count one `type_rows` call and return the identifiers that
    /// `MemoryStore::duplicate_type_row_on_call` makes due.
    pub(crate) fn take_type_row_duplicates(&self) -> Vec<recipe_domain::plant::PlcTypeId> {
        self.shared.lock().take_type_row_duplicates()
    }

    /// Count one `machine_by_code` call for `MemoryStore::replace_machine_at`.
    pub(crate) fn count_machine_read(&self) {
        self.shared
            .lock()
            .run_machine_replacement(ReplaceEvent::MachineRead);
    }

    /// Run the hook of `MemoryStore::on_read_draft`, when one is set.
    pub(crate) fn run_read_draft_hook(&self) {
        MemoryStore::from_shared(Arc::clone(&self.shared)).run_read_draft_hook();
    }

    /// Run the hook of `MemoryStore::on_lock_version_shared`, when one is set.
    pub(crate) fn run_lock_version_hook(&self) {
        MemoryStore::from_shared(Arc::clone(&self.shared)).run_lock_version_hook();
    }

    /// Replace the working copy with the latest committed state, as a lock of PostgreSQL does.
    ///
    /// The method solves one problem: a lock in `READ COMMITTED` reads the latest row, so the
    /// reads after it must not see the older copy of `begin`, and `finish` must not write that
    /// copy back over a commit. Only a `ReadCommitted` transaction without a write refreshes.
    /// A `ReadCommitted` transaction that wrote returns an error, because a refresh would drop
    /// its writes and a merge of the untouched parts has no model in PostgreSQL. Every other
    /// level keeps its copy.
    pub(crate) fn refresh_after_lock(&mut self) -> Result<(), StorageError> {
        if self.isolation != Isolation::ReadCommitted {
            return Ok(());
        }
        if self.has_written {
            return Err(StorageError::invariant(
                "the test store cannot refresh a transaction that wrote before a lock",
            ));
        }
        self.state = self.shared.lock().state.clone();
        Ok(())
    }

    /// Return a copy of the state that `read_draft` sees at the isolation level of the transaction.
    ///
    /// A `RepeatableRead` transaction gets its working copy, which is the state at `begin`. This
    /// models the one snapshot of PostgreSQL in `REPEATABLE READ` (ADR-0050 (f)). Every other
    /// level gets the latest committed state, not the working copy of the transaction.
    pub(crate) fn committed_state(&self) -> MemoryState {
        if self.isolation == Isolation::RepeatableRead {
            return self.state.clone();
        }
        self.shared.lock().state.clone()
    }

    /// Return a copy of the audit entries that were committed at `begin`, with their commit times.
    ///
    /// The entries are in commit order. The entries of this transaction and the entries that
    /// commit after `begin` are not in the result.
    ///
    /// A query uses this method. A command that reads the log after a lock needs the latest log,
    /// as `read_draft` reads the latest state.
    pub(crate) fn audit_at_begin(&self) -> Vec<(Timestamp, AuditEntry)> {
        let shared = self.shared.lock();
        shared
            .audit_times
            .iter()
            .copied()
            .zip(shared.audit.iter().cloned())
            .take(self.visible.audit)
            .collect()
    }

    /// Return a copy of the events that the sink held at `begin`, with their times, in record order.
    ///
    /// A query uses this method. A command that reads the events after a lock needs the latest
    /// events, as `read_draft` reads the latest state.
    pub(crate) fn events_at_begin(&self) -> Vec<RecordedEvent> {
        let mut events = self.shared.lock().sink.recorded();
        events.truncate(self.visible.events);
        events
    }

    /// Return the instant of `now()` in this transaction: the time of the clock at `begin`.
    #[must_use]
    pub const fn now(&self) -> Timestamp {
        self.now
    }

    /// Take the oldest queued fault of `point`, or return `None` (`MemoryStore::fail_next`).
    pub fn take_queued_fault(&self, point: FaultPoint) -> Option<Fault> {
        self.shared.lock().take_queued(point)
    }

    /// Record a lock call in the journal of the store.
    pub fn lock(&self, table: &'static str, mode: LockMode, key: &str) {
        self.shared.lock().journal.push(JournalEntry::Lock(Lock {
            table,
            mode,
            key: key.to_owned(),
        }));
    }

    /// Record a draft write statement in the log of the store.
    pub fn record_draft_write(&self, kind: WriteKind, key: ParameterKey) {
        self.shared
            .lock()
            .draft_writes
            .push(DraftWrite { kind, key });
    }

    /// Return the working copy of the state.
    #[must_use]
    pub const fn state(&self) -> &MemoryState {
        &self.state
    }

    /// Return the working copy of the state for a write.
    ///
    /// The method solves one problem: a write in a read-only level must fail, as it does in
    /// `PgTransaction` (design D7). Both levels of a query are `READ ONLY`, so the method gives
    /// `StorageError::Other` with the SQLSTATE `25006` for them.
    pub fn state_for_write(&mut self) -> Result<&mut MemoryState, StorageError> {
        self.refuse_read_only_write()?;
        self.has_written = true;
        Ok(&mut self.state)
    }

    /// Refuse a `FOR UPDATE` or `FOR SHARE` row lock in a `READ ONLY` level, also when no row matches.
    ///
    /// The method solves one problem: PostgreSQL refuses the statement with `25006` before it
    /// reads a row, so a memory row lock must fail the same way (design D7, ADR-0042 (a)).
    pub fn refuse_row_lock_for_update(&self) -> Result<(), StorageError> {
        self.refuse_read_only_write()
    }

    /// Return the error of a write in a `READ ONLY` transaction, or `Ok` for the other levels.
    ///
    /// A statement that PostgreSQL always runs as a write, such as `INSERT ... ON CONFLICT DO
    /// NOTHING`, calls this method before it reads the state.
    pub fn refuse_read_only_write(&self) -> Result<(), StorageError> {
        if matches!(
            self.isolation,
            Isolation::ReadOnly | Isolation::RepeatableRead
        ) {
            return Err(StorageError::Other {
                sqlstate: Some(READ_ONLY_SQL_TRANSACTION.to_owned()),
                source: Box::new(WriteInReadOnlyTransaction),
            });
        }
        Ok(())
    }
}

#[async_trait]
impl Transaction for MemoryTransaction {
    fn plant(&mut self) -> &mut dyn PlantRepository {
        self
    }

    fn plc_connections(&mut self) -> &mut dyn PlcConnections {
        self
    }

    fn units(&mut self) -> &mut dyn UnitLookup {
        self
    }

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
        self.refuse_read_only_write()?;
        let mut shared = self.shared.lock();
        if let Some(fault) = shared.take_queued(FaultPoint::AppendAudit) {
            return Err(fault.into());
        }
        if let Some(fault) = shared.faults.append_audit {
            return Err(fault.into());
        }
        drop(shared);
        self.pending_audit.extend(entries.iter().cloned());
        Ok(())
    }

    async fn finish(self: Box<Self>, _written: AuditWritten) -> Result<(), StorageError> {
        let this = *self;
        // A query transaction reads one locked state (ADR-0042 (e)), so both levels are read only.
        if matches!(
            this.isolation,
            Isolation::ReadOnly | Isolation::RepeatableRead
        ) {
            return Err(StorageError::invariant(
                "a read-only transaction cannot finish",
            ));
        }
        let mut shared = this.shared.lock();
        if let Some(fault) = shared.take_queued(FaultPoint::Finish) {
            return Err(fault.into());
        }
        if let Some(fault) = shared.faults.finish {
            return Err(fault.into());
        }
        shared.state = this.state;
        shared
            .audit_times
            .extend(std::iter::repeat_n(this.now, this.pending_audit.len()));
        shared.audit.extend(this.pending_audit);
        shared.run_machine_replacement(ReplaceEvent::Commit);
        Ok(())
    }
}

mod settings;
#[cfg(test)]
mod tests;
