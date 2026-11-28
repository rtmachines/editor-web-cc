//! Sequence number of a status report (`domain-model.md` section 2.5).

use std::fmt;

use super::LinkParseReason;

/// Number of a status report in one run of the adapter, from 0 to `i64::MAX`.
///
/// The type solves one problem: the value always fits the `BIGINT` column `machine_link_state.seq`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReportSeq(i64);

impl ReportSeq {
    /// Parse a sequence number. The input is wider than `i64`, so the upper bound is testable.
    ///
    /// # Errors
    ///
    /// Returns [`LinkParseReason::SeqNegative`] for a value below 0.
    /// Returns [`LinkParseReason::SeqTooLarge`] for a value above `i64::MAX`.
    pub fn parse(value: i128) -> Result<Self, LinkParseReason> {
        if value < 0 {
            return Err(LinkParseReason::SeqNegative);
        }
        i64::try_from(value)
            .map(Self)
            .map_err(|_| LinkParseReason::SeqTooLarge)
    }

    /// Return the value for the `BIGINT` column.
    #[must_use]
    pub const fn as_i64(self) -> i64 {
        self.0
    }
}

impl fmt::Display for ReportSeq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
