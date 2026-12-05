//! Step 2 of design D10 for the commands that start from a machine code.

use recipe_domain::plant::{Machine, MachineCode, MachineId, PlantError};

use crate::context::AppContext;
use crate::error::{AppError, Missing};
use crate::ports::{Isolation, Locked};

/// Accept the locked machine only when it is live.
///
/// The function solves one problem: the URL step resolves a live machine, but a concurrent
/// command can archive it before the lock. The command then gives the result of the URL
/// step, `E-WEB-005` (`api.md` section 2.2). Commands whose row lists `E-PLT-010` do not use it.
///
/// # Errors
///
/// Returns `AppError::NotFound` (`E-WEB-005`) when the lock found no machine or an archived one.
pub(super) fn require_live(
    locked: Option<Locked<Machine>>,
    code: MachineCode,
) -> Result<Locked<Machine>, AppError> {
    locked
        .filter(|locked| locked.state.is_live())
        .ok_or(AppError::NotFound {
            entity: Missing::Machine(code),
        })
}

/// Read the live machine with `code` in a `ReadOnly` transaction and compare it with the form.
///
/// The function solves one problem: a form names a machine by its code in the URL and by its
/// identifier in the body. A form of an old machine must not change a new machine that reuses
/// the code (ADR-0239 (b)). The transaction takes no lock and ends before the function returns.
/// The caller never runs a domain method on the state of this read (design D10).
///
/// # Errors
///
/// Returns `AppError::NotFound` (`E-WEB-005`) when no live machine has the code.
/// Returns `PlantError::MachineFormMismatch` (`E-PLT-059`) when `sent` names another machine.
/// Returns `AppError::Storage` when the read fails.
pub(super) async fn live_machine(
    ctx: &AppContext,
    code: MachineCode,
    sent: Option<MachineId>,
) -> Result<Machine, AppError> {
    let mut tx = ctx.uow.begin(Isolation::ReadOnly).await?;
    let machine = tx
        .plant()
        .machine_by_code(code)
        .await?
        .ok_or(AppError::NotFound {
            entity: Missing::Machine(code),
        })?;
    match sent {
        Some(id) if id != machine.id() => Err(PlantError::MachineFormMismatch { code }.into()),
        _ => Ok(machine),
    }
}

/// Resolve the live machine with `code` in a `ReadOnly` transaction.
///
/// The function solves one problem: a URL names a machine by its code, but a lock needs its
/// identifier. It sends no identifier of a form, so it does not compare one.
///
/// # Errors
///
/// Returns the errors of [`live_machine`] without the mismatch.
pub(super) async fn live_machine_id(
    ctx: &AppContext,
    code: MachineCode,
) -> Result<MachineId, AppError> {
    live_machine(ctx, code, None)
        .await
        .map(|machine| machine.id())
}

#[cfg(test)]
mod tests;
