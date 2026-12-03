//! Platform shape of a PLC connection (ADR-0154, design decision D3).

use super::{
    AmsNetId, CommMode, ConnectionFields, ConnectionTarget, PasswordPlan, PasswordState,
    PlcAddress, PlcHost, PlcLogin, PlcPassword, Rack, Slot, StoredPassword, TcpPort,
};
use crate::plant::{MachineCode, PlantError, PlantErrors, PlcPlatform};

/// The connection settings of a PLC. Each mode has one of two shapes (ADR-0230 (d)).
///
/// [`PlcConnection::for_platform`] is the one constructor. It builds the settings of a request
/// and the settings of a stored row. A storage adapter calls it for each row that it reads.
#[derive(Debug)]
pub enum PlcConnection {
    /// A Siemens S7 PLC in the mode `S7Comm`. The shape holds no mode field.
    S7Comm {
        /// Host of the PLC.
        host: PlcHost,
        /// Rack of the PLC.
        rack: Rack,
        /// Slot of the PLC.
        slot: Slot,
    },
    /// A PLC in any other mode. `for_platform` never builds it with the mode `S7Comm`.
    Endpoint {
        /// Host of the PLC.
        host: PlcHost,
        /// TCP port of the PLC.
        port: TcpPort,
        /// Address of the PLC.
        address: PlcAddress,
        /// Communication mode. It is never `S7Comm`.
        mode: CommMode,
        /// Login. The password is not part of the value, see [`PasswordPlan`].
        login: Option<PlcLogin>,
    },
}

/// The result of [`PlcConnection::for_platform`].
#[derive(Debug)]
pub struct ConnectionPlan {
    /// The checked connection settings.
    pub connection: PlcConnection,
    /// The action on the stored password. A mode without credentials gives `Clear`.
    pub password: PasswordPlan,
}

impl PlcConnection {
    /// Check the fields of a request against a platform and build the connection settings.
    ///
    /// The function lists every fault in one [`PlantErrors`] (ADR-0041).
    /// `machine` names the machine in each error. It is no part of the settings.
    ///
    /// # Errors
    ///
    /// Returns the faults of the request in the order of `domain-model.md` section 2.1.
    pub fn for_platform(
        machine: MachineCode,
        platform: PlcPlatform,
        fields: ConnectionFields,
        stored: StoredPassword,
    ) -> Result<ConnectionPlan, PlantErrors> {
        let mut faults = Faults::new(machine, platform);
        let is_s7_comm = platform.is_s7() && matches!(fields.mode, None | Some(CommMode::S7Comm));
        let built = if is_s7_comm {
            s7_comm_plan(&mut faults, fields)
        } else {
            endpoint_plan(&mut faults, fields, &stored)
        };
        faults.finish(built)
    }
}

/// Collects the faults of one request in the order that the checks find them.
struct Faults {
    machine: MachineCode,
    platform: PlcPlatform,
    errors: Vec<PlantError>,
}

impl Faults {
    /// Record `E-PLT-058` on the field `password`.
    fn push_password_for_new_target(&mut self) {
        self.errors
            .push(PlantError::PasswordForNewTarget { code: self.machine });
    }

    fn new(machine: MachineCode, platform: PlcPlatform) -> Self {
        Self {
            machine,
            platform,
            errors: Vec::new(),
        }
    }

    /// Record `E-PLT-022` for each named field that holds a value.
    /// The field is one that no mode of the platform uses.
    fn refuse_on_platform(&mut self, fields: &[(&'static str, bool)]) {
        let refused = fields
            .iter()
            .filter(|(_, has_value)| *has_value)
            .map(|(field, _)| PlantError::ConnectionFieldNotOnPlatform {
                code: self.machine,
                field,
                platform: self.platform,
            });
        self.errors.extend(refused);
    }

    /// Return the value of a required field. Record `E-PLT-023` when the field has no value.
    fn require<T>(&mut self, field: &'static str, value: Option<T>) -> Option<T> {
        if value.is_none() {
            self.errors.push(PlantError::ConnectionFieldMissing {
                code: self.machine,
                field,
            });
        }
        value
    }

    /// Record `E-PLT-025` when the platform does not permit the mode.
    fn check_mode(&mut self, mode: CommMode) {
        if !CommMode::permitted_on(self.platform).contains(&mode) {
            self.errors.push(PlantError::CommModeNotOnPlatform {
                code: self.machine,
                mode,
                platform: self.platform,
            });
        }
    }

    /// Record `E-PLT-026` when the address of an `Ads` request is not an AMS Net ID.
    fn check_ams_net_id(&mut self, address: &PlcAddress) {
        if AmsNetId::parse(address.as_str()).is_err() {
            self.errors.push(PlantError::AddressNotAmsNetId {
                code: self.machine,
                address: address.clone(),
            });
        }
    }

    /// Record `E-PLT-055` when the address of a `RestApi` request is outside the grammar of D3.
    ///
    /// The error holds the machine code only, because a refused address can hold a secret.
    fn check_rest_url(&mut self, address: &PlcAddress) {
        if address.check_rest_url().is_err() {
            self.errors
                .push(PlantError::AddressNotHttpUrl { code: self.machine });
        }
    }

    /// Record `E-PLT-023` for the login and the password that the mode needs.
    ///
    /// `OpcUa` and `CodesysV3` need a login and a password. `Ads` and `RestApi` need both or
    /// neither. A stored password stands for the password of the request.
    fn check_missing_credentials(
        &mut self,
        mode: CommMode,
        has_login: bool,
        has_new_password: bool,
        stored: PasswordState,
    ) {
        let has_password = has_new_password || stored == PasswordState::Stored;
        match mode {
            CommMode::S7Comm | CommMode::ModbusTcp => {}
            CommMode::OpcUa | CommMode::CodesysV3 => {
                self.require_flag("login", has_login);
                self.require_flag("password", has_password);
            }
            // A password without a login is a fault on the login. A login without a password
            // is a fault on the password. The two cases cannot occur together.
            CommMode::Ads | CommMode::RestApi if has_login => {
                self.require_flag("password", has_password);
            }
            CommMode::Ads | CommMode::RestApi => self.require_flag("login", !has_new_password),
        }
    }

    /// Record `E-PLT-028` for the login and the password that the mode refuses.
    ///
    /// `ModbusTcp` refuses both. The other modes refuse none.
    fn check_refused_credentials(
        &mut self,
        mode: CommMode,
        has_login: bool,
        has_new_password: bool,
    ) {
        if mode == CommMode::ModbusTcp {
            self.refuse_in_mode(
                mode,
                &[("login", has_login), ("password", has_new_password)],
            );
        }
    }

    /// Record `E-PLT-028` for each named field that holds a value.
    fn refuse_in_mode(&mut self, mode: CommMode, fields: &[(&'static str, bool)]) {
        let refused = fields
            .iter()
            .filter(|(_, has_value)| *has_value)
            .map(|(field, _)| PlantError::ConnectionFieldNotInMode {
                code: self.machine,
                field,
                mode,
            });
        self.errors.extend(refused);
    }

    /// Record `E-PLT-023` when a required field has no value.
    fn require_flag(&mut self, field: &'static str, is_present: bool) {
        if !is_present {
            self.errors.push(PlantError::ConnectionFieldMissing {
                code: self.machine,
                field,
            });
        }
    }

    /// Return the plan when no check found a fault. Return every fault otherwise.
    fn finish(self, built: Option<ConnectionPlan>) -> Result<ConnectionPlan, PlantErrors> {
        let code = self.machine;
        match (PlantErrors::from_vec(self.errors), built) {
            (None, Some(plan)) => Ok(plan),
            (Some(errors), _) => Err(errors),
            // A branch builds no plan only after it recorded a fault, so this arm is unreachable.
            // The arm gives a defined error in place of a panic (`reliability.md` section 2).
            (None, None) => Err(PlantError::ConnectionNotConfigured { code }.into()),
        }
    }
}

/// Check the fields of an S7 request in the mode `S7Comm`.
///
/// An empty mode on an S7 platform means `S7Comm` (ADR-0230 (c)). The mode has no credentials,
/// so the plan on the stored password is `Clear`.
fn s7_comm_plan(faults: &mut Faults, fields: ConnectionFields) -> Option<ConnectionPlan> {
    let host = faults.require("host", fields.host);
    let rack = faults.require("rack", fields.rack);
    let slot = faults.require("slot", fields.slot);
    faults.refuse_in_mode(
        CommMode::S7Comm,
        &[
            ("port", fields.port.is_some()),
            ("address", fields.address.is_some()),
            ("login", fields.login.is_some()),
            ("password", fields.password.is_some()),
        ],
    );
    let (Some(host), Some(rack), Some(slot)) = (host, rack, slot) else {
        return None;
    };
    Some(ConnectionPlan {
        connection: PlcConnection::S7Comm { host, rack, slot },
        password: PasswordPlan::Clear,
    })
}

/// The four values of a request that make its connection target.
struct Request<'a> {
    mode: CommMode,
    host: &'a PlcHost,
    port: TcpPort,
    address: &'a PlcAddress,
}

impl Request<'_> {
    /// Return whether the request names the stored target.
    fn is_on(&self, stored: &ConnectionTarget) -> bool {
        stored.is_for(self.mode, self.host, self.port, self.address)
    }
}

/// The request needs a password again, because the connection target changed (`E-PLT-058`).
struct TargetChanged;

/// Return whether the mode and the login use a password (ADR-0235 (g)).
fn mode_uses_password(mode: CommMode, has_login: bool) -> bool {
    match mode {
        CommMode::OpcUa | CommMode::CodesysV3 => true,
        CommMode::Ads | CommMode::RestApi => has_login,
        CommMode::S7Comm | CommMode::ModbusTcp => false,
    }
}

/// Derive the action on the stored password from the mode, the login, and the request.
///
/// A mode without credentials gives `Clear`. This covers `S7Comm` and `ModbusTcp`, and `Ads` or
/// `RestApi` without a login. It holds on every connection target.
/// `OpcUa`, `CodesysV3`, and `Ads` or `RestApi` with a login use a password. They give `Replace`
/// for a new password and `Keep` for a stored one on the same connection target (ADR-0235 (g)).
/// A stored password on a changed target without a new password is `TargetChanged`.
/// The case of a mode with credentials, no new password, and no stored password is a fault
/// that `Faults::check_missing_credentials` records. Its plan is `Clear` and the caller never uses
/// it.
fn password_plan(
    request: &Request<'_>,
    has_login: bool,
    new: Option<PlcPassword>,
    stored: &StoredPassword,
) -> Result<PasswordPlan, TargetChanged> {
    match (mode_uses_password(request.mode, has_login), new, stored) {
        (true, Some(new), _) => Ok(PasswordPlan::Replace(new)),
        (true, None, StoredPassword::Stored(Some(target))) if request.is_on(target) => {
            Ok(PasswordPlan::Keep)
        }
        (true, None, StoredPassword::Stored(_)) => Err(TargetChanged),
        (true, None, StoredPassword::Absent) | (false, _, _) => Ok(PasswordPlan::Clear),
    }
}

/// The mode of a request and the presence of its credentials and S7 fields.
struct UsedFields<'a> {
    mode: Option<CommMode>,
    has_login: bool,
    has_new_password: bool,
    has_s7_fields: &'a [(&'static str, bool)],
}

impl UsedFields<'_> {
    /// Return whether an empty password field meets a stored password of another target.
    ///
    /// The rule needs a mode, because only the mode decides that a password is in use.
    fn is_target_changed(
        &self,
        stored: &StoredPassword,
        host: Option<&PlcHost>,
        port: Option<TcpPort>,
        address: Option<&PlcAddress>,
    ) -> bool {
        self.mode.is_some_and(|mode| {
            !self.has_new_password
                && mode_uses_password(mode, self.has_login)
                && stored.differs_in(mode, host, port, address)
        })
    }
}

/// Record the faults that depend on the mode of a request.
fn check_mode_fields(
    faults: &mut Faults,
    used: &UsedFields<'_>,
    address: Option<&PlcAddress>,
    stored: &StoredPassword,
) {
    let (has_login, has_new_password) = (used.has_login, used.has_new_password);
    if let Some(mode) = used.mode {
        faults.check_missing_credentials(mode, has_login, has_new_password, stored.state());
        faults.check_mode(mode);
    }
    match (used.mode, address) {
        (Some(CommMode::Ads), Some(address)) => faults.check_ams_net_id(address),
        (Some(CommMode::RestApi), Some(address)) => faults.check_rest_url(address),
        _ => {}
    }
    if let Some(mode) = used.mode {
        if faults.platform.is_s7() {
            faults.refuse_in_mode(mode, used.has_s7_fields);
        }
        faults.check_refused_credentials(mode, has_login, has_new_password);
    }
}

/// Derive the password plan of a complete request and record `E-PLT-058` on a changed target.
fn endpoint_password(
    faults: &mut Faults,
    request: &Request<'_>,
    has_login: bool,
    new: Option<PlcPassword>,
    stored: &StoredPassword,
) -> PasswordPlan {
    match password_plan(request, has_login, new, stored) {
        Ok(plan) => plan,
        Err(TargetChanged) => {
            faults.push_password_for_new_target();
            PasswordPlan::Clear
        }
    }
}

/// Check the fields of a request in a mode other than `S7Comm`.
///
/// The function checks the credentials of the mode, keeps the login, and derives a password
/// plan from the request and the stored state. A rack or a slot is `E-PLT-022` on an IEC
/// platform. On an S7 platform it is `E-PLT-028`, because the platform has it and the mode
/// does not use it.
fn endpoint_plan(
    faults: &mut Faults,
    fields: ConnectionFields,
    stored: &StoredPassword,
) -> Option<ConnectionPlan> {
    let has_s7_fields = [
        ("rack", fields.rack.is_some()),
        ("slot", fields.slot.is_some()),
    ];
    if !faults.platform.is_s7() {
        faults.refuse_on_platform(&has_s7_fields);
    }
    let host = faults.require("host", fields.host);
    let port = faults.require("port", fields.port);
    let address = faults.require("address", fields.address);
    let mode = faults.require("comm_mode", fields.mode);
    let has_login = fields.login.is_some();
    let has_new_password = fields.password.is_some();
    let used = UsedFields {
        mode,
        has_login,
        has_new_password,
        has_s7_fields: &has_s7_fields,
    };
    check_mode_fields(faults, &used, address.as_ref(), stored);
    let is_target_changed = used.is_target_changed(stored, host.as_ref(), port, address.as_ref());
    let (Some(host), Some(port), Some(address), Some(mode)) = (host, port, address, mode) else {
        if is_target_changed {
            faults.push_password_for_new_target();
        }
        return None;
    };
    let request = Request {
        mode,
        host: &host,
        port,
        address: &address,
    };
    let password = endpoint_password(faults, &request, has_login, fields.password, stored);
    Some(ConnectionPlan {
        connection: PlcConnection::Endpoint {
            host,
            port,
            address,
            mode,
            login: fields.login,
        },
        password,
    })
}

#[cfg(test)]
mod tests;
