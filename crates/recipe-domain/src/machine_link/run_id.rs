//! Identifier of one run of the adapter (`domain-model.md` section 2.5).

use std::fmt;

use uuid::Uuid;

use super::LinkParseReason;

/// UUID of one run of the adapter. The adapter makes a new value at each start.
///
/// The type solves one problem: a stored run id is always a UUID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AdapterRunId(Uuid);

impl AdapterRunId {
    /// Parse the text of a UUID.
    ///
    /// # Errors
    ///
    /// Returns [`LinkParseReason::NotUuid`] when the text is not a UUID.
    pub fn parse(text: &str) -> Result<Self, LinkParseReason> {
        Uuid::parse_str(text)
            .map(Self)
            .map_err(|_| LinkParseReason::NotUuid)
    }

    /// Return the UUID of this run.
    #[must_use]
    pub const fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl From<Uuid> for AdapterRunId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl fmt::Display for AdapterRunId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
