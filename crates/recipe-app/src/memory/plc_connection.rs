//! In-memory `PlcConnections` (task 5.1, ADR-0154).

use async_trait::async_trait;
use recipe_domain::plant::{
    CommMode, ConnectionFields, DataBlockNumber, MachineCode, MachineId, PasswordState, PlcAddress,
    PlcConnection, PlcConnectionId, PlcHost, PlcLogin, PlcPlatform, Rack, Slot, StoredPassword,
    TcpPort,
};
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use uuid::Uuid;

use super::images::{object, time_value};
use super::rows::{check_violation, duplicate, missing_reference, missing_row};
use super::{LockMode, MemoryStore, MemoryTransaction};
use crate::error::{PLC_CONNECTION_MACHINE_PLATFORM, PLC_CONNECTION_MACHINE_UNIQUE, StorageError};
use crate::ports::{
    Locked, PasswordWrite, PlcConnections, RowImage, SealedSecret, SharedConnection,
    StoredConnection,
};

/// The table name of the journal for a connection lock.
const TABLE: &str = "plc_connection";

/// The high bits of every row id of this table, so a row id never equals the id of a machine that a test seeds.
const ROW_ID_BASE: u128 = 1 << 100;

/// Return the id of the row with this serial number.
fn row_id(serial: u128) -> Uuid {
    Uuid::from_u128(ROW_ID_BASE | serial)
}

/// The columns of a row that depend on the platform shape.
///
/// The type solves one problem: [`PlcConnection`] has no `Clone`, and the state of the
/// in-memory store must copy at `begin`. The row keeps the values and builds a connection on demand.
/// An S7 row also keeps `db_number`, the copy of the number of the machine (design D7). The
/// connection never holds it. The shape `Endpoint` on an S7 platform has the copy as well.
#[derive(Clone, Debug)]
pub(crate) enum ShapeRow {
    /// The columns of a row in the mode `S7Comm`. The database stores `comm_mode` as `NULL`.
    S7Comm {
        host: PlcHost,
        rack: Rack,
        slot: Slot,
        db_number: DataBlockNumber,
    },
    /// The columns of a row with an endpoint. `db_number` is set on an S7 platform only.
    Endpoint {
        host: PlcHost,
        port: TcpPort,
        address: PlcAddress,
        mode: CommMode,
        login: Option<PlcLogin>,
        db_number: Option<DataBlockNumber>,
    },
}

impl ShapeRow {
    /// Build the row columns of `connection`. A row on an S7 platform takes the copy from `machine_number`.
    ///
    /// # Errors
    ///
    /// Returns a check violation when a row on an S7 platform meets a machine without a number
    /// (`plc_connection_shape` needs `db_number` on an S7 row).
    fn of(
        connection: &PlcConnection,
        platform: PlcPlatform,
        machine_number: Option<DataBlockNumber>,
    ) -> Result<Self, StorageError> {
        Ok(match connection {
            PlcConnection::S7Comm { host, rack, slot } => Self::S7Comm {
                host: host.clone(),
                rack: *rack,
                slot: *slot,
                db_number: machine_number.ok_or_else(check_violation)?,
            },
            PlcConnection::Endpoint {
                host,
                port,
                address,
                mode,
                login,
            } => Self::Endpoint {
                host: host.clone(),
                port: *port,
                address: address.clone(),
                mode: *mode,
                login: login.clone(),
                db_number: if platform.is_s7() {
                    Some(machine_number.ok_or_else(check_violation)?)
                } else {
                    None
                },
            },
        })
    }

    /// Return the fields of the row for `PlcConnection::for_platform`. The password stays empty.
    fn to_fields(&self) -> ConnectionFields {
        match self {
            Self::S7Comm {
                host, rack, slot, ..
            } => ConnectionFields {
                host: Some(host.clone()),
                rack: Some(*rack),
                slot: Some(*slot),
                ..ConnectionFields::default()
            },
            Self::Endpoint {
                host,
                port,
                address,
                mode,
                login,
                ..
            } => ConnectionFields {
                host: Some(host.clone()),
                port: Some(*port),
                address: Some(address.clone()),
                mode: Some(*mode),
                login: login.clone(),
                ..ConnectionFields::default()
            },
        }
    }

    /// Return the copy of the data block number, or `None` on a row of an IEC platform.
    fn data_block_mut(&mut self) -> Option<&mut DataBlockNumber> {
        match self {
            Self::S7Comm { db_number, .. } => Some(db_number),
            Self::Endpoint { db_number, .. } => db_number.as_mut(),
        }
    }

    /// Return true when the shape and the mode fit the platform (`plc_connection_shape` and
    /// `plc_connection_mode_value`).
    ///
    /// An S7 platform permits `S7Comm` and `Endpoint` with `OpcUa` (design D1, D2). The shape
    /// `Endpoint` never holds `S7Comm`. An S7 row has the copy `db_number` in both modes.
    /// An IEC platform permits `Endpoint` with a mode of its list, and no `db_number`.
    fn fits(&self, platform: PlcPlatform) -> bool {
        match self {
            Self::S7Comm { .. } => platform.is_s7(),
            Self::Endpoint {
                mode, db_number, ..
            } => {
                if platform.is_s7() {
                    *mode == CommMode::OpcUa && db_number.is_some()
                } else {
                    db_number.is_none() && CommMode::permitted_on(platform).contains(mode)
                }
            }
        }
    }

    /// Return true when the login and the password follow the mode (`plc_connection_credentials`).
    fn credentials_fit(&self, has_password: bool) -> bool {
        match self {
            Self::S7Comm { .. } => !has_password,
            Self::Endpoint { mode, login, .. } => match mode {
                CommMode::OpcUa | CommMode::CodesysV3 => login.is_some() && has_password,
                CommMode::Ads | CommMode::RestApi => login.is_some() == has_password,
                CommMode::S7Comm | CommMode::ModbusTcp => login.is_none() && !has_password,
            },
        }
    }

    /// Return true when the address follows the grammar of its mode (`plc_connection_rest_address`).
    ///
    /// Only `RestApi` has a grammar here (design D3). The domain method gives the same answers
    /// as the database check.
    fn address_fits(&self) -> bool {
        match self {
            Self::Endpoint {
                mode: CommMode::RestApi,
                address,
                ..
            } => address.check_rest_url().is_ok(),
            Self::S7Comm { .. } | Self::Endpoint { .. } => true,
        }
    }

    /// Return the columns of the shape for a row image.
    fn columns(&self) -> Vec<(&'static str, Value)> {
        match self {
            Self::S7Comm {
                host,
                rack,
                slot,
                db_number,
            } => vec![
                ("host", Value::from(host.as_str())),
                ("rack", Value::from(rack.value())),
                ("slot", Value::from(slot.value())),
                ("db_number", Value::from(db_number.value())),
                ("port", Value::Null),
                ("address", Value::Null),
                ("comm_mode", Value::Null),
                ("login", Value::Null),
            ],
            Self::Endpoint {
                host,
                port,
                address,
                mode,
                login,
                db_number,
            } => vec![
                ("host", Value::from(host.as_str())),
                ("rack", Value::Null),
                ("slot", Value::Null),
                (
                    "db_number",
                    db_number.map_or(Value::Null, |number| Value::from(number.value())),
                ),
                ("port", Value::from(port.value())),
                ("address", Value::from(address.as_str())),
                ("comm_mode", Value::from(mode.as_str())),
                (
                    "login",
                    login
                        .as_ref()
                        .map_or(Value::Null, |login| Value::from(login.as_str())),
                ),
            ],
        }
    }
}

/// A row of the table `plc_connection` (`data-model.md` section 3.18).
#[derive(Clone, Debug)]
pub(crate) struct ConnectionRow {
    id: Uuid,
    platform: PlcPlatform,
    shape: ShapeRow,
    sealed: Option<SealedSecret>,
    row_version: i64,
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl ConnectionRow {
    /// Copy the data block number of the machine into an S7 record and add 1 to `row_version` (design D7).
    ///
    /// A record on an IEC platform has no data block number, so it stays as it was. A record that
    /// holds the number already stays as it was, with its `row_version` (ADR-0157 (j)).
    pub(crate) fn copy_data_block(
        &mut self,
        number: DataBlockNumber,
        now: Timestamp,
    ) -> Result<(), StorageError> {
        let Some(db_number) = self.shape.data_block_mut() else {
            return Ok(());
        };
        if *db_number == number {
            return Ok(());
        }
        *db_number = number;
        self.row_version = self
            .row_version
            .checked_add(1)
            .ok_or_else(|| StorageError::invariant("the row version overflows"))?;
        self.updated_at = now;
        Ok(())
    }

    /// Build the stored record through `PlcConnection::for_platform` (design D6).
    ///
    /// # Errors
    ///
    /// Returns the error of a broken invariant when the platform refuses the row.
    fn stored(&self, machine: MachineCode) -> Result<StoredConnection, StorageError> {
        let password = if self.sealed.is_some() {
            PasswordState::Stored
        } else {
            PasswordState::Absent
        };
        let fields = self.shape.to_fields();
        let stored = StoredPassword::of_fields(password, &fields);
        let plan =
            PlcConnection::for_platform(machine, self.platform, fields, stored).map_err(|_| {
                StorageError::invariant("a stored connection breaks the rules of its platform")
            })?;
        Ok(StoredConnection {
            id: PlcConnectionId::from(self.id),
            connection: plan.connection,
            row_version: self.row_version,
            password,
        })
    }

    /// Return the image of the row. It never holds `password_sealed`.
    fn image(&self, machine: MachineId) -> RowImage {
        let mut pairs = vec![
            ("id", Value::String(self.id.to_string())),
            ("machine_id", Value::String(machine.to_string())),
            ("plc_platform", Value::String(self.platform.to_string())),
            ("row_version", Value::from(self.row_version)),
            ("created_at", time_value(self.created_at)),
            ("updated_at", time_value(self.updated_at)),
        ];
        pairs.extend(self.shape.columns());
        RowImage::new(object(pairs))
    }
}

/// Check the shape and the credentials of a row like the table checks do.
fn check_row(
    shape: &ShapeRow,
    platform: PlcPlatform,
    has_password: bool,
) -> Result<(), StorageError> {
    if shape.fits(platform) && shape.credentials_fit(has_password) && shape.address_fits() {
        Ok(())
    } else {
        Err(check_violation())
    }
}

impl MemoryTransaction {
    /// Return the data block number of a machine (design D7), or `None` when it has none.
    fn machine_number(&self, machine: MachineId) -> Option<DataBlockNumber> {
        self.state()
            .machines
            .get(&machine)
            .and_then(|row| row.db_number)
    }

    /// Return the code of a machine. A connection without its machine breaks an invariant.
    fn machine_code(&self, machine: MachineId) -> Result<MachineCode, StorageError> {
        self.state()
            .machines
            .get(&machine)
            .map(|row| row.code)
            .ok_or_else(|| StorageError::invariant("a connection has no machine"))
    }

    /// Return the platform of a machine, or a missing reference for the composite foreign key.
    fn platform_of(&self, machine: MachineId) -> Result<PlcPlatform, StorageError> {
        self.state()
            .machines
            .get(&machine)
            .map(|row| row.platform)
            .ok_or_else(|| missing_reference(PLC_CONNECTION_MACHINE_PLATFORM))
    }
}

impl MemoryStore {
    /// Store a committed record for `machine` at `row_version` 1 without a transaction.
    ///
    /// A fixture of the tests uses it for a record that exists before a command runs.
    /// The method keeps no record when the machine is missing, so a test names a seeded machine.
    /// An S7 record takes its `db_number` copy from the machine, so the method also keeps no S7
    /// record for a machine without a number.
    pub fn seed_connection(
        &self,
        machine: MachineId,
        connection: &PlcConnection,
        password: Option<SealedSecret>,
    ) {
        self.update_state(|state, now| {
            let Some(platform) = state.machines.get(&machine).map(|row| row.platform) else {
                return;
            };
            let machine_number = state.machines.get(&machine).and_then(|row| row.db_number);
            let Ok(shape) = ShapeRow::of(connection, platform, machine_number) else {
                return;
            };
            let Ok(serial) = state.next_connection_serial() else {
                return;
            };
            let row = ConnectionRow {
                id: row_id(serial),
                platform,
                shape,
                sealed: password,
                row_version: 1,
                created_at: now,
                updated_at: now,
            };
            state.connections.insert(machine, row);
        });
    }
}

#[async_trait]
impl PlcConnections for MemoryTransaction {
    async fn connection_by_machine(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<StoredConnection>, StorageError> {
        let Some(row) = self.state().connections.get(&machine) else {
            return Ok(None);
        };
        let code = self.machine_code(machine)?;
        row.stored(code).map(Some)
    }

    async fn lock_connection_for_update(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<Locked<StoredConnection>>, StorageError> {
        let Some(row) = self.state().connections.get(&machine) else {
            return Ok(None);
        };
        let code = self.machine_code(machine)?;
        let locked = Locked {
            state: row.stored(code)?,
            before: row.image(machine),
        };
        self.lock(TABLE, LockMode::ForUpdate, &machine.to_string());
        Ok(Some(locked))
    }

    async fn lock_connection_shared(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<SharedConnection>, StorageError> {
        let Some(row) = self.state().connections.get(&machine) else {
            return Ok(None);
        };
        let code = self.machine_code(machine)?;
        let shared = SharedConnection {
            stored: row.stored(code)?,
            sealed: row.sealed.clone(),
        };
        self.lock(TABLE, LockMode::ForShare, &machine.to_string());
        Ok(Some(shared))
    }

    async fn insert_connection(
        &mut self,
        machine: MachineId,
        connection: &PlcConnection,
        password: Option<&SealedSecret>,
    ) -> Result<RowImage, StorageError> {
        let platform = self.platform_of(machine)?;
        if self.state().connections.contains_key(&machine) {
            return Err(duplicate(PLC_CONNECTION_MACHINE_UNIQUE));
        }
        let shape = ShapeRow::of(connection, platform, self.machine_number(machine))?;
        check_row(&shape, platform, password.is_some())?;
        let serial = self.state_for_write()?.next_connection_serial()?;
        let now = self.now();
        let row = ConnectionRow {
            id: row_id(serial),
            platform,
            shape,
            sealed: password.cloned(),
            row_version: 1,
            created_at: now,
            updated_at: now,
        };
        let image = row.image(machine);
        self.state_for_write()?.connections.insert(machine, row);
        Ok(image)
    }

    async fn update_connection(
        &mut self,
        machine: MachineId,
        connection: &PlcConnection,
        password: &PasswordWrite,
    ) -> Result<RowImage, StorageError> {
        let now = self.now();
        let machine_number = self.machine_number(machine);
        let Some(existing) = self.state().connections.get(&machine) else {
            return Err(missing_row(TABLE));
        };
        let shape = ShapeRow::of(connection, existing.platform, machine_number)?;
        let sealed = match password {
            PasswordWrite::Keep => existing.sealed.clone(),
            PasswordWrite::Set(secret) => Some(secret.clone()),
            PasswordWrite::Clear => None,
        };
        check_row(&shape, existing.platform, sealed.is_some())?;
        let row_version = existing
            .row_version
            .checked_add(1)
            .ok_or_else(|| StorageError::invariant("the row version overflows"))?;
        let row = ConnectionRow {
            shape,
            sealed,
            row_version,
            updated_at: now,
            ..existing.clone()
        };
        let image = row.image(machine);
        self.state_for_write()?.connections.insert(machine, row);
        Ok(image)
    }
}

#[cfg(test)]
mod tests;
