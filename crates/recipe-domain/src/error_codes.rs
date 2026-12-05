//! Stable error codes of the domain (`reliability.md` section 1.2).
//!
//! A code has the text form `E-<CTX>-<nnn>`. Only this module creates
//! values of [`ErrorCode`], so every code appears in [`REGISTRY`].

use std::fmt;

/// A stable error code such as `E-PLT-001`.
///
/// The type solves one problem: a caller cannot invent a code that has no
/// row in `reliability.md` section 1.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ErrorCode(&'static str);

impl ErrorCode {
    /// E-PLT-001, `PlantError::DuplicateMachineCode`.
    pub const PLT_001: Self = Self::new("E-PLT-001");
    /// E-PLT-002, `PlantError::UnitDepthExceeded`.
    pub const PLT_002: Self = Self::new("E-PLT-002");
    /// E-PLT-003, `PlantError::ParentNotFound`.
    pub const PLT_003: Self = Self::new("E-PLT-003");
    /// E-PLT-004, `PlantError::DuplicateUnitPath`.
    pub const PLT_004: Self = Self::new("E-PLT-004");
    /// E-PLT-005, `PlantError::TypeCycle`.
    pub const PLT_005: Self = Self::new("E-PLT-005");
    /// E-PLT-006, `PlantError::MemberTypeNotOnPlatform`.
    pub const PLT_006: Self = Self::new("E-PLT-006");
    /// E-PLT-008, `PlantError::LastMainUnit`.
    pub const PLT_008: Self = Self::new("E-PLT-008");
    /// E-PLT-009, `PlantError::UnitArchived`.
    pub const PLT_009: Self = Self::new("E-PLT-009");
    /// E-PLT-010, `PlantError::MachineArchived`.
    pub const PLT_010: Self = Self::new("E-PLT-010");
    /// E-PLT-011, `PlantError::MachineHasDraft`.
    pub const PLT_011: Self = Self::new("E-PLT-011");
    /// E-PLT-012, `PlantError::UnitReferencedByDraft`.
    pub const PLT_012: Self = Self::new("E-PLT-012");
    /// E-PLT-013, `PlantError::DerivedTypeInvalid`.
    pub const PLT_013: Self = Self::new("E-PLT-013");
    /// E-PLT-014, `PlantError::UnitReferencedByApproved`.
    pub const PLT_014: Self = Self::new("E-PLT-014");
    /// E-PLT-015, `PlantError::DuplicateTypeName`.
    pub const PLT_015: Self = Self::new("E-PLT-015");
    /// E-PLT-016, `PlantError::StructHasNoMembers`.
    pub const PLT_016: Self = Self::new("E-PLT-016");
    /// E-PLT-017, `PlantError::InvalidUnitPath`.
    pub const PLT_017: Self = Self::new("E-PLT-017");
    /// E-PLT-018, `PlantError::TypeTooLarge`.
    pub const PLT_018: Self = Self::new("E-PLT-018");
    /// E-PLT-019, `PlantError::MachineNotFound`.
    pub const PLT_019: Self = Self::new("E-PLT-019");
    /// E-PLT-020, `PlantError::UnitNotFound`.
    pub const PLT_020: Self = Self::new("E-PLT-020");

    /// E-PLT-021, `PlantError::DuplicateMemberName`.
    pub const PLT_021: Self = Self::new("E-PLT-021");
    /// E-PLT-022, `PlantError::ConnectionFieldNotOnPlatform`.
    pub const PLT_022: Self = Self::new("E-PLT-022");
    /// E-PLT-023, `PlantError::ConnectionFieldMissing`.
    pub const PLT_023: Self = Self::new("E-PLT-023");
    /// E-PLT-024, `PlantError::DataBlockOutOfRange`.
    pub const PLT_024: Self = Self::new("E-PLT-024");
    /// E-PLT-025, `PlantError::CommModeNotOnPlatform`.
    pub const PLT_025: Self = Self::new("E-PLT-025");
    /// E-PLT-026, `PlantError::AddressNotAmsNetId`.
    pub const PLT_026: Self = Self::new("E-PLT-026");
    /// E-PLT-027, `PlantError::ConnectionNotConfigured`.
    pub const PLT_027: Self = Self::new("E-PLT-027");
    /// E-PLT-028, `PlantError::ConnectionFieldNotInMode`.
    pub const PLT_028: Self = Self::new("E-PLT-028");
    /// E-PLT-029, `PlantError::ConnectionRecipeMismatch`.
    pub const PLT_029: Self = Self::new("E-PLT-029");
    /// E-PLT-050, `PlantError::DataBlockMissing`.
    pub const PLT_050: Self = Self::new("E-PLT-050");
    /// E-PLT-051, `PlantError::DataBlockNotOnPlatform`.
    pub const PLT_051: Self = Self::new("E-PLT-051");
    /// E-PLT-052, `PlantError::RevisionUnchanged`.
    pub const PLT_052: Self = Self::new("E-PLT-052");
    /// E-PLT-053, `PlantError::StringEncodingNotOnPlatform`.
    pub const PLT_053: Self = Self::new("E-PLT-053");
    /// E-PLT-054, `PlantError::StringEncodingFrozen`.
    pub const PLT_054: Self = Self::new("E-PLT-054");
    /// E-PLT-055, `PlantError::AddressNotHttpUrl`.
    pub const PLT_055: Self = Self::new("E-PLT-055");
    /// E-PLT-056, `PlantError::ConnectionNeedsDocumentV2`.
    pub const PLT_056: Self = Self::new("E-PLT-056");
    /// E-PLT-057, `PlantError::ConnectionMachineMismatch`.
    pub const PLT_057: Self = Self::new("E-PLT-057");
    /// E-PLT-058, `PlantError::PasswordForNewTarget`.
    pub const PLT_058: Self = Self::new("E-PLT-058");
    /// E-PLT-059, `PlantError::MachineFormMismatch`.
    pub const PLT_059: Self = Self::new("E-PLT-059");

    /// E-RCP-001, `RecipeError::DuplicateReference`.
    pub const RCP_001: Self = Self::new("E-RCP-001");
    /// E-RCP-002, `RecipeError::VersionNotEditable`.
    pub const RCP_002: Self = Self::new("E-RCP-002");
    /// E-RCP-003, `RecipeError::S7AddressRequired`.
    pub const RCP_003: Self = Self::new("E-RCP-003");
    /// E-RCP-004, `RecipeError::ValueOutOfLimit`.
    pub const RCP_004: Self = Self::new("E-RCP-004");
    /// E-RCP-005, `RecipeError::ValueShapeMismatch`.
    pub const RCP_005: Self = Self::new("E-RCP-005");
    /// E-RCP-006, `RecipeError::LimitOutsideTypeRange`.
    pub const RCP_006: Self = Self::new("E-RCP-006");
    /// E-RCP-007, `RecipeError::VersionNotDraft`.
    pub const RCP_007: Self = Self::new("E-RCP-007");
    /// E-RCP-008, `RecipeError::DraftHasNoParameters`.
    pub const RCP_008: Self = Self::new("E-RCP-008");
    /// E-RCP-009, `RecipeError::VersionNotApproved`.
    pub const RCP_009: Self = Self::new("E-RCP-009");
    /// E-RCP-010, `RecipeError::RecipeHasApprovedVersion`.
    pub const RCP_010: Self = Self::new("E-RCP-010");
    /// E-RCP-011, `RecipeError::DraftAlreadyExists`.
    pub const RCP_011: Self = Self::new("E-RCP-011");
    /// E-RCP-012, `RecipeError::RecipeDeleted`.
    pub const RCP_012: Self = Self::new("E-RCP-012");
    /// E-RCP-013, `RecipeError::TypeNotOnPlatform`.
    pub const RCP_013: Self = Self::new("E-RCP-013");
    /// E-RCP-014, `RecipeError::DuplicateTag`.
    pub const RCP_014: Self = Self::new("E-RCP-014");
    /// E-RCP-015, `RecipeError::ApproverEditedDraft`.
    pub const RCP_015: Self = Self::new("E-RCP-015");
    /// E-RCP-016, `RecipeError::LimitMissing`.
    pub const RCP_016: Self = Self::new("E-RCP-016");
    /// E-RCP-017, `RecipeError::LeafPathNotFound`.
    pub const RCP_017: Self = Self::new("E-RCP-017");
    /// E-RCP-018, `RecipeError::MinGreaterThanMax`.
    pub const RCP_018: Self = Self::new("E-RCP-018");
    /// E-RCP-019, `RecipeError::LimitNotApplicable`.
    pub const RCP_019: Self = Self::new("E-RCP-019");
    /// E-RCP-020, `RecipeError::ValidationFailed`.
    pub const RCP_020: Self = Self::new("E-RCP-020");
    /// E-RCP-021, `RecipeError::SizeBudgetExceeded`.
    pub const RCP_021: Self = Self::new("E-RCP-021");
    /// E-RCP-022, `RecipeError::S7AddressOverlap`.
    pub const RCP_022: Self = Self::new("E-RCP-022");
    /// E-RCP-023, `RecipeError::S7AddressMisaligned`.
    pub const RCP_023: Self = Self::new("E-RCP-023");
    /// E-RCP-024, `RecipeError::TypeRevisionOutdated`.
    pub const RCP_024: Self = Self::new("E-RCP-024");
    /// E-RCP-025, `RecipeError::RecipeNotDeleted`.
    pub const RCP_025: Self = Self::new("E-RCP-025");
    /// E-RCP-026, `RecipeError::RecipeHasRetiredVersion`.
    pub const RCP_026: Self = Self::new("E-RCP-026");
    /// E-RCP-027, `RecipeError::InvalidLangCode`.
    pub const RCP_027: Self = Self::new("E-RCP-027");
    /// E-RCP-028, `RecipeError::RebindNeedsValue`.
    pub const RCP_028: Self = Self::new("E-RCP-028");
    /// E-RCP-029, `RecipeError::RebindDropsLimit`.
    pub const RCP_029: Self = Self::new("E-RCP-029");
    /// E-RCP-050, `RecipeError::TranslationNotFound`.
    pub const RCP_050: Self = Self::new("E-RCP-050");
    /// E-RCP-051, `RecipeError::ParameterNotFound`.
    pub const RCP_051: Self = Self::new("E-RCP-051");
    /// E-RCP-052, `RecipeError::RebindTargetInvalid`.
    pub const RCP_052: Self = Self::new("E-RCP-052");
    /// E-RCP-053, `RecipeError::S7AddressNotAllowed`.
    pub const RCP_053: Self = Self::new("E-RCP-053");
    /// E-RCP-054, `RecipeError::S7AddressWidthMismatch`.
    pub const RCP_054: Self = Self::new("E-RCP-054");
    /// E-RCP-055, `RecipeError::PrecisionExceeded`.
    pub const RCP_055: Self = Self::new("E-RCP-055");
    /// E-RCP-056, `RecipeError::S7AddressPastBlockEnd`.
    pub const RCP_056: Self = Self::new("E-RCP-056");
    /// E-RCP-057, `RecipeError::S7DataBlockOutOfRange`.
    pub const RCP_057: Self = Self::new("E-RCP-057");
    /// E-RCP-058, `RecipeError::S7TypeNotAddressable`.
    pub const RCP_058: Self = Self::new("E-RCP-058");
    /// E-RCP-059, `RecipeError::DuplicatePlcSymbol`.
    pub const RCP_059: Self = Self::new("E-RCP-059");

    /// E-AUD-001, `AppError::AuditWriteFailed`.
    pub const AUD_001: Self = Self::new("E-AUD-001");
    /// E-AUD-002, `AuditError::ChainBroken`.
    pub const AUD_002: Self = Self::new("E-AUD-002");
    /// E-AUD-003, `StorageError::Constraint`, trigger `security_event_guard`.
    pub const AUD_003: Self = Self::new("E-AUD-003");

    /// E-IDN-001, `IdentityError::DuplicateLogin`.
    pub const IDN_001: Self = Self::new("E-IDN-001");
    /// E-IDN-002, `IdentityError::LastAdministrator`.
    pub const IDN_002: Self = Self::new("E-IDN-002");
    /// E-IDN-003, `IdentityError::InvalidCredentials`.
    pub const IDN_003: Self = Self::new("E-IDN-003");
    /// E-IDN-004, `IdentityError::UserInactive`.
    pub const IDN_004: Self = Self::new("E-IDN-004");
    /// E-IDN-005, `IdentityError::LoginThrottled`.
    pub const IDN_005: Self = Self::new("E-IDN-005");
    /// E-IDN-006, `IdentityError::PasswordPolicy`.
    pub const IDN_006: Self = Self::new("E-IDN-006");
    /// E-IDN-007, `IdentityError::MustChangePassword`.
    pub const IDN_007: Self = Self::new("E-IDN-007");
    /// E-IDN-008, `IdentityError::InvalidCurrentPassword`.
    pub const IDN_008: Self = Self::new("E-IDN-008");
    /// E-IDN-009, `IdentityError::UserAlreadyActive`.
    pub const IDN_009: Self = Self::new("E-IDN-009");
    /// E-IDN-010, `IdentityError::UserAlreadyInactive`.
    pub const IDN_010: Self = Self::new("E-IDN-010");
    /// E-IDN-011, `IdentityError::TechnicalRoleChange`.
    pub const IDN_011: Self = Self::new("E-IDN-011");
    /// E-IDN-012, `IdentityError::ThrottlePolicyInvalid`.
    pub const IDN_012: Self = Self::new("E-IDN-012");
    /// E-LNK-001, `LinkError::NoFreshReport`.
    pub const LNK_001: Self = Self::new("E-LNK-001");
    /// E-LNK-002, `LinkError::MachineNotReady`.
    pub const LNK_002: Self = Self::new("E-LNK-002");
    /// E-LNK-003, `LinkError::LoadRequestActive`.
    pub const LNK_003: Self = Self::new("E-LNK-003");
    /// E-LNK-004, `LinkError::LoadRequestNotFound`.
    pub const LNK_004: Self = Self::new("E-LNK-004");
    /// E-LNK-005, `LinkError::ClaimDeadlinePassed`.
    pub const LNK_005: Self = Self::new("E-LNK-005");
    /// E-LNK-006, `LinkError::LoadRequestNotPending`.
    pub const LNK_006: Self = Self::new("E-LNK-006");
    /// E-LNK-007, `LinkError::ResultDiffers`.
    pub const LNK_007: Self = Self::new("E-LNK-007");
    /// E-LNK-008, `LinkError::ResultWithoutClaim`.
    pub const LNK_008: Self = Self::new("E-LNK-008");
    /// E-LNK-009, `LinkError::BadBody`.
    pub const LNK_009: Self = Self::new("E-LNK-009");
    /// E-LNK-010, `LinkError::BadEntryList`.
    pub const LNK_010: Self = Self::new("E-LNK-010");
    /// E-LNK-012, `LinkError::ReportNotNewer`.
    pub const LNK_012: Self = Self::new("E-LNK-012");
    /// E-LNK-013, `LinkError::ResultFromOtherAccount`.
    pub const LNK_013: Self = Self::new("E-LNK-013");
    /// E-LNK-014, `LinkError::VersionNotApproved`.
    pub const LNK_014: Self = Self::new("E-LNK-014");
    /// E-LNK-015, `LinkError::VersionNotLoadable`.
    pub const LNK_015: Self = Self::new("E-LNK-015");
    /// E-LNK-016, `LinkError::ReportedByOtherRun`.
    pub const LNK_016: Self = Self::new("E-LNK-016");
    /// E-LNK-017, `LinkError::NoUnknownResult`.
    pub const LNK_017: Self = Self::new("E-LNK-017");
    /// E-LNK-018, `LinkError::LoadRequestIdInUse`.
    pub const LNK_018: Self = Self::new("E-LNK-018");
    /// E-LNK-030, `StorageError::Constraint`, trigger `load_request_transition`.
    pub const LNK_030: Self = Self::new("E-LNK-030");
    /// E-LNK-031, `StorageError::Constraint`, trigger `load_request_insert`.
    pub const LNK_031: Self = Self::new("E-LNK-031");
    /// E-LNK-032, `StorageError::Constraint`, trigger `load_request_insert`.
    pub const LNK_032: Self = Self::new("E-LNK-032");
    /// E-LNK-033, `StorageError::Constraint`, trigger `load_request_transition`.
    pub const LNK_033: Self = Self::new("E-LNK-033");
    /// E-LNK-034, `StorageError::Constraint`, trigger `load_request_transition`.
    pub const LNK_034: Self = Self::new("E-LNK-034");
    /// E-LNK-035, `StorageError::Constraint`, trigger `load_request_transition`.
    pub const LNK_035: Self = Self::new("E-LNK-035");
    /// E-LNK-036, `StorageError::Constraint`, trigger `load_request_transition`.
    pub const LNK_036: Self = Self::new("E-LNK-036");
    /// E-LNK-037, `StorageError::Constraint`, trigger `load_request_transition`.
    pub const LNK_037: Self = Self::new("E-LNK-037");

    /// E-DB-001, `StorageError::Deadlock`.
    pub const DB_001: Self = Self::new("E-DB-001");
    /// E-DB-002, `StorageError::StatementTimeout`.
    pub const DB_002: Self = Self::new("E-DB-002");
    /// E-DB-003, `StorageError::Constraint`.
    pub const DB_003: Self = Self::new("E-DB-003");
    /// E-DB-004, `StorageError::PoolTimeout`.
    pub const DB_004: Self = Self::new("E-DB-004");
    /// E-DB-005, `StorageError::Unavailable`.
    pub const DB_005: Self = Self::new("E-DB-005");
    /// E-DB-006, `StorageError::Duplicate` with an unknown constraint name.
    pub const DB_006: Self = Self::new("E-DB-006");
    /// E-DB-007, `StorageError::MissingReference` with an unknown constraint name.
    pub const DB_007: Self = Self::new("E-DB-007");
    /// E-DB-008, `StorageError::Other`.
    pub const DB_008: Self = Self::new("E-DB-008");

    /// E-EXP-001, `ExportError::NoApprovedVersion`.
    pub const EXP_001: Self = Self::new("E-EXP-001");
    /// E-EXP-002, `ExportError::ContentHashMismatch`.
    pub const EXP_002: Self = Self::new("E-EXP-002");
    /// E-EXP-003, `ExportError::VersionNotExportable`.
    pub const EXP_003: Self = Self::new("E-EXP-003");
    /// E-EXP-004, `ExportError::Serialize`.
    pub const EXP_004: Self = Self::new("E-EXP-004");
    /// E-EXP-005, `ExportError::EmptyScope`.
    pub const EXP_005: Self = Self::new("E-EXP-005");

    /// E-PLT-030, `StorageError::Constraint`, trigger `machine_platform_frozen`.
    pub const PLT_030: Self = Self::new("E-PLT-030");
    /// E-PLT-031, `StorageError::Constraint`, trigger `enforce_type_platform`.
    pub const PLT_031: Self = Self::new("E-PLT-031");
    /// E-PLT-032, `StorageError::Constraint`, trigger `enforce_type_platform`.
    pub const PLT_032: Self = Self::new("E-PLT-032");
    /// E-PLT-033, `StorageError::Constraint`, trigger `plc_type_immutable`.
    pub const PLT_033: Self = Self::new("E-PLT-033");
    /// E-PLT-034, `StorageError::Constraint`, trigger `plc_type_immutable`.
    pub const PLT_034: Self = Self::new("E-PLT-034");
    /// E-PLT-035, `StorageError::Constraint`, trigger `plc_type_immutable`.
    pub const PLT_035: Self = Self::new("E-PLT-035");
    /// E-PLT-036, `StorageError::Constraint`, trigger `plc_type_struct_has_member`.
    pub const PLT_036: Self = Self::new("E-PLT-036");
    /// E-PLT-037, `StorageError::Constraint`, trigger `freeze_identifiers`.
    pub const PLT_037: Self = Self::new("E-PLT-037");
    /// E-PLT-038, `StorageError::Constraint`, trigger `freeze_identifiers`.
    pub const PLT_038: Self = Self::new("E-PLT-038");

    /// E-RCP-030, `StorageError::Constraint`, trigger `enforce_version_mutable`.
    pub const RCP_030: Self = Self::new("E-RCP-030");
    /// E-RCP-031, `StorageError::Constraint`, trigger `enforce_version_mutable`.
    pub const RCP_031: Self = Self::new("E-RCP-031");
    /// E-RCP-032, `StorageError::Constraint`, trigger `enforce_unit_machine`.
    pub const RCP_032: Self = Self::new("E-RCP-032");
    /// E-RCP-033, `StorageError::Constraint`, trigger `recipe_version_transition`.
    pub const RCP_033: Self = Self::new("E-RCP-033");
    /// E-RCP-034, `StorageError::Constraint`, trigger `freeze_identifiers`.
    pub const RCP_034: Self = Self::new("E-RCP-034");
    /// E-RCP-035, `StorageError::Constraint`, trigger `version_size_budget`.
    pub const RCP_035: Self = Self::new("E-RCP-035");
    /// E-RCP-036, `StorageError::Constraint`, trigger `version_size_budget`.
    pub const RCP_036: Self = Self::new("E-RCP-036");
    /// E-RCP-037, `StorageError::Constraint`, trigger `recipe_version_insert_draft`.
    pub const RCP_037: Self = Self::new("E-RCP-037");

    /// E-WEB-001, `AppError::ConcurrentEdit`.
    pub const WEB_001: Self = Self::new("E-WEB-001");
    /// E-WEB-002, `AppError::Forbidden`.
    pub const WEB_002: Self = Self::new("E-WEB-002");
    /// E-WEB-003, `WebError::PayloadTooLarge`.
    pub const WEB_003: Self = Self::new("E-WEB-003");
    /// E-WEB-004, `AppError::Unauthenticated`.
    pub const WEB_004: Self = Self::new("E-WEB-004");
    /// E-WEB-005, `AppError::NotFound`.
    pub const WEB_005: Self = Self::new("E-WEB-005");
    /// E-WEB-006, `WebError::ReadOnlyMode`.
    pub const WEB_006: Self = Self::new("E-WEB-006");
    /// E-WEB-007, `WebError::CsrfRejected`.
    pub const WEB_007: Self = Self::new("E-WEB-007");
    /// E-WEB-008, `WebError::BadRequest`.
    pub const WEB_008: Self = Self::new("E-WEB-008");
    /// E-WEB-009, `AppError::Timeout`.
    pub const WEB_009: Self = Self::new("E-WEB-009");
    /// E-WEB-010, `WebError::Internal`.
    pub const WEB_010: Self = Self::new("E-WEB-010");
    /// E-WEB-011, `AppError::TaskFailed`.
    pub const WEB_011: Self = Self::new("E-WEB-011");
    /// E-WEB-012, `WebError::MissingBasicCredentials`.
    pub const WEB_012: Self = Self::new("E-WEB-012");
    /// E-WEB-013, `AppError::ConnectionConcurrentEdit`.
    pub const WEB_013: Self = Self::new("E-WEB-013");
    /// E-WEB-014, `AppError::SecretUnreadable`.
    pub const WEB_014: Self = Self::new("E-WEB-014");
    /// E-WEB-015, the script `request-state.js`. No Rust error type returns it.
    pub const WEB_015: Self = Self::new("E-WEB-015");
    /// E-WEB-016, `CheckResultFault::Unreadable`.
    pub const WEB_016: Self = Self::new("E-WEB-016");
    /// E-WEB-017, `CheckResultFault::Malformed`.
    pub const WEB_017: Self = Self::new("E-WEB-017");

    const fn new(text: &'static str) -> Self {
        Self(text)
    }

    /// Return the text form of the code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }

    /// Return the registry entry with the text `text`, or `None` when no entry has it.
    #[must_use]
    pub fn find(text: &str) -> Option<Self> {
        REGISTRY.iter().copied().find(|code| code.as_str() == text)
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Every error code of the domain, in ascending order.
pub const REGISTRY: &[ErrorCode] = &[
    ErrorCode::AUD_001,
    ErrorCode::AUD_002,
    ErrorCode::AUD_003,
    ErrorCode::DB_001,
    ErrorCode::DB_002,
    ErrorCode::DB_003,
    ErrorCode::DB_004,
    ErrorCode::DB_005,
    ErrorCode::DB_006,
    ErrorCode::DB_007,
    ErrorCode::DB_008,
    ErrorCode::EXP_001,
    ErrorCode::EXP_002,
    ErrorCode::EXP_003,
    ErrorCode::EXP_004,
    ErrorCode::EXP_005,
    ErrorCode::IDN_001,
    ErrorCode::IDN_002,
    ErrorCode::IDN_003,
    ErrorCode::IDN_004,
    ErrorCode::IDN_005,
    ErrorCode::IDN_006,
    ErrorCode::IDN_007,
    ErrorCode::IDN_008,
    ErrorCode::IDN_009,
    ErrorCode::IDN_010,
    ErrorCode::IDN_011,
    ErrorCode::IDN_012,
    ErrorCode::LNK_001,
    ErrorCode::LNK_002,
    ErrorCode::LNK_003,
    ErrorCode::LNK_004,
    ErrorCode::LNK_005,
    ErrorCode::LNK_006,
    ErrorCode::LNK_007,
    ErrorCode::LNK_008,
    ErrorCode::LNK_009,
    ErrorCode::LNK_010,
    ErrorCode::LNK_012,
    ErrorCode::LNK_013,
    ErrorCode::LNK_014,
    ErrorCode::LNK_015,
    ErrorCode::LNK_016,
    ErrorCode::LNK_017,
    ErrorCode::LNK_018,
    ErrorCode::LNK_030,
    ErrorCode::LNK_031,
    ErrorCode::LNK_032,
    ErrorCode::LNK_033,
    ErrorCode::LNK_034,
    ErrorCode::LNK_035,
    ErrorCode::LNK_036,
    ErrorCode::LNK_037,
    ErrorCode::PLT_001,
    ErrorCode::PLT_002,
    ErrorCode::PLT_003,
    ErrorCode::PLT_004,
    ErrorCode::PLT_005,
    ErrorCode::PLT_006,
    ErrorCode::PLT_008,
    ErrorCode::PLT_009,
    ErrorCode::PLT_010,
    ErrorCode::PLT_011,
    ErrorCode::PLT_012,
    ErrorCode::PLT_013,
    ErrorCode::PLT_014,
    ErrorCode::PLT_015,
    ErrorCode::PLT_016,
    ErrorCode::PLT_017,
    ErrorCode::PLT_018,
    ErrorCode::PLT_019,
    ErrorCode::PLT_020,
    ErrorCode::PLT_021,
    ErrorCode::PLT_022,
    ErrorCode::PLT_023,
    ErrorCode::PLT_024,
    ErrorCode::PLT_025,
    ErrorCode::PLT_026,
    ErrorCode::PLT_027,
    ErrorCode::PLT_028,
    ErrorCode::PLT_029,
    ErrorCode::PLT_030,
    ErrorCode::PLT_031,
    ErrorCode::PLT_032,
    ErrorCode::PLT_033,
    ErrorCode::PLT_034,
    ErrorCode::PLT_035,
    ErrorCode::PLT_036,
    ErrorCode::PLT_037,
    ErrorCode::PLT_038,
    ErrorCode::PLT_050,
    ErrorCode::PLT_051,
    ErrorCode::PLT_052,
    ErrorCode::PLT_053,
    ErrorCode::PLT_054,
    ErrorCode::PLT_055,
    ErrorCode::PLT_056,
    ErrorCode::PLT_057,
    ErrorCode::PLT_058,
    ErrorCode::PLT_059,
    ErrorCode::RCP_001,
    ErrorCode::RCP_002,
    ErrorCode::RCP_003,
    ErrorCode::RCP_004,
    ErrorCode::RCP_005,
    ErrorCode::RCP_006,
    ErrorCode::RCP_007,
    ErrorCode::RCP_008,
    ErrorCode::RCP_009,
    ErrorCode::RCP_010,
    ErrorCode::RCP_011,
    ErrorCode::RCP_012,
    ErrorCode::RCP_013,
    ErrorCode::RCP_014,
    ErrorCode::RCP_015,
    ErrorCode::RCP_016,
    ErrorCode::RCP_017,
    ErrorCode::RCP_018,
    ErrorCode::RCP_019,
    ErrorCode::RCP_020,
    ErrorCode::RCP_021,
    ErrorCode::RCP_022,
    ErrorCode::RCP_023,
    ErrorCode::RCP_024,
    ErrorCode::RCP_025,
    ErrorCode::RCP_026,
    ErrorCode::RCP_027,
    ErrorCode::RCP_028,
    ErrorCode::RCP_029,
    ErrorCode::RCP_030,
    ErrorCode::RCP_031,
    ErrorCode::RCP_032,
    ErrorCode::RCP_033,
    ErrorCode::RCP_034,
    ErrorCode::RCP_035,
    ErrorCode::RCP_036,
    ErrorCode::RCP_037,
    ErrorCode::RCP_050,
    ErrorCode::RCP_051,
    ErrorCode::RCP_052,
    ErrorCode::RCP_053,
    ErrorCode::RCP_054,
    ErrorCode::RCP_055,
    ErrorCode::RCP_056,
    ErrorCode::RCP_057,
    ErrorCode::RCP_058,
    ErrorCode::RCP_059,
    ErrorCode::WEB_001,
    ErrorCode::WEB_002,
    ErrorCode::WEB_003,
    ErrorCode::WEB_004,
    ErrorCode::WEB_005,
    ErrorCode::WEB_006,
    ErrorCode::WEB_007,
    ErrorCode::WEB_008,
    ErrorCode::WEB_009,
    ErrorCode::WEB_010,
    ErrorCode::WEB_011,
    ErrorCode::WEB_012,
    ErrorCode::WEB_013,
    ErrorCode::WEB_014,
    ErrorCode::WEB_015,
    ErrorCode::WEB_016,
    ErrorCode::WEB_017,
];

/// Return true when `code` has the format and a number range of section 1.2.
#[cfg(test)]
fn in_registry_range(code: &str) -> bool {
    let Some(rest) = code.strip_prefix("E-") else {
        return false;
    };
    let Some((context, digits)) = rest.split_once('-') else {
        return false;
    };
    if digits.len() != 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Ok(number) = digits.parse::<u16>() else {
        return false;
    };
    match context {
        "PLT" | "RCP" => (1..=69).contains(&number),
        "LNK" => (1..=49).contains(&number),
        "IDN" | "WEB" => (1..=19).contains(&number),
        "AUD" | "EXP" | "DB" => (1..=9).contains(&number),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
