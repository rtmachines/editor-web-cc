//! The reads before the transaction of `RequestRecipeLoad` (ADR-0227 (ao), design decision 11).
//!
//! The first read resolves the URL and the `load_request_id` in one `ReadOnly` transaction. The
//! `loadable` check of a new id runs after it, under a permit of `export.permits`.

use recipe_domain::export::ExportStatus;
use recipe_domain::machine_link::LinkError;
use recipe_domain::plant::{Machine, MachineCode, MachineId};
use recipe_domain::recipe::{Recipe, RecipeId, RecipeVersionId, ReferenceNumber, VersionState};

use super::get::EffectiveLoadRequest;
use super::request::RequestRecipeLoadInput;
use crate::context::AppContext;
use crate::error::{AppError, Missing};
use crate::export::{BodyRows, read_rows};
use crate::ports::Isolation;

/// The result of the `loadable` check for the version of a new request.
///
/// The type solves one problem: rule 3 of design D7 (a version that is not `Approved`) comes
/// before rule 4 (a version that is not loadable), and only the transaction decides rule 3 under
/// its locks. The check therefore reports its result and does not refuse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loadability {
    /// The version was not `Approved` at the read, so no check ran and no permit was taken.
    NotApproved,
    /// The document v1 of the version has `loadable = true`.
    Loadable,
    /// The document v1 of the version has `loadable = false`: a rule fault or a `Utf8` machine.
    NotLoadable,
}

/// The answer of `RequestRecipeLoad`: the request with its effective state and the machine code.
///
/// The type solves one problem: the route needs the code of the machine for the link to the machine
/// page and for the fresh form, and the row holds only the `MachineId`. The command reads the
/// machine anyway, so the code costs no extra read after the commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadRequestAnswer {
    /// The stored request and its effective state.
    pub request: EffectiveLoadRequest,
    /// The code of the machine of the recipe.
    pub machine: MachineCode,
}

/// What the check found for a new `load_request_id`.
///
/// The type solves one problem: the transaction of the command needs the identifiers that the URL
/// names and the result of the check, and it must not resolve the URL a second time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionCheck {
    /// The recipe of the URL.
    pub recipe: RecipeId,
    /// The version of the URL.
    pub version: RecipeVersionId,
    /// The machine of the recipe.
    pub machine: MachineId,
    /// The result of the `loadable` check.
    pub loadability: Loadability,
}

impl VersionCheck {
    /// Apply rule 4 of design D7: refuse a version that is not loadable (`E-LNK-015`).
    ///
    /// A version with `Loadability::NotApproved` passes. Rule 3 refuses it first, under the locks
    /// of the transaction. The caller applies this rule only after rule 3.
    ///
    /// # Errors
    ///
    /// Returns `LinkError::VersionNotLoadable` (`E-LNK-015`) for `Loadability::NotLoadable`.
    pub const fn require_loadable(&self) -> Result<(), LinkError> {
        match self.loadability {
            Loadability::NotLoadable => Err(LinkError::VersionNotLoadable),
            Loadability::Loadable | Loadability::NotApproved => Ok(()),
        }
    }
}

/// The answer of the stage before the transaction of `RequestRecipeLoad`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequestCheck {
    /// The id is known and names the same machine, recipe, and version. Rule 1 answers with the
    /// stored request and its effective state at `now()` of the read. The stage took no permit and
    /// ran no check.
    Stored(Box<LoadRequestAnswer>),
    /// The id is new. The transaction of the command applies rules 3 to 7 with this result.
    New(VersionCheck),
}

/// What the first read found.
pub(super) struct Resolved {
    /// The stored request of the id with its effective state at `now()` of the read, if any.
    pub(super) stored: Option<EffectiveLoadRequest>,
    /// The version of the URL.
    pub(super) target: Target,
    /// The state of the version at the read.
    pub(super) state: VersionState,
    /// The code of the machine of the recipe.
    pub(super) code: MachineCode,
    /// The whole machine, read only for an `Approved` version of a new id. `check_loadable` needs it.
    pub(super) machine: Option<Machine>,
}

/// The version that the URL names.
pub(super) struct Target {
    pub(super) reference: ReferenceNumber,
    pub(super) number: u32,
    pub(super) recipe: RecipeId,
    pub(super) version: RecipeVersionId,
    pub(super) machine: MachineId,
}

/// Read the `load_request_id`, resolve the URL, and read the machine in one `ReadOnly` transaction.
///
/// The function solves one problem: a known id must give its answer at once, before a permit or a
/// check. The answer names the code of the machine, so every path reads the code. Only an
/// `Approved` version of a new id reads the whole machine, because `check_loadable` needs it. The
/// other paths read the code alone and not the unit tree. The transaction ends when the function
/// returns.
///
/// # Errors
///
/// Returns `NotFound` (`E-WEB-005`) when no recipe or version has the URL and the id is new.
/// Returns `LinkError::LoadRequestIdInUse` (`E-LNK-018`) when no recipe or version has the URL and
/// the id is known: a known id comes first (design D7, "A known id gives the answer of rule 1 or 2
/// at once"), and its stored request names another version.
/// Returns `AppError::Storage` when the database fails.
pub(super) async fn resolve(
    ctx: &AppContext,
    input: &RequestRecipeLoadInput,
) -> Result<Resolved, AppError> {
    let mut tx = ctx.uow.begin(Isolation::ReadOnly).await?;
    let stored = match tx
        .machine_link_reads()
        .load_request(input.request_id)
        .await?
    {
        Some(row) => {
            let now = tx.load_requests().transaction_time().await?;
            Some(EffectiveLoadRequest::at(row, now))
        }
        None => None,
    };
    let found = tx.recipes().recipe_by_reference(&input.reference).await?;
    let (state, target) = match locate(input, found) {
        Ok(located) => located,
        // Orchestrator decision: a known id comes first, so a URL that names nothing is rule 2.
        Err(_) if stored.is_some() => return Err(LinkError::LoadRequestIdInUse.into()),
        Err(error) => return Err(error),
    };
    let id = target.machine;
    let missing = || AppError::NotFound {
        entity: Missing::MachineId(id),
    };
    let (code, machine) = if stored.is_none() && state == VersionState::Approved {
        let machine = tx.plant().machine_by_id(id).await?.ok_or_else(missing)?;
        (machine.code(), Some(machine))
    } else {
        let code = tx
            .plant()
            .machine_code_by_id(id)
            .await?
            .ok_or_else(missing)?;
        (code, None)
    };
    Ok(Resolved {
        stored,
        target,
        state,
        code,
        machine,
    })
}

/// Find the version of the URL in the recipe that the read returned.
///
/// The function solves one problem: `resolve` must turn a URL that names nothing into `E-LNK-018`
/// when the id is known, and into `E-WEB-005` when the id is new.
///
/// # Errors
///
/// Returns `NotFound` (`E-WEB-005`) when no recipe or version has the URL.
fn locate(
    input: &RequestRecipeLoadInput,
    found: Option<Recipe>,
) -> Result<(VersionState, Target), AppError> {
    let recipe = found.ok_or_else(|| AppError::NotFound {
        entity: Missing::Recipe(input.reference.clone()),
    })?;
    let header = recipe
        .version(input.number)
        .ok_or_else(|| AppError::NotFound {
            entity: Missing::version(&input.reference, input.number),
        })?;
    let target = Target {
        reference: input.reference.clone(),
        number: input.number,
        recipe: recipe.id(),
        version: header.id(),
        machine: recipe.machine(),
    };
    Ok((header.state(), target))
}

/// Run the `loadable` check of ADR-0119 (j), (k) for an `Approved` version of a new id.
///
/// The function solves one problem: the check copies the rows of the version, so it takes a permit
/// of `export.permits` first, outside any transaction (ADR-0056 (b)). The wait, the read, and the
/// blocking task share `timeout.export`. The read runs in its own `RepeatableRead` transaction and
/// ends before the task starts, as the version page does.
///
/// # Errors
///
/// Returns `AppError::Timeout` (`E-WEB-009`) when the wait, the read, and the task pass
/// `timeout.export`. A busy gate gives it too.
/// Returns `AppError::TaskFailed` (`E-WEB-011`) when the task fails.
/// Returns `AppError::Storage` (`E-DB-008`) when a stored part breaks the earlier rule set.
pub(super) async fn check_loadable(
    ctx: &AppContext,
    target: &Target,
    machine: Machine,
) -> Result<Loadability, AppError> {
    let blocking = ctx.settings.blocking;
    let loadable = blocking
        .export(async {
            let permit = ctx.export_gate.acquire().await?;
            let rows = read_check_rows(ctx, target, &machine).await?;
            blocking
                .rebuild_export(permit, move || rows.v1_loadable(ExportStatus::Approved))
                .await?
                .map_err(AppError::from)
        })
        .await?;
    Ok(if loadable {
        Loadability::Loadable
    } else {
        Loadability::NotLoadable
    })
}

/// Read the rows of the version in one `RepeatableRead` transaction.
async fn read_check_rows(
    ctx: &AppContext,
    target: &Target,
    machine: &Machine,
) -> Result<BodyRows, AppError> {
    let mut tx = ctx.uow.begin(Isolation::RepeatableRead).await?;
    read_rows(
        tx.as_mut(),
        machine,
        (&target.reference, target.version, target.number),
    )
    .await
}
