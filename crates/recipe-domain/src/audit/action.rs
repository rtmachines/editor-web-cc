use std::fmt;

/// The action of an audit entry. One name per command result.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AuditAction {
    /// A machine was created.
    MachineCreated,
    /// A machine was renamed.
    MachineRenamed,
    /// The data block number of a machine was set.
    MachineDataBlockSet,
    /// The `STRING` encoding of a machine was set.
    MachineStringEncodingSet,
    /// A machine was archived.
    MachineArchived,
    /// A unit was added to a machine.
    UnitAdded,
    /// A unit was renamed.
    UnitRenamed,
    /// A unit was archived.
    UnitArchived,
    /// A user-defined data type was defined.
    UdtDefined,
    /// A derived type was created by the internal operation.
    DerivedTypeCreated,
    /// The PLC connection record of a machine was created or changed.
    PlcConnectionSet,
    /// A recipe was created.
    RecipeCreated,
    /// A recipe was renamed.
    RecipeRenamed,
    /// A recipe was deleted.
    RecipeDeleted,
    /// A deleted recipe was restored.
    RecipeRestored,
    /// A version was created.
    VersionCreated,
    /// A draft was discarded.
    DraftDiscarded,
    /// A version was approved.
    VersionApproved,
    /// A version was retired.
    VersionRetired,
    /// A parameter was added.
    ParameterAdded,
    /// A parameter definition was updated.
    ParameterDefinitionUpdated,
    /// A parameter value was set.
    ParameterValueSet,
    /// The limits of a parameter were replaced.
    LimitsReplaced,
    /// A translation was inserted or updated.
    TranslationUpserted,
    /// A translation was removed.
    TranslationRemoved,
    /// A parameter was removed.
    ParameterRemoved,
    /// A recipe was rebound to a new type revision.
    TypeRevisionRebound,
    /// A user logged in.
    UserLoggedIn,
    /// A user logged out.
    UserLoggedOut,
    /// A user was created.
    UserCreated,
    /// The role of a user was set.
    UserRoleSet,
    /// A user was deactivated.
    UserDeactivated,
    /// A user was activated.
    UserActivated,
    /// A password was reset by an administrator.
    PasswordReset,
    /// A user changed the own password.
    OwnPasswordChanged,
    /// A login throttle was lifted.
    LoginUnlocked,
    /// A version was exported.
    VersionExported,
    /// The PLC connection document of a machine was exported.
    PlcConnectionExported,
    /// A load of an approved version into a machine was requested.
    RecipeLoadRequested,
    /// The adapter claimed a load request.
    RecipeLoadClaimed,
    /// The adapter reported that a load succeeded.
    RecipeLoadSucceeded,
    /// The adapter reported that a load failed.
    RecipeLoadFailed,
    /// A person cancelled a pending load request.
    RecipeLoadCancelled,
    /// A load request expired.
    RecipeLoadExpired,
    /// A person released a claimed load request.
    RecipeLoadReleased,
    /// A startup setting was changed.
    SettingChanged,
}

impl AuditAction {
    /// Every audit action, in the order of `data-model.md` section 10.
    pub const ALL: [Self; 46] = [
        Self::MachineCreated,
        Self::MachineRenamed,
        Self::MachineDataBlockSet,
        Self::MachineStringEncodingSet,
        Self::MachineArchived,
        Self::UnitAdded,
        Self::UnitRenamed,
        Self::UnitArchived,
        Self::UdtDefined,
        Self::DerivedTypeCreated,
        Self::PlcConnectionSet,
        Self::RecipeCreated,
        Self::RecipeRenamed,
        Self::RecipeDeleted,
        Self::RecipeRestored,
        Self::VersionCreated,
        Self::DraftDiscarded,
        Self::VersionApproved,
        Self::VersionRetired,
        Self::ParameterAdded,
        Self::ParameterDefinitionUpdated,
        Self::ParameterValueSet,
        Self::LimitsReplaced,
        Self::TranslationUpserted,
        Self::TranslationRemoved,
        Self::ParameterRemoved,
        Self::TypeRevisionRebound,
        Self::UserLoggedIn,
        Self::UserLoggedOut,
        Self::UserCreated,
        Self::UserRoleSet,
        Self::UserDeactivated,
        Self::UserActivated,
        Self::PasswordReset,
        Self::OwnPasswordChanged,
        Self::LoginUnlocked,
        Self::VersionExported,
        Self::PlcConnectionExported,
        Self::RecipeLoadRequested,
        Self::RecipeLoadClaimed,
        Self::RecipeLoadSucceeded,
        Self::RecipeLoadFailed,
        Self::RecipeLoadCancelled,
        Self::RecipeLoadExpired,
        Self::RecipeLoadReleased,
        Self::SettingChanged,
    ];

    /// Return the name that the `action` column stores.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MachineCreated => "MachineCreated",
            Self::MachineRenamed => "MachineRenamed",
            Self::MachineDataBlockSet => "MachineDataBlockSet",
            Self::MachineStringEncodingSet => "MachineStringEncodingSet",
            Self::MachineArchived => "MachineArchived",
            Self::UnitAdded => "UnitAdded",
            Self::UnitRenamed => "UnitRenamed",
            Self::UnitArchived => "UnitArchived",
            Self::UdtDefined => "UdtDefined",
            Self::DerivedTypeCreated => "DerivedTypeCreated",
            Self::PlcConnectionSet => "PlcConnectionSet",
            Self::RecipeCreated => "RecipeCreated",
            Self::RecipeRenamed => "RecipeRenamed",
            Self::RecipeDeleted => "RecipeDeleted",
            Self::RecipeRestored => "RecipeRestored",
            Self::VersionCreated => "VersionCreated",
            Self::DraftDiscarded => "DraftDiscarded",
            Self::VersionApproved => "VersionApproved",
            Self::VersionRetired => "VersionRetired",
            Self::ParameterAdded => "ParameterAdded",
            Self::ParameterDefinitionUpdated => "ParameterDefinitionUpdated",
            Self::ParameterValueSet => "ParameterValueSet",
            Self::LimitsReplaced => "LimitsReplaced",
            Self::TranslationUpserted => "TranslationUpserted",
            Self::TranslationRemoved => "TranslationRemoved",
            Self::ParameterRemoved => "ParameterRemoved",
            Self::TypeRevisionRebound => "TypeRevisionRebound",
            Self::UserLoggedIn => "UserLoggedIn",
            Self::UserLoggedOut => "UserLoggedOut",
            Self::UserCreated => "UserCreated",
            Self::UserRoleSet => "UserRoleSet",
            Self::UserDeactivated => "UserDeactivated",
            Self::UserActivated => "UserActivated",
            Self::PasswordReset => "PasswordReset",
            Self::OwnPasswordChanged => "OwnPasswordChanged",
            Self::LoginUnlocked => "LoginUnlocked",
            Self::VersionExported => "VersionExported",
            Self::PlcConnectionExported => "PlcConnectionExported",
            Self::RecipeLoadRequested => "RecipeLoadRequested",
            Self::RecipeLoadClaimed => "RecipeLoadClaimed",
            Self::RecipeLoadSucceeded => "RecipeLoadSucceeded",
            Self::RecipeLoadFailed => "RecipeLoadFailed",
            Self::RecipeLoadCancelled => "RecipeLoadCancelled",
            Self::RecipeLoadExpired => "RecipeLoadExpired",
            Self::RecipeLoadReleased => "RecipeLoadReleased",
            Self::SettingChanged => "SettingChanged",
        }
    }
}

impl fmt::Display for AuditAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests;
