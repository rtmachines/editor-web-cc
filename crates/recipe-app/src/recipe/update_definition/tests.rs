use recipe_domain::audit::{AggregateType, AuditAction, SecurityEventKind};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::Role;
use std::collections::BTreeSet;

use recipe_domain::plant::{
    ArrayDimension, ArrayDimensions, DerivedTypeReason, PlantError, PlcPlatform, PlcType,
    PlcTypeRecord, Primitive, RecordShape, RuleSet, TypeExpr,
};
use recipe_domain::recipe::{Ordinal, ParameterKey, ParameterTag, StoredParameter, StoredValue};
use serde_json::json;

use super::requests::{run, speed_request, with_retype, with_type};
use super::{UpdateParameterDefinition, UpdateParameterDefinitionInput};
use crate::auth::Operation;
use crate::context::UseCase;
use crate::error::{AppError, PARAMETER_TAG_UNIQUE, StorageError};
use crate::memory::fixtures::{
    Fixture, actor, assert_prefix_then_key_set, lock_line, meta, mid, parameter_on, pkey, rid,
    text, tid, uid, vid,
};
use crate::memory::{DERIVED_TYPE_LOCK_TABLE, JournalEntry, LockMode, WriteKind, seed_type_id};
use crate::ports::Isolation;
use crate::recipe::DraftOutput;
use crate::recipe::definition_steps::map_definition_error;
use crate::recipe::test_support::{
    DRAFT_VERSION, DraftSnapshot, bounds, seed_speed_draft, seed_zone_on_int_struct, speed_key,
    stored_parameters, twincat_draft, zone_key,
};

fn speed(fixture: &Fixture) -> StoredParameter {
    stored_parameters(fixture)
        .into_iter()
        .find(|row| row.key == speed_key())
        .unwrap()
}

fn advisory(name: &str) -> JournalEntry {
    lock_line(
        DERIVED_TYPE_LOCK_TABLE,
        LockMode::Advisory,
        format!("{}:{name}", mid(1)),
    )
}

fn lock_prefix() -> Vec<JournalEntry> {
    vec![
        JournalEntry::Begin(Isolation::ReadOnly),
        JournalEntry::Begin(Isolation::ReadCommitted),
        lock_line("machine", LockMode::ForShare, mid(1).to_string()),
        lock_line("recipe", LockMode::ForUpdate, rid(1).to_string()),
        lock_line(
            "recipe_version",
            LockMode::ForUpdate,
            vid(DRAFT_VERSION).to_string(),
        ),
        lock_line("unit", LockMode::ForShare, uid(101).to_string()),
    ]
}

fn actions(fixture: &Fixture) -> Vec<AuditAction> {
    fixture
        .store
        .audit_entries()
        .iter()
        .map(|entry| entry.action())
        .collect()
}

#[test]
fn the_use_case_declares_its_operation() {
    assert_eq!(
        UpdateParameterDefinition::OPERATION,
        Operation::UpdateParameterDefinition
    );
}

#[tokio::test]
async fn a_type_change_without_a_value_gives_rcp_005_and_changes_nothing() {
    let fixture = twincat_draft();
    let before = DraftSnapshot::capture(&fixture);
    let error = run(&fixture, with_type(speed_request(), "DINT"))
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_005);
    before.assert_unchanged(&fixture);
}

#[tokio::test]
async fn the_same_type_with_a_new_name_keeps_the_value_and_the_limits() {
    let fixture = twincat_draft();
    let mut request = speed_request();
    request.name_en = text("Renamed");
    let output = run(&fixture, request).await.unwrap();
    assert_eq!(
        output,
        DraftOutput {
            version: vid(DRAFT_VERSION),
            row_version: 2
        }
    );
    let row = speed(&fixture);
    assert_eq!(row.name_en.as_str(), "Renamed");
    assert_eq!(row.value.as_json(), &json!(120));
    assert_eq!(row.limits.len(), 1);
    let entries = fixture.store.audit_entries();
    assert_eq!(entries.len(), 1);
    let entry = entries.first().unwrap();
    assert_eq!(entry.action(), AuditAction::ParameterDefinitionUpdated);
    assert_eq!(entry.target().entity_type(), "parameter");
    assert_eq!(entry.target().entity_id(), row.id.as_uuid());
    assert_eq!(entry.target().aggregate_type(), AggregateType::Recipe);
    assert_eq!(entry.target().aggregate_id(), rid(1).as_uuid());
    assert_eq!(entry.before(), Some(&json!({"name_en": "Name"})));
    assert_eq!(entry.after(), Some(&json!({"name_en": "Renamed"})));
    assert_eq!(
        fixture.store.state().editors_of(vid(DRAFT_VERSION)),
        vec![actor(Role::ProcessEngineer).user()]
    );
}

fn writes_of(fixture: &Fixture) -> Vec<(WriteKind, ParameterKey)> {
    fixture
        .store
        .draft_writes()
        .into_iter()
        .map(|write| (write.kind, write.key))
        .collect()
}

#[tokio::test]
async fn a_request_without_retype_writes_no_value_and_no_limit_row() {
    let fixture = twincat_draft();
    let mut request = speed_request();
    request.name_en = text("Renamed");
    run(&fixture, request).await.unwrap();
    assert_eq!(
        writes_of(&fixture),
        vec![(WriteKind::Definition, speed_key())]
    );
}

#[tokio::test]
async fn a_request_with_retype_writes_the_definition_then_the_value_then_the_limits() {
    let fixture = twincat_draft();
    let request = with_retype(speed_request(), "130", vec![bounds("10", "250")]);
    run(&fixture, request).await.unwrap();
    assert_eq!(
        writes_of(&fixture),
        vec![
            (WriteKind::Definition, speed_key()),
            (WriteKind::Value, speed_key()),
            (WriteKind::Limits, speed_key()),
        ]
    );
}

#[tokio::test]
async fn the_same_type_with_a_new_value_and_limits_replaces_both() {
    let fixture = twincat_draft();
    let request = with_retype(speed_request(), "130", vec![bounds("10", "250")]);
    run(&fixture, request).await.unwrap();
    let row = speed(&fixture);
    assert_eq!(row.value.as_json(), &json!(130));
    assert_eq!(row.limits.len(), 1);
    let entries = fixture.store.audit_entries();
    let entry = entries.first().unwrap();
    let before = entry.before().unwrap();
    let after = entry.after().unwrap();
    assert!(before.get("value").is_some());
    assert!(after.get("value").is_some());
    assert_ne!(before.get("value"), after.get("value"));
    assert!(after.get("name_en").is_none());
}

#[tokio::test]
async fn the_same_type_with_a_value_above_the_new_limit_gives_rcp_004() {
    let fixture = twincat_draft();
    let before = DraftSnapshot::capture(&fixture);
    let request = with_retype(speed_request(), "300", vec![bounds("10", "250")]);
    let error = run(&fixture, request).await.unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_004);
    before.assert_unchanged(&fixture);
}

#[tokio::test]
async fn a_type_change_with_a_value_and_limits_succeeds_and_the_diff_holds_the_type() {
    let fixture = twincat_draft();
    let old_type = speed(&fixture).plc_type;
    let request = with_retype(
        with_type(speed_request(), "DINT"),
        "130",
        vec![bounds("10", "250")],
    );
    run(&fixture, request).await.unwrap();
    let row = speed(&fixture);
    assert_ne!(row.plc_type, old_type);
    assert_eq!(row.value.as_json(), &json!(130));
    let entries = fixture.store.audit_entries();
    let entry = entries.first().unwrap();
    assert_eq!(
        entry.before().unwrap().get("plc_type_id"),
        Some(&json!(old_type.to_string()))
    );
    assert_eq!(
        entry.after().unwrap().get("plc_type_id"),
        Some(&json!(row.plc_type.to_string()))
    );
}

#[tokio::test]
async fn a_tag_that_another_parameter_holds_gives_rcp_014() {
    let fixture = Fixture::new();
    seed_speed_draft(&fixture);
    let other = crate::memory::fixtures::parameter_on(
        recipe_domain::plant::PlcPlatform::TwinCat3,
        3,
        "OTHER",
        uid(102),
        0,
    );
    fixture.store.seed_parameter(vid(DRAFT_VERSION), &other);
    let before = DraftSnapshot::capture(&fixture);
    let mut request = speed_request();
    request.tag = ParameterTag::parse("OTHER").unwrap();
    let error = run(&fixture, request).await.unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_014);
    before.assert_unchanged(&fixture);
}

#[tokio::test]
async fn an_unknown_key_gives_rcp_051() {
    let fixture = twincat_draft();
    let before = DraftSnapshot::capture(&fixture);
    let mut request = speed_request();
    request.key = pkey(9);
    let error = run(&fixture, request).await.unwrap_err();
    assert_eq!(error.code(), ErrorCode::RCP_051);
    before.assert_unchanged(&fixture);
}

#[tokio::test]
async fn an_old_row_version_gives_web_001_and_writes_nothing() {
    let fixture = twincat_draft();
    let before = DraftSnapshot::capture(&fixture);
    let mut request = speed_request();
    request.expected_row_version = 7;
    let error = run(&fixture, request).await.unwrap_err();
    assert_eq!(error.code(), ErrorCode::WEB_001);
    before.assert_unchanged(&fixture);
}

#[tokio::test]
async fn an_array_of_sized_strings_takes_the_array_and_string_key_set_after_the_unit_lock() {
    let fixture = twincat_draft();
    let request = with_retype(
        with_type(speed_request(), "ARRAY[1..2] OF STRING(16)"),
        r#"["a","b"]"#,
        Vec::new(),
    );
    run(&fixture, request).await.unwrap();
    assert_prefix_then_key_set(
        &fixture.store.journal(),
        &lock_prefix(),
        &[advisory("STRING"), advisory("ARRAY")],
    );
}

#[tokio::test]
async fn a_same_type_update_takes_no_advisory_key() {
    let fixture = twincat_draft();
    run(&fixture, speed_request()).await.unwrap();
    assert_eq!(fixture.store.journal(), lock_prefix());
}

#[tokio::test]
async fn a_new_sized_string_gives_a_derived_type_entry_before_the_definition_entry() {
    let fixture = twincat_draft();
    let request = with_retype(
        with_type(speed_request(), "STRING(20)"),
        "\"text\"",
        Vec::new(),
    );
    run(&fixture, request).await.unwrap();
    assert_eq!(
        actions(&fixture),
        vec![
            AuditAction::DerivedTypeCreated,
            AuditAction::ParameterDefinitionUpdated
        ]
    );
}

#[test]
fn the_constraint_parameter_tag_unique_maps_to_rcp_014() {
    let tag = ParameterTag::parse("FEED").unwrap();
    let error = map_definition_error(
        StorageError::Duplicate {
            constraint: PARAMETER_TAG_UNIQUE.to_owned(),
        },
        (&tag, None),
        3,
    );
    assert_eq!(error.code(), ErrorCode::RCP_014);
}

#[test]
fn another_constraint_stays_a_storage_error() {
    let tag = ParameterTag::parse("FEED").unwrap();
    let error = map_definition_error(
        StorageError::Duplicate {
            constraint: "other_unique".to_owned(),
        },
        (&tag, None),
        3,
    );
    assert_eq!(error.code(), ErrorCode::DB_006);
}

#[tokio::test]
async fn an_operator_is_forbidden_and_opens_no_transaction() {
    let fixture = twincat_draft();
    let error = UpdateParameterDefinition::new(fixture.context())
        .execute(&actor(Role::Operator), &meta(), speed_request())
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::WEB_002);
    let events = fixture.sink.events();
    assert_eq!(events.len(), 1);
    assert_eq!(events.first().unwrap().kind(), SecurityEventKind::Forbidden);
    assert!(fixture.store.journal().is_empty());
    assert!(fixture.store.audit_entries().is_empty());
}

/// The request that keeps `ZONE`, the parameter of the stored struct `Int@1`.
fn zone_request() -> UpdateParameterDefinitionInput {
    UpdateParameterDefinitionInput {
        key: zone_key(),
        tag: ParameterTag::parse("ZONE").unwrap(),
        ordinal: Ordinal::parse(1).unwrap(),
        type_expr: TypeExpr::from_stored("Int@1", RuleSet::Earlier).unwrap(),
        ..speed_request()
    }
}

fn reason_of(error: &AppError) -> Option<DerivedTypeReason> {
    match error {
        AppError::Plant(PlantError::DerivedTypeInvalid { reason, .. }) => Some(*reason),
        _ => None,
    }
}

#[tokio::test]
async fn a_new_type_with_a_reserved_struct_name_gives_plt_013_and_keeps_the_type() {
    let fixture = twincat_draft();
    seed_zone_on_int_struct(&fixture);
    let before = DraftSnapshot::capture(&fixture);
    let request = UpdateParameterDefinitionInput {
        type_expr: TypeExpr::from_stored("Int@1", RuleSet::Earlier).unwrap(),
        ..speed_request()
    };
    let error = run(&fixture, request).await.unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_013);
    assert_eq!(reason_of(&error), Some(DerivedTypeReason::ReservedName));
    assert_eq!(
        speed(&fixture).plc_type,
        seed_type_id(Primitive::Int, None).unwrap()
    );
    before.assert_unchanged(&fixture);
}

#[tokio::test]
async fn the_stored_type_int_struct_stays_when_only_the_name_changes() {
    let fixture = twincat_draft();
    seed_zone_on_int_struct(&fixture);
    let request = UpdateParameterDefinitionInput {
        name_en: text("Renamed zone"),
        ..zone_request()
    };
    let output = run(&fixture, request).await.unwrap();
    assert_eq!(output.row_version, 2);
    let row = stored_parameters(&fixture)
        .into_iter()
        .find(|row| row.key == zone_key())
        .unwrap();
    assert_eq!(row.name_en.as_str(), "Renamed zone");
    assert_eq!(row.plc_type, tid(701));
    assert_eq!(row.value.as_json(), &json!({"x": 1}));
}

#[tokio::test]
async fn an_array_of_a_reserved_struct_name_takes_no_unit_lock_and_no_type_key() {
    let fixture = twincat_draft();
    seed_zone_on_int_struct(&fixture);
    let before = DraftSnapshot::capture(&fixture);
    let request = UpdateParameterDefinitionInput {
        type_expr: TypeExpr::from_stored("ARRAY[1..2] OF Int@1", RuleSet::Earlier).unwrap(),
        ..speed_request()
    };
    let error = run(&fixture, request).await.unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_013);
    assert_eq!(reason_of(&error), Some(DerivedTypeReason::ReservedName));
    let tables: Vec<&str> = fixture
        .store
        .journal()
        .into_iter()
        .filter_map(|line| match line {
            JournalEntry::Lock(lock) => Some(lock.table),
            JournalEntry::Begin(_) => None,
        })
        .collect();
    assert!(!tables.contains(&DERIVED_TYPE_LOCK_TABLE), "{tables:?}");
    assert!(!tables.contains(&"unit"), "{tables:?}");
    before.assert_unchanged(&fixture);
}

/// The id of the stored type `ARRAY[1..2] OF Int@1`.
const ZONES_TYPE: u128 = 702;

/// A draft with `SPEED`, `ZONE` of the stored struct `Int@1`, and `ZONES` of the stored type
/// `ARRAY[1..2] OF Int@1`. The array row has the earlier struct as its element.
fn zones_draft() -> Fixture {
    let fixture = twincat_draft();
    seed_zone_on_int_struct(&fixture);
    let array = PlcType::try_from(PlcTypeRecord {
        id: tid(ZONES_TYPE),
        machine: Some(mid(1)),
        platforms: BTreeSet::from([PlcPlatform::TwinCat3]),
        shape: RecordShape::Array {
            element: tid(701),
            dimensions: ArrayDimensions::parse(vec![ArrayDimension::parse(1, 2).unwrap()]).unwrap(),
        },
    })
    .unwrap();
    fixture.store.seed_type(&array);
    let zones = StoredParameter {
        plc_type: tid(ZONES_TYPE),
        value: StoredValue::from(json!([{"x": 1}, {"x": 2}])),
        limits: Vec::new(),
        ..parameter_on(PlcPlatform::TwinCat3, 3, "ZONES", uid(101), 2)
    };
    fixture.store.seed_parameter(vid(DRAFT_VERSION), &zones);
    fixture
}

#[tokio::test]
async fn an_array_of_the_stored_struct_int_keeps_its_type_with_a_new_name_and_adds_no_type() {
    let fixture = zones_draft();
    let types_before = fixture.store.state().types.len();
    let request = UpdateParameterDefinitionInput {
        key: pkey(3),
        tag: ParameterTag::parse("ZONES").unwrap(),
        ordinal: Ordinal::parse(2).unwrap(),
        name_en: text("Renamed zones"),
        type_expr: TypeExpr::from_stored("ARRAY[1..2] OF Int@1", RuleSet::Earlier).unwrap(),
        ..speed_request()
    };
    let output = run(&fixture, request).await.unwrap();
    assert_eq!(output.row_version, 2);
    let row = stored_parameters(&fixture)
        .into_iter()
        .find(|row| row.key == pkey(3))
        .unwrap();
    assert_eq!(row.name_en.as_str(), "Renamed zones");
    assert_eq!(row.plc_type, tid(ZONES_TYPE));
    assert_eq!(row.value.as_json(), &json!([{"x": 1}, {"x": 2}]));
    assert_eq!(fixture.store.state().types.len(), types_before);
    assert_eq!(
        actions(&fixture),
        vec![AuditAction::ParameterDefinitionUpdated]
    );
}

#[tokio::test]
async fn a_machine_type_string_20_stays_when_only_the_name_changes() {
    let fixture = twincat_draft();
    let first = with_retype(
        with_type(speed_request(), "STRING(20)"),
        "\"text\"",
        Vec::new(),
    );
    run(&fixture, first).await.unwrap();
    let string_type = speed(&fixture).plc_type;
    let types_before = fixture.store.state().types.len();
    let actions_before = actions(&fixture);
    let mut second = with_type(speed_request(), "STRING(20)");
    second.expected_row_version = 2;
    second.name_en = text("Renamed");
    let output = run(&fixture, second).await.unwrap();
    assert_eq!(output.row_version, 3);
    let row = speed(&fixture);
    assert_eq!(row.name_en.as_str(), "Renamed");
    assert_eq!(row.plc_type, string_type);
    assert_eq!(row.value.as_json(), &json!("text"));
    assert_eq!(fixture.store.state().types.len(), types_before);
    let mut expected = actions_before;
    expected.push(AuditAction::ParameterDefinitionUpdated);
    assert_eq!(actions(&fixture), expected);
}
