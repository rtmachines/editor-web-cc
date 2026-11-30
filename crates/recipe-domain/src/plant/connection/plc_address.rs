//! Address of a PLC on an IEC connection (ADR-0154, design decision D2).

use std::fmt;
use std::sync::LazyLock;

use regex::Regex;

use super::host::{HostReason, PlcHost};
use super::text::{ConnectionTextReason, check_text};

/// Highest number of characters of an address.
const MAX_ADDRESS_LENGTH: usize = 200;

/// Form of the address of the mode `RestApi` (design decision D3, ADR-0230 (ia)).
///
/// Group 1 is the host. The database check `plc_connection_rest_address` holds the same text.
/// The text also keeps the rules of the host (`PlcHost`) and of the address text (`PlcAddress`).
const REST_URL_FORM_PATTERN: &str = "^https?://([^:/]+)(:(6553[0-5]|655[0-2][0-9]|65[0-4][0-9]{2}|6[0-4][0-9]{3}|[1-5][0-9]{4}|[1-9][0-9]{0,3}))?(/([A-Za-z0-9._~/-]|%[0-9A-Fa-f]{2})*)?$";

/// The compiled form of a `RestApi` address. A unit test compiles it, so a bad pattern fails the
/// build.
static REST_URL_FORM: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(REST_URL_FORM_PATTERN));

/// Reason why an address is not a `RestApi` address.
///
/// The reason holds no part of the address, because a refused address can hold a secret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestUrlReason {
    /// The address is not `scheme "://" host [":" port] [path]` with the rules of design
    /// decision D3 for the scheme, the port, and the path.
    Form,
    /// The host part is not a valid [`PlcHost`].
    Host(HostReason),
    /// The form pattern did not compile. The unit test of the pattern prevents this reason.
    PatternUnavailable,
}

impl fmt::Display for RestUrlReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Form => f.write_str(
                "a REST address is a lower case http or https scheme, a host, an optional port, and an optional path without @, ?, or #",
            ),
            Self::Host(reason) => write!(f, "{reason}"),
            Self::PatternUnavailable => f.write_str("the form of a REST address is not available"),
        }
    }
}

/// Address of a PLC: 1 to 200 characters without a control character.
///
/// With the mode `Ads`, the address is also an `AmsNetId`. That rule belongs to the platform
/// shape and not to this type.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlcAddress(String);

impl PlcAddress {
    /// Parse an address such as `192.168.1.10.1.1` or `PLC1`.
    ///
    /// # Errors
    ///
    /// Returns the [`ConnectionTextReason`] that names the first broken rule.
    pub fn parse(text: &str) -> Result<Self, ConnectionTextReason> {
        check_text(text, MAX_ADDRESS_LENGTH)?;
        Ok(Self(text.to_owned()))
    }

    /// Return the address as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Check the address against the grammar of the mode `RestApi` (design decision D3).
    ///
    /// The function matches the form pattern and then parses its first group with
    /// [`PlcHost::parse`]. The port rule is part of the pattern.
    ///
    /// # Errors
    ///
    /// Returns the [`RestUrlReason`] that names the broken rule.
    pub fn check_rest_url(&self) -> Result<(), RestUrlReason> {
        let form = REST_URL_FORM
            .as_ref()
            .map_err(|_| RestUrlReason::PatternUnavailable)?;
        let host = form
            .captures(&self.0)
            .and_then(|captures| captures.get(1))
            .ok_or(RestUrlReason::Form)?;
        PlcHost::parse(host.as_str())
            .map(drop)
            .map_err(RestUrlReason::Host)
    }
}

impl fmt::Display for PlcAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
pub(super) mod tests;
