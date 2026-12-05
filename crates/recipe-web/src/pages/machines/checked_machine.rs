//! The read of a machine on a field fault of a machine form (ADR-0239 (d), (m), design D4).
//!
//! A route that refuses a field before its use case runs reads the machine by code. It compares
//! the id of that machine with the id that the form sent. Thus an old form never gets a refused
//! form with a value of the new machine that has the same code.

use recipe_app::error::AppError;
use recipe_app::plant::{GetMachine, GetMachineInput, MachineRef, MachineView};
use recipe_domain::plant::{MachineCode, MachineId, PlantError};

use crate::error::WebError;
use crate::pages::request::PageRequest;
use crate::state::WebState;

/// Read the live machine `code` and return it when its id is `machine`.
///
/// The function solves one problem: a refusal of a field comes before the use case, so no
/// use case compares the id. Only this read can name the owner of the code.
///
/// # Errors
///
/// Returns `E-PLT-059` (`PlantError::MachineFormMismatch`) when the live machine has another id.
/// Returns the `WebError` of the read in every other fault. The mapping logs it once.
pub(super) async fn checked_machine(
    state: &WebState,
    request: &PageRequest,
    (code, machine): (MachineCode, MachineId),
) -> Result<MachineView, WebError> {
    let input = GetMachineInput {
        machine: MachineRef::Code(code),
        archived: None,
    };
    let view = GetMachine::new(state.identity().app().clone())
        .execute(request.auth()?.user(), &request.meta(), input)
        .await?;
    if view.machine.id() != machine {
        return Err(AppError::Plant(PlantError::MachineFormMismatch { code }).into());
    }
    Ok(view)
}
