//! Tests of the table `machine_link_state` of migration `0020_machine_link.sql` (ADR-0227,
//! design D5, `data-model.md` sections 3.19 and 5.2, task 4.1).
//!
//! Each violating row changes one column of a valid row, so the named constraint is the only one
//! that fails. The constraint tests run as `recipe_migrator`, the owner of the tables. The grant
//! tests run as `recipe_app`.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::support::fixtures::{self, TWIN_CAT};
use crate::support::{
    CHECK_VIOLATION, FOREIGN_KEY_VIOLATION, Role, TestDatabase, UNIQUE_VIOLATION,
    assert_constraint, assert_privilege_denied, document_sql, migration_sql,
};

const MIGRATION: &str = "0020_machine_link.sql";
const SECTION: &str = "3.19";
/// The reference of a valid row. It has the pattern of `recipe_reference_format`.
const REFERENCE: &str = "REF-1";
/// A hash of a valid row: 64 lower-case hexadecimal digits.
const HASH_LENGTH: usize = 64;

/// The constraints of `machine_link_state` that the tests of this module violate.
pub const COVERED: &[&str] = &[
    "machine_link_state_pkey",
    "machine_link_state_machine_id_fkey",
    "machine_link_state_reported_by_fkey",
    "machine_link_state_state_value",
    "machine_link_state_seq_nonnegative",
    "machine_link_state_loaded_all_or_none",
    "machine_link_state_loaded_reference_format",
    "machine_link_state_loaded_version_positive",
    "machine_link_state_loaded_sha256_format",
];

/// The columns that the upsert of `ReportMachineState` sets (`data-model.md` section 5.2).
const UPSERT: &str = "INSERT INTO machine_link_state \
         (machine_id, state, run_id, seq, loaded_reference, loaded_version, loaded_sha256, \
          reported_by, received_at) \
     VALUES ($1, 'running', $2, 1, 'REF-1', 1, $3, $4, now()) \
     ON CONFLICT (machine_id) DO UPDATE SET \
         state = EXCLUDED.state, run_id = EXCLUDED.run_id, seq = EXCLUDED.seq, \
         loaded_reference = EXCLUDED.loaded_reference, loaded_version = EXCLUDED.loaded_version, \
         loaded_sha256 = EXCLUDED.loaded_sha256, reported_by = EXCLUDED.reported_by, \
         received_at = GREATEST(machine_link_state.received_at, EXCLUDED.received_at)";

/// The values of one row. `Row::valid` is a row that every constraint accepts.
struct Row<'a> {
    state: &'a str,
    seq: i64,
    reference: Option<&'a str>,
    version: Option<i32>,
    sha256: Option<String>,
}

impl Row<'_> {
    /// A row with the loaded recipe.
    fn valid() -> Self {
        Self {
            state: "running",
            seq: 0,
            reference: Some(REFERENCE),
            version: Some(1),
            sha256: Some(hash()),
        }
    }

    /// A row where the adapter does not know the loaded recipe.
    fn without_loaded() -> Self {
        Self {
            reference: None,
            version: None,
            sha256: None,
            ..Self::valid()
        }
    }
}

/// A valid hash.
fn hash() -> String {
    "a".repeat(HASH_LENGTH)
}

/// Return a migrated database connection as the owner of the tables.
async fn connection() -> PgConnection {
    TestDatabase::create()
        .await
        .into_session(Role::Migrator)
        .await
}

/// A machine and an account for a row.
async fn parents(conn: &mut PgConnection) -> (Uuid, Uuid) {
    let machine = fixtures::machine(conn, TWIN_CAT).await;
    let user = fixtures::user(conn).await;
    (machine, user)
}

/// Insert a row for a machine. The row sets every column that the upsert sets.
async fn insert(
    conn: &mut PgConnection,
    machine: Uuid,
    user: Uuid,
    row: &Row<'_>,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO machine_link_state \
             (machine_id, state, run_id, seq, loaded_reference, loaded_version, loaded_sha256, \
              reported_by, received_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, now())",
    )
    .bind(machine)
    .bind(row.state)
    .bind(Uuid::new_v4())
    .bind(row.seq)
    .bind(row.reference)
    .bind(row.version)
    .bind(row.sha256.as_deref())
    .bind(user)
    .execute(conn)
    .await
}

/// Assert that the row violates the check `constraint`. `case` names the tested value.
async fn assert_check(case: &str, row: Row<'_>, constraint: &str) {
    let mut conn = connection().await;
    let (machine, user) = parents(&mut conn).await;

    let result = insert(&mut conn, machine, user, &row).await;

    assert!(result.is_err(), "{case}: the check rejects the row");
    assert_constraint(result, CHECK_VIOLATION, constraint);
}

/// Assert that the row is accepted. `case` names the tested value.
async fn assert_accepted(case: &str, row: Row<'_>) {
    let mut conn = connection().await;
    let (machine, user) = parents(&mut conn).await;

    let result = insert(&mut conn, machine, user, &row).await;

    assert!(result.is_ok(), "{case}: {result:?}");
}

#[test]
fn machine_link_state_migration_0020_holds_the_sql_block_of_section_3_19() {
    let document = document_sql(&[SECTION], &[]);
    let file = migration_sql(MIGRATION);

    assert!(document.starts_with("CREATE TABLE machine_link_state ("));
    assert!(
        file.contains(&document),
        "0020_machine_link.sql lacks the SQL block of section 3.19"
    );
}

#[tokio::test]
async fn machine_link_state_accepts_a_row_with_and_a_row_without_the_loaded_recipe() {
    assert_accepted("loaded recipe", Row::valid()).await;
    assert_accepted("no loaded recipe", Row::without_loaded()).await;
    assert_accepted(
        "longest reference",
        Row {
            reference: Some(&"A".repeat(50)),
            ..Row::valid()
        },
    )
    .await;
}

#[tokio::test]
async fn machine_link_state_state_outside_the_four_values_violates_its_check() {
    for state in ["no_link", "idle", "Running", ""] {
        assert_check(
            state,
            Row {
                state,
                ..Row::valid()
            },
            "machine_link_state_state_value",
        )
        .await;
    }
}

#[tokio::test]
async fn machine_link_state_accepts_each_of_the_four_states() {
    for state in ["ready_for_changeover", "running", "stopped", "fault"] {
        assert_accepted(
            state,
            Row {
                state,
                ..Row::valid()
            },
        )
        .await;
    }
}

#[tokio::test]
async fn machine_link_state_negative_seq_violates_its_check() {
    assert_check(
        "seq -1",
        Row {
            seq: -1,
            ..Row::valid()
        },
        "machine_link_state_seq_nonnegative",
    )
    .await;
    assert_accepted(
        "seq i64::MAX",
        Row {
            seq: i64::MAX,
            ..Row::valid()
        },
    )
    .await;
}

#[tokio::test]
async fn machine_link_state_a_partial_loaded_recipe_violates_its_check() {
    let cases = [
        (
            "reference only",
            Row {
                version: None,
                sha256: None,
                ..Row::valid()
            },
        ),
        (
            "version only",
            Row {
                reference: None,
                sha256: None,
                ..Row::valid()
            },
        ),
        (
            "hash only",
            Row {
                reference: None,
                version: None,
                ..Row::valid()
            },
        ),
        (
            "no hash",
            Row {
                sha256: None,
                ..Row::valid()
            },
        ),
        (
            "no version",
            Row {
                version: None,
                ..Row::valid()
            },
        ),
        (
            "no reference",
            Row {
                reference: None,
                ..Row::valid()
            },
        ),
    ];

    for (case, row) in cases {
        assert_check(case, row, "machine_link_state_loaded_all_or_none").await;
    }
}

#[tokio::test]
async fn machine_link_state_a_loaded_reference_outside_the_pattern_violates_its_check() {
    let too_long = "A".repeat(51);
    let cases = [
        "ref-1",
        "REF 1",
        "-REF",
        "_REF",
        "REF.1",
        "REF\n",
        "",
        too_long.as_str(),
    ];

    for reference in cases {
        assert_check(
            reference,
            Row {
                reference: Some(reference),
                ..Row::valid()
            },
            "machine_link_state_loaded_reference_format",
        )
        .await;
    }
}

#[tokio::test]
async fn machine_link_state_a_loaded_version_below_one_violates_its_check() {
    for version in [0, -1, i32::MIN] {
        assert_check(
            &version.to_string(),
            Row {
                version: Some(version),
                ..Row::valid()
            },
            "machine_link_state_loaded_version_positive",
        )
        .await;
    }
    assert_accepted(
        "version i32::MAX",
        Row {
            version: Some(i32::MAX),
            ..Row::valid()
        },
    )
    .await;
}

#[tokio::test]
async fn machine_link_state_a_loaded_hash_outside_the_grammar_violates_its_check() {
    let cases = [
        ("63 digits", "a".repeat(63)),
        ("65 digits", "a".repeat(65)),
        ("upper case", "A".repeat(HASH_LENGTH)),
        ("not hexadecimal", "g".repeat(HASH_LENGTH)),
        ("empty", String::new()),
        ("trailing line feed", format!("{}\n", "a".repeat(63))),
    ];

    for (case, sha256) in cases {
        assert_check(
            case,
            Row {
                sha256: Some(sha256),
                ..Row::valid()
            },
            "machine_link_state_loaded_sha256_format",
        )
        .await;
    }
}

#[tokio::test]
async fn machine_link_state_a_second_row_of_one_machine_violates_the_primary_key() {
    let mut conn = connection().await;
    let (machine, user) = parents(&mut conn).await;
    insert(&mut conn, machine, user, &Row::valid())
        .await
        .unwrap();

    let result = insert(&mut conn, machine, user, &Row::valid()).await;

    assert_constraint(result, UNIQUE_VIOLATION, "machine_link_state_pkey");
}

#[tokio::test]
async fn machine_link_state_an_unknown_machine_violates_its_foreign_key() {
    let mut conn = connection().await;
    let user = fixtures::user(&mut conn).await;

    let result = insert(&mut conn, Uuid::new_v4(), user, &Row::valid()).await;

    assert_constraint(
        result,
        FOREIGN_KEY_VIOLATION,
        "machine_link_state_machine_id_fkey",
    );
}

#[tokio::test]
async fn machine_link_state_an_unknown_reporter_violates_its_foreign_key() {
    let mut conn = connection().await;
    let machine = fixtures::machine(&mut conn, TWIN_CAT).await;

    let result = insert(&mut conn, machine, Uuid::new_v4(), &Row::valid()).await;

    assert_constraint(
        result,
        FOREIGN_KEY_VIOLATION,
        "machine_link_state_reported_by_fkey",
    );
}

#[tokio::test]
async fn machine_link_state_reported_by_has_an_index() {
    let mut conn = connection().await;

    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT indexdef FROM pg_indexes \
         WHERE schemaname = 'public' AND tablename = 'machine_link_state'",
    )
    .fetch_all(&mut conn)
    .await
    .unwrap();

    assert!(
        indexes
            .iter()
            .any(|definition| definition.ends_with("(reported_by)")),
        "no index on reported_by: {indexes:?}"
    );
}

/// Two sessions on one database: the fixture owner and the application role.
async fn app_session() -> (PgConnection, PgConnection, Uuid, Uuid) {
    let database = TestDatabase::create().await;
    let mut owner = database.connect(Role::Migrator).await;
    let (machine, user) = parents(&mut owner).await;
    let app = database.connect(Role::App).await;
    database.keep_until_thread_ends();
    (owner, app, machine, user)
}

#[tokio::test]
async fn machine_link_state_recipe_app_upsert_of_the_eight_columns_succeeds() {
    let (_owner, mut app, machine, user) = app_session().await;
    let run = Uuid::new_v4();

    for _ in 0..2 {
        sqlx::query(UPSERT)
            .bind(machine)
            .bind(run)
            .bind(hash())
            .bind(user)
            .execute(&mut app)
            .await
            .unwrap();
    }

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM machine_link_state")
        .fetch_one(&mut app)
        .await
        .unwrap();
    assert_eq!(rows, 1);
}

#[tokio::test]
async fn machine_link_state_recipe_app_update_of_machine_id_gives_42501() {
    let (mut owner, mut app, machine, user) = app_session().await;
    insert(&mut owner, machine, user, &Row::valid())
        .await
        .unwrap();
    let other = fixtures::machine(&mut owner, TWIN_CAT).await;

    let result = sqlx::query("UPDATE machine_link_state SET machine_id = $1 WHERE machine_id = $2")
        .bind(other)
        .bind(machine)
        .execute(&mut app)
        .await;

    assert_privilege_denied(result);
}

#[tokio::test]
async fn machine_link_state_recipe_app_delete_and_truncate_give_42501() {
    let (mut owner, mut app, machine, user) = app_session().await;
    insert(&mut owner, machine, user, &Row::valid())
        .await
        .unwrap();

    let delete = sqlx::query("DELETE FROM machine_link_state WHERE machine_id = $1")
        .bind(machine)
        .execute(&mut app)
        .await;
    let truncate = sqlx::query("TRUNCATE machine_link_state")
        .execute(&mut app)
        .await;

    assert_privilege_denied(delete);
    assert_privilege_denied(truncate);
}
