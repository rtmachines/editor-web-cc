//! The query `GetMachineLink` (ADR-0227, design D5, D6, and D10).

use recipe_domain::machine_link::{
    EffectiveLinkState, EffectiveLoadRequestState, effective_link_state,
};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::ReferenceNumber;
use recipe_domain::timestamp::Timestamp;

use crate::auth::{CurrentUser, Operation, RequestMeta, authorize};
use crate::context::{AppContext, UseCase};
use crate::error::{AppError, StorageError};
use crate::ports::{
    Isolation, LinkPolicy, LinkStateRow, LinkedRequest, LoadRequestRow, LoadedLookup,
    MachineLinkView,
};

/// The request of `GetMachineLink`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetMachineLinkInput {
    /// The machine of the panel. The caller has already resolved it.
    pub machine: MachineId,
}

/// The result of the comparison of the loaded recipe with the editor (ADR-0227 (z)).
///
/// The type solves one problem: the panel must tell a loaded version that the editor approved from
/// another version and from a recipe that the editor does not know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadedComparison {
    /// The reported hash equals the hash of the approved version of the recipe.
    ApprovedVersion,
    /// The recipe is known, and its approved version has another hash or does not exist.
    OtherVersion,
    /// The adapter reports no loaded recipe, or no recipe of the machine has the reference.
    UnknownRecipe,
}

/// A load request with its effective state at the time of the read.
///
/// The type solves one problem: the stored state alone is wrong after a deadline, and the
/// effective state of `domain-model.md` section 2.5 is never stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveLoadRequest {
    /// The stored row.
    pub row: LoadRequestRow,
    /// The effective state at `MachineLinkStatus::read_at`.
    pub state: EffectiveLoadRequestState,
}

impl EffectiveLoadRequest {
    /// Pair a stored row with its effective state at `now`.
    ///
    /// The function is the one place where a use case derives the effective state of a row, so the
    /// panel and the commands cannot disagree (design D6).
    pub(super) fn at(row: LoadRequestRow, now: Timestamp) -> Self {
        let state = row.times().effective_state(now);
        Self { row, state }
    }
}

/// A request of the link panel: its effective state and the version that it loads.
///
/// The type solves one problem: the panel shows the reference number and the version number of a
/// request (`design-system.md` section 10.15), and `EffectiveLoadRequest` also serves the commands
/// that read no recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkRequest {
    /// The stored row and its effective state.
    pub request: EffectiveLoadRequest,
    /// The reference number of the recipe of the loaded version.
    pub reference: ReferenceNumber,
    /// The number of the loaded version.
    pub version_number: u32,
}

impl LinkRequest {
    /// Pair a stored row and its version with its effective state at `now`.
    ///
    /// The commands that read the active request in their transaction use it, so the panel and the
    /// commands build one `LinkRequest` the same way (design D6).
    pub(super) fn at(linked: LinkedRequest, now: Timestamp) -> Self {
        let LinkedRequest {
            row,
            reference,
            version_number,
        } = linked;
        Self {
            request: EffectiveLoadRequest::at(row, now),
            reference,
            version_number,
        }
    }
}

/// The status part of the link panel of one machine (design D10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineLinkStatus {
    /// `now()` of the snapshot. Every effective state is computed at this time.
    pub read_at: Timestamp,
    /// The effective link state: `no_link` or the reported state.
    pub state: EffectiveLinkState,
    /// The stored row of the last applied report, also when it is stale. The panel shows its time.
    pub link: Option<LinkStateRow>,
    /// The comparison of the loaded recipe. It is `None` when the effective link state is `no_link`.
    pub loaded: Option<LoadedComparison>,
    /// The request in the effective state `pending`, `claimed`, or `unknown`.
    pub active: Option<LinkRequest>,
    /// The last finished request, also a `pending` request after its claim deadline.
    pub last_finished: Option<LinkRequest>,
}

/// Shows the link state and the load requests of one machine.
///
/// The query solves one problem: the panel needs the link state, the active request, and the last
/// finished request from one snapshot, with the effective states of `domain-model.md` section 2.5.
/// It takes no lock and writes nothing. It also runs in read-only mode.
#[derive(Clone)]
pub struct GetMachineLink {
    ctx: AppContext,
    policy: LinkPolicy,
}

impl UseCase for GetMachineLink {
    const OPERATION: Operation = Operation::GetMachineLink;
}

impl GetMachineLink {
    /// Build the query over a context and the link settings.
    #[must_use]
    pub const fn new(ctx: AppContext, policy: LinkPolicy) -> Self {
        Self { ctx, policy }
    }

    /// Return the status part of the link panel of one machine.
    ///
    /// # Errors
    ///
    /// Returns `Forbidden` (`E-WEB-002`) when the role lacks the permission.
    /// Returns `AppError::Storage` when the database fails.
    #[tracing::instrument(name = "use_case", skip_all, fields(operation = %Self::OPERATION))]
    pub async fn execute(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: GetMachineLinkInput,
    ) -> Result<MachineLinkStatus, AppError> {
        authorize(Self::OPERATION, user, meta, self.ctx.security.as_ref()).await?;
        let view = self.read(input.machine).await?;
        Ok(self.status(view)?)
    }

    /// Read the snapshot in one `ReadOnly` transaction. The transaction ends when the function returns.
    async fn read(&self, machine: MachineId) -> Result<MachineLinkView, StorageError> {
        let mut tx = self.ctx.uow.begin(Isolation::ReadOnly).await?;
        tx.machine_link_reads().machine_link(machine).await
    }

    /// Apply the effective-state rules at the time of the snapshot.
    fn status(&self, view: MachineLinkView) -> Result<MachineLinkStatus, StorageError> {
        let now = view.read_at;
        let state = effective_link_state(
            view.link.as_ref().map(LinkStateRow::stored),
            now,
            self.policy.stale_after,
        );
        let loaded = match state {
            EffectiveLinkState::NoLink => None,
            EffectiveLinkState::Reported(_) => Some(compare(&view)),
        };
        let active = view
            .active
            .map(|linked| LinkRequest::at(linked, now))
            .filter(|request| request.request.state.is_active());
        let last_finished = view
            .last_finished
            .map(|linked| LinkRequest::at(linked, now))
            .map(|request| {
                if request.request.state.is_finished() {
                    Ok(request)
                } else {
                    Err(StorageError::invariant(
                        "the last finished load request is active",
                    ))
                }
            })
            .transpose()?;
        Ok(MachineLinkStatus {
            read_at: now,
            state,
            link: view.link,
            loaded,
            active,
            last_finished,
        })
    }
}

/// Compare the loaded recipe of the link row with the approved version that the editor knows.
fn compare(view: &MachineLinkView) -> LoadedComparison {
    let reported = view
        .link
        .as_ref()
        .and_then(|link| link.loaded.as_ref())
        .map(|loaded| loaded.content_sha256);
    match (view.loaded_lookup, reported) {
        (LoadedLookup::Known { approved_sha256 }, Some(hash)) if approved_sha256 == Some(hash) => {
            LoadedComparison::ApprovedVersion
        }
        (LoadedLookup::Known { .. }, Some(_)) => LoadedComparison::OtherVersion,
        _ => LoadedComparison::UnknownRecipe,
    }
}
