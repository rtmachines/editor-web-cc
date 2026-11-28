//! Reason why a text or number is not a value of the adapter link.

use std::fmt;

/// Reason why an input is not a value object of the adapter link (ADR-0025).
///
/// The enum is a parse reason and owns no code, like `ValueFaults` (`reliability.md` section 1.1).
/// The adapter routes map a refused value to `LinkError::BadBody`, which adds the path of the field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkParseReason {
    /// The text is none of the four machine state texts.
    UnknownMachineState,
    /// The text is none of the seven stored load request state texts.
    UnknownLoadRequestState,
    /// The text is not a UUID.
    NotUuid,
    /// The sequence number is below 0.
    SeqNegative,
    /// The sequence number is above `i64::MAX`.
    SeqTooLarge,
    /// The text is none of the eight failure reasons of the adapter.
    UnknownFailureReason,
    /// The text is none of the four written extent texts.
    UnknownWrittenExtent,
    /// The vendor code is below 0.
    VendorCodeNegative,
    /// The vendor code is above 4294967295.
    VendorCodeTooLarge,
}

impl fmt::Display for LinkParseReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::UnknownMachineState => {
                "a machine state is ready_for_changeover, running, stopped, or fault"
            }
            Self::UnknownLoadRequestState => {
                "a load request state is pending, claimed, succeeded, failed, cancelled, expired, or released"
            }
            Self::NotUuid => "an identifier is a UUID",
            Self::SeqNegative => "a report sequence number is not negative",
            Self::SeqTooLarge => "a report sequence number is at most 9223372036854775807",
            Self::UnknownFailureReason => {
                "a failure reason is machine_not_ready, interlock_refused, plc_unreachable, write_failed, verify_failed, document_changed, adapter_restarted, or other"
            }
            Self::UnknownWrittenExtent => "a written extent is none, partial, all, or unknown",
            Self::VendorCodeNegative => "a vendor code is not negative",
            Self::VendorCodeTooLarge => "a vendor code is at most 4294967295",
        };
        f.write_str(text)
    }
}
