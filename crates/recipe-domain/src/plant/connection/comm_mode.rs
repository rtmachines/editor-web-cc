//! Mode of a PLC connection (ADR-0154, ADR-0230).

use std::fmt;

use crate::plant::PlcPlatform;

/// Reason why a text is not a communication mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeReason {
    /// The text is none of the six mode names, or it has another case.
    Unknown,
}

impl fmt::Display for ModeReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => {
                f.write_str("a mode is S7Comm, Ads, OpcUa, CodesysV3, ModbusTcp, or RestApi with this exact case")
            }
        }
    }
}

/// Communication mode of a PLC connection, on an IEC or an S7 platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommMode {
    /// Siemens S7 communication. The database stores it as `NULL` on an S7 row (ADR-0230 (c)).
    S7Comm,
    /// Beckhoff ADS.
    Ads,
    /// OPC UA.
    OpcUa,
    /// CODESYS V3.
    CodesysV3,
    /// Modbus TCP.
    ModbusTcp,
    /// HTTP API of the PLC runtime.
    RestApi,
}

impl CommMode {
    /// Parse a mode name. The name is exact and case-sensitive.
    ///
    /// # Errors
    ///
    /// Returns [`ModeReason::Unknown`] when the text is none of the six names.
    pub fn parse(text: &str) -> Result<Self, ModeReason> {
        match text {
            "S7Comm" => Ok(Self::S7Comm),
            "Ads" => Ok(Self::Ads),
            "OpcUa" => Ok(Self::OpcUa),
            "CodesysV3" => Ok(Self::CodesysV3),
            "ModbusTcp" => Ok(Self::ModbusTcp),
            "RestApi" => Ok(Self::RestApi),
            _ => Err(ModeReason::Unknown),
        }
    }

    /// Return the name that [`CommMode::parse`] accepts.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::S7Comm => "S7Comm",
            Self::Ads => "Ads",
            Self::OpcUa => "OpcUa",
            Self::CodesysV3 => "CodesysV3",
            Self::ModbusTcp => "ModbusTcp",
            Self::RestApi => "RestApi",
        }
    }

    /// Return the modes that a platform permits, in the order of the mode list.
    ///
    /// The three S7 platforms have the same list (ADR-0230 (b)). The list only grows.
    #[must_use]
    pub const fn permitted_on(platform: PlcPlatform) -> &'static [Self] {
        match platform {
            PlcPlatform::S7_300 | PlcPlatform::S7_1200 | PlcPlatform::S7_1500 => {
                &[Self::S7Comm, Self::OpcUa]
            }
            PlcPlatform::CodesysIec => {
                &[Self::OpcUa, Self::CodesysV3, Self::ModbusTcp, Self::RestApi]
            }
            PlcPlatform::TwinCat3 => &[Self::Ads, Self::OpcUa, Self::ModbusTcp, Self::RestApi],
        }
    }
}

impl fmt::Display for CommMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests;
