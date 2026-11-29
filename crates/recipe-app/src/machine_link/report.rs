//! The adapter report `ReportMachineState` (ADR-0227 (q) to (u), design D4, D5, and D7).

use std::collections::BTreeSet;
use std::sync::Arc;

use recipe_domain::machine_link::{AdapterRunId, LinkError, ReportSeq};
use recipe_domain::plant::MachineCode;

use crate::auth::{CurrentUser, Operation, RequestMeta, authorize};
use crate::context::{AppContext, UseCase};
use crate::error::AppError;
use crate::ports::{EntryOutcome, LinkPolicy, MachineLinkStore, StatusEntry, StatusReport};

/// The largest entry list of one report: `machine_link.report_max_machines` (`reliability.md`
/// section 7.11, ADR-0227 (r)).
pub(crate) const REPORT_MAX_MACHINES: usize = 32;

/// The request of `ReportMachineState`.
///
/// The type solves one problem: the route parses the JSON body into value objects and the use
/// case needs the account of the caller as well. The account comes from the `CurrentUser`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportMachineStateInput {
    /// The run of the adapter.
    pub run_id: AdapterRunId,
    /// The number of the report in that run.
    pub seq: ReportSeq,
    /// The entries of the report. The use case checks the list.
    pub entries: Vec<StatusEntry>,
}

/// Applies the status report of an adapter to the link state of its machines.
///
/// The use case solves one problem: a status report is operational state, not a change of plant
/// or recipe data. It writes no audit entry (I13), so it cannot use `UnitOfWork::commit`. It calls
/// `MachineLinkStore::record` once, in its own short transaction, also in read-only mode.
#[derive(Clone)]
pub struct ReportMachineState {
    ctx: AppContext,
    store: Arc<dyn MachineLinkStore>,
    policy: LinkPolicy,
}

impl UseCase for ReportMachineState {
    const OPERATION: Operation = Operation::ReportMachineState;
}

impl ReportMachineState {
    /// Build the use case over a context, the store of the link state, and the link settings.
    #[must_use]
    pub fn new(ctx: AppContext, store: Arc<dyn MachineLinkStore>, policy: LinkPolicy) -> Self {
        Self { ctx, store, policy }
    }

    /// Apply one status report and return one outcome per entry, in the order of the entries.
    ///
    /// An entry that the run rule or the machine lookup refuses changes nothing. The other
    /// entries apply (ADR-0227 (s)).
    ///
    /// # Errors
    ///
    /// Returns `Forbidden` (`E-WEB-002`) when the role lacks `MachineLinkReport`.
    /// Returns `LinkError::BadEntryList` (`E-LNK-010`) for an empty list, a list above
    /// `machine_link.report_max_machines`, or a machine code twice.
    /// Returns `LinkError::BadBody` (`E-LNK-009`) for a loaded version above `i32::MAX`.
    /// Returns `AppError::Storage` when the database fails.
    #[tracing::instrument(name = "use_case", skip_all, fields(operation = %Self::OPERATION))]
    pub async fn execute(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: ReportMachineStateInput,
    ) -> Result<Vec<EntryOutcome>, AppError> {
        authorize(Self::OPERATION, user, meta, self.ctx.security.as_ref()).await?;
        check_entry_list(&input.entries)?;
        check_loaded_versions(&input.entries)?;
        let report = StatusReport {
            account: user.user(),
            run_id: input.run_id,
            seq: input.seq,
            entries: input.entries,
        };
        Ok(self.store.record(&report, &self.policy).await?)
    }
}

/// Refuse an empty list, a long list, and a machine code twice (`E-LNK-010`).
fn check_entry_list(entries: &[StatusEntry]) -> Result<(), LinkError> {
    let mut seen: BTreeSet<&MachineCode> = BTreeSet::new();
    let is_distinct = entries.iter().all(|entry| seen.insert(&entry.machine));
    if entries.is_empty() || entries.len() > REPORT_MAX_MACHINES || !is_distinct {
        return Err(LinkError::BadEntryList);
    }
    Ok(())
}

/// Refuse a loaded version above `i32::MAX` (`E-LNK-009`). The column `loaded_version` is an
/// `INTEGER`, so the store would report such a value as a row defect.
fn check_loaded_versions(entries: &[StatusEntry]) -> Result<(), LinkError> {
    let is_too_high = |entry: &StatusEntry| {
        entry
            .loaded
            .as_ref()
            .is_some_and(|loaded| i32::try_from(loaded.version).is_err())
    };
    match entries.iter().position(is_too_high) {
        Some(index) => Err(LinkError::BadBody {
            path: format!("$.machines[{index}].loaded.version"),
        }),
        None => Ok(()),
    }
}
