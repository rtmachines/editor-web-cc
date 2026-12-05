//! The in-memory unit of work.

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use parking_lot::Mutex;
use recipe_domain::audit::AuditEntry;
use recipe_domain::plant::Machine;
use recipe_domain::plant::PlcTypeId;
use recipe_domain::timestamp::Timestamp;

use super::journal::{DraftWrite, JournalEntry};
use super::machine_replacement::{MachineReplacement, ReplaceEvent, ReplaceTrigger, run_due};
use super::state::MemoryState;
use super::transaction::{MemoryTransaction, VisibleLogs};
use crate::error::StorageError;
use crate::memory::{Fault, FaultPoint, MemoryClock, MemorySink, MissingRow};
use crate::ports::Clock as _;
use crate::ports::{Isolation, Transaction, UnitOfWork};

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Faults {
    pub(super) begin: Option<Fault>,
    pub(super) append_audit: Option<Fault>,
    pub(super) finish: Option<Fault>,
    pub(super) insert_unit: Option<Fault>,
    pub(super) insert_struct: Option<Fault>,
    pub(super) insert_version: Option<Fault>,
    pub(super) parameter_write: Option<Fault>,
    /// The fault of `fail_begin_after_commit` and the number of committed audit entries when
    /// the method armed it.
    pub(super) begin_after_commit: Option<(Fault, usize)>,
}

/// The change that a race test makes. It gets the store.
type Hook = Box<dyn FnOnce(&MemoryStore) + Send>;

/// A change that runs once, just before the next `read_draft`.
#[derive(Default)]
pub(super) struct ReadDraftHook(Option<Hook>);

impl fmt::Debug for ReadDraftHook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_some() {
            "ReadDraftHook(set)"
        } else {
            "ReadDraftHook(empty)"
        })
    }
}

/// A change that runs once, just before the lock of the next `ReadCommitted` transaction.
#[derive(Default)]
pub(super) struct LockVersionHook(Option<Hook>);

impl fmt::Debug for LockVersionHook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_some() {
            "LockVersionHook(set)"
        } else {
            "LockVersionHook(empty)"
        })
    }
}

/// The state that all clones of a store and all its transactions share.
#[derive(Debug)]
pub(super) struct Shared {
    pub(super) state: MemoryState,
    pub(super) audit: Vec<AuditEntry>,
    /// The commit time of each entry of `audit`, in the same order (`occurred_at` in SQL).
    pub(super) audit_times: Vec<Timestamp>,
    pub(super) journal: Vec<JournalEntry>,
    pub(super) draft_writes: Vec<DraftWrite>,
    pub(super) faults: Faults,
    pub(super) queued_faults: Vec<(FaultPoint, Fault)>,
    /// The lookups that return `None` once, although the row exists (`miss_next`).
    pub(super) missing_rows: Vec<MissingRow>,
    /// The pending duplicates of `type_rows` (`duplicate_type_row_on_call`).
    pub(super) type_row_duplicates: Vec<TypeRowDuplicate>,
    pub(super) clock: MemoryClock,
    pub(super) read_draft_hook: ReadDraftHook,
    pub(super) lock_version_hook: LockVersionHook,
    /// The replacement of a machine that `replace_machine_at` armed.
    pub(super) machine_replacement: Option<MachineReplacement>,
    /// The security event sink of the store. It shares the clock (ADR-0051 (a)).
    pub(super) sink: MemorySink,
}

/// A duplicate row that `type_rows` adds when its call counter reaches zero.
#[derive(Debug)]
pub(super) struct TypeRowDuplicate {
    calls_left: u32,
    id: PlcTypeId,
}

impl Default for Shared {
    /// Build an empty state with the default clock, shared by the sink.
    fn default() -> Self {
        Self::with_clock(MemoryClock::default())
    }
}

impl Shared {
    /// Build an empty state whose transactions and sink take their time from `clock`.
    fn with_clock(clock: MemoryClock) -> Self {
        Self {
            state: MemoryState::default(),
            audit: Vec::new(),
            audit_times: Vec::new(),
            journal: Vec::new(),
            draft_writes: Vec::new(),
            faults: Faults::default(),
            queued_faults: Vec::new(),
            missing_rows: Vec::new(),
            type_row_duplicates: Vec::new(),
            sink: MemorySink::with_clock(clock.clone()),
            clock,
            read_draft_hook: ReadDraftHook::default(),
            lock_version_hook: LockVersionHook::default(),
            machine_replacement: None,
        }
    }

    /// Take the oldest queued fault of `point` out of the queue, or return `None`.
    pub(super) fn take_queued(&mut self, point: FaultPoint) -> Option<Fault> {
        let index = self
            .queued_faults
            .iter()
            .position(|(queued, _fault)| *queued == point)?;
        Some(self.queued_faults.remove(index).1)
    }

    /// Count `event` for the armed machine replacement and run it when it is due.
    pub(super) fn run_machine_replacement(&mut self, event: ReplaceEvent) {
        let now = self.clock.now();
        run_due(&mut self.machine_replacement, event, &mut self.state, now);
    }

    /// Take one pending miss of `lookup` out of the list and return `true`, or return `false`.
    pub(super) fn take_missing(&mut self, lookup: MissingRow) -> bool {
        let Some(index) = self
            .missing_rows
            .iter()
            .position(|queued| *queued == lookup)
        else {
            return false;
        };
        self.missing_rows.remove(index);
        true
    }

    /// Count one call of `type_rows` and return the identifiers whose duplicate is due.
    pub(super) fn take_type_row_duplicates(&mut self) -> Vec<PlcTypeId> {
        let mut due = Vec::new();
        self.type_row_duplicates.retain_mut(|pending| {
            pending.calls_left = pending.calls_left.saturating_sub(1);
            if pending.calls_left == 0 {
                due.push(pending.id);
                return false;
            }
            true
        });
        due
    }
}

/// An in-memory `UnitOfWork`.
///
/// The type solves one problem: a use case test needs a transaction with all or
/// nothing semantics (R29), a record of the lock order, and failure injection, with
/// no database. A clone shares the state. A transaction works on a copy of the state
/// and replaces the shared state only at `finish`.
#[derive(Clone, Debug, Default)]
pub struct MemoryStore {
    shared: Arc<Mutex<Shared>>,
}

impl MemoryStore {
    /// Build an empty store whose transactions take their time from `clock`.
    ///
    /// The time of `now()` in SQL is the time of the clock at `begin`. A seed helper uses
    /// the time of the clock at the call.
    #[must_use]
    pub fn with_clock(clock: MemoryClock) -> Self {
        Self {
            shared: Arc::new(Mutex::new(Shared::with_clock(clock))),
        }
    }

    /// Return a handle of the security event sink of the store.
    ///
    /// The handle shares the events and the clock of the store. The read model of the audit
    /// views reads these events (ADR-0051 (a)).
    #[must_use]
    pub fn sink(&self) -> MemorySink {
        self.shared.lock().sink.clone()
    }

    /// Build a handle of the store that owns `shared`.
    pub(super) const fn from_shared(shared: Arc<Mutex<Shared>>) -> Self {
        Self { shared }
    }

    /// Return a handle of the clock of the store. The handle shares the time.
    #[must_use]
    pub fn clock(&self) -> MemoryClock {
        self.shared.lock().clock.clone()
    }

    /// Change the committed state outside a transaction. The seed helpers use it.
    ///
    /// The closure gets the state and the current time of the clock.
    pub(crate) fn update_state<R>(
        &self,
        change: impl FnOnce(&mut MemoryState, Timestamp) -> R,
    ) -> R {
        let mut shared = self.shared.lock();
        let now = shared.clock.now();
        change(&mut shared.state, now)
    }

    /// Open a transaction and return its concrete type.
    ///
    /// The port method `begin` boxes the result. A test and an adapter of a later
    /// task use this method to reach `lock` and `state_for_write`.
    ///
    /// # Errors
    ///
    /// Returns the fault that `fail_begin` set. The journal then holds no `Begin` line.
    pub fn begin_memory(&self, isolation: Isolation) -> Result<MemoryTransaction, StorageError> {
        let mut shared = self.shared.lock();
        if let Some(fault) = shared.take_queued(FaultPoint::Begin) {
            return Err(fault.into());
        }
        if let Some(fault) = shared.faults.begin {
            return Err(fault.into());
        }
        if let Some((fault, armed_at)) = shared.faults.begin_after_commit
            && shared.audit.len() > armed_at
        {
            shared.faults.begin_after_commit = None;
            return Err(fault.into());
        }
        shared.journal.push(JournalEntry::Begin(isolation));
        let visible = VisibleLogs {
            audit: shared.audit.len(),
            events: shared.sink.recorded_count(),
        };
        Ok(MemoryTransaction::new(
            Arc::clone(&self.shared),
            shared.state.clone(),
            shared.clock.now(),
            isolation,
            visible,
        ))
    }

    /// Run `work` as one pool-level transaction that commits at once (`LoginAttemptStore`,
    /// `SessionStore`).
    ///
    /// The method solves one problem: a pool port opens its own transaction and cannot use
    /// `UnitOfWork::commit`, because it writes no audit entry. It honours the fault of
    /// `fail_begin`, journals a `Begin` line, and gives `work` the committed state, the time of the
    /// clock, and the journal. The mutex stays locked while `work` runs, so the work is atomic.
    ///
    /// # Errors
    ///
    /// Returns the fault that `fail_begin` set. The journal then holds no `Begin` line.
    pub(crate) fn pool_transaction<R>(
        &self,
        isolation: Isolation,
        work: impl FnOnce(&mut MemoryState, Timestamp, &mut Vec<JournalEntry>) -> R,
    ) -> Result<R, StorageError> {
        let mut shared = self.shared.lock();
        if let Some(fault) = shared.faults.begin {
            return Err(fault.into());
        }
        shared.journal.push(JournalEntry::Begin(isolation));
        let now = shared.clock.now();
        let Shared { state, journal, .. } = &mut *shared;
        Ok(work(state, now, journal))
    }

    /// Return a copy of the committed audit entries, in commit order.
    #[must_use]
    pub fn audit_entries(&self) -> Vec<AuditEntry> {
        self.shared.lock().audit.clone()
    }

    /// Return a copy of the lock journal, in call order. Rolled back transactions stay in it.
    #[must_use]
    pub fn journal(&self) -> Vec<JournalEntry> {
        self.shared.lock().journal.clone()
    }

    /// Return a copy of the draft write log, in call order. Rolled back transactions stay in it.
    #[must_use]
    pub fn draft_writes(&self) -> Vec<DraftWrite> {
        self.shared.lock().draft_writes.clone()
    }

    /// Return a copy of the committed state.
    #[must_use]
    pub fn state(&self) -> MemoryState {
        self.shared.lock().state.clone()
    }

    /// Make every later `begin` fail with `fault`.
    pub fn fail_begin(&self, fault: Fault) {
        self.shared.lock().faults.begin = Some(fault);
    }

    /// Make the first `begin_memory` after the next commit fail with `fault`. Later calls succeed.
    ///
    /// The method solves one problem: a handler reads the state after its command committed,
    /// and a test needs that read to fail while the command succeeds. A `begin` before the
    /// commit passes, so the command runs. A commit is a growth of the committed audit log,
    /// because every command commit writes at least one entry. The failure leaves no `Begin`
    /// line in the journal. `pool_transaction` does not take part.
    pub fn fail_begin_after_commit(&self, fault: Fault) {
        let mut shared = self.shared.lock();
        let committed = shared.audit.len();
        shared.faults.begin_after_commit = Some((fault, committed));
    }

    /// Make the next `times` calls at `point` fail with `fault`. Later calls succeed.
    ///
    /// The method solves one problem: a retry test needs a failure that happens once or twice
    /// and then stops, while the `fail_*` methods fail every later call. A queued failure at
    /// `Begin` leaves no `Begin` line in the journal.
    pub fn fail_next(&self, point: FaultPoint, fault: Fault, times: u32) {
        let mut shared = self.shared.lock();
        for _ in 0..times {
            shared.queued_faults.push((point, fault));
        }
    }

    /// Make every later `append_audit` fail with `fault`.
    pub fn fail_append_audit(&self, fault: Fault) {
        self.shared.lock().faults.append_audit = Some(fault);
    }

    /// Make every later `finish` fail with `fault`.
    pub fn fail_finish(&self, fault: Fault) {
        self.shared.lock().faults.finish = Some(fault);
    }

    /// Make every later `insert_unit` fail with `fault`.
    ///
    /// The domain check of the command runs first and passes, so the failure models the
    /// second line of the database (`unit_path_unique`, `unit_parent_exists`).
    pub fn fail_insert_unit(&self, fault: Fault) {
        self.shared.lock().faults.insert_unit = Some(fault);
    }

    /// Make every later `insert_struct` fail with `fault`.
    ///
    /// The domain check of the command runs first and passes, so the failure models the
    /// second line of the database (`plc_type_named_unique`).
    pub fn fail_insert_struct(&self, fault: Fault) {
        self.shared.lock().faults.insert_struct = Some(fault);
    }

    /// Make every later `insert_version` fail with `fault`.
    ///
    /// The domain check of the command runs first and passes, so the failure models the
    /// second line of the database (`recipe_version_one_live_draft`).
    pub fn fail_insert_version(&self, fault: Fault) {
        self.shared.lock().faults.insert_version = Some(fault);
    }

    /// Make every later `insert_parameter` and `update_definition` fail with `fault`.
    ///
    /// The domain check of the command runs first and passes, so the failure models the
    /// second line of the database (`parameter_tag_unique`, `parameter_plc_symbol_ci_unique`).
    pub fn fail_parameter_write(&self, fault: Fault) {
        self.shared.lock().faults.parameter_write = Some(fault);
    }

    /// Run `hook` once, just before the next `read_draft` of any transaction.
    ///
    /// The method solves one problem: a request can read the root, and another request can
    /// commit before the first request reads the draft. The hook makes that commit. A second
    /// call replaces a hook that did not run yet.
    pub fn on_read_draft(&self, hook: impl FnOnce(&Self) + Send + 'static) {
        self.shared.lock().read_draft_hook = ReadDraftHook(Some(Box::new(hook)));
    }

    /// Take the hook of `on_read_draft` out of the store and run it without a lock.
    pub(super) fn run_read_draft_hook(&self) {
        let hook = self.shared.lock().read_draft_hook.0.take();
        if let Some(hook) = hook {
            hook(self);
        }
    }

    /// Run `hook` once, just before the next `lock_version_shared`.
    ///
    /// The method solves one problem: the export reads the recipe in a `ReadOnly` transaction,
    /// and another request can commit before the export locks the version in its
    /// `ReadCommitted` transaction (step 3). The hook makes that commit. It runs inside
    /// `lock_version_shared`, and the lock then reads the latest committed row, as the lock of
    /// PostgreSQL does. A `begin` does not run the hook. A hook can arm the next hook. A second
    /// call replaces a hook that did not run yet.
    pub fn on_lock_version_shared(&self, hook: impl FnOnce(&Self) + Send + 'static) {
        self.shared.lock().lock_version_hook = LockVersionHook(Some(Box::new(hook)));
    }

    /// Take the hook of `on_lock_version_shared` out of the store and run it without a lock.
    pub(super) fn run_lock_version_hook(&self) {
        let hook = self.shared.lock().lock_version_hook.0.take();
        if let Some(hook) = hook {
            hook(self);
        }
    }

    /// Replace the live machine with the code of `replacement` just after the event `trigger`.
    ///
    /// The method solves one problem: a request reads a machine by code, and another request
    /// can archive that machine and create a new one with the same code before the first
    /// request ends (ADR-0239). The replacement archives the live machine with the code and
    /// inserts `replacement`, which must be live and have that code. It runs once. The event
    /// itself sees the old state. A `begin` after the event sees the new machine. A second call
    /// replaces a replacement that did not run yet. A trigger with the number 0 arms nothing.
    pub fn replace_machine_at(&self, trigger: ReplaceTrigger, replacement: Machine) {
        self.shared.lock().machine_replacement = MachineReplacement::new(trigger, replacement);
    }

    /// Make the next call of `lookup` return `Ok(None)`, although the row exists.
    ///
    /// The method solves one problem: a command reads a row that it just read or that the
    /// plant must hold. Only a defect of the storage makes such a row vanish between two reads.
    /// The miss models that defect. It fires once per call of the method, it takes no
    /// lock, and it writes no journal line. A second call queues one more miss.
    pub fn miss_next(&self, lookup: MissingRow) {
        self.shared.lock().missing_rows.push(lookup);
    }

    /// Add one more row with the identifier `id` to the result of the `call`-th next `type_rows`.
    ///
    /// The method solves one problem: the storage keeps one row for each type identifier.
    /// A command can meet two rows with one identifier only through a defect of the storage.
    /// The extra row copies the kept row with that identifier. Call 1 is the next call. A call
    /// that holds no row with that identifier gets no extra row. A call of 0 never fires.
    pub fn duplicate_type_row_on_call(&self, call: u32, id: PlcTypeId) {
        if call == 0 {
            return;
        }
        self.shared
            .lock()
            .type_row_duplicates
            .push(TypeRowDuplicate {
                calls_left: call,
                id,
            });
    }

    /// Stop all failures that the `fail_*` methods started.
    pub fn clear_failures(&self) {
        let mut shared = self.shared.lock();
        shared.faults = Faults::default();
        shared.queued_faults.clear();
        shared.missing_rows.clear();
        shared.type_row_duplicates.clear();
    }
}

#[async_trait]
impl UnitOfWork for MemoryStore {
    async fn begin(&self, isolation: Isolation) -> Result<Box<dyn Transaction>, StorageError> {
        Ok(Box::new(self.begin_memory(isolation)?))
    }
}
