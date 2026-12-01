//! The migrator (design D10, ADR-0031).
//!
//! The migrator solves two problems. Two migrators must not run at the same time, and a lock wait
//! of a migration must not hang the deployment. `sqlx` takes an advisory lock. A session
//! `lock_timeout` ends each wait, and the retry loop starts the migration again.
//!
//! A third problem is a concurrent index that a failed attempt left INVALID, or a valid index
//! with no row in `_sqlx_migrations`. The repair step drops such an index before each run
//! (ADR-0233).

#[cfg(feature = "test-support")]
use std::path::Path;

use recipe_app::error::StorageError;
use sqlx::migrate::{Migrate as _, MigrateError, Migrator};
use sqlx::{ConnectOptions as _, Connection as _, PgConnection};

use crate::error::{is_lock_timeout, map_error};
use crate::options::connect_options;
use crate::settings::{Connection, MigrateSettings};

/// Apply the migrations of the directory `migrations/` that this crate embeds.
///
/// Each attempt opens one new connection without a pool and sets `lock_timeout` on it.
/// A server that does not answer within `connect_timeout` ends the attempt without a retry.
/// An attempt that fails with SQLSTATE `55P03` closes its connection. The function then waits
/// `retry_pause` and tries again, at most `retries` times. A migration that it applied before
/// stays applied. The last failure maps to `StorageError`: `E-DB-001` for a lock timeout.
///
/// # Errors
///
/// Returns `StorageError::Deadlock` when the last attempt ends in a lock timeout,
/// `StorageError::Unavailable` when the server does not answer, and `StorageError::Other`
/// for every other failure.
pub async fn migrate(target: &Connection, settings: &MigrateSettings) -> Result<(), StorageError> {
    run_with_retries(target, settings, &EMBEDDED).await
}

/// The index of each `-- no-transaction` migration file, as a pair of the version of the file
/// and the name of the index in schema `public` (ADR-0233 (a)).
///
/// A test keeps the list equal to the files. A new `-- no-transaction` file adds its pair here.
const CONCURRENT_INDEXES: &[(i64, &str)] = &[(23, "parameter_plc_symbol_ci_unique")];

/// The migrations of the directory `migrations/`, embedded at build time.
static EMBEDDED: Migrator = sqlx::migrate!("../../migrations");

/// Return the embedded migrations. The readiness probe compares them with the database
/// (ADR-0059). The caller reads the list and never runs it.
pub(crate) fn embedded() -> &'static Migrator {
    &EMBEDDED
}

/// Apply the migration files of a directory that the program reads at run time.
///
/// The storage tests use it to run the retry loop with small migrations. It has the same rules
/// and the same errors as [`migrate`]. The feature `test-support` enables it. It solves one
/// problem: a production build must not offer a way to run migration files from any directory.
///
/// # Errors
///
/// See [`migrate`]. A directory that cannot be read gives `StorageError::Other`.
#[cfg(feature = "test-support")]
pub async fn migrate_from_directory(
    target: &Connection,
    settings: &MigrateSettings,
    directory: &Path,
) -> Result<(), StorageError> {
    let migrator = Migrator::new(directory)
        .await
        .map_err(|error| Failure::Migrate(error).into_storage_error())?;
    run_with_retries(target, settings, &migrator).await
}

/// The failure of one attempt.
enum Failure {
    /// The attempt could not open the connection or set the timeout.
    Connect(sqlx::Error),
    /// The server did not answer within `migrate.connect_timeout`.
    ConnectTimeout,
    /// The migration run failed.
    Migrate(MigrateError),
}

impl Failure {
    /// Return the driver error inside the failure, when there is one.
    fn driver_error(&self) -> Option<&sqlx::Error> {
        match self {
            Self::Connect(error)
            | Self::Migrate(
                MigrateError::Execute(error) | MigrateError::ExecuteMigration(error, _),
            ) => Some(error),
            Self::ConnectTimeout | Self::Migrate(_) => None,
        }
    }

    fn is_lock_timeout(&self) -> bool {
        self.driver_error().is_some_and(is_lock_timeout)
    }

    fn into_storage_error(self) -> StorageError {
        match self {
            Self::Connect(error)
            | Self::Migrate(
                MigrateError::Execute(error) | MigrateError::ExecuteMigration(error, _),
            ) => map_error(error),
            Self::ConnectTimeout => StorageError::Unavailable,
            Self::Migrate(other) => StorageError::Other {
                sqlstate: None,
                source: Box::new(other),
            },
        }
    }
}

async fn run_with_retries(
    target: &Connection,
    settings: &MigrateSettings,
    migrator: &Migrator,
) -> Result<(), StorageError> {
    let mut retries_left = settings.retries;
    loop {
        let failure = match attempt(target, settings, migrator).await {
            Ok(()) => return Ok(()),
            Err(failure) => failure,
        };
        match retries_left.checked_sub(1) {
            Some(left) if failure.is_lock_timeout() => {
                retries_left = left;
                tokio::time::sleep(settings.retry_pause).await;
            }
            _ => return Err(failure.into_storage_error()),
        }
    }
}

/// Run the migrations once on a new connection. The connection closes in every case.
///
/// `sqlx` 0.8.6 does not release its advisory lock after a failed migration. A new connection
/// for each attempt therefore frees the lock for the next attempt.
async fn attempt(
    target: &Connection,
    settings: &MigrateSettings,
    migrator: &Migrator,
) -> Result<(), Failure> {
    let mut connection = open(target, settings).await?;
    let result = repair_then_run(&mut connection, migrator)
        .await
        .map_err(Failure::Migrate);
    // The result matters. A failed close of a finished connection changes nothing.
    let _ = connection.close().await;
    result
}

/// Run the repair step and then the migrations on one connection.
async fn repair_then_run(
    connection: &mut PgConnection,
    migrator: &Migrator,
) -> Result<(), MigrateError> {
    drop_leftover_concurrent_indexes(connection).await?;
    migrator.run(connection).await
}

/// Drop each listed concurrent index that a failed attempt left behind (ADR-0233).
///
/// `CREATE INDEX CONCURRENTLY` can leave an INVALID index, and a stop before the record of `sqlx`
/// leaves a VALID index with no record. In both cases the next run of the file stops on `42P07`.
/// The step holds the advisory lock of `sqlx`, so no other migrator can run a build that the step
/// could drop. `Migrator::run` takes the same lock again, and the two levels stack.
async fn drop_leftover_concurrent_indexes(
    connection: &mut PgConnection,
) -> Result<(), MigrateError> {
    connection.lock().await?;
    for &(version, name) in CONCURRENT_INDEXES {
        if is_leftover(connection, version, name).await? {
            // The name is a literal of `CONCURRENT_INDEXES`, never input.
            let statement = format!("DROP INDEX CONCURRENTLY IF EXISTS public.{name}");
            sqlx::query(&statement).execute(&mut *connection).await?;
        }
    }
    Ok(())
}

/// Tell whether the index exists and is INVALID or has no successful record of its version.
///
/// The step reads `_sqlx_migrations` only for an existing VALID index. A database that has no
/// such table has no record, so the index counts as a leftover.
async fn is_leftover(
    connection: &mut PgConnection,
    version: i64,
    name: &str,
) -> Result<bool, sqlx::Error> {
    let is_valid: Option<bool> = sqlx::query_scalar(
        "SELECT i.indisvalid FROM pg_index i \
         JOIN pg_class c ON c.oid = i.indexrelid \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = 'public' AND c.relname = $1",
    )
    .bind(name)
    .fetch_optional(&mut *connection)
    .await?;
    match is_valid {
        None => Ok(false),
        Some(false) => Ok(true),
        Some(true) => Ok(!is_recorded(connection, version).await?),
    }
}

/// Tell whether `_sqlx_migrations` holds a successful row of the version.
async fn is_recorded(connection: &mut PgConnection, version: i64) -> Result<bool, sqlx::Error> {
    let has_table: bool =
        sqlx::query_scalar("SELECT to_regclass('public._sqlx_migrations') IS NOT NULL")
            .fetch_one(&mut *connection)
            .await?;
    if !has_table {
        return Ok(false);
    }
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM _sqlx_migrations WHERE version = $1 AND success)",
    )
    .bind(version)
    .fetch_one(&mut *connection)
    .await
}

/// Open the dedicated connection and set `lock_timeout` for the whole session.
///
/// A server that accepts the TCP connection and never answers would hold the migrator for ever.
/// `connect_timeout` ends that wait (ADR-0069 (d)).
async fn open(target: &Connection, settings: &MigrateSettings) -> Result<PgConnection, Failure> {
    let mut connection =
        tokio::time::timeout(settings.connect_timeout, connect_options(target).connect())
            .await
            .map_err(|_elapsed| Failure::ConnectTimeout)?
            .map_err(Failure::Connect)?;
    let timeout = format!("{}ms", settings.lock_timeout.as_millis());
    sqlx::query("SELECT set_config('lock_timeout', $1, false)")
        .bind(timeout)
        .execute(&mut connection)
        .await
        .map_err(Failure::Connect)?;
    Ok(connection)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::CONCURRENT_INDEXES;

    const NO_TRANSACTION: &str = "-- no-transaction";

    /// The pair of version and index name of each `-- no-transaction` file of `migrations/`.
    fn indexes_of_files() -> Vec<(i64, String)> {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations");
        let mut pairs = Vec::new();
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            if text.lines().next() != Some(NO_TRANSACTION) {
                continue;
            }
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            let version: i64 = file.split('_').next().unwrap().parse().unwrap();
            assert!(
                text.contains("INDEX CONCURRENTLY"),
                "{file} builds no concurrent index"
            );
            let name = text
                .split_whitespace()
                .skip_while(|word| *word != "CONCURRENTLY")
                .nth(1)
                .expect("an index name after CONCURRENTLY");
            pairs.push((version, name.to_owned()));
        }
        pairs.sort();
        pairs
    }

    #[test]
    fn concurrent_indexes_equal_the_no_transaction_files_of_migrations() {
        let listed: Vec<(i64, String)> = CONCURRENT_INDEXES
            .iter()
            .map(|&(version, name)| (version, name.to_owned()))
            .collect();

        assert_eq!(listed, indexes_of_files());
    }
}
