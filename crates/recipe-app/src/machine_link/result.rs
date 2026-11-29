//! The command `ReportLoadResult` (ADR-0227, design D7 and D8).

use recipe_domain::audit::{AuditEntry, AuditTarget, RowAction, RowChange};
use recipe_domain::machine_link::{
    LinkError, LoadFailureReason, LoadRequestId, LoadRequestState, WrittenExtent,
};

use crate::auth::{CurrentUser, Operation, RequestMeta, authorize};
use crate::context::{AppContext, UseCase, audit_context};
use crate::error::AppError;
use crate::ports::{
    Isolation, LoadRequestRow, LoadResultBody, Locked, NonEmpty, RowImage, StoredOutcome,
};

/// The request of `ReportLoadResult`.
///
/// The type solves one problem: the route parses the `{request_id}` of the URL and the JSON body
/// into value objects, and the use case must not parse them again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportLoadResultInput {
    /// The `{request_id}` of the URL.
    pub request_id: LoadRequestId,
    /// The parsed body of the result (D8).
    pub body: LoadResultBody,
}

/// Stores the result that the adapter reports for a claimed load request.
///
/// The use case solves one problem: the adapter must tell the editor how a load ended, also after
/// `result_deadline` and after a release, and a lost answer must not change the stored result. It
/// locks `load_request FOR UPDATE` only. No rule of the result reads a machine column, so a late
/// result also applies to a request of an archived machine (ADR-0015, D7). A repeated equal result
/// writes no entry (I13).
#[derive(Clone)]
pub struct ReportLoadResult {
    ctx: AppContext,
}

impl UseCase for ReportLoadResult {
    const OPERATION: Operation = Operation::ReportLoadResult;
}

impl ReportLoadResult {
    /// Build the use case over a context.
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }

    /// Run the command.
    ///
    /// The command locks its request and reads it. The first rule that matches gives the answer.
    /// A `succeeded` body with another hash than the request becomes `failed` with
    /// `hash_mismatch` and `written` `all`. The row keeps the received body next to the stored
    /// outcome (D8).
    ///
    /// # Errors
    ///
    /// Returns `Forbidden` (`E-WEB-002`) when the role lacks `MachineLinkReport`.
    /// Returns `LinkError::LoadRequestNotFound` (`E-LNK-004`) when no request has the id.
    /// Returns `LinkError::ResultWithoutClaim` (`E-LNK-008`) for a request that nobody claimed
    /// (rule 1).
    /// Returns `LinkError::ResultFromOtherAccount` (`E-LNK-013`) for a request that another account
    /// claimed (rule 2).
    /// Returns `LinkError::ResultDiffers` (`E-LNK-007`) for a second result that differs from the
    /// received body (rule 3).
    /// Returns `AppError::Storage` or `AppError::AuditWriteFailed` when the database fails.
    #[tracing::instrument(name = "use_case", skip_all, fields(operation = %Self::OPERATION))]
    pub async fn execute(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: ReportLoadResultInput,
    ) -> Result<LoadRequestRow, AppError> {
        authorize(Self::OPERATION, user, meta, self.ctx.security.as_ref()).await?;
        let mut tx = self.ctx.uow.begin(Isolation::ReadCommitted).await?;
        let Some(Locked { state: row, before }) =
            tx.load_requests().lock_request(input.request_id).await?
        else {
            return Err(LinkError::LoadRequestNotFound.into());
        };
        // The drop of `tx` ends the transaction when the result is a repeat.
        if rule_result(&row, user, &input.body)? == ResultRuling::Repeated {
            return Ok(row);
        }
        // Rule 4: a `claimed` or `released` request takes its first result, also after
        // `result_deadline`.
        let stored = stored_outcome(&row, &input.body);
        let after = tx
            .load_requests()
            .record_result(row.id, &input.body, &stored)
            .await?;
        let now = tx.load_requests().transaction_time().await?;
        let entry = result_entry(&row, before, after, stored, user, meta);
        let reported = LoadRequestRow {
            state: stored_state(stored),
            reported_at: Some(now),
            received: Some(input.body),
            outcome: Some(stored),
            ..row
        };
        self.ctx.uow.commit(tx, NonEmpty::new(entry)).await?;
        Ok(reported)
    }
}

/// What rules 1 to 3 of D7 decide for a locked request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResultRuling {
    /// The request holds an equal result already, so the command writes nothing.
    Repeated,
    /// The request takes its first result.
    Store,
}

/// Apply rules 1 to 3 of D7 to a locked request.
fn rule_result(
    row: &LoadRequestRow,
    user: &CurrentUser,
    body: &LoadResultBody,
) -> Result<ResultRuling, AppError> {
    // Rule 1: a request that nobody claimed.
    if matches!(
        row.state,
        LoadRequestState::Pending | LoadRequestState::Cancelled | LoadRequestState::Expired
    ) {
        return Err(LinkError::ResultWithoutClaim.into());
    }
    // Rule 2: a request of another claimant.
    if row.claimed_by != Some(user.user()) {
        return Err(LinkError::ResultFromOtherAccount.into());
    }
    // Rule 3: a stored result.
    if matches!(
        row.state,
        LoadRequestState::Succeeded | LoadRequestState::Failed
    ) {
        return if row.received.as_ref() == Some(body) {
            Ok(ResultRuling::Repeated)
        } else {
            Err(LinkError::ResultDiffers.into())
        };
    }
    Ok(ResultRuling::Store)
}

/// Return the stored state that `outcome` gives to the request.
const fn stored_state(outcome: StoredOutcome) -> LoadRequestState {
    match outcome {
        StoredOutcome::Succeeded => LoadRequestState::Succeeded,
        StoredOutcome::Failed { .. } => LoadRequestState::Failed,
    }
}

/// Build the audit entry of the first result of `row`.
fn result_entry(
    row: &LoadRequestRow,
    before: RowImage,
    after: RowImage,
    stored: StoredOutcome,
    user: &CurrentUser,
    meta: &RequestMeta,
) -> AuditEntry {
    let action = match stored {
        StoredOutcome::Succeeded => RowAction::RecipeLoadSucceeded,
        StoredOutcome::Failed { .. } => RowAction::RecipeLoadFailed,
    };
    AuditEntry::row(
        action,
        AuditTarget::load_request(row.machine, row.id),
        RowChange::Update {
            before: before.into_value(),
            after: after.into_value(),
        },
        audit_context(user, meta),
    )
}

/// Return the outcome that the editor stores for `body` (D8).
///
/// A `succeeded` body with another hash than the request becomes `failed` with `HashMismatch` and
/// `written` `all`. Only the editor sets `HashMismatch`.
fn stored_outcome(row: &LoadRequestRow, body: &LoadResultBody) -> StoredOutcome {
    match body {
        LoadResultBody::Succeeded { content_sha256 } if *content_sha256 == row.content_sha256 => {
            StoredOutcome::Succeeded
        }
        LoadResultBody::Succeeded { .. } => StoredOutcome::Failed {
            reason: LoadFailureReason::HashMismatch,
            written: WrittenExtent::All,
        },
        LoadResultBody::Failed {
            reason, written, ..
        } => StoredOutcome::Failed {
            reason: *reason,
            written: *written,
        },
    }
}
