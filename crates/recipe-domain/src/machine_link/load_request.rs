//! Identifier and stored state of a load request (`domain-model.md` section 2.5).

use std::fmt;

use uuid::Uuid;

use super::LinkParseReason;

/// UUID of one load request. The server makes a new value at each render of the load form.
///
/// The type solves one problem: a stored request id is always a UUID, so a retry of a lost
/// answer finds the stored request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LoadRequestId(Uuid);

impl LoadRequestId {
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

    /// Return the UUID of this request.
    #[must_use]
    pub const fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl From<Uuid> for LoadRequestId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl fmt::Display for LoadRequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Stored state of a load request (`data-model.md` section 3.20, ADR-0227).
///
/// The type solves one problem: a stored state is always one of the seven stored states.
/// The effective states `expired` (of a pending request) and `unknown` are computed from the
/// deadlines. No write stores `unknown`, so it has no variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoadRequestState {
    /// The request waits for the adapter.
    Pending,
    /// The adapter claimed the request.
    Claimed,
    /// The adapter reported a successful load.
    Succeeded,
    /// The adapter reported a failed load.
    Failed,
    /// A person or the machine archive cancelled the request before its claim deadline.
    Cancelled,
    /// The claim deadline passed and a write stored the end of the request.
    Expired,
    /// A person released the claim after the result deadline.
    Released,
}

impl LoadRequestState {
    /// Parse one of the seven stored state texts.
    ///
    /// # Errors
    ///
    /// Returns [`LinkParseReason::UnknownLoadRequestState`] for every other text, also for `unknown`.
    pub fn parse(text: &str) -> Result<Self, LinkParseReason> {
        match text {
            "pending" => Ok(Self::Pending),
            "claimed" => Ok(Self::Claimed),
            "succeeded" => Ok(Self::Succeeded),
            "failed" => Ok(Self::Failed),
            "cancelled" => Ok(Self::Cancelled),
            "expired" => Ok(Self::Expired),
            "released" => Ok(Self::Released),
            _ => Err(LinkParseReason::UnknownLoadRequestState),
        }
    }

    /// Return the text form, as in `load_request.state`.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Claimed => "claimed",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::Released => "released",
        }
    }

    /// Tell whether the transition table of `domain-model.md` section 3 (I25) holds the pair.
    ///
    /// The pair `Claimed` to `Claimed` is the lease. The function checks no deadline,
    /// because the deadlines are rules of the use cases.
    #[must_use]
    pub const fn can_move_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (
                Self::Pending,
                Self::Claimed | Self::Cancelled | Self::Expired
            ) | (
                Self::Claimed,
                Self::Claimed | Self::Succeeded | Self::Failed | Self::Released
            ) | (Self::Released, Self::Succeeded | Self::Failed)
        )
    }
}

impl fmt::Display for LoadRequestState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests;
