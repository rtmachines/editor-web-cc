//! The error type of the Plant Model context.

use crate::error_codes::ErrorCode;

use crate::recipe::ReferenceNumber;

use std::fmt;

use super::limits::{MAX_DEPTH, MAX_LEAF_PATH_BYTES, MAX_LEAVES, MAX_MEMBERS, MAX_S7_NESTING};
use super::{
    CommMode, MachineCode, MemberName, PlcAddress, PlcPlatform, StringEncoding, StringLengthReason,
    TypeName, UnitPath,
};

/// The size limit that a type breaks (`E-PLT-018`).
///
/// The enum is the `limit` field of [`PlantError::TypeTooLarge`].
/// It is not an error type and has no code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeLimit {
    /// The number of scalar leaves of one parameter.
    Leaves,
    /// The number of JSON levels of one value.
    Depth,
    /// The number of members of one struct.
    Members,
    /// The number of nesting levels of a type on an S7 platform, in the Siemens count
    /// (ADR-0179 (l)).
    S7Nesting,
    /// The number of bytes of the canonical text of a leaf path (ADR-0211).
    LeafPathBytes,
}

impl fmt::Display for TypeLimit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Leaves => write!(f, "{MAX_LEAVES} leaves"),
            Self::Depth => write!(f, "{MAX_DEPTH} levels"),
            Self::Members => write!(f, "{MAX_MEMBERS} members"),
            Self::S7Nesting => write!(f, "{MAX_S7_NESTING} levels of the S7 count"),
            Self::LeafPathBytes => write!(f, "{MAX_LEAF_PATH_BYTES} bytes of a leaf path"),
        }
    }
}

/// Reason why a type is not valid (`E-PLT-013`, ADR-0025).
///
/// The enum is the `reason` field of [`PlantError::DerivedTypeInvalid`].
/// It is not an error type and has no code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DerivedTypeReason {
    /// The text does not match the type grammar.
    Grammar,
    /// The struct or the revision does not exist on the machine.
    UnknownStruct,
    /// The type does not exist on the platform of the machine.
    NotOnPlatform,
    /// A bound, a dimension, or a length is outside its range.
    OutOfRange,
    /// The stored type row does not match its kind.
    ///
    /// Only a corrupt stored row or a bug gives this reason. P2.4 maps it
    /// to a storage error (design D5, D6).
    RowShape,
    /// The struct name is a reserved IEC 61131-3 word or a primitive name (ADR-0143 (c)).
    ReservedName,
    /// The member name is a reserved IEC 61131-3 keyword on `CodesysIec` or `TwinCat3`
    /// (ADR-0203 (d)).
    ReservedMemberName,
    /// The struct has one member on `CodesysIec`, which needs at least 2 (ADR-0204 (a)).
    TooFewMembers,
}

impl fmt::Display for DerivedTypeReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Grammar => "the text does not match the type grammar",
            Self::UnknownStruct => "the struct or the revision does not exist on the machine",
            Self::NotOnPlatform => "the type does not exist on the platform of the machine",
            Self::OutOfRange => "a bound, a dimension, or a length is outside its range",
            Self::RowShape => "the stored type row does not match its kind",
            Self::ReservedName => {
                "the struct name is a reserved IEC 61131-3 word or a primitive name"
            }
            Self::ReservedMemberName => "the member name is a reserved IEC 61131-3 keyword",
            Self::TooFewMembers => "the struct has too few members on this platform",
        })
    }
}

impl From<StringLengthReason> for DerivedTypeReason {
    fn from(reason: StringLengthReason) -> Self {
        match reason {
            StringLengthReason::NotOnPlatform => Self::NotOnPlatform,
            StringLengthReason::OutOfRange => Self::OutOfRange,
        }
    }
}

/// Error of the Plant Model context (`reliability.md` section 1.1).
///
/// The enum has one variant for each code in the ranges `E-PLT-001` to
/// `E-PLT-029` and `E-PLT-050` to `E-PLT-069`. The range `E-PLT-030` to
/// `E-PLT-049` belongs to the database triggers.
#[derive(Clone, Debug, thiserror::Error)]
pub enum PlantError {
    /// A unit path has more than five segments (`E-PLT-002`).
    #[error("Unit path {path} has more than 5 levels. Use at most 5 levels.")]
    UnitDepthExceeded {
        /// The rejected input text.
        path: String,
    },
    /// A machine code is already in use (`E-PLT-001`).
    #[error("Machine code {code} is already in use. Use a different code.")]
    DuplicateMachineCode {
        /// The code that exists.
        code: MachineCode,
    },
    /// The parent unit of a unit path does not exist (`E-PLT-003`).
    #[error("The parent unit of {path} does not exist. Create the parent unit first.")]
    ParentNotFound {
        /// The path of the unit that has no parent.
        path: UnitPath,
    },
    /// A unit path already exists on the machine (`E-PLT-004`).
    #[error("Unit {path} already exists on this machine.")]
    DuplicateUnitPath {
        /// The path that exists twice.
        path: UnitPath,
    },
    /// A change would leave the machine without a live main unit (`E-PLT-008`).
    #[error("Unit {path} is the last main unit of machine {code}. A machine needs one main unit.")]
    LastMainUnit {
        /// The code of the machine.
        code: MachineCode,
        /// The path of the last main unit.
        path: UnitPath,
    },
    /// A unit is archived and the command needs a live unit (`E-PLT-009`).
    #[error("Unit {path} is archived. Select a live unit.")]
    UnitArchived {
        /// The path of the archived unit.
        path: UnitPath,
    },
    /// A machine is archived and the command needs a live machine (`E-PLT-010`).
    #[error("Machine {code} is archived.")]
    MachineArchived {
        /// The code of the archived machine.
        code: MachineCode,
    },
    /// A machine has a live draft and cannot be archived (`E-PLT-011`).
    #[error(
        "Machine {code} has a draft in recipe {reference}. Approve or discard the draft first."
    )]
    MachineHasDraft {
        /// The code of the machine.
        code: MachineCode,
        /// The reference number of the recipe with the draft.
        reference: ReferenceNumber,
    },
    /// The live draft of a recipe uses the unit (`E-PLT-012`).
    #[error(
        "Unit {path} is used by the draft of recipe {reference}. Move or delete those parameters first."
    )]
    UnitReferencedByDraft {
        /// The path of the unit in use.
        path: UnitPath,
        /// The reference number of the recipe with the draft.
        reference: ReferenceNumber,
    },
    /// The approved version of a recipe uses the unit (`E-PLT-014`).
    #[error(
        "Unit {path} is used by the approved version of recipe {reference}. An Administrator can retire the version."
    )]
    UnitReferencedByApproved {
        /// The path of the unit in use.
        path: UnitPath,
        /// The reference number of the recipe with the approved version.
        reference: ReferenceNumber,
    },
    /// A struct has itself as a member (`E-PLT-005`).
    #[error("Type {type_name} contains itself. Delete the circular member.")]
    TypeCycle {
        /// The struct that contains itself.
        type_name: TypeName,
    },
    /// A member type does not exist on a platform of the struct (`E-PLT-006`).
    #[error("Member {member} of {type_name} uses a type that does not exist on {platform}.")]
    MemberTypeNotOnPlatform {
        /// The struct with the member.
        type_name: TypeName,
        /// The member with the type.
        member: MemberName,
        /// The platform without the type.
        platform: PlcPlatform,
    },
    /// A struct name exists on the machine (`E-PLT-015`).
    #[error("Type {type_name} already exists on this machine. Create a new revision instead.")]
    DuplicateTypeName {
        /// The name that exists.
        type_name: TypeName,
    },
    /// A struct has no member (`E-PLT-016`).
    #[error("Type {type_name} has no members. Add at least one member.")]
    StructHasNoMembers {
        /// The struct without members.
        type_name: TypeName,
    },
    /// A type is above a size limit (`E-PLT-018`).
    #[error(
        "Type {type_name} is larger than the limit {limit}. Use fewer elements, fewer members, fewer levels, or shorter member names."
    )]
    TypeTooLarge {
        /// The type as text. An array has no name.
        type_name: String,
        /// The limit that the type breaks.
        limit: TypeLimit,
    },
    /// Two members of a struct have one name (`E-PLT-021`).
    #[error(
        "Type {type_name} has two members with the name {member}. Give each member a different name."
    )]
    DuplicateMemberName {
        /// The struct with the two members.
        type_name: TypeName,
        /// The name that exists twice.
        member: MemberName,
    },
    /// A type is not valid (`E-PLT-013`).
    #[error(
        "The type {type_expr} is not valid: {reason}. Use a type such as INT, STRING(20), ST_Zone@3, or ARRAY[1..8] OF REAL."
    )]
    DerivedTypeInvalid {
        /// The type as text.
        type_expr: String,
        /// Why the type is not valid.
        reason: DerivedTypeReason,
    },
    /// A text is not a unit path (`E-PLT-017`).
    #[error(
        "{text} is not a unit path. A unit path is U and 1 to 5 numbers from 1 to 64, with a dot between two numbers. Example: U1.2."
    )]
    InvalidUnitPath {
        /// The rejected input text.
        text: String,
    },
    /// A machine does not exist (`E-PLT-019`). An unknown identifier has no code to show.
    #[error("The selected machine does not exist. Reload the page and select a machine again.")]
    MachineNotFound,
    /// A unit does not exist on the machine (`E-PLT-020`).
    #[error("Unit {path} does not exist on this machine. Select an existing unit.")]
    UnitNotFound {
        /// The path that names no unit.
        path: UnitPath,
    },
    /// A connection request has a field that the platform does not have (`E-PLT-022`).
    #[error(
        "The connection of machine {code} has no field {field} on platform {platform}. Delete the value of {field}."
    )]
    ConnectionFieldNotOnPlatform {
        /// The code of the machine.
        code: MachineCode,
        /// The name of the form field.
        field: &'static str,
        /// The platform of the machine.
        platform: PlcPlatform,
    },
    /// A connection request has no value for a required field (`E-PLT-023`).
    ///
    /// The variant names no platform, because a mode can also require a field.
    #[error("The connection of machine {code} needs a value in field {field}. Enter a value.")]
    ConnectionFieldMissing {
        /// The code of the machine.
        code: MachineCode,
        /// The name of the form field.
        field: &'static str,
    },
    /// A data block number is above the limit of the platform (`E-PLT-024`).
    #[error(
        "Data block {number} of machine {code} is above {max}. The controller of the machine has no such data block."
    )]
    DataBlockOutOfRange {
        /// The code of the machine.
        code: MachineCode,
        /// The rejected data block number.
        number: u16,
        /// The highest data block number of the platform.
        max: u16,
    },
    /// A communication mode does not exist on the platform (`E-PLT-025`).
    #[error(
        "Platform {platform} of machine {code} does not support the mode {mode}. Select a mode of this platform."
    )]
    CommModeNotOnPlatform {
        /// The code of the machine.
        code: MachineCode,
        /// The rejected mode.
        mode: CommMode,
        /// The platform of the machine.
        platform: PlcPlatform,
    },
    /// The mode Ads has an address that is not an AMS Net ID (`E-PLT-026`).
    #[error(
        "Address {address} of machine {code} is not an AMS Net ID. The mode Ads needs an AMS Net ID."
    )]
    AddressNotAmsNetId {
        /// The code of the machine.
        code: MachineCode,
        /// The rejected address.
        address: PlcAddress,
    },
    /// A machine has no connection settings (`E-PLT-027`).
    #[error(
        "Machine {code} has no connection settings. Enter the settings on the page of the machine first."
    )]
    ConnectionNotConfigured {
        /// The code of the machine.
        code: MachineCode,
    },
    /// A connection request has a field that the mode does not use (`E-PLT-028`).
    #[error(
        "The mode {mode} of machine {code} does not use field {field}. Delete the value of {field}."
    )]
    ConnectionFieldNotInMode {
        /// The code of the machine.
        code: MachineCode,
        /// The name of the form field.
        field: &'static str,
        /// The mode of the request.
        mode: CommMode,
    },
    /// A recipe does not belong to the machine of the connection (`E-PLT-029`).
    #[error("Recipe {reference} does not belong to machine {code}. Use a recipe of this machine.")]
    ConnectionRecipeMismatch {
        /// The code of the machine.
        code: MachineCode,
        /// The reference number of the recipe.
        reference: ReferenceNumber,
    },
    /// A live machine on an S7 platform has no data block number (`E-PLT-050`).
    #[error("Machine {code} on platform {platform} needs a data block number. Enter a number.")]
    DataBlockMissing {
        /// The code of the machine.
        code: MachineCode,
        /// The platform of the machine.
        platform: PlcPlatform,
    },
    /// A machine on an IEC platform has a data block number (`E-PLT-051`).
    #[error("Platform {platform} of machine {code} has no data block number. Delete the number.")]
    DataBlockNotOnPlatform {
        /// The code of the machine.
        code: MachineCode,
        /// The platform of the machine.
        platform: PlcPlatform,
    },
    /// A new revision has the members of the latest revision (`E-PLT-052`).
    #[error(
        "Revision {revision} of type {type_name} has the same members. Change a member before you create the revision."
    )]
    RevisionUnchanged {
        /// The struct with the unchanged revision.
        type_name: TypeName,
        /// The latest revision of the struct.
        revision: u32,
    },
    /// A machine on an S7 platform has a `Utf8` STRING encoding (`E-PLT-053`).
    #[error(
        "Platform {platform} of machine {code} has no STRING encoding {encoding}. Select Latin1."
    )]
    StringEncodingNotOnPlatform {
        /// The code of the machine.
        code: MachineCode,
        /// The encoding that the platform does not have.
        encoding: StringEncoding,
        /// The platform of the machine.
        platform: PlcPlatform,
    },
    /// The STRING encoding of a machine with a recipe version cannot change (`E-PLT-054`).
    #[error(
        "The STRING encoding of machine {code} cannot change, because the machine has a recipe version."
    )]
    StringEncodingFrozen {
        /// The code of the machine.
        code: MachineCode,
    },
    /// The address of the mode `RestApi` is outside the grammar of an HTTP address (`E-PLT-055`).
    ///
    /// The variant holds no address text, because a refused address can hold a secret.
    #[error(
        "The address of machine {code} is not an HTTP address. Use the form http://host/path or https://host:port/path. Do not enter a login, a query, or a fragment."
    )]
    AddressNotHttpUrl {
        /// The code of the machine.
        code: MachineCode,
    },
    /// The route of the connection document v1 got a record in a new mode (`E-PLT-056`).
    #[error(
        "The connection document v1 cannot hold machine {code}, because it uses the mode {mode}. Use the route of the connection document v2."
    )]
    ConnectionNeedsDocumentV2 {
        /// The code of the machine.
        code: MachineCode,
        /// The mode of the connection record.
        mode: CommMode,
    },
    /// The connection form belongs to a different machine than the target of the save (`E-PLT-057`).
    #[error(
        "This connection form is for a different machine. Reload the page of machine {code} and enter the settings again."
    )]
    ConnectionMachineMismatch {
        /// The code of the machine of the target.
        code: MachineCode,
    },
    /// A changed connection target needs the password again (`E-PLT-058`).
    #[error(
        "The connection of machine {code} has a new mode, host, port, or address. Enter the password again."
    )]
    PasswordForNewTarget {
        /// The code of the machine of the target.
        code: MachineCode,
    },
    /// A form that names a machine belongs to a different machine than the one it targets (`E-PLT-059`).
    #[error(
        "This form is for a different machine. Reload the page of machine {code} and enter the change again."
    )]
    MachineFormMismatch {
        /// The code of the machine of the page.
        code: MachineCode,
    },
}

impl PlantError {
    /// Return the stable error code of this error.
    #[must_use]
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::UnitDepthExceeded { .. } => ErrorCode::PLT_002,
            Self::DuplicateMachineCode { .. } => ErrorCode::PLT_001,
            Self::ParentNotFound { .. } => ErrorCode::PLT_003,
            Self::DuplicateUnitPath { .. } => ErrorCode::PLT_004,
            Self::LastMainUnit { .. } => ErrorCode::PLT_008,
            Self::UnitArchived { .. } => ErrorCode::PLT_009,
            Self::MachineArchived { .. } => ErrorCode::PLT_010,
            Self::MachineHasDraft { .. } => ErrorCode::PLT_011,

            Self::UnitReferencedByDraft { .. } => ErrorCode::PLT_012,
            Self::UnitReferencedByApproved { .. } => ErrorCode::PLT_014,
            Self::TypeCycle { .. } => ErrorCode::PLT_005,
            Self::MemberTypeNotOnPlatform { .. } => ErrorCode::PLT_006,
            Self::DerivedTypeInvalid { .. } => ErrorCode::PLT_013,
            Self::DuplicateTypeName { .. } => ErrorCode::PLT_015,
            Self::StructHasNoMembers { .. } => ErrorCode::PLT_016,
            Self::TypeTooLarge { .. } => ErrorCode::PLT_018,
            Self::DuplicateMemberName { .. } => ErrorCode::PLT_021,
            Self::InvalidUnitPath { .. } => ErrorCode::PLT_017,
            Self::MachineNotFound => ErrorCode::PLT_019,
            Self::UnitNotFound { .. } => ErrorCode::PLT_020,
            Self::ConnectionFieldNotOnPlatform { .. } => ErrorCode::PLT_022,
            Self::ConnectionFieldMissing { .. } => ErrorCode::PLT_023,
            Self::DataBlockOutOfRange { .. } => ErrorCode::PLT_024,
            Self::CommModeNotOnPlatform { .. } => ErrorCode::PLT_025,
            Self::AddressNotAmsNetId { .. } => ErrorCode::PLT_026,
            Self::ConnectionNotConfigured { .. } => ErrorCode::PLT_027,
            Self::ConnectionFieldNotInMode { .. } => ErrorCode::PLT_028,
            Self::ConnectionRecipeMismatch { .. } => ErrorCode::PLT_029,
            Self::DataBlockMissing { .. } => ErrorCode::PLT_050,
            Self::DataBlockNotOnPlatform { .. } => ErrorCode::PLT_051,
            Self::RevisionUnchanged { .. } => ErrorCode::PLT_052,
            Self::StringEncodingNotOnPlatform { .. } => ErrorCode::PLT_053,
            Self::StringEncodingFrozen { .. } => ErrorCode::PLT_054,
            Self::AddressNotHttpUrl { .. } => ErrorCode::PLT_055,
            Self::ConnectionNeedsDocumentV2 { .. } => ErrorCode::PLT_056,
            Self::ConnectionMachineMismatch { .. } => ErrorCode::PLT_057,
            Self::PasswordForNewTarget { .. } => ErrorCode::PLT_058,
            Self::MachineFormMismatch { .. } => ErrorCode::PLT_059,
        }
    }
}

#[cfg(test)]
mod connection_tests;
#[cfg(test)]
mod reuse_tests;
#[cfg(test)]
mod tests;
