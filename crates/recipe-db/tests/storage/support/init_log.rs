//! The server log of a fresh container that logs every statement (ADR-0123, design D1).
//!
//! The container has its own label value, so the cleanup of the harness never removes it.
//! The harness container migrates its template database once per binary and cannot serve here.

use std::fs::{File, OpenOptions};
use std::path::PathBuf;

use sqlx::ConnectOptions as _;

use super::container::{
    LOG_EVERY_STATEMENT, LOG_LABEL_VALUE, Role, start_container, wait_for_login,
};
use super::container::{remove_old_containers, sweep_stale_owner_locks};
use super::session::options;

/// What the log test reads from the container after the init ended.
#[derive(Debug)]
pub struct InitLog {
    /// The names of the roles from the list that exist in `pg_roles`, sorted.
    pub roles: Vec<String>,
    /// The stdout and the stderr of the container as text.
    pub text: String,
    /// The stdout of the container only. The temporary server of the init writes its log there.
    pub init_text: String,
}

/// The five roles that `01-roles.sh` and the image create.
pub fn expected_roles() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Role::WITH_SECRET_FILE
        .iter()
        .map(|role| role.name())
        .collect();
    names.push(Role::Superuser.name());
    names.sort_unstable();
    names
}

/// The name of the lock file in the temporary directory. All test processes of the host share it.
const GUARD_FILE_NAME: &str = "recipe-db-init-log.lock";

/// An OS file lock that lets one test process at a time own the init-log container.
///
/// The owner label of each container already protects the container of a live test process from
/// the cleanup in `read_init_log`. This lock only lets one process at a time run the init-log
/// container. The OS frees the lock when its holder dies, so a killed run never blocks the next
/// run.
#[derive(Debug)]
struct InitLogGuard {
    _file: File,
}

impl InitLogGuard {
    /// Wait for the guard on the shared lock file.
    async fn acquire() -> Result<Self, String> {
        Self::acquire_at(std::env::temp_dir().join(GUARD_FILE_NAME)).await
    }

    /// Wait for the guard on one lock file. The wait runs in `spawn_blocking`.
    async fn acquire_at(path: PathBuf) -> Result<Self, String> {
        tokio::task::spawn_blocking(move || {
            let file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&path)
                .map_err(|error| {
                    format!("Cannot open the lock file {}: {error}", path.display())
                })?;
            file.lock()
                .map_err(|error| format!("Cannot lock the file {}: {error}", path.display()))?;
            Ok(Self { _file: file })
        })
        .await
        .map_err(|error| format!("The lock task failed: {error}"))?
    }
}

/// Start a fresh container, wait until the init ends, and read its log.
///
/// The call removes the container before it returns, also when a step fails. A guard on a lock
/// file keeps other test processes out until then.
pub async fn read_init_log() -> Result<InitLog, String> {
    let _guard = InitLogGuard::acquire().await?;
    remove_old_containers(LOG_LABEL_VALUE);
    sweep_stale_owner_locks();
    let (server, container) = start_container(LOG_LABEL_VALUE, &LOG_EVERY_STATEMENT).await?;
    let outcome = async {
        // The temporary server of the init accepts no TCP login, so this login proves that the
        // init scripts are done.
        wait_for_login(&server, &container).await?;
        let mut admin = options(&server, Role::Superuser, "postgres")
            .connect()
            .await
            .map_err(|error| format!("The superuser cannot connect: {error}"))?;
        let roles: Vec<String> =
            sqlx::query_scalar("SELECT rolname FROM pg_roles WHERE rolname = ANY($1) ORDER BY 1")
                .bind(expected_roles())
                .fetch_all(&mut admin)
                .await
                .map_err(|error| format!("Cannot read pg_roles: {error}"))?;
        // The temporary server of the init writes its log to the stdout of the container. The
        // final server writes it to the stderr. The text holds both streams.
        let stdout = container
            .stdout_to_vec()
            .await
            .map_err(|error| format!("Cannot read the stdout of the container: {error}"))?;
        let stderr = container
            .stderr_to_vec()
            .await
            .map_err(|error| format!("Cannot read the stderr of the container: {error}"))?;
        let init_text = String::from_utf8_lossy(&stdout).into_owned();
        Ok(InitLog {
            roles,
            text: format!(
                "{init_text}
{}",
                String::from_utf8_lossy(&stderr)
            ),
            init_text,
        })
    }
    .await;
    // A failed removal leaves a container with the label. The next run removes it.
    let _ = container.rm().await;
    outcome
}

#[cfg(test)]
mod tests {
    use std::fs::{File, TryLockError};

    use super::*;

    const RETRIES: u32 = 50;
    const RETRY_PAUSE: std::time::Duration = std::time::Duration::from_millis(100);

    #[tokio::test]
    async fn a_second_holder_of_the_init_log_guard_is_refused_until_the_first_drops() {
        let path = std::env::temp_dir().join(format!(
            "recipe-db-init-log-guard-test-{}.lock",
            std::process::id()
        ));
        let guard = InitLogGuard::acquire_at(path.clone())
            .await
            .expect("the first holder takes the guard");

        let other = File::open(&path).expect("the lock file exists");
        assert!(
            matches!(other.try_lock(), Err(TryLockError::WouldBlock)),
            "a second holder must wait while the guard lives"
        );

        drop(guard);
        // A parallel test may hold a forked child with the descriptor until its `exec`, so the
        // lock stays held for a moment after the drop. The test tries the lock again.
        let mut freed = false;
        for _ in 0..RETRIES {
            if other.try_lock().is_ok() {
                freed = true;
                break;
            }
            tokio::time::sleep(RETRY_PAUSE).await;
        }
        assert!(freed, "the lock stays held after the guard drops");
        drop(other);
        let _ = std::fs::remove_file(&path);
    }
}
