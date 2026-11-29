//! The command `RequestRecipeLoad` (ADR-0227 (ao), (ap), design D7 and decision 11).
//!
//! This file holds the stage before the transaction: the permission check, the short read of the
//! `load_request_id`, rule 1 and rule 2 of a known id, and the `loadable` check of a new id. The
//! rule order of a new id and the write transaction join this use case in a later task. They
//! start from `RequestCheck::New`.

use recipe_domain::machine_link::{LinkError, LoadRequestId};
use recipe_domain::recipe::{ReferenceNumber, VersionState};

use super::request_check::{
    Loadability, RequestCheck, Target, VersionCheck, check_loadable, resolve,
};
use crate::auth::{CurrentUser, Operation, RequestMeta, authorize};
use crate::context::{AppContext, UseCase};
use crate::error::AppError;
use crate::ports::LoadRequestRow;

/// The request of `RequestRecipeLoad`.
///
/// The type solves one problem: the route parses the URL and the form into value objects, and the
/// use case must not parse them again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestRecipeLoadInput {
    /// The reference number of the recipe in the URL.
    pub reference: ReferenceNumber,
    /// The number of the version in the URL.
    pub number: u32,
    /// The `load_request_id` of the form. It becomes the primary key of a new request.
    pub request_id: LoadRequestId,
}

/// Asks the adapter to load one approved version into the PLC of its machine.
///
/// The use case solves one problem: a person must start a load that the adapter then claims, and a
/// retry of a lost answer must find the stored request. A new request is business history, so the
/// command writes an audit entry in the transaction of its write stage.
#[derive(Clone)]
pub struct RequestRecipeLoad {
    ctx: AppContext,
}

impl UseCase for RequestRecipeLoad {
    const OPERATION: Operation = Operation::RequestRecipeLoad;
}

impl RequestRecipeLoad {
    /// Build the use case over a context.
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }

    /// Run the stage before the transaction.
    ///
    /// After the permission check, a short `ReadOnly` read finds the `load_request_id`. A known id
    /// gives rule 1 or rule 2 at once, with no permit and no check. For a new id, the stage runs
    /// the `loadable` check of an `Approved` version under a permit of `export.permits` and opens
    /// no transaction that takes a lock.
    ///
    /// # Errors
    ///
    /// Returns `Forbidden` (`E-WEB-002`) when the role lacks `RecipeLoadRequest`.
    /// Returns `NotFound` (`E-WEB-005`) when no recipe or version has the URL.
    /// Returns `LinkError::LoadRequestIdInUse` (`E-LNK-018`) when a known id names another
    /// machine, recipe, or version.
    /// Returns `AppError::Timeout` (`E-WEB-009`) when the gate stays busy or the check passes
    /// `timeout.export`.
    /// Returns `AppError::TaskFailed` (`E-WEB-011`) when the blocking task fails.
    /// Returns `AppError::Storage` when the database fails.
    #[tracing::instrument(name = "use_case", skip_all, fields(operation = %Self::OPERATION))]
    pub async fn check(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: RequestRecipeLoadInput,
    ) -> Result<RequestCheck, AppError> {
        authorize(Self::OPERATION, user, meta, self.ctx.security.as_ref()).await?;
        let resolved = resolve(&self.ctx, &input).await?;
        let target = resolved.target;
        if let Some(row) = resolved.stored {
            return Ok(RequestCheck::Stored(Box::new(known_id(row, &target)?)));
        }
        let loadability = match resolved.machine {
            Some(machine) if resolved.state == VersionState::Approved => {
                check_loadable(&self.ctx, &target, machine).await?
            }
            _ => Loadability::NotApproved,
        };
        Ok(RequestCheck::New(VersionCheck {
            recipe: target.recipe,
            version: target.version,
            machine: target.machine,
            loadability,
        }))
    }
}

/// Apply rule 1 and rule 2 to a known id.
///
/// The version fixes the recipe, and the recipe fixes the machine. The function still compares the
/// machine, because the stored row names it.
fn known_id(row: LoadRequestRow, target: &Target) -> Result<LoadRequestRow, LinkError> {
    if row.version == target.version && row.machine == target.machine {
        Ok(row)
    } else {
        Err(LinkError::LoadRequestIdInUse)
    }
}
