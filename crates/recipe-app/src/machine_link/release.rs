//! The command `ReleaseRecipeLoad` (ADR-0227, design D7 and D10).

use recipe_domain::audit::{AuditEntry, AuditTarget, RowAction, RowChange};
use recipe_domain::machine_link::{
    EffectiveLoadRequestState, LinkError, LoadRequestId, LoadRequestState,
};
use recipe_domain::plant::{MachineCode, MachineId};

use super::get::LinkRequest;
use super::person::{active_after, live_machine_id, request_not_found, require_live};
use crate::auth::{CurrentUser, Operation, RequestMeta, authorize};
use crate::context::{AppContext, UseCase, audit_context};
use crate::error::AppError;
use crate::ports::{Isolation, LoadRequestRow, Locked, NonEmpty, RowImage};

/// The request of `ReleaseRecipeLoad`.
///
/// The type solves one problem: the route parses the URL into value objects, and the use case
/// must not parse them again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReleaseRecipeLoadInput {
    /// The code of the machine in the URL.
    pub code: MachineCode,
    /// The `{request_id}` of the URL.
    pub request_id: LoadRequestId,
}

/// The result of `ReleaseRecipeLoad` (design D10).
///
/// The type solves one problem: the answer is a fresh action part, so it needs the active request
/// of the machine after the change with its reference number and version number, read in the
/// same transaction as the release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseRecipeLoadOutput {
    /// The request of the URL. It has `released_by` and `released_at`.
    ///
    /// Its stored state is `released`, or `succeeded` or `failed` after a late result.
    pub request: LoadRequestRow,
    /// The request in the effective state `pending`, `claimed`, or `unknown` after the change.
    ///
    /// It is `None` after a first release. A repeated release can find a newer request.
    pub active: Option<LinkRequest>,
}

/// Releases a `claimed` request whose result deadline passed without a result.
///
/// The use case solves one problem: a request in the effective state `unknown` blocks the machine,
/// and a person must free it after a check of the machine. It locks the machine
/// `FOR NO KEY UPDATE` and then the request `FOR UPDATE` (ADR-0015) and applies the first rule of
/// D7 that matches. A repeated release writes no entry (I13).
#[derive(Clone)]
pub struct ReleaseRecipeLoad {
    ctx: AppContext,
}

impl UseCase for ReleaseRecipeLoad {
    const OPERATION: Operation = Operation::ReleaseRecipeLoad;
}

impl ReleaseRecipeLoad {
    /// Build the use case over a context.
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }

    /// Run the command.
    ///
    /// The command reads its rows under the locks and computes the effective state with `now()` of
    /// its transaction. The first rule that matches gives the answer.
    ///
    /// # Errors
    ///
    /// Returns `Forbidden` (`E-WEB-002`) when the role lacks `RecipeLoadRequest`.
    /// Returns `NotFound` (`E-WEB-005`) when no live machine has the code, no request has the id,
    /// or the request belongs to another machine (rule 1).
    /// Returns `LinkError::NoUnknownResult` (`E-LNK-017`) for a request in another effective state
    /// than `unknown` that has no `released_at` (rule 3).
    /// Returns `AppError::Storage` or `AppError::AuditWriteFailed` when the database fails.
    #[tracing::instrument(name = "use_case", skip_all, fields(operation = %Self::OPERATION))]
    pub async fn execute(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: ReleaseRecipeLoadInput,
    ) -> Result<ReleaseRecipeLoadOutput, AppError> {
        authorize(Self::OPERATION, user, meta, self.ctx.security.as_ref()).await?;
        let machine_id = live_machine_id(&self.ctx, input.code).await?;
        let mut tx = self.ctx.uow.begin(Isolation::ReadCommitted).await?;
        let machine = require_live(
            tx.plant()
                .lock_machine_for_no_key_update(machine_id)
                .await?,
            input.code,
        )?;
        // Rule 1: a request of another machine looks like a request that does not exist. The
        // statement locks no row of another machine.
        let Some(Locked { state: row, before }) = tx
            .load_requests()
            .lock_machine_request(machine.id(), input.request_id)
            .await?
        else {
            return Err(request_not_found(input.request_id));
        };
        let now = tx.load_requests().transaction_time().await?;
        // Rule 2: a request with `released_at` gives success, also after a late result.
        // The drop of `tx` ends the transaction.
        if row.released_at.is_some() {
            let active = active_after(&mut *tx, machine.id(), now).await?;
            return Ok(ReleaseRecipeLoadOutput {
                request: row,
                active,
            });
        }
        // Rule 3: any other effective state than `unknown`.
        if row.times().effective_state(now) != EffectiveLoadRequestState::Unknown {
            return Err(LinkError::NoUnknownResult.into());
        }
        // Rule 4: otherwise the request becomes `released`.
        let after = tx
            .load_requests()
            .release_request(row.id, user.user())
            .await?;
        let entry = release_entry(machine.id(), row.id, before, after, user, meta);
        let active = active_after(&mut *tx, machine.id(), now).await?;
        let request = LoadRequestRow {
            state: LoadRequestState::Released,
            released_by: Some(user.user()),
            released_at: Some(now),
            ..row
        };
        self.ctx.uow.commit(tx, NonEmpty::new(entry)).await?;
        Ok(ReleaseRecipeLoadOutput { request, active })
    }
}

/// Build the audit entry that records the change of a request to `released`.
fn release_entry(
    machine: MachineId,
    request: LoadRequestId,
    before: RowImage,
    after: RowImage,
    user: &CurrentUser,
    meta: &RequestMeta,
) -> AuditEntry {
    AuditEntry::row(
        RowAction::RecipeLoadReleased,
        AuditTarget::load_request(machine, request),
        RowChange::Update {
            before: before.into_value(),
            after: after.into_value(),
        },
        audit_context(user, meta),
    )
}
