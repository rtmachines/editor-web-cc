//! The PostgreSQL container of the tests that run the built binary.
//!
//! The container is `postgres:16.15-bookworm` with `deploy/db/initdb/01-roles.sh`, the shared file
//! `deploy/db/cluster-access.sh`, and the four secret files, as the storage tests of `recipe-db`
//! start it. No shared test crate exists, so the tests of `recipe-server` include this file.
//! The tests cannot use `sqlx`, so they read the database with the `psql` of the container.

use std::collections::{BTreeMap, HashMap};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Once, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use testcontainers::bollard::models::{HostConfig, PortBinding};
use testcontainers::core::{ExecCommand, IntoContainerPort};
use testcontainers::runners::AsyncRunner;
use testcontainers::{ContainerAsync, CopyTargetOptions, GenericImage, ImageExt};

use super::cli::{CHILD_LIMIT, OUTPUT_LIMIT, run_bounded};
use super::temp::random_secret;

const IMAGE: &str = "postgres";
const IMAGE_TAG: &str = "16.15-bookworm";
const POSTGRES_PORT: u16 = 5432;
const LABEL_KEY: &str = "org.recipe-editor.server-tests";
/// The label that names the lock file of the process that owns a container.
const OWNER_LABEL_KEY: &str = "org.recipe-editor.test-owner";
const COMPOSE_SUBNET: &str = "172.28.0.0/16";
const INITDB_ARGS: &str = "--data-checksums --lc-collate=C --lc-ctype=C.UTF-8";
const INIT_SCRIPT_SOURCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../deploy/db/initdb/01-roles.sh"
);
const INIT_SCRIPT_TARGET: &str = "/docker-entrypoint-initdb.d/01-roles.sh";
/// The shared client rules of the cluster. The image mounts them outside the initdb directory,
/// so the entrypoint never runs them (ADR-0103 (l)).
const CLUSTER_ACCESS_SOURCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../deploy/db/cluster-access.sh"
);
const CLUSTER_ACCESS_TARGET: &str = "/etc/recipe-db/cluster-access.sh";
/// The test-only init script of the storage harness of `recipe-db` (ADR-0069 (u)). The test
/// connects from the Docker host, and `01-roles.sh` admits only the Compose subnet.
const TEST_HOSTS_SOURCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../recipe-db/tests/storage/support/02-test-hosts.sh"
);
const TEST_HOSTS_TARGET: &str = "/docker-entrypoint-initdb.d/02-test-hosts.sh";
const EXECUTABLE_MODE: u32 = 0o755;
/// The container secret files stay world-readable. The container user id differs from the host
/// user id, so a mode of `0o600` would lock the PostgreSQL user out. The files hold test values.
const SECRET_MODE: u32 = 0o644;
const STARTUP_TIMEOUT: Duration = Duration::from_secs(120);
const READY_ATTEMPTS: u32 = 240;
const READY_PAUSE: Duration = Duration::from_millis(500);
/// The password of the migrator role.
pub const MIGRATOR_PASSWORD: &str = "test-migrator-password";
/// The password of the application role.
pub const APP_PASSWORD: &str = "test-app-password";
/// The roles with a secret file, as `(file name, password)`.
const SECRETS: [(&str, &str); 4] = [
    ("migrator_password", MIGRATOR_PASSWORD),
    ("app_password", APP_PASSWORD),
    ("backup_password", "test-backup-password"),
    ("replicator_password", "test-replicator-password"),
];

/// The container type that `start_container` returns.
pub type Postgres = ContainerAsync<GenericImage>;

/// The OS lock that marks this process as the owner of its containers.
///
/// Problem: the cleanup of one test process must not remove the live container of another
/// process. The lock file names the owner. The OS frees the lock when the process ends, also
/// after a kill, so the next cleanup finds a free lock and removes the leftover container.
#[derive(Debug)]
struct OwnerLock {
    path: PathBuf,
    _file: File,
}

/// Create a new lock file in `dir` and lock it. The file name holds the PID and the time.
fn create_owner_lock(dir: &Path) -> Result<OwnerLock, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("The clock is before the epoch: {error}"))?
        .as_nanos();
    let path = dir.join(format!(
        "recipe-test-owner-{}-{nanos}.lock",
        std::process::id()
    ));
    let file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)
        .map_err(|error| format!("Cannot create the lock file {}: {error}", path.display()))?;
    file.try_lock()
        .map_err(|error| format!("Cannot lock the file {}: {error}", path.display()))?;
    Ok(OwnerLock { path, _file: file })
}

/// The owner lock of this process. The process holds it until it ends.
static OWNER: OnceLock<OwnerLock> = OnceLock::new();

/// Return the owner lock of this process. The first call creates it.
fn owner_lock() -> &'static OwnerLock {
    OWNER.get_or_init(|| {
        create_owner_lock(&std::env::temp_dir()).expect("the owner lock file is available")
    })
}

/// The containers of earlier runs are removed once for each process.
///
/// Several tests of one process start containers at the same time. A second removal would stop
/// the container of a test that already runs. The owner label keeps the containers of other live
/// processes safe, also when several processes run one test binary.
static OLD_CONTAINERS: Once = Once::new();

/// What the probe of an owner lock found.
enum Probe {
    /// The lock file is missing.
    Missing,
    /// The owner is dead. The probe holds the lock.
    Dead(File),
    /// The owner is alive, or the probe cannot tell.
    Alive,
}

/// Try to lock the file of an owner. A held lock shows a live owner.
fn probe_owner(path: &str) -> Probe {
    let file = match OpenOptions::new().write(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Probe::Missing,
        Err(_) => return Probe::Alive,
    };
    match file.try_lock() {
        Ok(()) => Probe::Dead(file),
        Err(_) => Probe::Alive,
    }
}

/// Run one bounded `docker` command and return its output.
fn docker(args: &[&str]) -> std::process::Output {
    let mut command = Command::new("docker");
    command.args(args);
    run_bounded(command, CHILD_LIMIT, OUTPUT_LIMIT)
}

/// Remove the containers with the ids in `identifiers`. A failed removal leaves them.
fn remove_containers(identifiers: &[String]) {
    if identifiers.is_empty() {
        return;
    }
    let mut args = vec!["rm", "--force", "--volumes"];
    args.extend(identifiers.iter().map(String::as_str));
    let _ = docker(&args);
}

/// Remove the containers that earlier runs with the label value `label_value` left behind.
///
/// A container without an owner label is a leftover from before the owner lock, so it goes.
/// A container whose owner lock is free has a dead owner, so it goes with its lock file. A
/// container whose lock file is missing goes only when it is not `running`. Any other container
/// has a live owner and stays.
///
/// The removal is best effort: a failed `docker` command leaves the containers. A `docker` command
/// that does not exit within `CHILD_LIMIT` fails the test, as in every other bounded run.
fn remove_old_containers(label_value: &str) {
    let filter = format!("label={LABEL_KEY}={label_value}");
    let format = format!("{{{{.ID}}}}\t{{{{.State}}}}\t{{{{.Label \"{OWNER_LABEL_KEY}\"}}}}");
    let listing = docker(&["ps", "-a", "--filter", &filter, "--format", &format]);
    let mut without_owner = Vec::new();
    let mut by_owner: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new();
    for line in String::from_utf8_lossy(&listing.stdout).lines() {
        let mut fields = line.splitn(3, '\t');
        let (Some(id), Some(state), Some(owner)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        if owner.is_empty() {
            without_owner.push(id.to_owned());
        } else {
            by_owner
                .entry(owner.to_owned())
                .or_default()
                .push((id.to_owned(), state == "running"));
        }
    }
    remove_containers(&without_owner);
    for (owner, containers) in by_owner {
        match probe_owner(&owner) {
            Probe::Missing => {
                let stopped: Vec<String> = containers
                    .into_iter()
                    .filter(|(_, running)| !running)
                    .map(|(id, _)| id)
                    .collect();
                remove_containers(&stopped);
            }
            Probe::Dead(file) => {
                let all: Vec<String> = containers.into_iter().map(|(id, _)| id).collect();
                remove_containers(&all);
                drop(file);
                let _ = std::fs::remove_file(&owner);
            }
            Probe::Alive => {}
        }
    }
}

/// Publish the PostgreSQL port on 127.0.0.1 only, on a free host port.
fn bind_to_loopback(host_config: &mut HostConfig) {
    let binding = PortBinding {
        host_ip: Some("127.0.0.1".to_owned()),
        host_port: Some("0".to_owned()),
    };
    host_config.port_bindings = Some(HashMap::from([(
        format!("{POSTGRES_PORT}/tcp"),
        Some(vec![binding]),
    )]));
}

/// Start the container. The call fails with a clear message when Docker is not available.
///
/// `label_value` marks the container, so the next run of the same test file can remove a
/// container that a killed run left behind. The owner label names the lock file of this process,
/// so no other process removes the container while this process lives. The removal of old
/// containers runs once per process.
pub async fn start_container(label_value: &'static str) -> Postgres {
    let owner = owner_lock();
    OLD_CONTAINERS.call_once(|| remove_old_containers(label_value));
    // A checkout with CRLF line endings must not break the shell script.
    let script = std::fs::read_to_string(INIT_SCRIPT_SOURCE)
        .expect("deploy/db/initdb/01-roles.sh is readable")
        .replace("\r\n", "\n");
    let cluster_access = std::fs::read_to_string(CLUSTER_ACCESS_SOURCE)
        .expect("deploy/db/cluster-access.sh is readable")
        .replace("\r\n", "\n");
    let test_hosts = std::fs::read_to_string(TEST_HOSTS_SOURCE)
        .expect("the test-only init script 02-test-hosts.sh is readable")
        .replace("\r\n", "\n");
    let mut request = GenericImage::new(IMAGE, IMAGE_TAG)
        .with_exposed_port(POSTGRES_PORT.tcp())
        .with_label(LABEL_KEY, label_value)
        .with_label(OWNER_LABEL_KEY, owner.path.display().to_string())
        .with_env_var("POSTGRES_PASSWORD", random_secret())
        .with_env_var("POSTGRES_INITDB_ARGS", INITDB_ARGS)
        .with_env_var("COMPOSE_SUBNET", COMPOSE_SUBNET)
        .with_startup_timeout(STARTUP_TIMEOUT)
        .with_host_config_modifier(bind_to_loopback)
        .with_copy_to(
            CopyTargetOptions::new(INIT_SCRIPT_TARGET).with_mode(EXECUTABLE_MODE),
            script.into_bytes(),
        )
        .with_copy_to(
            CopyTargetOptions::new(CLUSTER_ACCESS_TARGET).with_mode(EXECUTABLE_MODE),
            cluster_access.into_bytes(),
        )
        .with_copy_to(
            CopyTargetOptions::new(TEST_HOSTS_TARGET).with_mode(EXECUTABLE_MODE),
            test_hosts.into_bytes(),
        );
    for (name, password) in SECRETS {
        request = request.with_copy_to(
            CopyTargetOptions::new(format!("/run/secrets/{name}")).with_mode(SECRET_MODE),
            format!("{password}\n").into_bytes(),
        );
    }
    request.start().await.expect(
        "these tests need Docker: cannot start the PostgreSQL container. Start Docker and run the test again",
    )
}

/// Return the host port that Docker published for the PostgreSQL port.
pub async fn host_port(container: &Postgres) -> u16 {
    container
        .get_host_port_ipv4(POSTGRES_PORT.tcp())
        .await
        .unwrap()
}

/// Run a command in the container and return its exit code and its standard output.
async fn exec(container: &Postgres, command: &[&str]) -> (i64, String) {
    let mut result = container
        .exec(ExecCommand::new(command.iter().copied()))
        .await
        .unwrap();
    let output = result.stdout_to_vec().await.unwrap();
    let code = result.exit_code().await.unwrap().unwrap_or(-1);
    (code, String::from_utf8_lossy(&output).trim().to_owned())
}

/// Wait until the final server of the container accepts connections on TCP.
///
/// The init scripts run on the Unix socket only, so a TCP answer proves that they are done.
pub async fn wait_until_ready(container: &Postgres) {
    let mut ready = false;
    for _ in 0..READY_ATTEMPTS {
        let (code, _) = exec(container, &["pg_isready", "-h", "127.0.0.1", "-q"]).await;
        if code == 0 {
            ready = true;
            break;
        }
        tokio::time::sleep(READY_PAUSE).await;
    }
    assert!(ready, "the container does not accept connections");
}

/// Run one SQL query as the superuser in the database `recipe` and return its text.
pub async fn query(container: &Postgres, sql: &str) -> String {
    let (code, text) = exec(
        container,
        &[
            "gosu", "postgres", "psql", "-U", "postgres", "-d", "recipe", "-tAc", sql,
        ],
    )
    .await;
    assert_eq!(code, 0, "psql failed: {text}");
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A container that the test removes when it ends, also when an assertion fails.
    struct Created(String);

    impl Drop for Created {
        fn drop(&mut self) {
            remove_containers(std::slice::from_ref(&self.0));
        }
    }

    /// The label value of one test. The PID keeps the three test binaries apart.
    fn label_value(name: &str) -> String {
        format!("server-cleanup-{name}-{}", std::process::id())
    }

    /// Create a container with the labels of `start_container`. It runs only when `running` is set.
    fn create_container(label_value: &str, owner: &str, running: bool) -> Created {
        let image = format!("{IMAGE}:{IMAGE_TAG}");
        let labels = [
            format!("{LABEL_KEY}={label_value}"),
            format!("{OWNER_LABEL_KEY}={owner}"),
        ];
        let mut args = vec![if running { "run" } else { "create" }];
        if running {
            args.extend(["-d", "--entrypoint", "sleep"]);
        }
        for label in &labels {
            args.extend(["--label", label]);
        }
        args.push(&image);
        if running {
            args.push("300");
        }
        let output = docker(&args);
        assert!(
            output.status.success(),
            "docker cannot create the container"
        );
        let id = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        Created(id)
    }

    /// Tell whether the container still exists.
    fn exists(container: &Created) -> bool {
        docker(&["inspect", "--format", "{{.Id}}", &container.0])
            .status
            .success()
    }

    #[test]
    fn keeps_the_container_of_a_live_owner_and_removes_it_after_the_owner_ends() {
        let value = label_value("live");
        let lock = create_owner_lock(&std::env::temp_dir()).unwrap();
        let path = lock.path.display().to_string();
        let container = create_container(&value, &path, false);

        remove_old_containers(&value);
        assert!(exists(&container), "the cleanup removed a live container");

        drop(lock);
        remove_old_containers(&value);
        assert!(!exists(&container), "the cleanup kept a dead container");
        assert!(!Path::new(&path).exists(), "the lock file stays");
    }

    #[test]
    fn a_held_owner_lock_refuses_a_second_lock() {
        let lock = create_owner_lock(&std::env::temp_dir()).unwrap();
        let second = OpenOptions::new().write(true).open(&lock.path).unwrap();
        assert!(second.try_lock().is_err());
        let path = lock.path.clone();
        drop(lock);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn keeps_a_running_container_whose_lock_file_is_missing() {
        let value = label_value("missing");
        let missing = std::env::temp_dir().join(format!("recipe-test-owner-none-{value}.lock"));
        let container = create_container(&value, &missing.display().to_string(), true);

        remove_old_containers(&value);
        assert!(
            exists(&container),
            "the cleanup removed a running container"
        );
    }

    #[test]
    fn removes_a_container_without_an_owner_label() {
        let value = label_value("legacy");
        let container = create_container(&value, "", false);

        remove_old_containers(&value);
        assert!(!exists(&container), "the cleanup kept a container");
    }
}
