//! The use case `ArchiveMachine` (`domain-model.md` section 5.1, `data-model.md` section 6).

use recipe_domain::audit::{AuditContext, AuditEntry, AuditTarget, RowAction, RowChange};
use recipe_domain::machine_link::{EffectiveLoadRequestState, LinkError};
use recipe_domain::plant::{MachineCode, MachineId};
use recipe_domain::recipe::{Recipe, ReferenceNumber, VersionState};

use super::resolve::{live_machine, require_live};
use crate::auth::{CurrentUser, Operation, RequestMeta, authorize};
use crate::context::{AppContext, UseCase, audit_context};
use crate::error::AppError;
use crate::ports::{Isolation, Locked, NonEmpty, Transaction};

/// The parsed request of `ArchiveMachine`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveMachineInput {
    /// The code of the live machine in the URL.
    pub code: MachineCode,
    /// The identifier of the machine that the form showed (ADR-0239 (b)).
    pub machine: MachineId,
}

/// The result of `ArchiveMachine`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArchiveMachineOutput {
    /// The identifier of the archived machine.
    pub machine: MachineId,
}

/// Archives a machine that has no live draft and no running load request.
///
/// The use case solves one problem: a draft or a load must not run on a machine while the machine
/// is archived. It locks the machine `FOR NO KEY UPDATE` and then every recipe of the machine
/// `FOR UPDATE` in `id` order (ADR-0015). It finds the live draft in the locked recipes,
/// so a draft that a concurrent command creates after the read is also found (design D10).
/// It then locks the active load request `FOR UPDATE` and applies the rule of design D7: a live
/// `pending` request becomes `cancelled`, an overdue one becomes `expired`, and a `claimed` or
/// `unknown` request gives `E-LNK-003`.
#[derive(Clone)]
pub struct ArchiveMachine {
    ctx: AppContext,
}

impl UseCase for ArchiveMachine {
    const OPERATION: Operation = Operation::ArchiveMachine;
}

/// Return the reference number of the first recipe that has a live draft.
fn first_live_draft(recipes: &[Recipe]) -> Option<ReferenceNumber> {
    recipes
        .iter()
        .find(|recipe| {
            recipe
                .versions()
                .iter()
                .any(|version| version.state() == VersionState::LiveDraft)
        })
        .map(|recipe| recipe.reference().clone())
}

/// End the active load request of the machine and return its audit entry (design D7).
///
/// The function solves one problem: the archive must not leave a `pending` request that the
/// adapter could claim on an archived machine. It compares the deadlines with `now()` of the
/// transaction. A machine without an active request gives `None`.
async fn end_active_request(
    tx: &mut dyn Transaction,
    machine: MachineId,
    code: MachineCode,
    context: AuditContext,
) -> Result<Option<AuditEntry>, AppError> {
    let Some(Locked { state: row, before }) =
        tx.load_requests().lock_active_request(machine).await?
    else {
        return Ok(None);
    };
    let now = tx.load_requests().transaction_time().await?;
    let (action, after) = match row.times().effective_state(now) {
        EffectiveLoadRequestState::Pending => (
            RowAction::RecipeLoadCancelled,
            tx.load_requests().cancel_request(row.id).await?,
        ),
        EffectiveLoadRequestState::Expired => (
            RowAction::RecipeLoadExpired,
            tx.load_requests().expire_request(row.id).await?,
        ),
        _ => return Err(LinkError::LoadRequestActive { machine: code }.into()),
    };
    Ok(Some(AuditEntry::row(
        action,
        AuditTarget::load_request(machine, row.id),
        RowChange::Update {
            before: before.into_value(),
            after: after.into_value(),
        },
        context,
    )))
}

impl ArchiveMachine {
    /// Build the use case over a context.
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }

    /// Archive the machine.
    ///
    /// # Errors
    ///
    /// Returns `Forbidden` when the role lacks `MachineManage`.
    /// Returns `NotFound` (`E-WEB-005`) when no live machine has the code.
    /// Returns `PlantError::MachineFormMismatch` (`E-PLT-059`) when the live machine has another id.
    /// Returns `PlantError::MachineHasDraft` (`E-PLT-011`) when a recipe of the machine has a live draft.
    /// Returns `LinkError::LoadRequestActive` (`E-LNK-003`) when a load request is in the effective
    /// state `claimed` or `unknown`.
    /// Returns `AppError::Storage` or `AppError::AuditWriteFailed` when the database fails.
    #[tracing::instrument(name = "use_case", skip_all, fields(operation = %Self::OPERATION))]
    pub async fn execute(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: ArchiveMachineInput,
    ) -> Result<ArchiveMachineOutput, AppError> {
        authorize(Self::OPERATION, user, meta, self.ctx.security.as_ref()).await?;
        let machine_id = live_machine(&self.ctx, input.code, Some(input.machine))
            .await?
            .id();
        let mut tx = self.ctx.uow.begin(Isolation::ReadCommitted).await?;
        let locked = tx
            .plant()
            .lock_machine_for_no_key_update(machine_id)
            .await?;
        let Locked {
            state: mut machine,
            before,
        } = require_live(locked, input.code)?;
        let recipes = tx.recipes().lock_recipes_of_machine(machine_id).await?;
        let live_draft = first_live_draft(&recipes);
        machine.archive(self.ctx.clock.now(), live_draft.as_ref())?;
        let request_entry = end_active_request(
            &mut *tx,
            machine_id,
            machine.code(),
            audit_context(user, meta),
        )
        .await?;
        let after = tx.plant().archive_machine(machine_id).await?;
        let archived = AuditEntry::row(
            RowAction::MachineArchived,
            AuditTarget::machine(machine_id),
            RowChange::Update {
                before: before.into_value(),
                after: after.into_value(),
            },
            audit_context(user, meta),
        );
        let entries = NonEmpty::with_last(request_entry.into_iter().collect(), archived);
        self.ctx.uow.commit(tx, entries).await?;
        Ok(ArchiveMachineOutput {
            machine: machine_id,
        })
    }
}

#[cfg(test)]
mod link_tests;
#[cfg(test)]
mod tests;
