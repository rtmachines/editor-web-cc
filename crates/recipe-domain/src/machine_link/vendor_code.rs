//! Error code of the PLC or of its protocol library (`domain-model.md` section 2.5).

use std::fmt;

use super::LinkParseReason;

/// Error code that the adapter reports with a failure, from 0 to 4294967295.
///
/// The type solves one problem: the value always fits the `BIGINT` column
/// `load_request.vendor_code` and the range `CHECK`, and the adapter never converts it with `as`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VendorCode(u32);

impl VendorCode {
    /// Parse a vendor code. The input is wider than `u32`, so both bounds are testable.
    ///
    /// # Errors
    ///
    /// Returns [`LinkParseReason::VendorCodeNegative`] for a value below 0.
    /// Returns [`LinkParseReason::VendorCodeTooLarge`] for a value above 4294967295.
    pub fn parse(value: i128) -> Result<Self, LinkParseReason> {
        if value < 0 {
            return Err(LinkParseReason::VendorCodeNegative);
        }
        u32::try_from(value)
            .map(Self)
            .map_err(|_| LinkParseReason::VendorCodeTooLarge)
    }

    /// Return the value.
    #[must_use]
    pub const fn as_u32(self) -> u32 {
        self.0
    }

    /// Return the value for the `BIGINT` column.
    #[must_use]
    pub fn as_i64(self) -> i64 {
        i64::from(self.0)
    }
}

impl fmt::Display for VendorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
