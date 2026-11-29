//! Extent that a failed load wrote (`domain-model.md` section 2.5).

use std::fmt;

use super::LinkParseReason;

/// How much of the version the adapter wrote before a failure (`api.md` section 10.7).
///
/// The type solves one problem: the stored extent is always one of four known texts.
/// `Unknown` states that the adapter does not know the extent. It is not an effective load request state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WrittenExtent {
    /// The adapter wrote nothing.
    None,
    /// The adapter wrote a part of the version.
    Partial,
    /// The adapter wrote the whole version.
    All,
    /// The adapter does not know how much it wrote.
    Unknown,
}

impl WrittenExtent {
    /// Parse one of the four extent texts.
    ///
    /// # Errors
    ///
    /// Returns [`LinkParseReason::UnknownWrittenExtent`] for every other text.
    pub fn parse(text: &str) -> Result<Self, LinkParseReason> {
        match text {
            "none" => Ok(Self::None),
            "partial" => Ok(Self::Partial),
            "all" => Ok(Self::All),
            "unknown" => Ok(Self::Unknown),
            _ => Err(LinkParseReason::UnknownWrittenExtent),
        }
    }

    /// Return the text form, as in the body and in the columns `written` and `received_written`.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Partial => "partial",
            Self::All => "all",
            Self::Unknown => "unknown",
        }
    }
}

impl fmt::Display for WrittenExtent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
