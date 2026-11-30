//! Parsed fields of a connection request (ADR-0154, design decision D3).

use super::{CommMode, PlcAddress, PlcHost, PlcLogin, PlcPassword, Rack, Slot, TcpPort};

/// The parsed fields of a connection request.
///
/// `recipe-web` turns an empty field text into `None` before it parses a value.
/// The request holds the fields of both shapes. `PlcConnection::for_platform` refuses
/// a value that the platform or the mode does not use.
/// The type has no `Clone`, because [`PlcPassword`] has none.
#[derive(Debug, Default)]
pub struct ConnectionFields {
    /// Host of the PLC. Every platform uses it.
    pub host: Option<PlcHost>,
    /// Rack of an S7 PLC in the mode `S7Comm`.
    pub rack: Option<Rack>,
    /// Slot of an S7 PLC in the mode `S7Comm`.
    pub slot: Option<Slot>,
    /// TCP port of a PLC in a mode other than `S7Comm`.
    pub port: Option<TcpPort>,
    /// Address of a PLC in a mode other than `S7Comm`.
    pub address: Option<PlcAddress>,
    /// Communication mode. `None` on an S7 platform means `S7Comm`.
    pub mode: Option<CommMode>,
    /// Login of a PLC in a mode with credentials.
    pub login: Option<PlcLogin>,
    /// New password of a PLC in a mode with credentials. `None` means that the field is empty.
    pub password: Option<PlcPassword>,
}
