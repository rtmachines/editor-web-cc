//! Atomic tests of ADR-0239: the id of an archived machine gives `E-PLT-059` and writes nothing.

use recipe_app::plant::{
    AddUnit, AddUnitInput, ArchiveMachine, ArchiveMachineInput, ArchiveUnit, ArchiveUnitInput,
    DefineUdt, DefineUdtInput, DefineUdtMode, RenameMachine, RenameMachineInput, RenameUnit,
    RenameUnitInput, SetMachineDataBlock, SetMachineDataBlockInput, SetMachineStringEncoding,
    SetMachineStringEncodingInput,
};
use recipe_domain::plant::{
    DataBlockNumber, MachineCode, MachineId, MemberName, StringEncoding, TypeExpr, TypeName,
    UnitPath,
};

use super::plant::{s7_machine_with_record, text};
use crate::support::app::{App, Seeded};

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

    let results = [
        ("RenameMachine", &renamed),
        ("SetMachineDataBlock", &block),
        ("SetMachineStringEncoding", &encoding),
        ("ArchiveMachine", &archived),
    ];
    for (command, error) in results {
        assert_eq!(error.code(), ErrorCode::PLT_059, "{command}");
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

    let results = [
        ("AddUnit", &added),
        ("RenameUnit", &renamed),
        ("ArchiveUnit", &archived),
        ("DefineUdt New", &defined),
        ("DefineUdt Revision", &revised),
    ];
    for (command, error) in results {
        assert_eq!(error.code(), ErrorCode::PLT_059, "{command}");
    }
    assert_eq!(units_and_types(&mut app, new).await, rows_before);
    app.assert_chain_unchanged(&before).await;
}
