//! The error type of the Machine Link context.

use crate::error_codes::ErrorCode;
use crate::plant::MachineCode;

/// Error of the Machine Link context (`reliability.md` section 1.1, ADR-0227).
///
/// The enum has one variant for each code in the range `E-LNK-001` to `E-LNK-010`.
/// A refused value of a request body maps to `BadBody` with the path of the field.
/// `LinkParseReason` is the parse reason of a value object and owns no code.
#[derive(Debug, thiserror::Error)]
pub enum LinkError {
    /// The machine has no fresh status report (`E-LNK-001`).
    #[error("Machine {machine} has no fresh status report. Wait until the adapter sends a report.")]
    NoFreshReport {
        /// The code of the machine.
        machine: MachineCode,
    },
    /// The machine does not report `ready_for_changeover` (`E-LNK-002`).
    #[error(
        "Machine {machine} does not report ready for changeover. Wait until the machine is ready."
    )]
    MachineNotReady {
        /// The code of the machine.
        machine: MachineCode,
    },
    /// The machine has an active load request (`E-LNK-003`).
    #[error("Machine {machine} has an active load request. Wait until the request ends.")]
    LoadRequestActive {
        /// The code of the machine.
        machine: MachineCode,
    },
    /// The load request of an adapter route does not exist or its id is malformed (`E-LNK-004`).
    #[error("The load request does not exist.")]
    LoadRequestNotFound,
    /// The claim deadline of the load request passed (`E-LNK-005`).
    #[error("The claim deadline of the load request passed.")]
    ClaimDeadlinePassed,
    /// The load request is not `pending` (`E-LNK-006`).
    #[error("The load request is not pending.")]
    LoadRequestNotPending,
    /// A second result differs from the received result (`E-LNK-007`).
    #[error("The load request already has a different result.")]
    ResultDiffers,
    /// A result came for a request that nobody claimed (`E-LNK-008`).
    #[error("The load request has no claim, so it cannot get a result.")]
    ResultWithoutClaim,
    /// The body, the media type, or the JSON syntax of an adapter route is bad (`E-LNK-009`).
    ///
    /// The message has no path. The JSON answer of the route carries the path as its own field.
    #[error("The request body is not valid.")]
    BadBody {
        /// The place of the fault in the request body, for example `$.machines[0].state`.
        /// The path names only places of the schema, never a name that the client sent.
        path: String,
    },
    /// A report has no entry, too many entries, or a machine code twice (`E-LNK-010`).
    #[error("The report has no entry, too many entries, or a machine code twice.")]
    BadEntryList,
}

impl LinkError {
    /// Return the stable code of the error (`reliability.md` section 1.2).
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::NoFreshReport { .. } => ErrorCode::LNK_001,
            Self::MachineNotReady { .. } => ErrorCode::LNK_002,
            Self::LoadRequestActive { .. } => ErrorCode::LNK_003,
            Self::LoadRequestNotFound => ErrorCode::LNK_004,
            Self::ClaimDeadlinePassed => ErrorCode::LNK_005,
            Self::LoadRequestNotPending => ErrorCode::LNK_006,
            Self::ResultDiffers => ErrorCode::LNK_007,
            Self::ResultWithoutClaim => ErrorCode::LNK_008,
            Self::BadBody { .. } => ErrorCode::LNK_009,
            Self::BadEntryList => ErrorCode::LNK_010,
        }
    }
}

#[cfg(test)]
mod tests;
