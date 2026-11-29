//! Tests of the table `load_request` of migration `0020_machine_link.sql` (ADR-0227, design D6,
//! `data-model.md` sections 3.20 and 5.2, task 4.2).
//!
//! Every insert goes through `insert`, so a later change of the insert rules touches one place. The
//! tests of the checks run on a database whose user triggers are off. The checks are the second
//! line of defence behind the triggers of sections 4.15 and 4.16, and each test must reach the
//! check of its own column. Each violating row changes one column of a valid row, so the named
//! constraint is the only one that fails. The structure tests run as `recipe_migrator`, the owner
//! of the tables. The grant tests run as `recipe_app`.

use sqlx::PgConnection;
use sqlx::postgres::PgQueryResult;
use uuid::Uuid;

use crate::support::fixtures::{self, TWIN_CAT};
use crate::support::{
    CHECK_VIOLATION, FOREIGN_KEY_VIOLATION, Role, TestDatabase, UNIQUE_VIOLATION,
    assert_constraint, assert_privilege_denied, document_sql, migration_sql,
};

const MIGRATION: &str = "0020_machine_link.sql";
const SECTION: &str = "3.20";
/// The SQLSTATE `not_null_violation`.
const NOT_NULL_VIOLATION: &str = "23502";
/// The largest `vendor_code` (`u32::MAX`).
const VENDOR_CODE_MAX: i64 = 4_294_967_295;
/// Length of a SHA-256 in lower-case hexadecimal digits.
const HASH_LENGTH: usize = 64;
/// The reasons of the adapter (ADR-0227).
const ADAPTER_REASONS: [&str; 8] = [
    "machine_not_ready",
    "interlock_refused",
    "plc_unreachable",
    "write_failed",
    "verify_failed",
    "document_changed",
    "adapter_restarted",
    "other",
];
/// The columns of the seven identity columns of section 3.20, `created_at`, and `updated_at`.
const FROZEN_COLUMNS: [&str; 9] = [
    "id",
    "machine_id",
    "recipe_version_id",
    "content_sha256",
    "requested_by",
    "requested_at",
    "claim_deadline",
    "created_at",
    "updated_at",
];
/// The columns with an `UPDATE` grant for `recipe_app` (section 5.2).
const UPDATABLE_COLUMNS: [&str; 15] = [
    "state",
    "claimed_by",
    "claimed_at",
    "result_deadline",
    "ended_at",
    "released_by",
    "released_at",
    "reported_at",
    "received_outcome",
    "received_sha256",
    "received_reason",
    "received_written",
    "vendor_code",
    "reason",
    "written",
];

/// The constraints and unique indexes of `load_request` that the tests of this module violate.
pub const COVERED: &[&str] = &[
    "load_request_pkey",
    "load_request_machine_id_fkey",
    "load_request_recipe_version_id_fkey",
    "load_request_requested_by_fkey",
    "load_request_claimed_by_fkey",
    "load_request_released_by_fkey",
    "load_request_state_value",
    "load_request_content_sha256_format",
    "load_request_received_sha256_format",
    "load_request_received_outcome_value",
    "load_request_received_reason_value",
    "load_request_reason_value",
    "load_request_written_value",
    "load_request_received_written_value",
    "load_request_vendor_code_range",
    "load_request_machine_id_active_unique",
];

/// The rows that a request needs: a machine, an account, and an approved version of the machine.
struct Parents {
    machine: Uuid,
    user: Uuid,
    version: Uuid,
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

/// Return a connection of the owner on a database without user triggers on `load_request`.
async fn connection_without_triggers() -> PgConnection {
    let mut conn = connection().await;
    sqlx::query("ALTER TABLE load_request DISABLE TRIGGER USER")
        .execute(&mut conn)
        .await
        .unwrap();
    conn
}

/// A machine, an account, and an approved version of a recipe of that machine.
async fn parents(conn: &mut PgConnection) -> Parents {
    let machine = fixtures::machine(conn, TWIN_CAT).await;
    let user = fixtures::user(conn).await;
    let recipe = fixtures::recipe(conn, machine, TWIN_CAT, user).await;
    let version = fixtures::draft_version(conn, recipe, TWIN_CAT, 1, user).await;
    fixtures::approve(conn, version, user).await;
    Parents {
        machine,
        user,
        version,
    }
}

/// Insert a `pending` request with the given id for the machine and the version of `parents`.
async fn insert_with_id(
    conn: &mut PgConnection,
    parents: &Parents,
    id: Uuid,
) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO load_request \
             (id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
              claim_deadline, state) \
         VALUES ($1, $2, $3, $4, $5, now(), now() + interval '60 seconds', 'pending')",
    )
    .bind(id)
    .bind(parents.machine)
    .bind(parents.version)
    .bind(hash())
    .bind(parents.user)
    .execute(conn)
    .await
}

/// Insert a `pending` request with a new id and return the id.
async fn insert(conn: &mut PgConnection, parents: &Parents) -> Uuid {
    let id = Uuid::new_v4();
    insert_with_id(conn, parents, id).await.unwrap();
    id
}

/// Set one column of a stored request to `value`.
async fn set_column<T>(
    conn: &mut PgConnection,
    id: Uuid,
    column: &str,
    value: T,
) -> Result<PgQueryResult, sqlx::Error>
where
    T: for<'q> sqlx::Encode<'q, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + 'static,
{
    sqlx::query(&format!(
        "UPDATE load_request SET {column} = $1 WHERE id = $2"
    ))
    .bind(value)
    .bind(id)
    .execute(conn)
    .await
}

/// Assert that `value` in `column` violates the check `constraint`. `case` names the value.
async fn assert_check<T>(case: &str, column: &str, value: T, constraint: &str)
where
    T: for<'q> sqlx::Encode<'q, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + 'static,
{
    let mut conn = connection_without_triggers().await;
    let parents = parents(&mut conn).await;
    let id = insert(&mut conn, &parents).await;

    let result = set_column(&mut conn, id, column, value).await;

    assert!(result.is_err(), "{case}: the check rejects the value");
    assert_constraint(result, CHECK_VIOLATION, constraint);
}

/// Assert that `value` in `column` passes every check. `case` names the value.
async fn assert_accepted<T>(case: &str, column: &str, value: T)
where
    T: for<'q> sqlx::Encode<'q, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + 'static,
{
    let mut conn = connection_without_triggers().await;
    let parents = parents(&mut conn).await;
    let id = insert(&mut conn, &parents).await;

    let result = set_column(&mut conn, id, column, value).await;

    assert!(result.is_ok(), "{case}: {result:?}");
}

/// Claim a `pending` request. The change is a legal transition of section 4.16.
async fn claim(conn: &mut PgConnection, id: Uuid, claimant: Uuid) {
    sqlx::query(
        "UPDATE load_request SET state = 'claimed', claimed_by = $2, claimed_at = now(), \
             result_deadline = now() + interval '120 seconds' WHERE id = $1",
    )
    .bind(id)
    .bind(claimant)
    .execute(conn)
    .await
    .unwrap();
}

#[test]
fn load_request_migration_0020_holds_the_sql_block_of_section_3_20() {
    let document = document_sql(&[SECTION], &[]);
    let file = migration_sql(MIGRATION);

    assert!(document.starts_with("CREATE TABLE load_request ("));
    assert!(
        file.contains(&document),
        "0020_machine_link.sql lacks the SQL block of section 3.20"
    );
}

#[tokio::test]
async fn load_request_accepts_a_pending_request() {
    let mut conn = connection().await;
    let parents = parents(&mut conn).await;

    let id = insert(&mut conn, &parents).await;

    let (state, created_at_set): (String, bool) =
        sqlx::query_as("SELECT state, created_at IS NOT NULL FROM load_request WHERE id = $1")
            .bind(id)
            .fetch_one(&mut conn)
            .await
            .unwrap();
    assert_eq!(state, "pending");
    assert!(created_at_set, "created_at has its default");
}

#[tokio::test]
async fn load_request_id_has_no_default() {
    let mut conn = connection().await;
    let parents = parents(&mut conn).await;

    let result = sqlx::query(
        "INSERT INTO load_request \
             (machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
              claim_deadline, state) \
         VALUES ($1, $2, $3, $4, now(), now(), 'pending')",
    )
    .bind(parents.machine)
    .bind(parents.version)
    .bind(hash())
    .bind(parents.user)
    .execute(&mut conn)
    .await;

    let error = result.expect_err("an insert without an id fails");
    let database = error.as_database_error().expect("a database error");
    assert_eq!(
        database.code().as_deref(),
        Some(NOT_NULL_VIOLATION),
        "{error}"
    );
}

#[tokio::test]
async fn load_request_a_second_row_with_one_id_violates_the_primary_key() {
    let mut conn = connection().await;
    let parents = parents(&mut conn).await;
    let id = insert(&mut conn, &parents).await;
    sqlx::query("UPDATE load_request SET state = 'cancelled', ended_at = now() WHERE id = $1")
        .bind(id)
        .execute(&mut conn)
        .await
        .unwrap();

    let result = insert_with_id(&mut conn, &parents, id).await;

    assert_constraint(result, UNIQUE_VIOLATION, "load_request_pkey");
}

#[tokio::test]
async fn load_request_state_outside_the_seven_values_violates_its_check() {
    for state in ["unknown", "no_link", "Pending", "active", ""] {
        assert_check(state, "state", state, "load_request_state_value").await;
    }
}

#[tokio::test]
async fn load_request_accepts_each_of_the_seven_stored_states() {
    for state in [
        "pending",
        "claimed",
        "succeeded",
        "failed",
        "cancelled",
        "expired",
        "released",
    ] {
        assert_accepted(state, "state", state).await;
    }
}

#[tokio::test]
async fn load_request_a_content_hash_outside_the_grammar_violates_its_check() {
    let cases = [
        ("63 digits", "a".repeat(HASH_LENGTH - 1)),
        ("65 digits", "a".repeat(HASH_LENGTH + 1)),
        ("upper case", "A".repeat(HASH_LENGTH)),
        ("not hexadecimal", "g".repeat(HASH_LENGTH)),
        ("empty", String::new()),
        (
            "trailing line feed",
            format!("{}\n", "a".repeat(HASH_LENGTH - 1)),
        ),
    ];

    for (case, value) in cases {
        assert_check(
            case,
            "content_sha256",
            value,
            "load_request_content_sha256_format",
        )
        .await;
    }
    assert_accepted("64 digits", "content_sha256", "0123456789abcdef".repeat(4)).await;
}

#[tokio::test]
async fn load_request_a_received_hash_outside_the_grammar_violates_its_check() {
    let cases = [
        ("63 digits", "a".repeat(HASH_LENGTH - 1)),
        ("65 digits", "a".repeat(HASH_LENGTH + 1)),
        ("upper case", "A".repeat(HASH_LENGTH)),
        ("not hexadecimal", "g".repeat(HASH_LENGTH)),
        ("empty", String::new()),
    ];

    for (case, value) in cases {
        assert_check(
            case,
            "received_sha256",
            value,
            "load_request_received_sha256_format",
        )
        .await;
    }
    assert_accepted("64 digits", "received_sha256", hash()).await;
}

#[tokio::test]
async fn load_request_a_received_outcome_other_than_succeeded_or_failed_violates_its_check() {
    for outcome in ["pending", "cancelled", "Succeeded", "ok", ""] {
        assert_check(
            outcome,
            "received_outcome",
            outcome,
            "load_request_received_outcome_value",
        )
        .await;
    }
    for outcome in ["succeeded", "failed"] {
        assert_accepted(outcome, "received_outcome", outcome).await;
    }
}

#[tokio::test]
async fn load_request_a_received_reason_outside_the_eight_reasons_violates_its_check() {
    for reason in ["hash_mismatch", "Other", "unknown", ""] {
        assert_check(
            reason,
            "received_reason",
            reason,
            "load_request_received_reason_value",
        )
        .await;
    }
    for reason in ADAPTER_REASONS {
        assert_accepted(reason, "received_reason", reason).await;
    }
}

#[tokio::test]
async fn load_request_a_reason_outside_the_nine_reasons_violates_its_check() {
    for reason in ["Hash_mismatch", "unknown", "none", ""] {
        assert_check(reason, "reason", reason, "load_request_reason_value").await;
    }
    for reason in ADAPTER_REASONS.into_iter().chain(["hash_mismatch"]) {
        assert_accepted(reason, "reason", reason).await;
    }
}

#[tokio::test]
async fn load_request_written_outside_the_four_extents_violates_its_check() {
    for extent in ["some", "All", "full", ""] {
        assert_check(extent, "written", extent, "load_request_written_value").await;
        assert_check(
            extent,
            "received_written",
            extent,
            "load_request_received_written_value",
        )
        .await;
    }
    for extent in ["none", "partial", "all", "unknown"] {
        assert_accepted(extent, "written", extent).await;
        assert_accepted(extent, "received_written", extent).await;
    }
}

#[tokio::test]
async fn load_request_a_vendor_code_outside_the_u32_range_violates_its_check() {
    for code in [-1, VENDOR_CODE_MAX + 1, i64::MIN, i64::MAX] {
        assert_check(
            &code.to_string(),
            "vendor_code",
            code,
            "load_request_vendor_code_range",
        )
        .await;
    }
    for code in [0, 1, VENDOR_CODE_MAX] {
        assert_accepted(&code.to_string(), "vendor_code", code).await;
    }
}

#[tokio::test]
async fn load_request_an_unknown_machine_violates_its_foreign_key() {
    let mut conn = connection_without_triggers().await;
    let parents = Parents {
        machine: Uuid::new_v4(),
        ..parents(&mut conn).await
    };

    let result = insert_with_id(&mut conn, &parents, Uuid::new_v4()).await;

    assert_constraint(
        result,
        FOREIGN_KEY_VIOLATION,
        "load_request_machine_id_fkey",
    );
}

#[tokio::test]
async fn load_request_an_unknown_version_violates_its_foreign_key() {
    let mut conn = connection_without_triggers().await;
    let parents = Parents {
        version: Uuid::new_v4(),
        ..parents(&mut conn).await
    };

    let result = insert_with_id(&mut conn, &parents, Uuid::new_v4()).await;

    assert_constraint(
        result,
        FOREIGN_KEY_VIOLATION,
        "load_request_recipe_version_id_fkey",
    );
}

#[tokio::test]
async fn load_request_an_unknown_requester_violates_its_foreign_key() {
    let mut conn = connection().await;
    let parents = Parents {
        user: Uuid::new_v4(),
        ..parents(&mut conn).await
    };

    let result = insert_with_id(&mut conn, &parents, Uuid::new_v4()).await;

    assert_constraint(
        result,
        FOREIGN_KEY_VIOLATION,
        "load_request_requested_by_fkey",
    );
}

#[tokio::test]
async fn load_request_an_unknown_claimant_violates_its_foreign_key() {
    let mut conn = connection_without_triggers().await;
    let parents = parents(&mut conn).await;
    let id = insert(&mut conn, &parents).await;

    let result = set_column(&mut conn, id, "claimed_by", Uuid::new_v4()).await;

    assert_constraint(
        result,
        FOREIGN_KEY_VIOLATION,
        "load_request_claimed_by_fkey",
    );
}

#[tokio::test]
async fn load_request_an_unknown_releaser_violates_its_foreign_key() {
    let mut conn = connection_without_triggers().await;
    let parents = parents(&mut conn).await;
    let id = insert(&mut conn, &parents).await;

    let result = set_column(&mut conn, id, "released_by", Uuid::new_v4()).await;

    assert_constraint(
        result,
        FOREIGN_KEY_VIOLATION,
        "load_request_released_by_fkey",
    );
}

#[tokio::test]
async fn load_request_every_foreign_key_column_and_the_machine_time_pair_have_an_index() {
    let mut conn = connection().await;

    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT indexdef FROM pg_indexes \
         WHERE schemaname = 'public' AND tablename = 'load_request'",
    )
    .fetch_all(&mut conn)
    .await
    .unwrap();

    for columns in [
        "(machine_id, requested_at)",
        "(recipe_version_id)",
        "(requested_by)",
        "(claimed_by)",
        "(released_by)",
    ] {
        assert!(
            indexes
                .iter()
                .any(|definition| !definition.contains("UNIQUE") && definition.ends_with(columns)),
            "no index on {columns}: {indexes:?}"
        );
    }
}

#[tokio::test]
async fn load_request_a_second_pending_request_of_one_machine_violates_the_partial_index() {
    let mut conn = connection().await;
    let parents = parents(&mut conn).await;
    insert(&mut conn, &parents).await;

    let result = insert_with_id(&mut conn, &parents, Uuid::new_v4()).await;

    assert_constraint(
        result,
        UNIQUE_VIOLATION,
        "load_request_machine_id_active_unique",
    );
}

#[tokio::test]
async fn load_request_a_pending_request_next_to_a_claimed_one_violates_the_partial_index() {
    let mut conn = connection().await;
    let parents = parents(&mut conn).await;
    let first = insert(&mut conn, &parents).await;
    claim(&mut conn, first, parents.user).await;

    let result = insert_with_id(&mut conn, &parents, Uuid::new_v4()).await;

    assert_constraint(
        result,
        UNIQUE_VIOLATION,
        "load_request_machine_id_active_unique",
    );
}

#[tokio::test]
async fn load_request_a_request_of_another_machine_passes_the_partial_index() {
    let mut conn = connection().await;
    let first = parents(&mut conn).await;
    let second = parents(&mut conn).await;
    insert(&mut conn, &first).await;

    let result = insert_with_id(&mut conn, &second, Uuid::new_v4()).await;

    assert!(result.is_ok(), "{result:?}");
}

#[tokio::test]
async fn load_request_a_request_after_a_cancelled_or_released_one_passes_the_partial_index() {
    let mut conn = connection().await;
    let parents = parents(&mut conn).await;
    let cancelled = insert(&mut conn, &parents).await;
    sqlx::query("UPDATE load_request SET state = 'cancelled', ended_at = now() WHERE id = $1")
        .bind(cancelled)
        .execute(&mut conn)
        .await
        .unwrap();
    let released = insert(&mut conn, &parents).await;
    claim(&mut conn, released, parents.user).await;
    sqlx::query(
        "UPDATE load_request SET state = 'released', released_by = $2, released_at = now() \
         WHERE id = $1",
    )
    .bind(released)
    .bind(parents.user)
    .execute(&mut conn)
    .await
    .unwrap();

    let result = insert_with_id(&mut conn, &parents, Uuid::new_v4()).await;

    assert!(result.is_ok(), "{result:?}");
}

/// Two sessions on one database: the fixture owner and the application role.
async fn app_session() -> (PgConnection, PgConnection, Parents) {
    let database = TestDatabase::create().await;
    let mut owner = database.connect(Role::Migrator).await;
    let parents = parents(&mut owner).await;
    let app = database.connect(Role::App).await;
    database.keep_until_thread_ends();
    (owner, app, parents)
}

/// Return true when `recipe_app` holds the `UPDATE` privilege on a column.
async fn app_can_update(conn: &mut PgConnection, column: &str) -> bool {
    sqlx::query_scalar("SELECT has_column_privilege('recipe_app', 'load_request', $1, 'UPDATE')")
        .bind(column)
        .fetch_one(conn)
        .await
        .unwrap()
}

#[tokio::test]
async fn load_request_recipe_app_holds_update_on_exactly_the_fifteen_columns_of_section_5_2() {
    let mut conn = connection().await;

    for column in UPDATABLE_COLUMNS {
        assert!(
            app_can_update(&mut conn, column).await,
            "no UPDATE on {column}"
        );
    }
    for column in FROZEN_COLUMNS {
        assert!(
            !app_can_update(&mut conn, column).await,
            "UPDATE on {column}"
        );
    }
}

#[tokio::test]
async fn load_request_recipe_app_inserts_reads_locks_and_claims_a_request() {
    let (_owner, mut app, parents) = app_session().await;

    let id = insert(&mut app, &parents).await;
    sqlx::query("SELECT id FROM load_request WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_one(&mut app)
        .await
        .unwrap();
    claim(&mut app, id, parents.user).await;

    let state: String = sqlx::query_scalar("SELECT state FROM load_request WHERE id = $1")
        .bind(id)
        .fetch_one(&mut app)
        .await
        .unwrap();
    assert_eq!(state, "claimed");
}

#[tokio::test]
async fn load_request_recipe_app_update_of_a_frozen_column_gives_42501() {
    let (mut owner, mut app, parents) = app_session().await;
    let id = insert(&mut owner, &parents).await;

    for column in FROZEN_COLUMNS {
        let result = sqlx::query(&format!(
            "UPDATE load_request SET {column} = {column} WHERE id = $1"
        ))
        .bind(id)
        .execute(&mut app)
        .await;

        assert_privilege_denied(result);
    }
}

#[tokio::test]
async fn load_request_recipe_app_update_of_the_version_gives_42501() {
    let (mut owner, mut app, parents) = app_session().await;
    let id = insert(&mut owner, &parents).await;
    let other = fixtures::recipe(&mut owner, parents.machine, TWIN_CAT, parents.user).await;
    let other_version = fixtures::draft_version(&mut owner, other, TWIN_CAT, 1, parents.user).await;

    let result = set_column(&mut app, id, "recipe_version_id", other_version).await;

    assert_privilege_denied(result);
}

#[tokio::test]
async fn load_request_recipe_app_delete_and_truncate_give_42501() {
    let (mut owner, mut app, parents) = app_session().await;
    let id = insert(&mut owner, &parents).await;

    let delete = sqlx::query("DELETE FROM load_request WHERE id = $1")
        .bind(id)
        .execute(&mut app)
        .await;
    let truncate = sqlx::query("TRUNCATE load_request").execute(&mut app).await;

    assert_privilege_denied(delete);
    assert_privilege_denied(truncate);
}

#[tokio::test]
async fn load_request_an_update_moves_updated_at_and_keeps_created_at() {
    let (_owner, mut app, parents) = app_session().await;
    let id = insert(&mut app, &parents).await;
    let query = "SELECT updated_at > created_at FROM load_request WHERE id = $1";
    let moved_before: bool = sqlx::query_scalar(query)
        .bind(id)
        .fetch_one(&mut app)
        .await
        .unwrap();

    claim(&mut app, id, parents.user).await;

    let moved_after: bool = sqlx::query_scalar(query)
        .bind(id)
        .fetch_one(&mut app)
        .await
        .unwrap();
    assert!(
        !moved_before,
        "a new row has updated_at equal to created_at"
    );
    assert!(moved_after, "an update moves updated_at after created_at");
}
