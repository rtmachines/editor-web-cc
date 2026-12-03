//! What a connection command does with the stored password (ADR-0154, design decision D3).

use super::{CommMode, ConnectionFields, PlcAddress, PlcConnection, PlcHost, PlcPassword, TcpPort};

/// Tells whether the stored record of a machine holds a password.
///
/// The state comes from a read without a lock. The `row_version` compare of the command
/// proves that the state did not change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasswordState {
    /// The record holds no password, or no record exists.
    Absent,
    /// The record holds a password.
    Stored,
}

/// The action of a connection command on the stored password.
///
/// The type has no `PartialEq`, because a password has no constant-time compare.
#[derive(Debug)]
pub enum PasswordPlan {
    /// Keep the stored ciphertext.
    Keep,
    /// Seal this password and store it.
    Replace(PlcPassword),
    /// Delete the stored ciphertext.
    Clear,
}

/// The mode, the host, the port, and the address of a connection record (ADR-0235 (f)).
///
/// The type solves one problem: a stored password stays only on the target that it was set for.
/// The login is not part of the target, because a new login sends the password to the same host.
/// The type therefore differs from the shape `Endpoint`, which also holds the login.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionTarget {
    mode: CommMode,
    host: PlcHost,
    port: TcpPort,
    address: PlcAddress,
}

impl ConnectionTarget {
    /// Return the target of a connection, or `None` for the shape `S7Comm`.
    ///
    /// A record in the mode `S7Comm` has no port and no address, and it never holds a password.
    #[must_use]
    pub fn of(connection: &PlcConnection) -> Option<Self> {
        match connection {
            PlcConnection::S7Comm { .. } => None,
            PlcConnection::Endpoint {
                host,
                port,
                address,
                mode,
                ..
            } => Some(Self {
                mode: *mode,
                host: host.clone(),
                port: *port,
                address: address.clone(),
            }),
        }
    }

    /// Return the target of request fields, or `None` when a value of the target is missing.
    ///
    /// The mode `S7Comm` and an empty mode have no target.
    #[must_use]
    pub fn from_fields(fields: &ConnectionFields) -> Option<Self> {
        match (&fields.host, fields.port, &fields.address, fields.mode) {
            (Some(host), Some(port), Some(address), Some(mode)) if mode != CommMode::S7Comm => {
                Some(Self {
                    mode,
                    host: host.clone(),
                    port,
                    address: address.clone(),
                })
            }
            _ => None,
        }
    }

    /// Return whether the request values name this target.
    pub(super) fn is_for(
        &self,
        mode: CommMode,
        host: &PlcHost,
        port: TcpPort,
        address: &PlcAddress,
    ) -> bool {
        self.mode == mode && self.host == *host && self.port == port && self.address == *address
    }

    /// Return whether a present request value differs from this target.
    ///
    /// A missing value cannot differ. The check solves one problem: `E-PLT-058` must reach the
    /// first form answer when another value of the target is missing (ADR-0041).
    pub(super) fn differs_in(
        &self,
        mode: CommMode,
        host: Option<&PlcHost>,
        port: Option<TcpPort>,
        address: Option<&PlcAddress>,
    ) -> bool {
        self.mode != mode
            || host.is_some_and(|host| self.host != *host)
            || port.is_some_and(|port| self.port != port)
            || address.is_some_and(|address| self.address != *address)
    }
}

/// The stored password of a machine with the target that it belongs to (ADR-0235 (g)).
///
/// The type solves one problem: `PlcConnection::for_platform` must refuse an empty password
/// field on a changed target, so the stored state carries the target of the stored record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoredPassword {
    /// The record holds no password, or no record exists.
    Absent,
    /// The record holds a password. The value is the target of the stored record.
    ///
    /// `None` means that the stored shape has no target. A request in a mode with a password
    /// then counts as a new target.
    Stored(Option<ConnectionTarget>),
}

impl StoredPassword {
    /// Build the state of a stored row from its password state and its connection.
    #[must_use]
    pub fn of_connection(state: PasswordState, connection: &PlcConnection) -> Self {
        match state {
            PasswordState::Absent => Self::Absent,
            PasswordState::Stored => Self::Stored(ConnectionTarget::of(connection)),
        }
    }

    /// Build the state of a stored row from its password state and its fields.
    ///
    /// A reader of a stored row calls this before it passes the fields to `for_platform`.
    #[must_use]
    pub fn of_fields(state: PasswordState, fields: &ConnectionFields) -> Self {
        match state {
            PasswordState::Absent => Self::Absent,
            PasswordState::Stored => Self::Stored(ConnectionTarget::from_fields(fields)),
        }
    }

    /// Return whether a stored password exists and a present request value leaves its target.
    pub(super) fn differs_in(
        &self,
        mode: CommMode,
        host: Option<&PlcHost>,
        port: Option<TcpPort>,
        address: Option<&PlcAddress>,
    ) -> bool {
        match self {
            Self::Absent => false,
            Self::Stored(None) => true,
            Self::Stored(Some(target)) => target.differs_in(mode, host, port, address),
        }
    }

    /// Return the password state without the target.
    #[must_use]
    pub const fn state(&self) -> PasswordState {
        match self {
            Self::Absent => PasswordState::Absent,
            Self::Stored(_) => PasswordState::Stored,
        }
    }
}
