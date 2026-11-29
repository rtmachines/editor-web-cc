//! Port of the link state and the status report (`data-model.md` section 3.19, ADR-0227, design D5).

use std::time::Duration;

use async_trait::async_trait;
use recipe_domain::export::Sha256;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{
    AdapterRunId, LoadRequestId, MachineState, ReportSeq, StoredLinkState,
};
use recipe_domain::plant::{MachineCode, MachineId};
use recipe_domain::recipe::ReferenceNumber;
use recipe_domain::timestamp::Timestamp;

use crate::error::StorageError;

/// Default of `machine_link.stale_after` in seconds (`reliability.md` section 7.11).
const DEFAULT_STALE_AFTER_SECONDS: u64 = 30;
/// Default of `machine_link.result_timeout` in seconds (`reliability.md` section 7.11).
const DEFAULT_RESULT_TIMEOUT_SECONDS: u64 = 120;

/// The two settings that `MachineLinkStore::record` applies (`reliability.md` section 7.11).
///
/// The type solves one problem: the run rule needs `machine_link.stale_after` and the lease needs
/// `machine_link.result_timeout`, and both come from the settings, not from the store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkPolicy {
    /// The age from which a link row is stale (`machine_link.stale_after`).
    pub stale_after: Duration,
    /// The time that a lease adds to `now()` (`machine_link.result_timeout`).
    pub result_timeout: Duration,
}

impl Default for LinkPolicy {
    /// Return the values of `reliability.md` section 7.11.
    fn default() -> Self {
        Self {
            stale_after: Duration::from_secs(DEFAULT_STALE_AFTER_SECONDS),
            result_timeout: Duration::from_secs(DEFAULT_RESULT_TIMEOUT_SECONDS),
        }
    }
}

/// The recipe that an adapter reports as loaded on a machine.
///
/// The type solves one problem: the three loaded columns are all set or all empty (`data-model.md`
/// section 3.19), so they travel as one value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedRecipe {
    /// The reference number of the recipe. The editor may not know it.
    pub reference: ReferenceNumber,
    /// The version number, from 1 to `i32::MAX`.
    pub version: u32,
    /// The hash that the adapter reports for the loaded version.
    pub content_sha256: Sha256,
}

/// One machine entry of a status report (ADR-0227 (q), (r)).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusEntry {
    /// The code of the machine.
    pub machine: MachineCode,
    /// The reported state.
    pub state: MachineState,
    /// The loaded recipe, or `None` when the adapter does not know it.
    pub loaded: Option<LoadedRecipe>,
    /// The load request that the adapter executes on this machine. It renews the claim.
    pub claim: Option<LoadRequestId>,
}

/// A status report after the use case parsed and checked its body.
///
/// The type solves one problem: `record` needs the account, the run, and the entries together. The
/// use case has already refused an empty list, a long list, and a repeated code (`E-LNK-010`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusReport {
    /// The account that sent the report.
    pub account: UserId,
    /// The run of the adapter.
    pub run_id: AdapterRunId,
    /// The number of the report in that run.
    pub seq: ReportSeq,
    /// The entries, each code once.
    pub entries: Vec<StatusEntry>,
}

/// A load request as the adapter sees it in an answer (ADR-0227 (v)).
///
/// The type solves one problem: the answer needs the code of the machine and the reference and
/// number of the version, which are not columns of the request row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRequest {
    /// The id of the request.
    pub id: LoadRequestId,
    /// The code of the machine.
    pub machine: MachineCode,
    /// The reference number of the recipe.
    pub reference: ReferenceNumber,
    /// The number of the version.
    pub version: u32,
    /// The hash of the version at the time of the request.
    pub content_sha256: Sha256,
    /// The result deadline. It is set for a claimed request.
    pub result_deadline: Option<Timestamp>,
}

/// Why an entry changed nothing (ADR-0227 (s)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryRefusal {
    /// No machine has the code (`E-PLT-019`).
    UnknownMachine,
    /// Only an archived machine has the code (`E-PLT-010`).
    ArchivedMachine,
    /// The same run and account sent a `seq` that is not higher (`E-LNK-012`).
    StaleSeq,
    /// Another run or account reported while the stored row is fresh (`E-LNK-016`).
    OtherRun,
}

/// The result of one entry of a status report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryResult {
    /// The entry replaced the row. The fields follow ADR-0227 (t).
    Applied {
        /// The request of the machine in the effective state `pending`.
        pending: Option<OpenRequest>,
        /// The request in the stored state `claimed` by this account, also when its result is unknown.
        claimed: Option<OpenRequest>,
        /// The `claim` of the entry when it names no such claimed request.
        claim_lost: Option<LoadRequestId>,
    },
    /// The entry changed nothing. `claim_lost` is set for `StaleSeq` and `OtherRun` only (ADR-0227 (u)).
    Refused {
        /// The reason.
        reason: EntryRefusal,
        /// The `claim` of the entry when it names no claimed request of this account.
        claim_lost: Option<LoadRequestId>,
    },
}

/// The result of one entry, with the code that the report named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryOutcome {
    /// The code of the entry.
    pub machine: MachineCode,
    /// What the report did with the entry.
    pub result: EntryResult,
}

/// A row of `machine_link_state` (`data-model.md` section 3.19).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkStateRow {
    /// The machine. It is the primary key.
    pub machine: MachineId,
    /// The state of the last applied report.
    pub state: MachineState,
    /// The run of that report.
    pub run_id: AdapterRunId,
    /// The number of that report in its run.
    pub seq: ReportSeq,
    /// The loaded recipe of that report, or `None`.
    pub loaded: Option<LoadedRecipe>,
    /// The account that sent that report.
    pub reported_by: UserId,
    /// The time at which the editor applied that report.
    pub received_at: Timestamp,
}

impl LinkStateRow {
    /// Return the part of the row that the freshness rule needs.
    #[must_use]
    pub const fn stored(&self) -> StoredLinkState {
        StoredLinkState {
            state: self.state,
            received_at: self.received_at,
        }
    }
}

/// Pool-level port of the adapter status report (ADR-0227 (w), design D5).
///
/// The port solves one problem: a status report writes no audit entry, so it cannot use
/// `UnitOfWork::commit`. It is the fifth write port, a store write like `LoginAttemptStore`. It
/// runs in its own short transaction, also in read-only mode.
#[async_trait]
pub trait MachineLinkStore: Send + Sync {
    /// Apply one status report in one short transaction (`data-model.md` section 6).
    ///
    /// The store sorts the entries once by machine id. It takes each `machine FOR SHARE`, runs each
    /// upsert, then each lease update, each step in that order. It sets
    /// `received_at = GREATEST(received_at, now())`. A report of the stored run and account applies
    /// only with a higher `seq`. A report of another run or account applies only to a stale row. An
    /// entry with a `claim` of its own account in the stored state `claimed` sets
    /// `result_deadline = GREATEST(result_deadline, now() + policy.result_timeout)`. The list holds
    /// one outcome per entry, in the order of `report.entries`.
    async fn record(
        &self,
        report: &StatusReport,
        policy: &LinkPolicy,
    ) -> Result<Vec<EntryOutcome>, StorageError>;
}
