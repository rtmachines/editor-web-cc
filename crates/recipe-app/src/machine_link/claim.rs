//! The command `ClaimLoadRequest` (ADR-0227, design D7 and decision 11).

use std::time::Duration;

use recipe_domain::audit::{AuditEntry, AuditTarget, RowAction, RowChange};
use recipe_domain::machine_link::{
    EffectiveLoadRequestState, LinkError, LoadRequestId, LoadRequestState,
};
use recipe_domain::plant::{Machine, MachineId, PlantError};
use recipe_domain::recipe::VersionState;
use recipe_domain::timestamp::Timestamp;

use crate::auth::{CurrentUser, Operation, RequestMeta, authorize};
use crate::context::{AppContext, UseCase, audit_context};
use crate::error::{AppError, Missing, StorageError};
use crate::ports::{Isolation, LinkPolicy, LoadRequestRow, Locked, NonEmpty};

/// The request of `ClaimLoadRequest`.
///
/// The type solves one problem: the route parses the `{request_id}` of the URL into a value
/// object, and the use case must not parse it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClaimLoadRequestInput {
    /// The `{request_id}` of the URL.
    pub request_id: LoadRequestId,
}

/// Claims a `pending` load request for the adapter account.
///
/// The use case solves one problem: the adapter must take a request before it writes to the PLC,
/// and two adapters must not take the same request. It locks `machine FOR SHARE`,
/// `recipe_version FOR SHARE`, and then the request `FOR UPDATE` (ADR-0015) and applies the first
/// rule of D7 that matches. A repeated claim by the same account writes no entry (I13). The claim
/// does not run the `loadable` check and takes no export permit (decision 11).
#[derive(Clone)]
pub struct ClaimLoadRequest {
    ctx: AppContext,
    policy: LinkPolicy,
}

impl UseCase for ClaimLoadRequest {
    const OPERATION: Operation = Operation::ClaimLoadRequest;
}

impl ClaimLoadRequest {
    /// Build the use case over a context and the link settings.
    #[must_use]
    pub const fn new(ctx: AppContext, policy: LinkPolicy) -> Self {
        Self { ctx, policy }
    }

    /// Run the command.
    ///
    /// The command reads the machine and the version of the request without a lock, because the
    /// identity columns never change (I26). It then takes its locks, reads the request, and
    /// computes the effective state with `now()` of its transaction. The first rule that matches
    /// gives the answer.
    ///
    /// # Errors
    ///
    /// Returns `Forbidden` (`E-WEB-002`) when the role lacks `MachineLinkReport`.
    /// Returns `LinkError::LoadRequestNotFound` (`E-LNK-004`) when no request has the id.
    /// Returns `LinkError::LoadRequestNotPending` (`E-LNK-006`) for a stored state other than
    /// `pending` that this account did not claim (rule 2).
    /// Returns `LinkError::ClaimDeadlinePassed` (`E-LNK-005`) for a `pending` request from its
    /// claim deadline (rule 3).
    /// Returns `PlantError::MachineArchived` (`E-PLT-010`) for an archived machine (rule 4).
    /// Returns `LinkError::VersionNotApproved` (`E-LNK-014`) for a version that is no longer
    /// `Approved` (rule 4).
    /// Returns `AppError::Storage` or `AppError::AuditWriteFailed` when the database fails.
    #[tracing::instrument(name = "use_case", skip_all, fields(operation = %Self::OPERATION))]
    pub async fn execute(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: ClaimLoadRequestInput,
    ) -> Result<LoadRequestRow, AppError> {
        authorize(Self::OPERATION, user, meta, self.ctx.security.as_ref()).await?;
        let mut tx = self.ctx.uow.begin(Isolation::ReadCommitted).await?;
        // The identity columns never change (I26), so this read needs no lock.
        let known = tx
            .machine_link_reads()
            .load_request(input.request_id)
            .await?
            .ok_or(LinkError::LoadRequestNotFound)?;
        let machine = require_machine(
            tx.plant().lock_machine_shared(known.machine).await?,
            known.machine,
        )?;
        let version = tx
            .recipes()
            .lock_version_shared(known.version)
            .await?
            .ok_or_else(|| StorageError::invariant("a load request names no recipe version"))?;
        let Some(Locked { state: row, before }) =
            tx.load_requests().lock_request(input.request_id).await?
        else {
            return Err(LinkError::LoadRequestNotFound.into());
        };
        let now = tx.load_requests().transaction_time().await?;
        // Rule 1: the stored claim of this account, also after the claim deadline.
        // The drop of `tx` ends the transaction.
        if row.state == LoadRequestState::Claimed && row.claimed_by == Some(user.user()) {
            return Ok(row);
        }
        // Rule 2: any other stored state than `pending`.
        if row.state != LoadRequestState::Pending {
            return Err(LinkError::LoadRequestNotPending.into());
        }
        // Rule 3: a `pending` request from its claim deadline. The request does not change.
        if row.times().effective_state(now) == EffectiveLoadRequestState::Expired {
            return Err(LinkError::ClaimDeadlinePassed.into());
        }
        // Rule 4: an archived machine, or a version that is no longer `Approved`.
        if !machine.is_live() {
            return Err(PlantError::MachineArchived {
                code: machine.code(),
            }
            .into());
        }
        if version.state != VersionState::Approved {
            return Err(LinkError::VersionNotApproved.into());
        }
        // Rule 5: otherwise the request becomes `claimed` by this account.
        let after = tx
            .load_requests()
            .claim_request(row.id, user.user(), self.policy.result_timeout)
            .await?;
        let entry = AuditEntry::row(
            RowAction::RecipeLoadClaimed,
            AuditTarget::load_request(machine.id(), row.id),
            RowChange::Update {
                before: before.into_value(),
                after: after.into_value(),
            },
            audit_context(user, meta),
        );
        let claimed = LoadRequestRow {
            state: LoadRequestState::Claimed,
            claimed_by: Some(user.user()),
            claimed_at: Some(now),
            result_deadline: Some(after_span(now, self.policy.result_timeout)),
            ..row
        };
        self.ctx.uow.commit(tx, NonEmpty::new(entry)).await?;
        Ok(claimed)
    }
}

/// Return the locked machine, or `NotFound` when it vanished after the unlocked read.
fn require_machine(locked: Option<Locked<Machine>>, id: MachineId) -> Result<Machine, AppError> {
    locked.map(|locked| locked.state).ok_or(AppError::NotFound {
        entity: Missing::MachineId(id),
    })
}

/// Return `instant + span`. The result stops at the largest instant on overflow.
fn after_span(instant: Timestamp, span: Duration) -> Timestamp {
    let span = time::Duration::try_from(span).unwrap_or(time::Duration::MAX);
    Timestamp::from(instant.as_offset_date_time().saturating_add(span))
}
