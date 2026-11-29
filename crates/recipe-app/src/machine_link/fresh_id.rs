//! The fresh `LoadRequestId` of a load form (ADR-0227 (bk)).

use recipe_domain::machine_link::LoadRequestId;

use crate::error::AppError;
use crate::identity::random_uuid;

/// Create the `LoadRequestId` of one render of the load form.
///
/// The function solves one problem: `recipe-domain` does no I/O, so it cannot make a random
/// value, and `recipe-web` must not use `Uuid::new_v4`, which panics when the operating system
/// gives no random bytes. The function makes the value through `random_uuid`, like the other
/// identifiers that `recipe-app` creates.
///
/// # Errors
///
/// Returns `AppError::TaskFailed` with the stage `Token` (`E-WEB-011`) when the read of the
/// random bytes fails.
pub fn new_load_request_id() -> Result<LoadRequestId, AppError> {
    Ok(LoadRequestId::from(random_uuid()?))
}
