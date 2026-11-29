//! Helpers that `CancelRecipeLoad` and `ReleaseRecipeLoad` share (ADR-0227, design D7).
//!
//! Both commands act on a request of a live machine named by the URL. The module solves one
//! problem: the two commands must resolve the machine, map a vanished machine, and read the active
//! request in the same way.

use recipe_domain::plant::{Machine, MachineCode, MachineId};
use recipe_domain::timestamp::Timestamp;

use super::get::EffectiveLoadRequest;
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
        .ok_or_else(|| not_found(code))
}

/// Return the locked machine, or `NotFound` when it is archived or vanished after the URL step.
pub(super) fn require_live(
    locked: Option<Locked<Machine>>,
    code: MachineCode,
) -> Result<Machine, AppError> {
    locked
        .map(|locked| locked.state)
        .filter(Machine::is_live)
        .ok_or_else(|| not_found(code))
}

/// Return `E-WEB-005` for the URL of `code`.
///
/// The error names the machine of the URL. A load request has no `Missing` variant, and the URL
/// `/machines/{code}/load-requests/{request_id}` does not exist for that machine.
pub(super) fn not_found(code: MachineCode) -> AppError {
    AppError::NotFound {
        entity: Missing::Machine(code),
    }
}

/// Read the active request of the machine in the open transaction and give it its effective state.
///
/// A stored `pending` request after its claim deadline is `expired`, so it is not active.
pub(super) async fn active_after(
    tx: &mut dyn Transaction,
    machine: MachineId,
    now: Timestamp,
) -> Result<Option<EffectiveLoadRequest>, AppError> {
    let row = tx.load_requests().active_request(machine).await?;
    Ok(row
        .map(|row| EffectiveLoadRequest {
            state: row.times().effective_state(now),
            row,
        })
        .filter(|request| request.state.is_active()))
}
