use super::*;
use std::collections::BTreeSet;

/// The 46 names of `data-model.md` section 10.
const EXPECTED: [&str; 46] = [
    "MachineCreated",
    "MachineRenamed",
    "MachineDataBlockSet",
    "MachineStringEncodingSet",
    "MachineArchived",
    "UnitAdded",
    "UnitRenamed",
    "UnitArchived",
    "UdtDefined",
    "DerivedTypeCreated",
    "PlcConnectionSet",
    "RecipeCreated",
    "RecipeRenamed",
    "RecipeDeleted",
    "RecipeRestored",
    "VersionCreated",
    "DraftDiscarded",
    "VersionApproved",
    "VersionRetired",
    "ParameterAdded",
    "ParameterDefinitionUpdated",
    "ParameterValueSet",
    "LimitsReplaced",
    "TranslationUpserted",
    "TranslationRemoved",
    "ParameterRemoved",
    "TypeRevisionRebound",
    "UserLoggedIn",
    "UserLoggedOut",
    "UserCreated",
    "UserRoleSet",
    "UserDeactivated",
    "UserActivated",
    "PasswordReset",
    "OwnPasswordChanged",
    "LoginUnlocked",
    "VersionExported",
    "PlcConnectionExported",
    "RecipeLoadRequested",
    "RecipeLoadClaimed",
    "RecipeLoadSucceeded",
    "RecipeLoadFailed",
    "RecipeLoadCancelled",
    "RecipeLoadExpired",
    "RecipeLoadReleased",
    "SettingChanged",
];

#[test]
fn all_holds_46_distinct_names() {
    let names: BTreeSet<&str> = AuditAction::ALL
        .iter()
        .map(|action| action.as_str())
        .collect();
    assert_eq!(AuditAction::ALL.len(), 46);
    assert_eq!(names.len(), 46);
}

#[test]
fn names_equal_the_section_10_table() {
    let names: BTreeSet<&str> = AuditAction::ALL
        .iter()
        .map(|action| action.as_str())
        .collect();
    let expected: BTreeSet<&str> = EXPECTED.into_iter().collect();
    assert_eq!(names, expected);
}

#[test]
fn names_satisfy_the_audit_log_action_format() {
    for action in AuditAction::ALL {
        let text = action.as_str();
        let starts_upper = text.chars().next().is_some_and(|c| c.is_ascii_uppercase());
        assert!(starts_upper, "{text}");
        assert!(text.chars().all(|c| c.is_ascii_alphabetic()), "{text}");
        assert!((3..=64).contains(&text.len()), "{text}");
    }
}

#[test]
fn display_writes_the_name() {
    for action in AuditAction::ALL {
        assert_eq!(action.to_string(), action.as_str());
    }
}

#[test]
fn the_seven_load_actions_have_their_text_forms() {
    let pairs = [
        (AuditAction::RecipeLoadRequested, "RecipeLoadRequested"),
        (AuditAction::RecipeLoadClaimed, "RecipeLoadClaimed"),
        (AuditAction::RecipeLoadSucceeded, "RecipeLoadSucceeded"),
        (AuditAction::RecipeLoadFailed, "RecipeLoadFailed"),
        (AuditAction::RecipeLoadCancelled, "RecipeLoadCancelled"),
        (AuditAction::RecipeLoadExpired, "RecipeLoadExpired"),
        (AuditAction::RecipeLoadReleased, "RecipeLoadReleased"),
    ];
    for (action, text) in pairs {
        assert_eq!(action.as_str(), text);
        assert!(AuditAction::ALL.contains(&action), "{text}");
    }
}
