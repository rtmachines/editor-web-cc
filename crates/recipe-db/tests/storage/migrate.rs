//! Tests of the baseline requirement "Migrator lock and retries" and of the template databases.

use std::time::{Duration, Instant};

use recipe_app::error::{LockFailure, StorageError};
use recipe_db::settings::{Connection, MigrateSettings, Password};
use recipe_db::{migrate, migrate_from_directory};
use recipe_domain::error_codes::ErrorCode;
use sqlx::migrate::Migrate as _;
use sqlx::{Connection as _, PgConnection};

use crate::support::{Role, TempMigrations, TestDatabase, connect, server};

const CREATE_TARGET: &str = "CREATE TABLE lock_target (id INTEGER PRIMARY KEY)";
const LOCK_TARGET: &str = "LOCK TABLE lock_target IN ACCESS EXCLUSIVE MODE";
/// The time above the connect timeout after which the test stops the migrator and fails. It only
/// guards against a hang.
const CONNECT_SLACK: Duration = Duration::from_secs(30);
/// A migration that waits for the lock of `lock_target`.
const TOUCH_MIGRATION: [(&str, &str); 1] =
    [("0001_touch.sql", "INSERT INTO lock_target (id) VALUES (1);")];

fn settings(lock_ms: u64, retries: u32, pause_ms: u64) -> MigrateSettings {
    MigrateSettings {
        lock_timeout: Duration::from_millis(lock_ms),
        retries,
        retry_pause: Duration::from_millis(pause_ms),
        connect_timeout: MigrateSettings::default().connect_timeout,
    }
}

/// The template carries the history of the real migrations. A test migration directory has other
/// files, so the history goes away and the test starts with a clean migrator.
const DROP_HISTORY: &str = "DROP TABLE _sqlx_migrations";

async fn database_with_target() -> TestDatabase {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;
    sqlx::query(DROP_HISTORY).execute(&mut conn).await.unwrap();
    sqlx::query(CREATE_TARGET).execute(&mut conn).await.unwrap();
    database
}

/// Open a transaction that holds an `ACCESS EXCLUSIVE` lock on `lock_target`.
async fn hold_lock(database: &TestDatabase) -> PgConnection {
    let mut holder = database.connect(Role::Migrator).await;
    sqlx::query("BEGIN").execute(&mut holder).await.unwrap();
    sqlx::query(LOCK_TARGET).execute(&mut holder).await.unwrap();
    holder
}

async fn rows_in_target(database: &TestDatabase) -> i64 {
    let mut conn = database.connect(Role::Migrator).await;
    sqlx::query_scalar("SELECT count(*) FROM lock_target")
        .fetch_one(&mut conn)
        .await
        .unwrap()
}

async fn migrator_sessions(database: &TestDatabase) -> i64 {
    let mut admin = connect(server(), Role::Superuser, "postgres").await;
    sqlx::query_scalar(
        "SELECT count(*) FROM pg_stat_activity WHERE datname = $1 AND usename = 'recipe_migrator'",
    )
    .bind(database.name())
    .fetch_one(&mut admin)
    .await
    .unwrap()
}

#[tokio::test]
async fn migrate_applies_the_files_of_a_directory_once() {
    let database = database_with_target().await;
    let files = TempMigrations::new(&TOUCH_MIGRATION);
    let target = database.target(Role::Migrator);

    migrate_from_directory(&target, &MigrateSettings::default(), files.path())
        .await
        .unwrap();
    migrate_from_directory(&target, &MigrateSettings::default(), files.path())
        .await
        .unwrap();

    assert_eq!(rows_in_target(&database).await, 1);
}

#[tokio::test]
async fn migrate_maps_a_held_table_lock_to_e_db_001_when_no_retry_remains() {
    let database = database_with_target().await;
    let mut holder = hold_lock(&database).await;
    let files = TempMigrations::new(&TOUCH_MIGRATION);

    let error = migrate_from_directory(
        &database.target(Role::Migrator),
        &settings(150, 0, 50),
        files.path(),
    )
    .await
    .unwrap_err();

    assert!(
        matches!(
            error,
            StorageError::Deadlock {
                cause: LockFailure::LockTimeout
            }
        ),
        "{error:?}"
    );
    assert_eq!(error.code(), ErrorCode::DB_001);
    sqlx::query("COMMIT").execute(&mut holder).await.unwrap();
    assert_eq!(rows_in_target(&database).await, 0);
}

#[tokio::test]
async fn migrate_succeeds_on_a_new_connection_after_the_lock_is_released() {
    let database = database_with_target().await;
    let mut holder = hold_lock(&database).await;
    let release = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(700)).await;
        sqlx::query("COMMIT").execute(&mut holder).await.unwrap();
    });
    let files = TempMigrations::new(&TOUCH_MIGRATION);
    let started = Instant::now();

    migrate_from_directory(
        &database.target(Role::Migrator),
        &settings(200, 20, 100),
        files.path(),
    )
    .await
    .unwrap();

    release.await.unwrap();
    assert!(started.elapsed() >= Duration::from_millis(600));
    assert_eq!(rows_in_target(&database).await, 1);
}

#[tokio::test]
async fn migrate_gives_e_db_001_after_the_last_retry_and_closes_its_connections() {
    let database = database_with_target().await;
    let mut holder = hold_lock(&database).await;
    let sessions_before = migrator_sessions(&database).await;
    let files = TempMigrations::new(&TOUCH_MIGRATION);
    let started = Instant::now();

    let error = migrate_from_directory(
        &database.target(Role::Migrator),
        &settings(100, 2, 50),
        files.path(),
    )
    .await
    .unwrap_err();

    // Three attempts wait 100 ms each. Two pauses of 50 ms separate them.
    assert!(started.elapsed() >= Duration::from_millis(390));
    assert_eq!(error.code(), ErrorCode::DB_001);
    assert_eq!(migrator_sessions(&database).await, sessions_before);
    sqlx::query("COMMIT").execute(&mut holder).await.unwrap();
    assert_eq!(rows_in_target(&database).await, 0);
}

/// The migration counts its attempts in a sequence, because a sequence keeps its value after a
/// rollback. The schema name is needed, because the migrator can have a schema of its own role
/// first in its path.
const ATTEMPT_COUNTER: &str = "CREATE SEQUENCE public.migrate_attempts; \
     GRANT USAGE ON SEQUENCE public.migrate_attempts TO recipe_migrator;";
const BROKEN_MIGRATION: [(&str, &str); 1] = [(
    "0001_broken.sql",
    "SELECT nextval('public.migrate_attempts'); SELECT * FROM no_such_table;",
)];
/// The `SQLSTATE` `undefined_table` of the broken migration.
const UNDEFINED_TABLE: &str = "42P01";
/// A guard against a hang only. The test checks the number of attempts, not the time.
const HANG_GUARD: Duration = Duration::from_secs(30);

#[tokio::test]
async fn migrate_does_not_retry_an_error_that_is_not_a_lock_timeout() {
    let database = database_with_target().await;
    let mut admin = connect(server(), Role::Superuser, database.name()).await;
    sqlx::raw_sql(ATTEMPT_COUNTER)
        .execute(&mut admin)
        .await
        .unwrap();
    let files = TempMigrations::new(&BROKEN_MIGRATION);

    let result = tokio::time::timeout(
        HANG_GUARD,
        migrate_from_directory(
            &database.target(Role::Migrator),
            &settings(100, 10, 50),
            files.path(),
        ),
    )
    .await;

    let error = result
        .expect("the migrator did not end within the hang guard")
        .unwrap_err();
    let attempts: i64 = sqlx::query_scalar(
        "SELECT CASE WHEN is_called THEN last_value ELSE 0 END FROM public.migrate_attempts",
    )
    .fetch_one(&mut admin)
    .await
    .unwrap();
    assert!(
        matches!(
            &error,
            StorageError::Other { sqlstate: Some(state), .. } if state == UNDEFINED_TABLE
        ),
        "{error:?}"
    );
    assert_eq!(attempts, 1);
}

/// A listener that never accepts: the handshake of TCP completes in the backlog, and no
/// PostgreSQL answer ever comes. The wait ends only through the connect timeout.
#[tokio::test]
async fn migrate_gives_unavailable_when_the_server_does_not_answer_within_the_connect_timeout() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let target = Connection {
        host: "127.0.0.1".to_owned(),
        port: listener.local_addr().unwrap().port(),
        database: "recipe".to_owned(),
        user: "recipe_migrator".to_owned(),
        password: Password::from("not-a-real-secret".to_owned()),
    };
    let connect_timeout = Duration::from_millis(300);
    let settings = MigrateSettings {
        connect_timeout,
        ..MigrateSettings::default()
    };
    let outer_bound = connect_timeout.checked_add(CONNECT_SLACK).unwrap();
    let started = Instant::now();

    let result = tokio::time::timeout(outer_bound, migrate(&target, &settings)).await;

    let elapsed = started.elapsed();
    let error = result
        .expect("the connect timeout did not end the wait of the migrator")
        .unwrap_err();
    assert!(matches!(error, StorageError::Unavailable), "{error:?}");
    assert_eq!(error.code(), ErrorCode::DB_005);
    assert!(elapsed >= connect_timeout, "{elapsed:?}");
    // The hang guard above allows for a slow CI host. This bound proves that the migrator uses
    // the configured timeout and not the default.
    let default_timeout = MigrateSettings::default().connect_timeout;
    assert!(elapsed < default_timeout, "{elapsed:?}");
    drop(listener);
}

#[tokio::test]
async fn a_new_test_database_belongs_to_the_migrator_and_accepts_its_tables() {
    let database = TestDatabase::create().await;
    let mut admin = connect(server(), Role::Superuser, "postgres").await;

    let owner: String =
        sqlx::query_scalar("SELECT pg_get_userbyid(datdba) FROM pg_database WHERE datname = $1")
            .bind(database.name())
            .fetch_one(&mut admin)
            .await
            .unwrap();
    let mut migrator = database.connect(Role::Migrator).await;
    sqlx::query("CREATE TABLE probe (id INTEGER)")
        .execute(&mut migrator)
        .await
        .unwrap();
    let has_history: bool =
        sqlx::query_scalar("SELECT to_regclass('public._sqlx_migrations') IS NOT NULL")
            .fetch_one(&mut migrator)
            .await
            .unwrap();

    assert_eq!(owner, "recipe_migrator");
    assert!(has_history, "the template carries the migration table");
}

#[tokio::test]
async fn a_new_test_database_repeats_the_connect_grants_of_the_init_script() {
    let database = TestDatabase::create().await;
    let mut admin = connect(server(), Role::Superuser, "postgres").await;

    for (role, expected) in [
        (Role::Migrator, true),
        (Role::App, true),
        (Role::Backup, true),
        (Role::Replicator, false),
    ] {
        let allowed: bool = sqlx::query_scalar("SELECT has_database_privilege($1, $2, 'CONNECT')")
            .bind(role.name())
            .bind(database.name())
            .fetch_one(&mut admin)
            .await
            .unwrap();
        assert_eq!(allowed, expected, "CONNECT of {}", role.name());
    }
    let public_temporary: bool =
        sqlx::query_scalar("SELECT has_database_privilege('recipe_replicator', $1, 'TEMPORARY')")
            .bind(database.name())
            .fetch_one(&mut admin)
            .await
            .unwrap();
    assert!(!public_temporary);
}

/// Migration 0009 adds the two checks of the role `export_client` as `NOT VALID`. Migration 0010
/// validates them (`data-model.md` section 3.5).
#[tokio::test]
async fn the_export_client_checks_of_app_user_are_validated_after_migrate() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;

    let rows: Vec<(String, bool)> = sqlx::query_as(
        "SELECT conname::text, convalidated FROM pg_constraint \
         WHERE conrelid = 'public.app_user'::regclass \
           AND conname IN ('app_user_role_value', 'app_user_export_client_password') \
         ORDER BY conname",
    )
    .fetch_all(&mut conn)
    .await
    .unwrap();

    assert_eq!(
        rows,
        vec![
            ("app_user_export_client_password".to_owned(), true),
            ("app_user_role_value".to_owned(), true),
        ]
    );
}

const SYMBOL_INDEX: &str = "parameter_plc_symbol_ci_unique";
const SYMBOL_VERSION: i64 = 23;

/// The state of the symbol index: `Some(indisvalid)`, or `None` when the index does not exist.
async fn symbol_index_validity(conn: &mut PgConnection) -> Option<bool> {
    sqlx::query_scalar(
        "SELECT i.indisvalid FROM pg_index i JOIN pg_class c ON c.oid = i.indexrelid \
         WHERE c.relname = $1",
    )
    .bind(SYMBOL_INDEX)
    .fetch_optional(conn)
    .await
    .unwrap()
}

async fn symbol_index_oid(conn: &mut PgConnection) -> i64 {
    sqlx::query_scalar("SELECT c.oid::bigint FROM pg_class c WHERE c.relname = $1")
        .bind(SYMBOL_INDEX)
        .fetch_one(conn)
        .await
        .unwrap()
}

async fn is_recorded(conn: &mut PgConnection, version: i64) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM _sqlx_migrations WHERE version = $1 AND success)",
    )
    .bind(version)
    .fetch_one(conn)
    .await
    .unwrap()
}

/// Remove the index and the record of the migration 0023, as if the file had not run.
async fn forget_symbol_migration(conn: &mut PgConnection) {
    sqlx::query(&format!("DROP INDEX {SYMBOL_INDEX}"))
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query("DELETE FROM _sqlx_migrations WHERE version = $1")
        .bind(SYMBOL_VERSION)
        .execute(conn)
        .await
        .unwrap();
}

#[tokio::test]
async fn migrate_builds_a_valid_symbol_index_on_an_empty_database() {
    let database = TestDatabase::create_empty().await;
    let mut conn = database.connect(Role::Migrator).await;

    migrate(
        &database.target(Role::Migrator),
        &MigrateSettings::default(),
    )
    .await
    .unwrap();

    assert_eq!(symbol_index_validity(&mut conn).await, Some(true));
    assert!(is_recorded(&mut conn, SYMBOL_VERSION).await);
}

/// Leave an INVALID symbol index and return the session that caused it.
///
/// A transaction that holds a write lock on `parameter` keeps `CREATE INDEX CONCURRENTLY` in its
/// wait phase. The lock timeout then ends the build and leaves an INVALID index. The returned
/// session still holds its lock. The caller commits it, or lets it keep blocking.
async fn leave_invalid_symbol_index(database: &TestDatabase) -> PgConnection {
    let mut conn = database.connect(Role::Migrator).await;
    forget_symbol_migration(&mut conn).await;
    let mut writer = database.connect(Role::Migrator).await;
    sqlx::query("BEGIN").execute(&mut writer).await.unwrap();
    sqlx::query("LOCK TABLE parameter IN ROW EXCLUSIVE MODE")
        .execute(&mut writer)
        .await
        .unwrap();

    let error = migrate(&database.target(Role::Migrator), &settings(200, 0, 50))
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::DB_001);
    assert_eq!(symbol_index_validity(&mut conn).await, Some(false));
    writer
}

#[tokio::test]
async fn migrate_repairs_an_invalid_symbol_index_after_a_lock_timeout() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;
    let mut writer = leave_invalid_symbol_index(&database).await;
    let target = database.target(Role::Migrator);

    sqlx::query("COMMIT").execute(&mut writer).await.unwrap();
    migrate(&target, &settings(200, 0, 50)).await.unwrap();

    assert_eq!(symbol_index_validity(&mut conn).await, Some(true));
    assert!(is_recorded(&mut conn, SYMBOL_VERSION).await);
}

/// The repair step holds the advisory lock of `sqlx` (ADR-0233 (c), (i)). Another migrator that
/// holds the lock may run a build, so the step must wait and must not drop the index.
#[tokio::test]
async fn migrate_does_not_drop_a_leftover_index_while_another_session_holds_the_migrator_lock() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;
    let mut writer = leave_invalid_symbol_index(&database).await;
    sqlx::query("COMMIT").execute(&mut writer).await.unwrap();
    let oid_before = symbol_index_oid(&mut conn).await;
    let mut other_migrator = database.connect(Role::Migrator).await;
    other_migrator.lock().await.unwrap();
    let target = database.target(Role::Migrator);

    let error = migrate(&target, &settings(200, 0, 50)).await.unwrap_err();

    assert_eq!(error.code(), ErrorCode::DB_001);
    assert_eq!(symbol_index_validity(&mut conn).await, Some(false));
    assert_eq!(symbol_index_oid(&mut conn).await, oid_before);
    other_migrator.close().await.unwrap();
    migrate(&target, &settings(200, 0, 50)).await.unwrap();
    assert_eq!(symbol_index_validity(&mut conn).await, Some(true));
    assert!(is_recorded(&mut conn, SYMBOL_VERSION).await);
}

/// A `55P03` of `DROP INDEX CONCURRENTLY` gets the retry of the loop (ADR-0233 (k)). The writer
/// blocks the drop of the INVALID index during the first attempts and commits later.
#[tokio::test]
async fn migrate_retries_when_the_drop_of_a_leftover_index_waits_for_a_lock() {
    const LOCK_TIMEOUT_MS: u64 = 300;
    const RELEASE_AFTER: Duration = Duration::from_millis(1_200);
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;
    let mut writer = leave_invalid_symbol_index(&database).await;
    let target = database.target(Role::Migrator);
    let release = tokio::spawn(async move {
        tokio::time::sleep(RELEASE_AFTER).await;
        sqlx::query("COMMIT").execute(&mut writer).await.unwrap();
    });
    let started = Instant::now();

    migrate(&target, &settings(LOCK_TIMEOUT_MS, 20, 100))
        .await
        .unwrap();

    release.await.unwrap();
    assert!(started.elapsed() >= Duration::from_millis(LOCK_TIMEOUT_MS));
    assert_eq!(symbol_index_validity(&mut conn).await, Some(true));
    assert!(is_recorded(&mut conn, SYMBOL_VERSION).await);
}

#[tokio::test]
async fn migrate_builds_the_symbol_index_again_when_its_record_is_missing() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;
    sqlx::query("DELETE FROM _sqlx_migrations WHERE version = $1")
        .bind(SYMBOL_VERSION)
        .execute(&mut conn)
        .await
        .unwrap();
    let oid_before = symbol_index_oid(&mut conn).await;

    migrate(
        &database.target(Role::Migrator),
        &MigrateSettings::default(),
    )
    .await
    .unwrap();

    assert_eq!(symbol_index_validity(&mut conn).await, Some(true));
    assert!(is_recorded(&mut conn, SYMBOL_VERSION).await);
    assert_ne!(symbol_index_oid(&mut conn).await, oid_before);
}

#[tokio::test]
async fn migrate_keeps_a_valid_recorded_symbol_index() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;
    let oid_before = symbol_index_oid(&mut conn).await;

    migrate(
        &database.target(Role::Migrator),
        &MigrateSettings::default(),
    )
    .await
    .unwrap();

    assert_eq!(symbol_index_oid(&mut conn).await, oid_before);
}

/// The migrator resolves `_sqlx_migrations` through `search_path`, as `sqlx` does. A schema named
/// like the role comes first in the default path. When it holds the table, the repair step
/// reads that table and keeps the recorded index (DB-08).
#[tokio::test]
async fn migrate_keeps_a_recorded_symbol_index_when_the_history_is_in_the_role_schema() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;
    sqlx::query("CREATE SCHEMA recipe_migrator")
        .execute(&mut conn)
        .await
        .unwrap();
    sqlx::query("ALTER TABLE public._sqlx_migrations SET SCHEMA recipe_migrator")
        .execute(&mut conn)
        .await
        .unwrap();
    let oid_before = symbol_index_oid(&mut conn).await;

    migrate(
        &database.target(Role::Migrator),
        &MigrateSettings::default(),
    )
    .await
    .unwrap();

    assert_eq!(symbol_index_validity(&mut conn).await, Some(true));
    assert_eq!(symbol_index_oid(&mut conn).await, oid_before);
}
