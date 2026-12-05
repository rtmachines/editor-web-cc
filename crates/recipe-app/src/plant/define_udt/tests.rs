use std::collections::BTreeSet;

use recipe_domain::audit::{AggregateType, AuditAction, SecurityEventKind};
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::Role;
use recipe_domain::plant::{
    ArrayDimension, ArrayDimensions, MachineCode, MemberName, PlantError, PlcPlatform, PlcType,
    PlcTypeId, PlcTypeRecord, Primitive, RecordShape, TypeExpr, TypeLimit, TypeMember, TypeName,
};
use serde_json::json;

use super::{DefineUdt, DefineUdtInput, DefineUdtMode};
use crate::auth::Operation;
use crate::context::UseCase;
use crate::error::{AppError, Missing};
use crate::memory::fixtures::{
    Fixture, actor, assert_prefix_then_key_set, lock_line, meta, mid, tid, timestamp,
};
use crate::memory::{DERIVED_TYPE_LOCK_TABLE, Fault, JournalEntry, LockMode, seed_type_id};
use crate::ports::Isolation;

mod adr_0177;
mod adr_0179;
mod adr_0186;
mod adr_0203;
mod adr_0204;
mod adr_0206;

pub(super) fn input(mode: DefineUdtMode, name: &str, members: &[(&str, &str)]) -> DefineUdtInput {
    DefineUdtInput {
        code: MachineCode::parse("M1").unwrap(),
        machine: mid(1),
        name: TypeName::parse(name).unwrap(),
        members: members
            .iter()
            .map(|(member, type_expr)| {
                (
                    MemberName::parse(member).unwrap(),
                    TypeExpr::parse(type_expr).unwrap(),
                )
            })
            .collect(),
        mode,
    }
}

fn zone_input(mode: DefineUdtMode) -> DefineUdtInput {
    input(mode, "ST_Zone", &[("setpoint", "REAL")])
}

#[tokio::test]
async fn the_id_of_another_machine_gives_plt_059_and_writes_nothing() {
    for mode in [DefineUdtMode::New, DefineUdtMode::Revision] {
        let fixture = fixture(PlcPlatform::TwinCat3);
        let mut sent = zone_input(mode);
        sent.machine = mid(2);
        let error = DefineUdt::new(fixture.context())
            .execute(&actor(Role::Administrator), &meta(), sent)
            .await
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::PLT_059);
        assert!(matches!(
            error,
            AppError::Plant(PlantError::MachineFormMismatch { .. })
        ));
        assert_eq!(
            fixture.store.journal(),
            vec![JournalEntry::Begin(Isolation::ReadOnly)]
        );
        assert!(fixture.store.audit_entries().is_empty());
        assert!(own_rows(&fixture).is_empty());
    }
}

pub(super) fn fixture(platform: PlcPlatform) -> Fixture {
    let fixture = Fixture::new();
    fixture.seed_machine_on(platform, 1, "M1");
    fixture
}

/// A stored struct of machine 1 on `TwinCat3`.
pub(super) fn stored_struct(
    id: u128,
    (name, revision): (&str, u32),
    supersedes: Option<u128>,
    members: &[(&str, PlcTypeId)],
) -> PlcType {
    PlcType::try_from(PlcTypeRecord {
        id: tid(id),
        machine: Some(mid(1)),
        platforms: BTreeSet::from([PlcPlatform::TwinCat3]),
        shape: RecordShape::Struct {
            name: TypeName::parse(name).unwrap(),
            revision,
            supersedes: supersedes.map(tid),
            members: members
                .iter()
                .map(|(member, type_id)| TypeMember {
                    name: MemberName::parse(member).unwrap(),
                    type_id: *type_id,
                })
                .collect(),
        },
    })
    .unwrap()
}

/// The name, the revision, the superseded row, and the members of a struct row.
fn struct_parts(row: &PlcType) -> (String, u32, Option<PlcTypeId>, Vec<TypeMember>) {
    match row.shape() {
        RecordShape::Struct {
            name,
            revision,
            supersedes,
            members,
        } => Some((name.to_string(), *revision, *supersedes, members.clone())),
        _ => None,
    }
    .unwrap()
}

pub(super) fn real() -> PlcTypeId {
    seed_type_id(Primitive::Real, None).unwrap()
}

/// The rows of machine 1 that the committed state holds.
pub(super) fn own_rows(fixture: &Fixture) -> Vec<PlcType> {
    fixture
        .store
        .state()
        .types
        .values()
        .map(|row| row.plc_type.clone())
        .filter(|row| row.machine() == Some(mid(1)))
        .collect()
}

pub(super) async fn run(
    fixture: &Fixture,
    role: Role,
    input: DefineUdtInput,
) -> Result<super::DefineUdtOutput, AppError> {
    DefineUdt::new(fixture.context())
        .execute(&actor(role), &meta(), input)
        .await
}

#[test]
fn the_use_case_declares_its_operation() {
    assert_eq!(DefineUdt::OPERATION, Operation::DefineUdt);
}

#[tokio::test]
async fn a_new_struct_gets_revision_1_and_no_supersedes() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let output = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Zone",
            &[("setpoint", "REAL"), ("label", "STRING(16)")],
        ),
    )
    .await
    .unwrap();
    assert_eq!(output.revision, 1);
    let rows = own_rows(&fixture);
    let row = rows.iter().find(|row| row.id() == output.type_id).unwrap();
    assert_eq!(row.platforms(), &BTreeSet::from([PlcPlatform::TwinCat3]));
    let (name, revision, supersedes, members) = struct_parts(row);
    assert_eq!(name.as_str(), "ST_Zone");
    assert_eq!(revision, 1);
    assert!(supersedes.is_none());
    let names: Vec<&str> = members.iter().map(|member| member.name.as_str()).collect();
    assert_eq!(names, vec!["setpoint", "label"]);
    assert_eq!(members.first().unwrap().type_id, real());
}

#[tokio::test]
async fn a_revision_gets_the_next_number_and_supersedes_the_last_one() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    fixture.store.seed_type(&stored_struct(
        901,
        ("ST_Zone", 1),
        None,
        &[("setpoint", real())],
    ));
    fixture.store.seed_type(&stored_struct(
        902,
        ("ST_Zone", 2),
        Some(901),
        &[("setpoint", real()), ("old", real())],
    ));
    let output = run(
        &fixture,
        Role::ProcessEngineer,
        zone_input(DefineUdtMode::Revision),
    )
    .await
    .unwrap();
    assert_eq!(output.revision, 3);
    let rows = own_rows(&fixture);
    let row = rows.iter().find(|row| row.id() == output.type_id).unwrap();
    assert!(matches!(
        row.shape(),
        RecordShape::Struct { revision: 3, supersedes: Some(previous), .. } if *previous == tid(902)
    ));
}

#[tokio::test]
async fn the_journal_holds_the_machine_lock_and_then_the_advisory_key_set() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Zone",
            &[("label", "STRING(16)"), ("temps", "ARRAY[1..2] OF REAL")],
        ),
    )
    .await
    .unwrap();
    let advisory = |name: &str| {
        lock_line(
            DERIVED_TYPE_LOCK_TABLE,
            LockMode::Advisory,
            format!("{}:{name}", mid(1)),
        )
    };
    assert_prefix_then_key_set(
        &fixture.store.journal(),
        &[
            JournalEntry::Begin(Isolation::ReadOnly),
            JournalEntry::Begin(Isolation::ReadCommitted),
            lock_line("machine", LockMode::ForShare, mid(1).to_string()),
        ],
        &[advisory("STRING"), advisory("ST_Zone"), advisory("ARRAY")],
    );
}

#[tokio::test]
async fn the_entries_hold_the_created_derived_types_and_then_the_struct_with_its_members() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let output = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Zone",
            &[("setpoint", "REAL"), ("label", "STRING(16)")],
        ),
    )
    .await
    .unwrap();
    let entries = fixture.store.audit_entries();
    let actions: Vec<AuditAction> = entries.iter().map(|entry| entry.action()).collect();
    assert_eq!(
        actions,
        vec![AuditAction::DerivedTypeCreated, AuditAction::UdtDefined]
    );
    let created = entries.first().unwrap();
    let defined = entries.get(1).unwrap();
    assert_eq!(defined.target().entity_type(), "plc_type");
    assert_eq!(defined.target().entity_id(), output.type_id.as_uuid());
    assert_eq!(defined.target().aggregate_type(), AggregateType::Machine);
    assert_eq!(defined.target().aggregate_id(), mid(1).as_uuid());
    assert!(defined.before().is_none());
    let after = defined.after().unwrap();
    assert_eq!(after.get("name"), Some(&json!("ST_Zone")));
    assert_eq!(after.get("revision"), Some(&json!(1)));
    let members = after.get("members").unwrap().as_array().unwrap();
    assert_eq!(members.len(), 2);
    assert_eq!(
        members.first().unwrap().get("member_name"),
        Some(&json!("setpoint"))
    );
    assert_eq!(
        members.get(1).unwrap().get("member_name"),
        Some(&json!("label"))
    );
    assert_eq!(
        members.get(1).unwrap().get("member_type_id"),
        Some(&json!(created.target().entity_id().to_string()))
    );
}

#[tokio::test]
async fn a_new_struct_with_a_used_name_gives_plt_015_and_writes_nothing() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    fixture.store.seed_type(&stored_struct(
        901,
        ("ST_Zone", 1),
        None,
        &[("setpoint", real())],
    ));
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(DefineUdtMode::New, "ST_Zone", &[("label", "STRING(16)")]),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_015);
    assert!(matches!(
        error,
        AppError::Plant(PlantError::DuplicateTypeName { .. })
    ));
    assert!(fixture.store.audit_entries().is_empty());
    assert_eq!(own_rows(&fixture).len(), 1);
}

#[tokio::test]
async fn the_constraint_plc_type_named_unique_gives_plt_015() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    fixture.store.fail_insert_struct(Fault::DuplicateTypeName);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        zone_input(DefineUdtMode::New),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_015);
    assert!(fixture.store.audit_entries().is_empty());
    assert!(own_rows(&fixture).is_empty());
}

#[tokio::test]
async fn the_constraint_plc_type_member_name_unique_gives_plt_021_with_the_struct_and_member() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    fixture.store.fail_insert_struct(Fault::DuplicateMemberName);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Zone",
            &[("speed", "INT"), ("label", "REAL")],
        ),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_021);
    assert!(matches!(
        &error,
        AppError::Plant(PlantError::DuplicateMemberName { type_name, member })
            if type_name.as_str() == "ST_Zone" && member.as_str() == "speed"
    ));
    assert!(fixture.store.audit_entries().is_empty());
    assert!(own_rows(&fixture).is_empty());
}

#[tokio::test]
async fn a_revision_of_an_unknown_name_gives_web_005() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        zone_input(DefineUdtMode::Revision),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::WEB_005);
    assert!(matches!(
        error,
        AppError::NotFound {
            entity: Missing::Type { .. }
        }
    ));
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn an_unknown_machine_gives_web_005() {
    let fixture = Fixture::new();
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        zone_input(DefineUdtMode::New),
    )
    .await
    .unwrap_err();
    assert!(matches!(
        error,
        AppError::NotFound {
            entity: Missing::Machine(_)
        }
    ));
}

#[tokio::test]
async fn a_member_type_not_on_the_platform_gives_plt_006_with_the_member() {
    let fixture = fixture(PlcPlatform::S7_300);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Zone",
            &[("setpoint", "REAL"), ("label", "WSTRING(10)")],
        ),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_006);
    assert!(matches!(
        &error,
        AppError::Plant(PlantError::MemberTypeNotOnPlatform { type_name, member, platform })
            if type_name.as_str() == "ST_Zone"
                && member.as_str() == "label"
                && platform == &PlcPlatform::S7_300
    ));
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn an_unknown_member_struct_gives_plt_013() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(DefineUdtMode::New, "ST_Zone", &[("inner", "ST_Missing@1")]),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_013);
}

/// The error of a nested array member: `E-PLT-006` with the struct, the member, and the platform.
fn assert_member_refused(error: &AppError, (name, member): (&str, &str), platform: PlcPlatform) {
    assert_eq!(error.code(), ErrorCode::PLT_006);
    assert!(matches!(
        error,
        AppError::Plant(PlantError::MemberTypeNotOnPlatform { type_name, member: refused, platform: on })
            if type_name.as_str() == name && refused.as_str() == member && *on == platform
    ));
}

#[tokio::test]
async fn a_member_array_of_an_array_on_s7_1200_gives_plt_006_with_the_member_and_creates_no_type() {
    let fixture = fixture(PlcPlatform::S7_1200);
    let before = fixture.store.state().types.len();
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Grid",
            &[("cells", "ARRAY[1..3] OF ARRAY[1..3] OF INT")],
        ),
    )
    .await
    .unwrap_err();
    assert_member_refused(&error, ("ST_Grid", "cells"), PlcPlatform::S7_1200);
    assert_eq!(fixture.store.state().types.len(), before);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn a_member_array_of_an_array_on_s7_1500_gives_plt_006() {
    let fixture = fixture(PlcPlatform::S7_1500);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Grid",
            &[
                ("mode", "INT"),
                ("cells", "ARRAY[1..3] OF ARRAY[1..3] OF INT"),
            ],
        ),
    )
    .await
    .unwrap_err();
    assert_member_refused(&error, ("ST_Grid", "cells"), PlcPlatform::S7_1500);
}

#[tokio::test]
async fn a_member_array_with_two_dimensions_on_s7_1200_succeeds() {
    let fixture = fixture(PlcPlatform::S7_1200);
    let output = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Grid",
            &[("cells", "ARRAY[1..3,1..3] OF BOOL")],
        ),
    )
    .await
    .unwrap();
    assert_eq!(output.revision, 1);
}

#[tokio::test]
async fn a_member_array_of_an_array_on_twincat_3_succeeds() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let output = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Grid",
            &[("cells", "ARRAY[1..3] OF ARRAY[1..3] OF INT")],
        ),
    )
    .await
    .unwrap();
    assert_eq!(output.revision, 1);
}

/// The struct `ST_Grid@1` with the stored member `cells` of type `ARRAY[1..2] OF ARRAY[1..3] OF
/// INT` on `S7_1500`. The rows come from the memory adapter, as if they were stored before
/// ADR-0148.
fn seed_stored_grid(fixture: &Fixture) {
    let int = seed_type_id(Primitive::Int, None).unwrap();
    let array = |id: u128, element: PlcTypeId, upper: i32| {
        PlcType::try_from(PlcTypeRecord {
            id: tid(id),
            machine: Some(mid(1)),
            platforms: BTreeSet::from([PlcPlatform::S7_1500]),
            shape: RecordShape::Array {
                element,
                dimensions: ArrayDimensions::parse(vec![ArrayDimension::parse(1, upper).unwrap()])
                    .unwrap(),
            },
        })
        .unwrap()
    };
    fixture.store.seed_type(&array(941, int, 3));
    fixture.store.seed_type(&array(942, tid(941), 2));
    let grid = PlcType::try_from(PlcTypeRecord {
        id: tid(943),
        machine: Some(mid(1)),
        platforms: BTreeSet::from([PlcPlatform::S7_1500]),
        shape: RecordShape::Struct {
            name: TypeName::parse("ST_Grid").unwrap(),
            revision: 1,
            supersedes: None,
            members: vec![TypeMember {
                name: MemberName::parse("cells").unwrap(),
                type_id: tid(942),
            }],
        },
    })
    .unwrap();
    fixture.store.seed_type(&grid);
}

#[tokio::test]
async fn a_revision_that_keeps_a_stored_array_of_an_array_gives_plt_006_and_creates_no_revision() {
    let fixture = fixture(PlcPlatform::S7_1500);
    seed_stored_grid(&fixture);
    let before = own_rows(&fixture).len();
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::Revision,
            "ST_Grid",
            &[
                ("cells", "ARRAY[1..2] OF ARRAY[1..3] OF INT"),
                ("mode", "INT"),
            ],
        ),
    )
    .await
    .unwrap_err();
    assert_member_refused(&error, ("ST_Grid", "cells"), PlcPlatform::S7_1500);
    assert_eq!(own_rows(&fixture).len(), before);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn a_member_length_out_of_range_stays_plt_013() {
    let fixture = fixture(PlcPlatform::S7_1500);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(DefineUdtMode::New, "ST_Zone", &[("label", "STRING(300)")]),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_013);
}

#[tokio::test]
async fn a_struct_without_members_gives_plt_016() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(DefineUdtMode::New, "ST_Zone", &[]),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_016);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn a_struct_with_1025_members_gives_plt_018() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let names: Vec<String> = (0..1025).map(|n| format!("m{n}")).collect();
    let members: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "INT")).collect();
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(DefineUdtMode::New, "ST_Big", &members),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_018);
}

#[tokio::test]
async fn two_members_with_one_name_give_plt_021() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Zone",
            &[("a", "INT"), ("a", "REAL")],
        ),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_021);
}

#[tokio::test]
async fn a_member_whose_struct_rows_form_a_cycle_gives_plt_005() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    fixture
        .store
        .seed_type(&stored_struct(911, ("ST_A", 1), None, &[("b", tid(912))]));
    fixture
        .store
        .seed_type(&stored_struct(912, ("ST_B", 1), None, &[("a", tid(911))]));
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(DefineUdtMode::New, "ST_C", &[("a", "ST_A@1")]),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_005);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn a_revision_with_a_member_of_an_earlier_revision_gives_plt_005_and_creates_no_type() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    fixture
        .store
        .seed_type(&stored_struct(921, ("ST_A", 1), None, &[("v", real())]));
    let before = own_rows(&fixture).len();
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(DefineUdtMode::Revision, "ST_A", &[("old", "ST_A@1")]),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_005);
    assert!(matches!(
        &error,
        AppError::Plant(PlantError::TypeCycle { type_name }) if type_name.as_str() == "ST_A"
    ));
    assert_eq!(own_rows(&fixture).len(), before);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn one_struct_on_two_member_paths_is_not_a_cycle() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    fixture
        .store
        .seed_type(&stored_struct(931, ("ST_Inner", 1), None, &[("v", real())]));
    let output = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Outer",
            &[("a", "ST_Inner@1"), ("b", "ST_Inner@1")],
        ),
    )
    .await
    .unwrap();
    assert_eq!(output.revision, 1);
}

#[tokio::test]
async fn a_member_array_above_the_leaf_limit_gives_plt_018_and_writes_nothing() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Zone",
            &[("big", "ARRAY[1..16385] OF INT")],
        ),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PLT_018);
    assert!(fixture.store.audit_entries().is_empty());
    assert!(own_rows(&fixture).is_empty());
}

#[tokio::test]
async fn a_machine_archived_between_the_read_and_the_lock_gives_web_005_and_writes_nothing() {
    let fixture = Fixture::new();
    let machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    let context = fixture.context_racing(move |store| {
        let mut archived = machine;
        archived.archive(timestamp(), None).unwrap();
        store.seed_machine(&archived);
    });
    let error = DefineUdt::new(context)
        .execute(
            &actor(Role::ProcessEngineer),
            &meta(),
            zone_input(DefineUdtMode::New),
        )
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::WEB_005);
    assert!(matches!(
        error,
        AppError::NotFound {
            entity: Missing::Machine(_)
        }
    ));
    assert!(fixture.store.audit_entries().is_empty());
    assert!(own_rows(&fixture).is_empty());
}

#[tokio::test]
async fn an_operator_is_forbidden_with_one_event_and_no_transaction() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    let error = run(&fixture, Role::Operator, zone_input(DefineUdtMode::New))
        .await
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::WEB_002);
    let events = fixture.sink.events();
    assert_eq!(events.len(), 1);
    assert_eq!(events.first().unwrap().kind(), SecurityEventKind::Forbidden);
    assert!(fixture.store.journal().is_empty());
    assert!(fixture.store.audit_entries().is_empty());
}

/// Store `ST_Mid@1` with one `REAL` member whose name has 64 characters.
///
/// The leaf path of `ST_Mid@1` is `.` and the name, so it has 65 bytes.
fn seed_mid_struct(fixture: &Fixture) -> String {
    let member = "n".repeat(64);
    fixture.store.seed_type(&stored_struct(
        931,
        ("ST_Mid", 1),
        None,
        &[(member.as_str(), real())],
    ));
    member
}

#[tokio::test]
async fn leaf_path_above_128_bytes_gives_e_plt_018() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    seed_mid_struct(&fixture);
    let outer = "o".repeat(63);
    let before = own_rows(&fixture).len();
    let error = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Top",
            &[(outer.as_str(), "ST_Mid@1")],
        ),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(
            &error,
            AppError::Plant(PlantError::TypeTooLarge {
                type_name,
                limit: TypeLimit::LeafPathBytes,
            }) if type_name == "ST_Top"
        ),
        "{error:?}"
    );
    assert_eq!(error.code(), ErrorCode::PLT_018);
    assert_eq!(own_rows(&fixture).len(), before);
    assert!(fixture.store.audit_entries().is_empty());
}

#[tokio::test]
async fn leaf_path_of_128_bytes_is_accepted() {
    let fixture = fixture(PlcPlatform::TwinCat3);
    seed_mid_struct(&fixture);
    let outer = "o".repeat(62);
    let output = run(
        &fixture,
        Role::ProcessEngineer,
        input(
            DefineUdtMode::New,
            "ST_Top",
            &[(outer.as_str(), "ST_Mid@1")],
        ),
    )
    .await
    .unwrap();
    assert_eq!(output.revision, 1);
}
