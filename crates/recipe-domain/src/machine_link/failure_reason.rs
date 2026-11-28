//! Reason of a failed load request (`domain-model.md` section 2.5).

use std::fmt;

use super::LinkParseReason;

/// Reason why a load request failed (`api.md` section 10.7, ADR-0227 (cj)).
///
/// The type solves one problem: the reason from the adapter and the reason of a stored outcome
/// share one set of texts, but only the editor sets `HashMismatch`.
/// [`LoadFailureReason::parse`] reads the adapter body and refuses `hash_mismatch`.
/// [`LoadFailureReason::from_stored`] reads the column `load_request.reason`, which can hold it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoadFailureReason {
    /// The machine was not ready for a load.
    MachineNotReady,
    /// An interlock of the machine refused the load.
    InterlockRefused,
    /// The adapter could not reach the PLC.
    PlcUnreachable,
    /// A write to the PLC failed.
    WriteFailed,
    /// The read-back of the written values did not match.
    VerifyFailed,
    /// The approved version or its document changed after the claim.
    DocumentChanged,
    /// The adapter restarted during the load.
    AdapterRestarted,
    /// Another failure.
    Other,
    /// The result hash is not the `content_sha256` of the request. Only the editor sets it.
    HashMismatch,
}

impl LoadFailureReason {
    /// Parse one of the eight reasons that the adapter can send.
    ///
    /// # Errors
    ///
    /// Returns [`LinkParseReason::UnknownFailureReason`] for every other text, also `hash_mismatch`.
    pub fn parse(text: &str) -> Result<Self, LinkParseReason> {
        match Self::from_stored(text)? {
            Self::HashMismatch => Err(LinkParseReason::UnknownFailureReason),
            reason => Ok(reason),
        }
    }

    /// Read the text of the column `load_request.reason`: the eight reasons and `hash_mismatch`.
    ///
    /// # Errors
    ///
    /// Returns [`LinkParseReason::UnknownFailureReason`] for every other text.
    pub fn from_stored(text: &str) -> Result<Self, LinkParseReason> {
        match text {
            "machine_not_ready" => Ok(Self::MachineNotReady),
            "interlock_refused" => Ok(Self::InterlockRefused),
            "plc_unreachable" => Ok(Self::PlcUnreachable),
            "write_failed" => Ok(Self::WriteFailed),
            "verify_failed" => Ok(Self::VerifyFailed),
            "document_changed" => Ok(Self::DocumentChanged),
            "adapter_restarted" => Ok(Self::AdapterRestarted),
            "other" => Ok(Self::Other),
            "hash_mismatch" => Ok(Self::HashMismatch),
            _ => Err(LinkParseReason::UnknownFailureReason),
        }
    }

    /// Return the snake_case text, as in the body and in the columns `reason` and `received_reason`.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::MachineNotReady => "machine_not_ready",
            Self::InterlockRefused => "interlock_refused",
            Self::PlcUnreachable => "plc_unreachable",
            Self::WriteFailed => "write_failed",
            Self::VerifyFailed => "verify_failed",
            Self::DocumentChanged => "document_changed",
            Self::AdapterRestarted => "adapter_restarted",
            Self::Other => "other",
            Self::HashMismatch => "hash_mismatch",
        }
    }

    /// Return `true` when the adapter can send the reason, so it fits `received_reason`.
    #[must_use]
    pub const fn is_from_adapter(&self) -> bool {
        !matches!(self, Self::HashMismatch)
    }
}

impl fmt::Display for LoadFailureReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
