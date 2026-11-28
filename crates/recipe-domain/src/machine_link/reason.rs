//! Reason why a text or number is not a value of the adapter link.

use std::fmt;

/// Reason why an input is not a `MachineState`, `AdapterRunId`, or `ReportSeq` (ADR-0025).
///
/// Task 2.6 replaces this enum with variants of `LinkError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkParseReason {
    /// The text is none of the four state texts.
    UnknownState,
    /// The text is not a UUID.
    NotUuid,
    /// The sequence number is below 0.
    SeqNegative,
    /// The sequence number is above `i64::MAX`.
    SeqTooLarge,
}

impl fmt::Display for LinkParseReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::UnknownState => {
                "a machine state is ready_for_changeover, running, stopped, or fault"
            }
            Self::NotUuid => "an adapter run id is a UUID",
            Self::SeqNegative => "a report sequence number is not negative",
            Self::SeqTooLarge => "a report sequence number is at most 9223372036854775807",
        };
        f.write_str(text)
    }
}
