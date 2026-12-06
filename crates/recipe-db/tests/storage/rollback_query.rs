//! Tests of the query of the runbook section "Roll back on the newer schema" (ADR-0202 (q3)).
//!
//! The reader takes the first SQL block after the heading from `docs/ops/runbook.md`. Each case
//! runs that query as the superuser, as the runbook does with `-u postgres`, in its own migrated
//! database.

use std::collections::BTreeSet;

use recipe_app::auth::CurrentUser;
use recipe_app::machine_link::{
    RequestPolicy, RequestRecipeLoad, RequestRecipeLoadInput, new_load_request_id,
};
use recipe_app::plant::{
    CreateMachine, CreateMachineInput, SetMachineStringEncoding, SetMachineStringEncodingInput,
};
use recipe_app::ports::{LinkPolicy, StatusEntry, StatusReport};
use recipe_app::recipe::{ApproveVersion, ApproveVersionInput, CreateRecipe, CreateRecipeInput};
use recipe_domain::audit::AuditAction;
use recipe_domain::identity::{Login, Role};
use recipe_domain::machine_link::{AdapterRunId, MachineState, ReportSeq};
use recipe_domain::plant::{MachineCode, MachineId, PlcPlatform, StringEncoding};
use recipe_domain::recipe::ReferenceNumber;
use sqlx::postgres::PgRow;
use sqlx::{Column, Row};
use uuid::Uuid;

use crate::atomic::world::{long_text, text};
use crate::stored_rules::{
    Case, ENGINEER, add_case_parameter, length_limit, new_meta, row_version,
};
use crate::support::app::{App, Seeded};
use crate::support::fixtures::{self, Draft, TWIN_CAT};
use crate::support::identity::PASSWORD;

/// The runbook, from the root of the crate.
const RUNBOOK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ops/runbook.md");
/// The heading of the section with the query.
const HEADING: &str = "#### Roll back on the newer schema";
/// The text that ends the shell line before the SQL of a block.
const BLOCK_START: &str = "<<'SQL'";
/// The line that ends a block.
const BLOCK_END: &str = "SQL";
/// The start of a line that opens or closes a code fence.
const FENCE: &str = "```";

/// The guide of the adapter account, from the root of the crate.
const ADAPTER_ACCOUNT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/ops/adapter-account.md"
);
/// The heading of the section with the count of the load actions.
const LOAD_HEADING: &str = "## Roll back the code";
/// The text that starts the list of action names in the query.
const LIST_START: &str = "IN (";
/// The prefix of the seven load actions (ADR-0227).
const LOAD_PREFIX: &str = "RecipeLoad";
/// The seven load actions of ADR-0227, written out so that a new variant fails the test.
const LOAD_ACTIONS: [AuditAction; 7] = [
    AuditAction::RecipeLoadRequested,
    AuditAction::RecipeLoadCancelled,
    AuditAction::RecipeLoadReleased,
    AuditAction::RecipeLoadClaimed,
    AuditAction::RecipeLoadSucceeded,
    AuditAction::RecipeLoadFailed,
    AuditAction::RecipeLoadExpired,
];

/// The first SQL block after the heading of the section, before the next heading.
fn rollback_query() -> String {
    let runbook = std::fs::read_to_string(RUNBOOK).expect("the runbook is readable");
    sql_block(&runbook, HEADING)
}

/// The two counts of the query.
async fn counts(app: &mut App) -> (i64, i64) {
    sqlx::query_as(&rollback_query())
        .fetch_one(app.admin())
        .await
        .unwrap()
}

/// Set the encoding of a machine through `SetMachineStringEncoding`.
async fn set_encoding(app: &App, seed: &Seeded, to: StringEncoding) {
    SetMachineStringEncoding::new(app.context())
        .execute(
            &app.user,
            &app.meta,
            SetMachineStringEncodingInput {
                code: seed.code,
                machine: MachineId::from(seed.id),
                string_encoding: to,
            },
        )
        .await
        .unwrap();
}

/// Approve a version of a machine with the `STRING(4)` value `é`. The value has 2 UTF-8 bytes.
async fn approve_utf8_value(app: &mut App, machine: MachineId) {
    let id = app
        .seed_user(ENGINEER, Role::ProcessEngineer, PASSWORD)
        .await;
    let engineer = CurrentUser::new(id, Login::parse(ENGINEER).unwrap(), Role::ProcessEngineer);
    let case = Case {
        reference: "RB-UTF8",
        platform: "CodesysIec",
        structs: Vec::new(),
        type_text: "STRING(4)",
        address: None,
        value: "\"é\"".to_owned(),
        limits: vec![length_limit("", 4)],
    };
    let reference = ReferenceNumber::parse(case.reference).unwrap();
    let created = CreateRecipeInput {
        machine,
        reference: reference.clone(),
        name: text(case.reference),
        change_note: long_text("Stored UTF-8 row"),
    };
    CreateRecipe::new(app.context())
        .execute(&engineer, &new_meta(), created)
        .await
        .unwrap();
    add_case_parameter(app, &engineer, &reference, &case).await;
    let approval = ApproveVersionInput {
        reference: reference.clone(),
        number: 1,
        expected_row_version: row_version(app, &reference).await,
        allow_outdated: false,
    };
    ApproveVersion::new(app.context())
        .execute(&app.user, &new_meta(), approval)
        .await
        .unwrap();

    let bytes: i32 = sqlx::query_scalar(
        "SELECT octet_length(convert_to(p.value #>> '{}', 'UTF8')) FROM parameter p \
         JOIN recipe_version v ON v.id = p.recipe_version_id \
         JOIN recipe r ON r.id = v.recipe_id WHERE r.reference_number = $1",
    )
    .bind(case.reference)
    .fetch_one(app.admin())
    .await
    .unwrap();
    assert_eq!(bytes, 2);
}

#[tokio::test]
async fn adr_0202_rollback_query_counts_utf8_machines_and_encoding_entries_on_a_fresh_database() {
    let mut app = App::create().await;

    assert_eq!(counts(&mut app).await, (0, 0));
}

#[tokio::test]
async fn adr_0202_rollback_query_counts_utf8_machines_and_encoding_entries_for_a_stored_utf8_value()
{
    let mut app = App::create().await;
    let seed = app.seed_machine("CodesysIec", &["U1"]).await;
    set_encoding(&app, &seed, StringEncoding::Utf8).await;
    approve_utf8_value(&mut app, MachineId::from(seed.id)).await;

    assert_eq!(counts(&mut app).await, (1, 1));
}

#[tokio::test]
async fn adr_0202_rollback_query_counts_utf8_machines_and_encoding_entries_after_a_change_back() {
    let mut app = App::create().await;
    let seed = app.seed_machine("CodesysIec", &["U1"]).await;

    set_encoding(&app, &seed, StringEncoding::Utf8).await;
    set_encoding(&app, &seed, StringEncoding::Latin1).await;

    assert_eq!(counts(&mut app).await, (0, 2));
}

#[tokio::test]
async fn adr_0202_rollback_query_counts_utf8_machines_and_encoding_entries_for_a_machine_created_as_utf8()
 {
    let mut app = App::create().await;
    let input = CreateMachineInput {
        code: MachineCode::parse("M901").unwrap(),
        name: text("Press"),
        platform: PlcPlatform::CodesysIec,
        db_number: None,
        string_encoding: StringEncoding::Utf8,
        main_unit_name: text("Feeder"),
    };
    let created = CreateMachine::new(app.context())
        .execute(&app.user, &app.meta, input.clone())
        .await
        .unwrap();
    approve_utf8_value(&mut app, created.machine).await;

    assert_eq!(counts(&mut app).await, (1, 0));
}

/// The first SQL block after `heading` in `text`, before the next heading.
/// A `#` line inside a code fence is not a heading.
fn sql_block(text: &str, heading: &str) -> String {
    let mut lines = text.lines().skip_while(|line| *line != heading);
    assert!(
        lines.next().is_some(),
        "the text has no heading {heading:?}"
    );
    let mut in_fence = false;
    let section = lines.take_while(|line| {
        if line.trim_start().starts_with(FENCE) {
            in_fence = !in_fence;
        }
        in_fence || !line.starts_with('#')
    });
    let query: Vec<&str> = section
        .skip_while(|line| !line.contains(BLOCK_START))
        .skip(1)
        .take_while(|line| *line != BLOCK_END)
        .collect();
    assert!(
        !query.is_empty(),
        "the text has no SQL block after {heading:?}"
    );
    query.join("\n")
}

/// The action names of the first `IN (...)` list of `sql`.
fn load_action_names(sql: &str) -> BTreeSet<String> {
    let (_, after_start) = sql
        .split_once(LIST_START)
        .expect("the query has an IN list");
    let (list, _) = after_start
        .split_once(')')
        .expect("the IN list of the query ends");
    list.split('\'')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// The names of `actions` as text.
fn names_of(actions: &[AuditAction]) -> BTreeSet<String> {
    actions
        .iter()
        .map(|action| action.as_str().to_owned())
        .collect()
}

/// Compare the action names of the query with `LOAD_ACTIONS`. The error names the difference.
fn check_load_actions(sql: &str) -> Result<(), String> {
    let found = load_action_names(sql);
    let expected = names_of(&LOAD_ACTIONS);
    let missing: Vec<&String> = expected.difference(&found).collect();
    let unknown: Vec<&String> = found.difference(&expected).collect();
    if missing.is_empty() && unknown.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the query misses {missing:?} and names the unknown {unknown:?}"
        ))
    }
}

/// The load count of `docs/ops/adapter-account.md`, section "Roll back the code".
fn load_count_query() -> String {
    let guide = std::fs::read_to_string(ADAPTER_ACCOUNT).expect("the guide is readable");
    sql_block(&guide, LOAD_HEADING)
}

/// The name of the one column of the load count query (design D2 of `release-rollback-count`).
const LOAD_COLUMN: &str = "load_entries";

/// Check that the query has exactly one column and that it is named `load_entries`.
fn check_load_columns(names: &[&str]) -> Result<(), String> {
    if names == [LOAD_COLUMN] {
        Ok(())
    } else {
        Err(format!(
            "the query has the columns {names:?} and not only {LOAD_COLUMN:?}"
        ))
    }
}

/// The count of the load actions. The query has one column, `load_entries`.
async fn load_entries(app: &mut App) -> i64 {
    let row: PgRow = sqlx::query(&load_count_query())
        .fetch_one(app.admin())
        .await
        .unwrap();
    let names: Vec<&str> = row.columns().iter().map(Column::name).collect();
    check_load_columns(&names).unwrap();
    row.try_get(0).unwrap()
}

/// A query in the shape of the guide with the given action names.
fn query_with(names: &[&str]) -> String {
    let list: Vec<String> = names.iter().map(|name| format!("'{name}'")).collect();
    format!(
        "SELECT count(*) AS load_entries\nFROM audit_log\nWHERE audit_log.action IN (\n  {}\n);",
        list.join(", ")
    )
}

/// The names of `LOAD_ACTIONS` as `&str`.
fn load_action_strs() -> Vec<&'static str> {
    LOAD_ACTIONS.iter().map(|action| action.as_str()).collect()
}

const GUIDE_SAMPLE: &str = "\
## Other section
```bash
psql <<'SQL'
SELECT 0;
SQL
```
## Roll back the code
Text.
```bash
docker compose exec psql <<'SQL'
SELECT 1
FROM t;
SQL
```
```bash
psql <<'SQL'
SELECT 2;
SQL
```
";

#[test]
fn sql_block_returns_the_first_block_after_the_heading() {
    assert_eq!(
        sql_block(GUIDE_SAMPLE, "## Roll back the code"),
        "SELECT 1\nFROM t;"
    );
}

#[test]
#[should_panic(expected = "no heading")]
fn sql_block_rejects_a_missing_heading() {
    sql_block(GUIDE_SAMPLE, "## Missing");
}

#[test]
#[should_panic(expected = "no SQL block")]
fn sql_block_rejects_a_heading_without_a_block() {
    sql_block("## Empty\nText only.\n", "## Empty");
}

#[test]
#[should_panic(expected = "no SQL block")]
fn sql_block_does_not_take_a_block_of_a_later_section() {
    let text = "## Empty\nText only.\n## Later\n```bash\npsql <<'SQL'\nSELECT 9;\nSQL\n```\n";

    sql_block(text, "## Empty");
}

#[test]
fn sql_block_ignores_a_hash_line_inside_a_fence_before_the_block() {
    let text = "## Section\n```bash\n# a shell comment\n```\n```bash\npsql <<'SQL'\nSELECT 5;\nSQL\n```\n## Next\n";

    assert_eq!(sql_block(text, "## Section"), "SELECT 5;");
}

#[test]
fn load_action_names_returns_the_names_of_the_in_list() {
    let sql = "SELECT count(*) FROM audit_log WHERE action IN (\n  'A', 'B',\n  'C'\n);";

    let names = load_action_names(sql);

    assert_eq!(names, names_of_strs(&["A", "B", "C"]));
}

/// A set of owned names.
fn names_of_strs(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn audit_action_all_has_exactly_the_seven_load_actions() {
    let with_prefix: Vec<AuditAction> = AuditAction::ALL
        .into_iter()
        .filter(|action| action.as_str().starts_with(LOAD_PREFIX))
        .collect();

    assert_eq!(with_prefix.len(), 7);
    assert_eq!(names_of(&with_prefix), names_of(&LOAD_ACTIONS));
}

#[test]
fn load_query_names_the_seven_load_actions() {
    let result = check_load_actions(&load_count_query());

    assert_eq!(result, Ok(()));
}

#[test]
fn comparison_accepts_a_query_with_the_seven_load_actions() {
    assert_eq!(check_load_actions(&query_with(&load_action_strs())), Ok(()));
}

#[test]
fn comparison_fails_when_the_query_lacks_one_load_action() {
    for missing in load_action_strs() {
        let kept: Vec<&str> = load_action_strs()
            .into_iter()
            .filter(|name| *name != missing)
            .collect();

        let result = check_load_actions(&query_with(&kept));

        let error = result.expect_err(missing);
        assert!(error.contains(missing), "{missing}: {error}");
    }
}

#[test]
fn comparison_fails_when_the_query_has_a_misspelled_action() {
    let mut names = load_action_strs();
    names.pop();
    names.push("RecipeLoadExpred");

    let error = check_load_actions(&query_with(&names)).unwrap_err();

    assert!(error.contains("RecipeLoadExpred"), "{error}");
}

#[test]
fn column_check_accepts_the_one_load_entries_column() {
    assert_eq!(check_load_columns(&[LOAD_COLUMN]), Ok(()));
}

#[test]
fn column_check_fails_when_the_column_is_renamed() {
    let error = check_load_columns(&["load_count"]).unwrap_err();

    assert!(error.contains("load_count"), "{error}");
}

#[test]
fn column_check_fails_when_the_query_has_a_second_column() {
    let error = check_load_columns(&[LOAD_COLUMN, "extra"]).unwrap_err();

    assert!(error.contains("extra"), "{error}");
}

#[test]
fn column_check_fails_when_the_query_has_no_column() {
    let error = check_load_columns(&[]).unwrap_err();

    assert!(error.contains(LOAD_COLUMN), "{error}");
}

/// A report of the administrator of the app with one entry in the state `ready_for_changeover`.
fn ready_report(app: &App, code: MachineCode) -> StatusReport {
    StatusReport {
        account: app.user.user(),
        run_id: AdapterRunId::from(Uuid::new_v4()),
        seq: ReportSeq::parse(1).unwrap(),
        entries: vec![StatusEntry {
            machine: code,
            state: MachineState::ReadyForChangeover,
            loaded: None,
            claim: None,
        }],
    }
}

/// Insert an approved version 1 of a new recipe of `machine`. Return the reference number.
async fn seed_approved_version(app: &mut App, machine: &Seeded) -> ReferenceNumber {
    let user = *app.user.user().as_uuid();
    let recipe = fixtures::recipe(app.migrator(), machine.id, TWIN_CAT, user).await;
    let version = fixtures::draft_version(app.migrator(), recipe, TWIN_CAT, 1, user).await;
    fixtures::approve(app.migrator(), version, user).await;
    let reference: String = sqlx::query_scalar("SELECT reference_number FROM recipe WHERE id = $1")
        .bind(recipe)
        .fetch_one(app.admin())
        .await
        .unwrap();
    ReferenceNumber::parse(&reference).unwrap()
}

/// Write the fresh link state `ready_for_changeover` of a machine through the store.
async fn record_ready(app: &App, code: MachineCode) {
    let store = app.database().machine_link();
    let outcomes = store
        .record(&ready_report(app, code), &LinkPolicy::default())
        .await
        .unwrap();
    assert_eq!(outcomes.len(), 1);
}

/// Request one load of an approved version on a machine with a fresh `ready_for_changeover`.
async fn request_one_load(app: &mut App) {
    let machine = app.seed_machine(TWIN_CAT, &["U1"]).await;
    let reference = seed_approved_version(app, &machine).await;
    record_ready(app, machine.code).await;
    let input = RequestRecipeLoadInput {
        reference,
        number: 1,
        request_id: new_load_request_id().unwrap(),
    };
    RequestRecipeLoad::new(
        app.context(),
        LinkPolicy::default(),
        RequestPolicy::default(),
    )
    .execute(&app.user, &app.meta, input)
    .await
    .unwrap();
}

#[tokio::test]
async fn adr_0229_load_count_is_0_on_a_fresh_database() {
    let mut app = App::create().await;

    assert_eq!(load_entries(&mut app).await, 0);
}

#[tokio::test]
async fn adr_0229_load_count_is_1_after_one_load_request() {
    let mut app = App::create().await;

    request_one_load(&mut app).await;

    assert_eq!(load_entries(&mut app).await, 1);
}

/// The heading of the section with the two counts of a rollback to 0.9.0 (design D10).
const DRIVER_HEADING: &str = "##### Counts of a rollback to 0.9.0";
/// The columns of that query, in order.
const DRIVER_COLUMNS: [&str; 2] = ["driver_records", "symbol_parameters"];
/// The sealed password of a record with credentials. The table checks only that it exists.
const SEALED_PASSWORD: &[u8] = &[1_u8];
/// The tag of the parameter that holds a symbol.
const SYMBOL_TAG: &str = "P_SYMBOL";
/// The symbol of that parameter.
const SYMBOL: &str = "MAIN.Speed";

/// The columns of one `plc_connection` record. A test inserts it as the owner of the table.
#[derive(Clone, Copy)]
struct Record {
    platform: &'static str,
    rack: Option<i16>,
    slot: Option<i16>,
    db_number: Option<i32>,
    port: Option<i32>,
    address: Option<&'static str>,
    mode: Option<&'static str>,
    has_credentials: bool,
}

impl Record {
    /// An S7 record without a mode, which is `S7Comm`. Release 0.9.0 reads it.
    const S7_COMM: Self = Self {
        platform: "S7_1500",
        rack: Some(0),
        slot: Some(2),
        db_number: Some(1),
        port: None,
        address: None,
        mode: None,
        has_credentials: false,
    };

    /// An S7 record in `OpcUa`. It has no rack and no slot. Release 0.9.0 cannot read it.
    const S7_OPC_UA: Self = Self {
        platform: "S7_1500",
        rack: None,
        slot: None,
        db_number: Some(1),
        port: Some(4840),
        address: Some("opc.tcp://10.0.0.9:4840"),
        mode: Some("OpcUa"),
        has_credentials: true,
    };

    /// An IEC record in `OpcUa`. Release 0.9.0 reads it.
    const IEC_OPC_UA: Self = Self {
        platform: "CodesysIec",
        rack: None,
        slot: None,
        db_number: None,
        port: Some(4840),
        address: Some("opc.tcp://10.0.0.9:4840"),
        mode: Some("OpcUa"),
        has_credentials: true,
    };

    /// An IEC record in `RestApi`. Release 0.9.0 cannot read it.
    const IEC_REST_API: Self = Self {
        platform: "CodesysIec",
        rack: None,
        slot: None,
        db_number: None,
        port: Some(8443),
        address: Some("https://10.0.0.8/api"),
        mode: Some("RestApi"),
        has_credentials: false,
    };
}

/// The first SQL block after the heading of the counts of a rollback to 0.9.0.
fn driver_query() -> String {
    let runbook = std::fs::read_to_string(RUNBOOK).expect("the runbook is readable");
    sql_block(&runbook, DRIVER_HEADING)
}

/// The counts `driver_records` and `symbol_parameters`. The query has exactly these two columns.
async fn driver_counts(app: &mut App) -> (i64, i64) {
    let row: PgRow = sqlx::query(&driver_query())
        .fetch_one(app.admin())
        .await
        .unwrap();
    let names: Vec<&str> = row.columns().iter().map(Column::name).collect();
    assert_eq!(names, DRIVER_COLUMNS);
    (row.try_get(0).unwrap(), row.try_get(1).unwrap())
}

/// Insert a machine of the platform of `record` and the connection record of that machine.
async fn insert_record(app: &mut App, record: Record) {
    let machine = app.seed_machine(record.platform, &["U1"]).await;
    sqlx::query(
        "INSERT INTO plc_connection \
             (machine_id, plc_platform, host, rack, slot, db_number, port, address, comm_mode, \
              login, password_sealed) \
         VALUES ($1, $2, '10.0.0.8', $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(machine.id)
    .bind(record.platform)
    .bind(record.rack)
    .bind(record.slot)
    .bind(record.db_number)
    .bind(record.port)
    .bind(record.address)
    .bind(record.mode)
    .bind(record.has_credentials.then_some("operator"))
    .bind(record.has_credentials.then_some(SEALED_PASSWORD))
    .execute(app.migrator())
    .await
    .unwrap();
}

/// The state of the version that holds the parameter of `insert_parameter`.
#[derive(Clone, Copy)]
enum Fate {
    Draft,
    Approved,
    Retired,
}

/// Insert a version with one parameter and move it to `fate`. The parameter has `symbol`, or no
/// symbol for `None`.
async fn insert_parameter_in(app: &mut App, fate: Fate, symbol: Option<&str>) {
    let draft = Draft::create(app.migrator()).await;
    sqlx::query(
        "INSERT INTO parameter \
             (recipe_version_id, plc_platform, unit_id, tag, name_en, description_en, \
              plc_type_id, plc_symbol, value) \
         VALUES ($1, 'TwinCat3', $2, $3, 'name', 'description', $4, $5, '0'::jsonb)",
    )
    .bind(draft.version)
    .bind(draft.unit)
    .bind(SYMBOL_TAG)
    .bind(draft.dint)
    .bind(symbol)
    .execute(app.migrator())
    .await
    .unwrap();
    if matches!(fate, Fate::Approved | Fate::Retired) {
        fixtures::approve(app.migrator(), draft.version, draft.user).await;
    }
    if matches!(fate, Fate::Retired) {
        fixtures::retire(app.migrator(), draft.version).await;
    }
}

/// Insert a draft with one parameter. The parameter has `symbol`, or no symbol for `None`.
async fn insert_parameter(app: &mut App, symbol: Option<&str>) {
    insert_parameter_in(app, Fate::Draft, symbol).await;
}

#[tokio::test]
async fn design_d10_driver_query_counts_0_and_0_on_a_fresh_database() {
    let mut app = App::create().await;

    assert_eq!(driver_counts(&mut app).await, (0, 0));
}

#[tokio::test]
async fn design_d10_driver_query_counts_an_s7_opc_ua_record_and_a_symbol() {
    let mut app = App::create().await;
    insert_record(&mut app, Record::S7_OPC_UA).await;
    insert_parameter(&mut app, Some(SYMBOL)).await;

    assert_eq!(driver_counts(&mut app).await, (1, 1));
}

#[tokio::test]
async fn design_d10_driver_query_counts_an_iec_rest_api_record() {
    let mut app = App::create().await;
    insert_record(&mut app, Record::IEC_REST_API).await;

    assert_eq!(driver_counts(&mut app).await, (1, 0));
}

#[tokio::test]
async fn design_d10_driver_query_ignores_records_that_release_0_9_0_reads() {
    let mut app = App::create().await;
    insert_record(&mut app, Record::S7_COMM).await;
    insert_record(&mut app, Record::IEC_OPC_UA).await;
    insert_parameter(&mut app, None).await;

    assert_eq!(driver_counts(&mut app).await, (0, 0));
}

#[tokio::test]
async fn design_d10_driver_query_does_not_change_the_counts_of_adr_0229() {
    let mut app = App::create().await;
    insert_record(&mut app, Record::S7_OPC_UA).await;

    assert_eq!(counts(&mut app).await, (0, 0));
}

#[tokio::test]
async fn design_d10_driver_query_counts_a_symbol_in_an_approved_version() {
    let mut app = App::create().await;
    insert_parameter_in(&mut app, Fate::Approved, Some(SYMBOL)).await;

    assert_eq!(driver_counts(&mut app).await, (0, 1));
}

#[tokio::test]
async fn design_d10_driver_query_counts_a_symbol_in_a_retired_version() {
    let mut app = App::create().await;
    insert_parameter_in(&mut app, Fate::Retired, Some(SYMBOL)).await;

    assert_eq!(driver_counts(&mut app).await, (0, 1));
}
