//! Cases of the requirement matrix, the read-only mode, and the adapter link rules.

use std::collections::BTreeSet;

use recipe_domain::identity::{Permission, Role};

use super::*;

#[test]
fn requirement_of_a_sample_matches_the_matrix() {
    let rows = [
        (
            Operation::CreateMachine,
            Requirement::Permission(Permission::MachineManage),
        ),
        (
            Operation::GetUnitForm,
            Requirement::Permission(Permission::UnitManage),
        ),
        (
            Operation::DeleteRecipe,
            Requirement::Permission(Permission::RecipeDelete),
        ),
        (
            Operation::ListDeletedRecipes,
            Requirement::Permission(Permission::RecipeRestore),
        ),
        (
            Operation::RebindTypeRevision,
            Requirement::Permission(Permission::ParameterEdit),
        ),
        (
            Operation::ExportApprovedVersion,
            Requirement::Permission(Permission::VersionExport),
        ),
        (
            Operation::ExportVersionByNumber,
            Requirement::Permission(Permission::VersionExportHistory),
        ),
        (
            Operation::ExportPlcConnection,
            Requirement::Permission(Permission::VersionExport),
        ),
        (
            Operation::GetAuditEntry,
            Requirement::AnyOf(Permission::AuditView, Permission::AuditViewRecipes),
        ),
        (
            Operation::ListSecurityEvents,
            Requirement::Permission(Permission::AuditView),
        ),
        (
            Operation::GetRecipeHistory,
            Requirement::Permission(Permission::RecipeView),
        ),
        (Operation::GetLoginForm, Requirement::NoSession),
        (Operation::GetOwnProfile, Requirement::Authenticated),
    ];
    for (operation, requirement) in rows {
        assert_eq!(operation.requirement(), requirement, "{operation}");
    }
}

#[test]
fn read_only_mode_runs_every_query_and_six_commands() {
    let allowed: BTreeSet<Operation> = Operation::ALL
        .iter()
        .copied()
        .filter(|op| op.runs_in_read_only())
        .collect();
    let queries = Operation::ALL.iter().filter(|op| !op.is_command()).copied();
    let commands = [
        Operation::Login,
        Operation::Logout,
        Operation::ExportApprovedVersion,
        Operation::ExportVersionByNumber,
        Operation::ExportPlcConnection,
        Operation::ReportLoadResult,
    ];
    let expected: BTreeSet<Operation> = queries.chain(commands).collect();
    assert_eq!(allowed.len(), 44);
    assert_eq!(allowed, expected);
}

#[test]
fn set_machine_data_block_needs_machine_manage_and_stops_in_read_only_mode() {
    let operation = Operation::SetMachineDataBlock;
    assert!(operation.is_command());
    assert_eq!(operation.name(), "SetMachineDataBlock");
    assert_eq!(
        operation.requirement(),
        Requirement::Permission(Permission::MachineManage)
    );
    assert!(!operation.runs_in_read_only());
}

#[test]
fn requirement_allows_follows_the_role() {
    let manage = Requirement::Permission(Permission::MachineManage);
    assert!(manage.allows(Role::ProcessEngineer));
    assert!(!manage.allows(Role::Operator));
    let audit = Requirement::AnyOf(Permission::AuditView, Permission::AuditViewRecipes);
    assert!(audit.allows(Role::Administrator));
    assert!(audit.allows(Role::ProcessEngineer));
    assert!(!audit.allows(Role::Operator));
    for role in Role::ALL {
        assert!(Requirement::Authenticated.allows(role));
        assert!(Requirement::NoSession.allows(role));
    }
    assert!(!Requirement::Authenticated.allows(Role::ExportClient));
    assert!(!Requirement::NoSession.allows(Role::ExportClient));
}

/// The seven use cases of the adapter link with their permission and their read-only rule (design D9).
const MACHINE_LINK_RULES: [(Operation, Permission, bool); 7] = [
    (Operation::GetMachineLink, Permission::RecipeView, true),
    (
        Operation::ReportMachineState,
        Permission::MachineLinkReport,
        true,
    ),
    (
        Operation::ReportLoadResult,
        Permission::MachineLinkReport,
        true,
    ),
    (
        Operation::ClaimLoadRequest,
        Permission::MachineLinkReport,
        false,
    ),
    (
        Operation::RequestRecipeLoad,
        Permission::RecipeLoadRequest,
        false,
    ),
    (
        Operation::CancelRecipeLoad,
        Permission::RecipeLoadRequest,
        false,
    ),
    (
        Operation::ReleaseRecipeLoad,
        Permission::RecipeLoadRequest,
        false,
    ),
];

#[test]
fn machine_link_use_cases_hold_the_permission_and_read_only_rule_of_d9() {
    for (operation, permission, runs_in_read_only) in MACHINE_LINK_RULES {
        assert_eq!(
            operation.requirement(),
            Requirement::Permission(permission),
            "permission of {operation}"
        );
        assert_eq!(
            operation.runs_in_read_only(),
            runs_in_read_only,
            "read-only rule of {operation}"
        );
    }
    let listed: BTreeSet<Operation> = MACHINE_LINK_RULES.iter().map(|row| row.0).collect();
    assert_eq!(listed.len(), 7, "each use case has one row");
}
