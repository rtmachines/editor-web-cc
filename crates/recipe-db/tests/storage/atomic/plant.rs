//! Atomic tests of the seven Plant Model commands and of `EnsureDerivedType` (task 10.1).
//!
//! `EnsureDerivedType` is not a use case of its own. `DefineUdt` calls it for each member type, so
//! a `STRING(16)` member and an `ARRAY` member create new derived rows in the same transaction.

use recipe_app::plant::{
    AddUnit, AddUnitInput, ArchiveMachine, ArchiveMachineInput, ArchiveUnit, ArchiveUnitInput,
    CreateMachine, CreateMachineInput, DefineUdt, DefineUdtInput, DefineUdtMode, RenameMachine,
    RenameMachineInput, RenameUnit, RenameUnitInput, SetMachineDataBlock, SetMachineDataBlockInput,
    SetMachineStringEncoding, SetMachineStringEncodingInput,
};
use recipe_domain::plant::{
    DataBlockNumber, MachineCode, MachineId, MemberName, PlcPlatform, StringEncoding, TypeExpr,
    TypeName, UnitPath,
};
use recipe_domain::text::Text;

use crate::support::app::{App, Seeded};
use crate::support::fault::{FAULT, assert_audit_fault, assert_statement_fault};
use crate::support::fixtures::{self, TWIN_CAT};

fn text(value: &str) -> Text {
    Text::parse(value).unwrap()
}

/// Seed a `TwinCat3` machine with the main unit `U1`.
async fn machine(app: &mut App) -> Seeded {
    app.seed_machine(TWIN_CAT, &["U1"]).await
}

// CreateMachine

fn create_input(code: &str) -> CreateMachineInput {
    CreateMachineInput {
        code: MachineCode::parse(code).unwrap(),
        name: text("Press"),
        platform: PlcPlatform::TwinCat3,
        db_number: None,
        string_encoding: StringEncoding::Latin1,
        main_unit_name: text("Feeder"),
    }
}

#[tokio::test]
async fn create_machine_commits_the_machine_the_unit_and_two_entries() {
    let mut app = App::create().await;
    let before = app.head().await;

    let output = CreateMachine::new(app.context())
        .execute(&app.user, &app.meta, create_input("M801"))
        .await
        .unwrap();

    let machine = *output.machine.as_uuid();
    assert_eq!(
        app.count("SELECT count(*) FROM machine WHERE id = $1", machine)
            .await,
        1
    );
    assert_eq!(
        app.count("SELECT count(*) FROM unit WHERE machine_id = $1", machine)
            .await,
        1
    );
    app.assert_chain_moved(&before, &["MachineCreated", "UnitAdded"])
        .await;
}

#[tokio::test]
async fn adr_0202_create_machine_commits_utf8() {
    let mut app = App::create().await;
    let before = app.head().await;
    let input = CreateMachineInput {
        platform: PlcPlatform::CodesysIec,
        string_encoding: StringEncoding::Utf8,
        ..create_input("M803")
    };

    let output = CreateMachine::new(app.context())
        .execute(&app.user, &app.meta, input)
        .await
        .unwrap();

    let machine = *output.machine.as_uuid();
    let stored: String = sqlx::query_scalar("SELECT string_encoding FROM machine WHERE id = $1")
        .bind(machine)
        .fetch_one(app.admin())
        .await
        .unwrap();
    assert_eq!(stored, "Utf8");
    let audited: String = sqlx::query_scalar(
        "SELECT after_state->>'string_encoding' FROM audit_log WHERE action = 'MachineCreated'",
    )
    .fetch_one(app.admin())
    .await
    .unwrap();
    assert_eq!(audited, "Utf8");
    app.assert_chain_moved(&before, &["MachineCreated", "UnitAdded"])
        .await;
}

#[tokio::test]
async fn create_machine_fails_midway_and_leaves_no_row_and_the_same_chain_head() {
    let mut app = App::create().await;
    let before = app.head().await;
    app.install_probe("unit", "BEFORE", "INSERT", FAULT).await;

    let error = CreateMachine::new(app.context())
        .execute(&app.user, &app.meta, create_input("M802"))
        .await
        .unwrap_err();

    assert_statement_fault(&error);
    assert_eq!(app.count_machines_with_code("M802").await, 0);
    app.assert_chain_unchanged(&before).await;
}

// RenameMachine

fn rename_machine_input(seed: &Seeded) -> RenameMachineInput {
    RenameMachineInput {
        code: seed.code,
        machine: MachineId::from(seed.id),
        name: text("Renamed"),
    }
}

#[tokio::test]
async fn rename_machine_commits_the_name_and_one_entry() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;

    RenameMachine::new(app.context())
        .execute(&app.user, &app.meta, rename_machine_input(&seed))
        .await
        .unwrap();

    assert_eq!(app.machine_name(seed.id).await, "Renamed");
    app.assert_chain_moved(&before, &["MachineRenamed"]).await;
}

#[tokio::test]
async fn rename_machine_fails_in_the_audit_insert_and_keeps_the_old_name() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;
    app.install_probe("audit_log", "BEFORE", "INSERT", FAULT)
        .await;

    let error = RenameMachine::new(app.context())
        .execute(&app.user, &app.meta, rename_machine_input(&seed))
        .await
        .unwrap_err();

    assert_audit_fault(&error);
    assert_eq!(app.machine_name(seed.id).await, "machine");
    app.assert_chain_unchanged(&before).await;
}

// SetMachineDataBlock

/// The number of the machine and the state of its record, before and after the command.
const DATA_BLOCK_STATE: &str = "SELECT machine.db_number::text || ' ' || \
                                plc_connection.db_number::text || ' ' || \
                                plc_connection.row_version::text \
                                FROM machine JOIN plc_connection ON plc_connection.machine_id = machine.id \
                                WHERE machine.id = $1";

/// A live `S7_1500` machine with the number 100 and a record that holds the copy 100.
async fn s7_machine_with_record(app: &mut App) -> Seeded {
    let seed = app.seed_machine("S7_1500", &["U1"]).await;
    sqlx::query("UPDATE machine SET db_number = 100 WHERE id = $1")
        .bind(seed.id)
        .execute(app.migrator())
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO plc_connection (machine_id, plc_platform, host, rack, slot, db_number) \
         VALUES ($1, 'S7_1500', 'plc.plant.local', 0, 1, 100)",
    )
    .bind(seed.id)
    .execute(app.migrator())
    .await
    .unwrap();
    seed
}

fn set_data_block_input(seed: &Seeded) -> SetMachineDataBlockInput {
    SetMachineDataBlockInput {
        code: seed.code,
        machine: MachineId::from(seed.id),
        db_number: Some(DataBlockNumber::parse("200").unwrap()),
    }
}

async fn data_block_state(app: &mut App, machine: uuid::Uuid) -> String {
    sqlx::query_scalar(DATA_BLOCK_STATE)
        .bind(machine)
        .fetch_one(app.admin())
        .await
        .unwrap()
}

#[tokio::test]
async fn set_machine_data_block_commits_the_number_the_copy_and_one_entry() {
    let mut app = App::create().await;
    let seed = s7_machine_with_record(&mut app).await;
    let before = app.head().await;
    assert_eq!(data_block_state(&mut app, seed.id).await, "100 100 1");

    SetMachineDataBlock::new(app.context())
        .execute(&app.user, &app.meta, set_data_block_input(&seed))
        .await
        .unwrap();

    assert_eq!(data_block_state(&mut app, seed.id).await, "200 200 2");
    app.assert_chain_moved(&before, &["MachineDataBlockSet"])
        .await;
}

#[tokio::test]
async fn set_machine_data_block_fails_in_the_audit_insert_and_changes_neither_table() {
    let mut app = App::create().await;
    let seed = s7_machine_with_record(&mut app).await;
    let before = app.head().await;
    app.install_probe("audit_log", "BEFORE", "INSERT", FAULT)
        .await;

    let error = SetMachineDataBlock::new(app.context())
        .execute(&app.user, &app.meta, set_data_block_input(&seed))
        .await
        .unwrap_err();

    assert_audit_fault(&error);
    assert_eq!(data_block_state(&mut app, seed.id).await, "100 100 1");
    app.assert_chain_unchanged(&before).await;
}

#[tokio::test]
async fn set_machine_data_block_fails_in_the_copy_and_leaves_the_machine_number_unchanged() {
    let mut app = App::create().await;
    let seed = s7_machine_with_record(&mut app).await;
    let before = app.head().await;
    app.install_probe("plc_connection", "BEFORE", "UPDATE", FAULT)
        .await;

    let error = SetMachineDataBlock::new(app.context())
        .execute(&app.user, &app.meta, set_data_block_input(&seed))
        .await
        .unwrap_err();

    assert_statement_fault(&error);
    assert_eq!(data_block_state(&mut app, seed.id).await, "100 100 1");
    app.assert_chain_unchanged(&before).await;
}

// SetMachineStringEncoding

const MACHINE_ENCODING: &str = "SELECT string_encoding FROM machine WHERE id = $1";

fn set_encoding_input(seed: &Seeded) -> SetMachineStringEncodingInput {
    SetMachineStringEncodingInput {
        code: seed.code,
        machine: MachineId::from(seed.id),
        string_encoding: StringEncoding::Utf8,
    }
}

async fn encoding_of(app: &mut App, machine: uuid::Uuid) -> String {
    sqlx::query_scalar(MACHINE_ENCODING)
        .bind(machine)
        .fetch_one(app.admin())
        .await
        .unwrap()
}

#[tokio::test]
async fn adr_0202_set_machine_string_encoding_commits_the_encoding_and_one_entry() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;
    assert_eq!(encoding_of(&mut app, seed.id).await, "Latin1");

    SetMachineStringEncoding::new(app.context())
        .execute(&app.user, &app.meta, set_encoding_input(&seed))
        .await
        .unwrap();

    assert_eq!(encoding_of(&mut app, seed.id).await, "Utf8");
    app.assert_chain_moved(&before, &["MachineStringEncodingSet"])
        .await;
}

#[tokio::test]
async fn adr_0202_set_machine_string_encoding_fails_in_the_audit_insert_and_keeps_the_encoding() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;
    app.install_probe("audit_log", "BEFORE", "INSERT", FAULT)
        .await;

    let error = SetMachineStringEncoding::new(app.context())
        .execute(&app.user, &app.meta, set_encoding_input(&seed))
        .await
        .unwrap_err();

    assert_audit_fault(&error);
    assert_eq!(encoding_of(&mut app, seed.id).await, "Latin1");
    app.assert_chain_unchanged(&before).await;
}

#[tokio::test]
async fn adr_0202_set_machine_string_encoding_with_a_version_gives_e_plt_054_and_keeps_the_encoding()
 {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let creator = *app.user.user().as_uuid();
    let recipe = fixtures::recipe(app.migrator(), seed.id, TWIN_CAT, creator).await;
    fixtures::draft_version(app.migrator(), recipe, TWIN_CAT, 1, creator).await;
    let before = app.head().await;

    let error = SetMachineStringEncoding::new(app.context())
        .execute(&app.user, &app.meta, set_encoding_input(&seed))
        .await
        .unwrap_err();

    assert_eq!(error.code(), recipe_domain::error_codes::ErrorCode::PLT_054);
    assert_eq!(encoding_of(&mut app, seed.id).await, "Latin1");
    app.assert_chain_unchanged(&before).await;
}

// ArchiveMachine

#[tokio::test]
async fn archive_machine_commits_the_archive_mark_and_one_entry() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;

    ArchiveMachine::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            ArchiveMachineInput {
                code: seed.code,
                machine: MachineId::from(seed.id),
            },
        )
        .await
        .unwrap();

    assert_eq!(
        app.count(
            "SELECT count(*) FROM machine WHERE id = $1 AND archived_at IS NOT NULL",
            seed.id
        )
        .await,
        1
    );
    app.assert_chain_moved(&before, &["MachineArchived"]).await;
}

#[tokio::test]
async fn archive_machine_fails_in_the_audit_insert_and_keeps_the_machine_live() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;
    app.install_probe("audit_log", "BEFORE", "INSERT", FAULT)
        .await;

    let error = ArchiveMachine::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            ArchiveMachineInput {
                code: seed.code,
                machine: MachineId::from(seed.id),
            },
        )
        .await
        .unwrap_err();

    assert_audit_fault(&error);
    assert_eq!(
        app.count(
            "SELECT count(*) FROM machine WHERE id = $1 AND archived_at IS NULL",
            seed.id
        )
        .await,
        1
    );
    app.assert_chain_unchanged(&before).await;
}

// AddUnit

fn add_unit_input(seed: &Seeded) -> AddUnitInput {
    AddUnitInput {
        code: seed.code,
        machine: MachineId::from(seed.id),
        parent_path: None,
        segment: "2".to_owned(),
        name: text("Second"),
    }
}

#[tokio::test]
async fn add_unit_commits_the_unit_and_one_entry() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;

    AddUnit::new(app.context())
        .execute(&app.user, &app.meta, add_unit_input(&seed))
        .await
        .unwrap();

    assert_eq!(
        app.count(
            "SELECT count(*) FROM unit WHERE machine_id = $1 AND path = 'U2'",
            seed.id
        )
        .await,
        1
    );
    app.assert_chain_moved(&before, &["UnitAdded"]).await;
}

#[tokio::test]
async fn add_unit_fails_in_the_audit_insert_and_leaves_no_unit() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;
    app.install_probe("audit_log", "BEFORE", "INSERT", FAULT)
        .await;

    let error = AddUnit::new(app.context())
        .execute(&app.user, &app.meta, add_unit_input(&seed))
        .await
        .unwrap_err();

    assert_audit_fault(&error);
    assert_eq!(
        app.count("SELECT count(*) FROM unit WHERE machine_id = $1", seed.id)
            .await,
        1
    );
    app.assert_chain_unchanged(&before).await;
}

// RenameUnit

fn rename_unit_input(seed: &Seeded) -> RenameUnitInput {
    RenameUnitInput {
        code: seed.code,
        machine: MachineId::from(seed.id),
        path: UnitPath::parse("U1").unwrap(),
        name: text("Renamed unit"),
    }
}

#[tokio::test]
async fn rename_unit_commits_the_name_and_one_entry() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;

    RenameUnit::new(app.context())
        .execute(&app.user, &app.meta, rename_unit_input(&seed))
        .await
        .unwrap();

    assert_eq!(app.unit_name(seed.id, "U1").await, "Renamed unit");
    app.assert_chain_moved(&before, &["UnitRenamed"]).await;
}

#[tokio::test]
async fn rename_unit_fails_in_the_audit_insert_and_keeps_the_old_name() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;
    app.install_probe("audit_log", "BEFORE", "INSERT", FAULT)
        .await;

    let error = RenameUnit::new(app.context())
        .execute(&app.user, &app.meta, rename_unit_input(&seed))
        .await
        .unwrap_err();

    assert_audit_fault(&error);
    assert_eq!(app.unit_name(seed.id, "U1").await, "unit");
    app.assert_chain_unchanged(&before).await;
}

// ArchiveUnit

async fn machine_with_a_unit_tree(app: &mut App) -> Seeded {
    app.seed_machine(TWIN_CAT, &["U1", "U2", "U2.1"]).await
}

fn archive_unit_input(seed: &Seeded) -> ArchiveUnitInput {
    ArchiveUnitInput {
        code: seed.code,
        path: UnitPath::parse("U2").unwrap(),
        machine: MachineId::from(seed.id),
    }
}

const LIVE_UNITS: &str = "SELECT count(*) FROM unit WHERE machine_id = $1 AND archived_at IS NULL";

#[tokio::test]
async fn archive_unit_commits_both_units_of_the_tree_and_two_entries() {
    let mut app = App::create().await;
    let seed = machine_with_a_unit_tree(&mut app).await;
    let before = app.head().await;

    let output = ArchiveUnit::new(app.context())
        .execute(&app.user, &app.meta, archive_unit_input(&seed))
        .await
        .unwrap();

    assert_eq!(output.units.len(), 2);
    assert_eq!(app.count(LIVE_UNITS, seed.id).await, 1);
    app.assert_chain_moved(&before, &["UnitArchived", "UnitArchived"])
        .await;
}

#[tokio::test]
async fn archive_unit_fails_on_the_second_unit_and_archives_no_unit() {
    let mut app = App::create().await;
    let seed = machine_with_a_unit_tree(&mut app).await;
    let before = app.head().await;
    app.install_probe(
        "unit",
        "BEFORE",
        "UPDATE",
        "IF NEW.path = 'U2.1' THEN RAISE EXCEPTION 'injected fault'; END IF;",
    )
    .await;

    let error = ArchiveUnit::new(app.context())
        .execute(&app.user, &app.meta, archive_unit_input(&seed))
        .await
        .unwrap_err();

    assert_statement_fault(&error);
    assert_eq!(app.count(LIVE_UNITS, seed.id).await, 3);
    app.assert_chain_unchanged(&before).await;
}

// DefineUdt and EnsureDerivedType

fn define_input(seed: &Seeded) -> DefineUdtInput {
    DefineUdtInput {
        code: seed.code,
        machine: MachineId::from(seed.id),
        name: TypeName::parse("ST_Zone").unwrap(),
        members: vec![
            (
                MemberName::parse("label").unwrap(),
                TypeExpr::parse("STRING(16)").unwrap(),
            ),
            (
                MemberName::parse("temps").unwrap(),
                TypeExpr::parse("ARRAY[1..2] OF REAL").unwrap(),
            ),
        ],
        mode: DefineUdtMode::New,
    }
}

const TYPE_ROWS: &str = "SELECT count(*) FROM plc_type WHERE machine_id = $1";

#[tokio::test]
async fn define_udt_commits_the_struct_its_members_and_the_new_derived_rows() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;

    DefineUdt::new(app.context())
        .execute(&app.user, &app.meta, define_input(&seed))
        .await
        .unwrap();

    assert_eq!(app.count(TYPE_ROWS, seed.id).await, 3);
    assert_eq!(
        app.count(
            "SELECT count(*) FROM plc_type_member m JOIN plc_type t ON t.id = m.struct_type_id \
             WHERE t.machine_id = $1",
            seed.id
        )
        .await,
        2
    );
    app.assert_chain_moved(
        &before,
        &["DerivedTypeCreated", "DerivedTypeCreated", "UdtDefined"],
    )
    .await;
}

#[tokio::test]
async fn define_udt_fails_on_the_member_insert_and_leaves_no_type_row() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;
    app.install_probe("plc_type_member", "BEFORE", "INSERT", FAULT)
        .await;

    let error = DefineUdt::new(app.context())
        .execute(&app.user, &app.meta, define_input(&seed))
        .await
        .unwrap_err();

    assert_statement_fault(&error);
    assert_eq!(app.count(TYPE_ROWS, seed.id).await, 0);
    app.assert_chain_unchanged(&before).await;
}

#[tokio::test]
async fn ensure_derived_type_rows_vanish_when_the_struct_insert_fails() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;
    let before = app.head().await;
    app.install_probe(
        "plc_type",
        "BEFORE",
        "INSERT",
        "IF NEW.kind = 'struct' THEN RAISE EXCEPTION 'injected fault'; END IF;",
    )
    .await;

    let error = DefineUdt::new(app.context())
        .execute(&app.user, &app.meta, define_input(&seed))
        .await
        .unwrap_err();

    assert_statement_fault(&error);
    assert_eq!(app.count(TYPE_ROWS, seed.id).await, 0);
    app.assert_chain_unchanged(&before).await;
}

#[tokio::test]
async fn ensure_derived_type_creates_a_string_row_and_an_array_row_on_success() {
    let mut app = App::create().await;
    let seed = machine(&mut app).await;

    DefineUdt::new(app.context())
        .execute(&app.user, &app.meta, define_input(&seed))
        .await
        .unwrap();

    assert_eq!(
        app.count(
            "SELECT count(*) FROM plc_type WHERE machine_id = $1 AND kind = 'primitive' \
             AND name = 'STRING' AND string_length = 16",
            seed.id
        )
        .await,
        1
    );
    assert_eq!(
        app.count(
            "SELECT count(*) FROM plc_type WHERE machine_id = $1 AND kind = 'array'",
            seed.id
        )
        .await,
        1
    );
}

// Reuse of a machine code (ADR-0239)

/// The machine row and the record of one machine as text, to compare before and after a command.
async fn machine_and_record(app: &mut App, machine: uuid::Uuid) -> (String, String) {
    let row = sqlx::query_scalar("SELECT to_jsonb(machine)::text FROM machine WHERE id = $1")
        .bind(machine)
        .fetch_one(app.admin())
        .await
        .unwrap();
    let record = sqlx::query_scalar(
        "SELECT to_jsonb(plc_connection)::text FROM plc_connection WHERE machine_id = $1",
    )
    .bind(machine)
    .fetch_one(app.admin())
    .await
    .unwrap();
    (row, record)
}

/// Archive a live S7 machine with a record and create a new live machine with the same code.
///
/// Returns the old machine and the identifier of the new machine.
async fn reuse_the_code(app: &mut App) -> (Seeded, uuid::Uuid) {
    let old = s7_machine_with_record(app).await;
    sqlx::query("UPDATE machine SET archived_at = now() WHERE id = $1")
        .bind(old.id)
        .execute(app.migrator())
        .await
        .unwrap();
    let new: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO machine (code, name, plc_platform, db_number) \
         VALUES ($1, 'new machine', 'S7_1500', 100) RETURNING id",
    )
    .bind(old.code.to_string())
    .fetch_one(app.migrator())
    .await
    .unwrap();
    sqlx::query("INSERT INTO unit (machine_id, path, name) VALUES ($1, 'U1', 'unit')")
        .bind(new)
        .execute(app.migrator())
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO plc_connection (machine_id, plc_platform, host, rack, slot, db_number) \
         VALUES ($1, 'S7_1500', 'new.plant.local', 0, 1, 100)",
    )
    .bind(new)
    .execute(app.migrator())
    .await
    .unwrap();
    (old, new)
}

#[tokio::test]
async fn adr_0239_four_machine_commands_with_the_id_of_an_archived_machine_leave_the_new_machine_unchanged()
 {
    use recipe_domain::error_codes::ErrorCode;

    let mut app = App::create().await;
    let (old, new) = reuse_the_code(&mut app).await;
    let sent = MachineId::from(old.id);
    let code = old.code;
    let rows_before = machine_and_record(&mut app, new).await;
    let before = app.head().await;

    let renamed = RenameMachine::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            RenameMachineInput {
                code,
                machine: sent,
                name: text("Renamed"),
            },
        )
        .await
        .unwrap_err();
    let block = SetMachineDataBlock::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            SetMachineDataBlockInput {
                code,
                machine: sent,
                db_number: Some(DataBlockNumber::parse("200").unwrap()),
            },
        )
        .await
        .unwrap_err();
    let encoding = SetMachineStringEncoding::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            SetMachineStringEncodingInput {
                code,
                machine: sent,
                string_encoding: StringEncoding::Utf8,
            },
        )
        .await
        .unwrap_err();
    let archived = ArchiveMachine::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            ArchiveMachineInput {
                code,
                machine: sent,
            },
        )
        .await
        .unwrap_err();

    for error in [&renamed, &block, &encoding, &archived] {
        assert_eq!(error.code(), ErrorCode::PLT_059);
    }
    assert_eq!(machine_and_record(&mut app, new).await, rows_before);
    app.assert_chain_unchanged(&before).await;
}

/// The units, the types with their members, and the revisions of one machine as text.
async fn units_and_types(app: &mut App, machine: uuid::Uuid) -> (String, String, String) {
    let units = sqlx::query_scalar(
        "SELECT coalesce(jsonb_agg(to_jsonb(unit) ORDER BY path), '[]')::text \
         FROM unit WHERE machine_id = $1",
    )
    .bind(machine)
    .fetch_one(app.admin())
    .await
    .unwrap();
    let types = sqlx::query_scalar(
        "SELECT coalesce(jsonb_agg(to_jsonb(plc_type) ORDER BY id), '[]')::text \
         FROM plc_type WHERE machine_id = $1",
    )
    .bind(machine)
    .fetch_one(app.admin())
    .await
    .unwrap();
    let members = sqlx::query_scalar(
        "SELECT coalesce(jsonb_agg(to_jsonb(m) ORDER BY m.struct_type_id, m.ordinal), '[]')::text \
         FROM plc_type_member m JOIN plc_type t ON t.id = m.struct_type_id \
         WHERE t.machine_id = $1",
    )
    .bind(machine)
    .fetch_one(app.admin())
    .await
    .unwrap();
    (units, types, members)
}

/// The input of `DefineUdt` for `ST_Zone` on the machine `machine` of the code `code`.
fn zone_input(code: MachineCode, machine: MachineId, mode: DefineUdtMode) -> DefineUdtInput {
    DefineUdtInput {
        code,
        machine,
        name: TypeName::parse("ST_Zone").unwrap(),
        members: vec![(
            MemberName::parse("label").unwrap(),
            TypeExpr::parse("STRING(16)").unwrap(),
        )],
        mode,
    }
}

#[tokio::test]
async fn adr_0239_unit_and_udt_commands_with_the_id_of_an_archived_machine_leave_the_new_machine_unchanged()
 {
    use recipe_domain::error_codes::ErrorCode;

    let mut app = App::create().await;
    let (old, new) = reuse_the_code(&mut app).await;
    let (sent, code, current) = (MachineId::from(old.id), old.code, MachineId::from(new));
    sqlx::query("INSERT INTO unit (machine_id, path, name) VALUES ($1, 'U1.2', 'child')")
        .bind(new)
        .execute(app.migrator())
        .await
        .unwrap();
    DefineUdt::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            zone_input(code, current, DefineUdtMode::New),
        )
        .await
        .unwrap();
    let rows_before = units_and_types(&mut app, new).await;
    let before = app.head().await;

    let added = AddUnit::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            AddUnitInput {
                code,
                machine: sent,
                parent_path: None,
                segment: "2".to_owned(),
                name: text("Second"),
            },
        )
        .await
        .unwrap_err();
    let renamed = RenameUnit::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            RenameUnitInput {
                code,
                machine: sent,
                path: UnitPath::parse("U1.2").unwrap(),
                name: text("Renamed unit"),
            },
        )
        .await
        .unwrap_err();
    let archived = ArchiveUnit::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            ArchiveUnitInput {
                code,
                path: UnitPath::parse("U1.2").unwrap(),
                machine: sent,
            },
        )
        .await
        .unwrap_err();
    let defined = DefineUdt::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            zone_input(code, sent, DefineUdtMode::New),
        )
        .await
        .unwrap_err();
    let revised = DefineUdt::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            zone_input(code, sent, DefineUdtMode::Revision),
        )
        .await
        .unwrap_err();

    for error in [&added, &renamed, &archived, &defined, &revised] {
        assert_eq!(error.code(), ErrorCode::PLT_059);
    }
    assert_eq!(units_and_types(&mut app, new).await, rows_before);
    app.assert_chain_unchanged(&before).await;
}
