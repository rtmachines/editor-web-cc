//! The machine of the machine link that the dev server seeds (ADR-0227).
//!
//! The module solves one problem: the e2e suite of the machine link needs one live machine that
//! the adapter account `plc-m12` reports on. The seed of that machine lives here, so the file of the
//! server stays below the size limit.

use recipe_domain::plant::{Machine, MachineCode, MachineId, PlcPlatform, StringEncoding, UnitId};
use recipe_domain::text::Text;
use uuid::Uuid;

use super::DevServerError;

/// The code of the seeded machine.
const SEEDED_MACHINE_CODE: &str = "M12";
/// The name of the seeded machine.
const SEEDED_MACHINE_NAME: &str = "Machine 12";
/// The name of the main unit of the seeded machine.
const SEEDED_UNIT_NAME: &str = "Main";
/// The identifier of the seeded machine.
const SEEDED_MACHINE_ID: u128 = 12;
/// The identifier of the main unit of the seeded machine.
const SEEDED_UNIT_ID: u128 = 1201;

/// Make the machine `M12` with its main unit `U1`.
pub(super) fn seeded_machine() -> Result<Machine, DevServerError> {
    let name = |text| Text::parse(text).map_err(|reason| DevServerError::MachineName { reason });
    Machine::create(
        MachineId::from(Uuid::from_u128(SEEDED_MACHINE_ID)),
        MachineCode::parse(SEEDED_MACHINE_CODE)
            .map_err(|reason| DevServerError::MachineCode { reason })?,
        name(SEEDED_MACHINE_NAME)?,
        PlcPlatform::TwinCat3,
        None,
        StringEncoding::Latin1,
        (
            UnitId::from(Uuid::from_u128(SEEDED_UNIT_ID)),
            name(SEEDED_UNIT_NAME)?,
        ),
    )
    .map_err(|reason| DevServerError::Machine { reason })
}
