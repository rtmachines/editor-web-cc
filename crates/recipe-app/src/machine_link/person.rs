//! Helpers that the commands `RequestRecipeLoad`, `CancelRecipeLoad`, `ReleaseRecipeLoad`,
//! and `ClaimLoadRequest` share (ADR-0227, design D7).
//!
//! Each command acts on a live machine named by the URL. The module solves one
//! problem: the commands must resolve the machine, map a vanished machine, and read the active
//! request in the same way.

use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::{Machine, MachineCode, MachineId};
use recipe_domain::timestamp::Timestamp;

use super::get::LinkRequest;
use crate::context::AppContext;
use crate::error::{AppError, Missing};
use crate::ports::{Isolation, Locked, Transaction};

/// Resolve the live machine with `code` in a `ReadOnly` transaction.
///
/// The transaction takes no lock and ends before the function returns.
pub(super) async fn live_machine_id(
    ctx: &AppContext,
    code: MachineCode,
) -> Result<MachineId, AppError> {
    let mut tx = ctx.uow.begin(Isolation::ReadOnly).await?;
    let machine = tx.plant().machine_by_code(code).await?;
    machine
        .map(|machine| machine.id())
        .ok_or_else(|| machine_not_found(code))
}

/// Return the locked machine, or `NotFound` when it is archived or vanished after the URL step.
pub(super) fn require_live(
    locked: Option<Locked<Machine>>,
    code: MachineCode,
) -> Result<Machine, AppError> {
    locked
        .map(|locked| locked.state)
        .filter(Machine::is_live)
        .ok_or_else(|| machine_not_found(code))
}

/// Return the locked machine, or `NotFound` when it vanished after an unlocked read.
///
/// The commands read the machine id before the transaction, so the locked read can find no row.
pub(super) fn require_machine(
    locked: Option<Locked<Machine>>,
    id: MachineId,
) -> Result<Machine, AppError> {
    locked.map(|locked| locked.state).ok_or(AppError::NotFound {
        entity: Missing::MachineId(id),
    })
}

/// Return `E-WEB-005` for a machine code of the URL that names no live machine.
pub(super) fn machine_not_found(code: MachineCode) -> AppError {
    AppError::NotFound {
        entity: Missing::Machine(code),
    }
}

/// Return `E-WEB-005` for a `{request_id}` of the URL that names no request of the machine.
///
/// The error also covers a request of another machine, so the answer does not show that the
/// request exists.
pub(super) fn request_not_found(id: LoadRequestId) -> AppError {
    AppError::NotFound {
        entity: Missing::LoadRequest(id),
    }
}

/// Read the active request of the machine in the open transaction and give it its effective state.
///
/// The read gives only the request in the stored state `pending` or `claimed` with its reference
/// number and version number. It does not read the link state or the history of the machine. It
/// takes no lock, so the lock order of the command does not change (ADR-0015).
/// A stored `pending` request after its claim deadline is `expired`, so it is not active.
pub(super) async fn active_after(
    tx: &mut dyn Transaction,
    machine: MachineId,
    now: Timestamp,
) -> Result<Option<LinkRequest>, AppError> {
    let active = tx.load_requests().active_request(machine).await?;
    Ok(active
        .map(|linked| LinkRequest::at(linked, now))
        .filter(|request| request.request.state.is_active()))
}
