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
/// The label that names the lock file of the test process that created a test container.
///
/// The `recipe-db` tests use the same key. The value is the absolute path of the lock file.
const TEST_PROCESS_LABEL_KEY: &str = "org.recipe-editor.test-process";
/// The start of the name of an owner lock file.
const LOCK_PREFIX: &str = "recipe-test-owner-";
/// The end of the name of an owner lock file.
const LOCK_SUFFIX: &str = ".lock";
/// A lock file must be older than this before the sweep removes it.
const SWEEP_MIN_AGE: Duration = Duration::from_secs(60);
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

/// Build the absolute path of a new lock file in `dir`. The file name holds the PID and the time.
///
/// The function creates no file.
fn owner_lock_path(dir: &Path) -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("The clock is before the epoch: {error}"))?
        .as_nanos();
    std::path::absolute(dir.join(format!(
        "{LOCK_PREFIX}{}-{nanos}{LOCK_SUFFIX}",
        std::process::id()
    )))
    .map_err(|error| format!("Cannot make the lock path absolute: {error}"))
}

/// Create a new lock file in `dir` and lock it.
fn create_owner_lock(dir: &Path) -> Result<OwnerLock, String> {
    let path = owner_lock_path(dir)?;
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
/// Several tests of one process start containers at the same time. The owner label keeps the
/// container of a running test safe, because the probe of this process finds the lock held. The
/// `Once` only saves `docker` calls.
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

/// Tell whether `path` names an owner lock file. The cleanup deletes no other file.
fn is_owner_lock_file(path: &str) -> bool {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(LOCK_PREFIX) && name.ends_with(LOCK_SUFFIX))
}

/// Try to lock the file of an owner. A held lock shows a live owner.
///
/// The probe opens the file read-only, because `flock` needs no write access.
fn probe_owner(path: &str) -> Probe {
    let file = match File::open(path) {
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
///
/// Return `true` when `docker` removed all of them.
fn remove_containers(identifiers: &[String]) -> bool {
    if identifiers.is_empty() {
        return true;
    }
    let mut args = vec!["rm", "--force", "--volumes"];
    args.extend(identifiers.iter().map(String::as_str));
    docker(&args).status.success()
}

/// Remove the containers that earlier runs with the label value `label_value` left behind.
///
/// A container without an owner label is a leftover from before the owner lock, so it goes.
/// A container whose owner lock is free has a dead owner, so it goes. Its lock file goes too,
/// unless a container of another label value still names it under the owner key or the process
/// key. A container whose lock file is missing goes only when it is `exited` or `dead`. A
/// `created` container can belong to a live owner on another host, because `testcontainers`
/// copies files into it before the start. Any other container has a live owner and stays.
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
                .push((id.to_owned(), matches!(state, "exited" | "dead")));
        }
    }
    let _ = remove_containers(&without_owner);
    for (owner, containers) in by_owner {
        match probe_owner(&owner) {
            Probe::Missing => {
                let stopped: Vec<String> = containers
                    .into_iter()
                    .filter(|(_, is_stopped)| *is_stopped)
                    .map(|(id, _)| id)
                    .collect();
                let _ = remove_containers(&stopped);
            }
            Probe::Dead(file) => {
                let all: Vec<String> = containers.into_iter().map(|(id, _)| id).collect();
                let removed = remove_containers(&all);
                drop(file);
                // A container of another label value can still name the file. The purge needs
                // the file to tell a missing lock from a free lock, so the file stays then.
                if removed
                    && is_owner_lock_file(&owner)
                    && referenced_lock_files().is_some_and(|names| !names.contains(&owner))
                {
                    let _ = std::fs::remove_file(&owner);
                }
            }
            Probe::Alive => {}
        }
    }
}

/// Remove the lock files in `dir` that no process holds and no container names.
///
/// A process that ends normally leaves its lock file, because its containers go with the
/// `testcontainers` drop. `referenced` lists the paths that the owner labels and the process
/// labels of all containers name. The sweep skips a file younger than `SWEEP_MIN_AGE`, so it
/// never races with a new owner.
fn sweep_owner_lock_files(dir: &Path, referenced: &[String]) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        // The owner label holds the absolute path, so the sweep compares that form.
        let name = std::path::absolute(&path)
            .unwrap_or_else(|_| path.clone())
            .display()
            .to_string();
        let is_old = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age >= SWEEP_MIN_AGE);
        if !is_owner_lock_file(&name) || !is_old || referenced.contains(&name) {
            continue;
        }
        if let Probe::Dead(file) = probe_owner(&name) {
            let _ = std::fs::remove_file(&path);
            drop(file);
        }
    }
}

/// List the lock files that the owner labels and the process labels of all test containers name.
///
/// Return `None` when `docker` fails, so the sweep does not run on a partial list.
fn referenced_lock_files() -> Option<Vec<String>> {
    let mut referenced = Vec::new();
    for key in [OWNER_LABEL_KEY, TEST_PROCESS_LABEL_KEY] {
        let filter = format!("label={key}");
        let format = format!("{{{{.Label \"{key}\"}}}}");
        let listing = docker(&["ps", "-a", "--filter", &filter, "--format", &format]);
        if !listing.status.success() {
            return None;
        }
        referenced.extend(
            String::from_utf8_lossy(&listing.stdout)
                .lines()
                .map(str::to_owned),
        );
    }
    Some(referenced)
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
    OLD_CONTAINERS.call_once(|| {
        remove_old_containers(label_value);
        if let Some(referenced) = referenced_lock_files() {
            sweep_owner_lock_files(&std::env::temp_dir(), &referenced);
        }
    });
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

    /// The label that names the lock file of the process that created a fixture.
    ///
    /// The tests set the process label to odd values, so no cleanup finds a fixture by that
    /// label. This label always holds the lock file of the creating process.
    const FIXTURE_LABEL_KEY: &str = "org.recipe-editor.server-test-fixture";
    /// The number of cleanup runs after the owner lock drops.
    const RELEASE_ATTEMPTS: u32 = 50;
    /// The pause between two cleanup runs after the owner lock drops.
    const RELEASE_PAUSE: Duration = Duration::from_millis(100);

    /// The containers of earlier test processes are removed once for each process.
    static ENDED_TESTS: Once = Once::new();

    /// Tell whether a process label value is the absolute path of an owner lock file.
    ///
    /// The `recipe-db` tests use the same label key and the same value format. The purge acts
    /// only on a value that passes this check. It leaves a container with any other value.
    /// A container with a path value and a free lock goes, whichever crate created it.
    fn is_process_lock_path(value: &str) -> bool {
        Path::new(value).is_absolute() && is_owner_lock_file(value)
    }

    /// Serializes the purge of this process with the test that needs a free lock and a live
    /// container at the same time. Another test thread must not purge that container.
    static PURGE_GUARD: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

    /// List the containers that carry the label `key`, grouped by the lock file that it names.
    ///
    /// Each entry holds the container id and whether the container is `exited` or `dead`. The
    /// list skips every label value that is not the absolute path of an owner lock file.
    fn containers_by_lock(key: &str) -> BTreeMap<String, Vec<(String, bool)>> {
        let filter = format!("label={key}");
        let format = format!("{{{{.ID}}}}\t{{{{.State}}}}\t{{{{.Label \"{key}\"}}}}");
        let listing = docker(&["ps", "-a", "--filter", &filter, "--format", &format]);
        let mut by_lock: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new();
        for line in String::from_utf8_lossy(&listing.stdout).lines() {
            let mut fields = line.splitn(3, '\t');
            let (Some(id), Some(state), Some(lock)) = (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if !is_process_lock_path(lock) {
                continue;
            }
            by_lock
                .entry(lock.to_owned())
                .or_default()
                .push((id.to_owned(), matches!(state, "exited" | "dead")));
        }
        by_lock
    }

    /// Remove the test containers of test processes that ended.
    ///
    /// Problem: a killed test process cannot run the `Drop` of `Created`, so it leaves its
    /// `created` and `exited` containers. The label value of each test holds the PID, so no later
    /// run finds them by that value. The process label names a lock file, and the OS frees that
    /// lock at the end of the process. A missing lock file means that the sweep removed it, so
    /// the purge removes only the `exited` and `dead` containers of it, as `remove_old_containers`
    /// does. The purge skips every label value that is not the absolute path of an owner lock
    /// file.
    fn remove_containers_of_ended_tests() {
        let _guard = PURGE_GUARD.lock();
        for (process, containers) in containers_by_lock(TEST_PROCESS_LABEL_KEY) {
            // The lock file stays, because a PostgreSQL container of the process can name it.
            match probe_owner(&process) {
                Probe::Missing => {
                    let stopped: Vec<String> = containers
                        .into_iter()
                        .filter(|(_, is_stopped)| *is_stopped)
                        .map(|(id, _)| id)
                        .collect();
                    let _ = remove_containers(&stopped);
                }
                Probe::Dead(file) => {
                    let all: Vec<String> = containers.into_iter().map(|(id, _)| id).collect();
                    let _ = remove_containers(&all);
                    drop(file);
                }
                Probe::Alive => {}
            }
        }
    }

    /// Remove the fixtures of test processes that ended.
    ///
    /// Problem: the fixtures of the purge tests carry process labels that no purge removes, and
    /// a killed test process leaves them. The fixture label names the lock file of the creating
    /// process, so a free lock shows that the fixtures are leftovers. A missing lock file can
    /// also belong to a live process in another mount namespace, so then the cleanup removes only
    /// the `exited` and `dead` fixtures, as the other cleanups do.
    fn remove_leftover_fixtures() {
        for (fixture, containers) in containers_by_lock(FIXTURE_LABEL_KEY) {
            let ids: Vec<String> = match probe_owner(&fixture) {
                Probe::Alive => continue,
                Probe::Missing => containers
                    .into_iter()
                    .filter(|(_, is_stopped)| *is_stopped)
                    .map(|(id, _)| id)
                    .collect(),
                Probe::Dead(_) => containers.into_iter().map(|(id, _)| id).collect(),
            };
            let _ = remove_containers(&ids);
        }
    }

    /// A container that the test removes when it ends, also when an assertion fails.
    struct Created(String);

    impl Drop for Created {
        fn drop(&mut self) {
            let _ = remove_containers(std::slice::from_ref(&self.0));
        }
    }

    /// The label value of one test. The PID keeps the three test binaries apart.
    fn label_value(name: &str) -> String {
        format!("server-cleanup-{name}-{}", std::process::id())
    }

    /// The state that `create_container` leaves a container in.
    #[derive(Clone, Copy)]
    enum Start {
        Created,
        Running,
        Exited,
    }

    /// Create a container with the labels of `start_container` and bring it into `start`.
    fn create_container(label_value: &str, owner: &str, start: Start) -> Created {
        let process = owner_lock().path.display().to_string();
        create_container_of(&process, label_value, owner, start)
    }

    /// Create a container like `create_container` for the test process with the lock file `process`.
    fn create_container_of(process: &str, label_value: &str, owner: &str, start: Start) -> Created {
        let fixture = owner_lock().path.display().to_string();
        create_fixture(&fixture, process, label_value, owner, start)
    }

    /// Create a container like `create_container_of` for the fixture label `fixture`.
    fn create_fixture(
        fixture: &str,
        process: &str,
        label_value: &str,
        owner: &str,
        start: Start,
    ) -> Created {
        ENDED_TESTS.call_once(|| {
            remove_containers_of_ended_tests();
            remove_leftover_fixtures();
        });
        let image = format!("{IMAGE}:{IMAGE_TAG}");
        let labels = [
            format!("{LABEL_KEY}={label_value}"),
            format!("{OWNER_LABEL_KEY}={owner}"),
            format!("{TEST_PROCESS_LABEL_KEY}={process}"),
            format!("{FIXTURE_LABEL_KEY}={fixture}"),
        ];
        let entrypoint = if matches!(start, Start::Running) {
            "sleep"
        } else {
            "true"
        };
        let mut args = vec!["create", "--entrypoint", entrypoint];
        if matches!(start, Start::Running) {
            // A killed test run must not leave a running container that nothing lists again.
            args.push("--rm");
        }
        for label in &labels {
            args.extend(["--label", label]);
        }
        args.push(&image);
        if matches!(start, Start::Running) {
            args.push("300");
        }
        let output = docker(&args);
        assert!(
            output.status.success(),
            "docker cannot create the container"
        );
        let id = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        let created = Created(id);
        match start {
            Start::Created => {}
            Start::Running => assert!(
                docker(&["start", &created.0]).status.success(),
                "docker cannot start the container"
            ),
            Start::Exited => {
                // Race: a purge of another test process can remove an `exited` container of a
                // missing or free lock between `start` and `wait`. Then `docker` fails and the
                // container is gone. A failure is a real error only while the container exists.
                // `start --attach` is no fix: its stream ends before the state is `exited`.
                let ran = docker(&["start", &created.0]).status.success()
                    && docker(&["wait", &created.0]).status.success();
                assert!(
                    ran || !exists(&created),
                    "the container does not run to its end"
                );
            }
        }
        created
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
        let container = create_container(&value, &path, Start::Exited);

        remove_old_containers(&value);
        assert!(exists(&container), "the cleanup removed a live container");

        drop(lock);
        // A child that another test thread spawns can hold the lock until its `exec`. Retry.
        for _ in 0..RELEASE_ATTEMPTS {
            remove_old_containers(&value);
            if !exists(&container) {
                break;
            }
            std::thread::sleep(RELEASE_PAUSE);
        }
        assert!(!exists(&container), "the cleanup kept a dead container");
        assert!(!Path::new(&path).exists(), "the lock file stays");
    }

    #[test]
    fn removes_the_created_and_exited_containers_of_an_ended_test_process() {
        let value = label_value("ended-process");
        let lock = create_owner_lock(&std::env::temp_dir()).unwrap();
        let process = lock.path.display().to_string();
        let _file = TempFile(lock.path.clone());
        let created = create_container_of(&process, &value, "", Start::Created);
        let exited = create_container_of(&process, &value, "", Start::Exited);

        // A live process keeps its containers.
        remove_containers_of_ended_tests();
        assert!(
            exists(&created) && exists(&exited),
            "the purge removed a live container"
        );

        drop(lock);
        for _ in 0..RELEASE_ATTEMPTS {
            remove_containers_of_ended_tests();
            if !exists(&created) && !exists(&exited) {
                break;
            }
            std::thread::sleep(RELEASE_PAUSE);
        }
        assert!(!exists(&created), "the purge kept a created container");
        assert!(!exists(&exited), "the purge kept an exited container");
    }

    #[test]
    fn a_held_owner_lock_refuses_a_second_lock() {
        let lock = create_owner_lock(&std::env::temp_dir()).unwrap();
        let second = OpenOptions::new().write(true).open(&lock.path).unwrap();
        assert!(matches!(
            second.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        let path = lock.path.clone();
        drop(lock);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn keeps_a_running_container_whose_lock_file_is_missing() {
        let value = label_value("missing");
        let missing = std::env::temp_dir().join(format!("recipe-test-owner-none-{value}.lock"));
        let container = create_container(&value, &missing.display().to_string(), Start::Running);

        remove_old_containers(&value);
        assert!(
            exists(&container),
            "the cleanup removed a running container"
        );
    }

    #[test]
    fn removes_a_container_without_an_owner_label() {
        let value = label_value("legacy");
        let container = create_container(&value, "", Start::Exited);

        remove_old_containers(&value);
        assert!(!exists(&container), "the cleanup kept a container");
    }

    #[test]
    fn keeps_a_created_container_whose_lock_file_is_missing() {
        let value = label_value("missing-created");
        let missing = std::env::temp_dir().join(format!("recipe-test-owner-none-{value}.lock"));
        let container = create_container(&value, &missing.display().to_string(), Start::Created);

        remove_old_containers(&value);
        assert!(
            exists(&container),
            "the cleanup removed a created container"
        );
    }

    #[test]
    fn removes_an_exited_container_whose_lock_file_is_missing() {
        let value = label_value("missing-exited");
        let missing = std::env::temp_dir().join(format!("recipe-test-owner-none-{value}.lock"));
        let container = create_container(&value, &missing.display().to_string(), Start::Exited);

        remove_old_containers(&value);
        assert!(!exists(&container), "the cleanup kept an exited container");
    }

    /// The path of an owner lock file that does not exist.
    fn missing_lock_path(value: &str) -> String {
        std::env::temp_dir()
            .join(format!("{LOCK_PREFIX}none-{value}{LOCK_SUFFIX}"))
            .display()
            .to_string()
    }

    #[test]
    fn the_purge_keeps_a_container_whose_process_label_is_a_pid() {
        let value = label_value("purge-pid");
        let pid = std::process::id().to_string();
        let container = create_container_of(&pid, &value, "", Start::Exited);

        remove_containers_of_ended_tests();
        assert!(
            exists(&container),
            "the purge removed a container with a PID label"
        );
    }

    #[test]
    fn the_purge_keeps_a_container_whose_process_label_is_a_relative_path() {
        let value = label_value("purge-relative");
        let relative = format!("{LOCK_PREFIX}relative-{value}{LOCK_SUFFIX}");
        let container = create_container_of(&relative, &value, "", Start::Exited);

        remove_containers_of_ended_tests();
        assert!(
            exists(&container),
            "the purge removed a container with a relative path label"
        );
    }

    #[test]
    fn the_purge_keeps_a_container_whose_process_label_is_not_an_owner_lock_file() {
        let value = label_value("purge-foreign");
        let path = std::env::temp_dir().join(format!("recipe-notes-{value}.txt"));
        std::fs::write(&path, "notes").unwrap();
        let _file = TempFile(path.clone());
        let container = create_container_of(&path.display().to_string(), &value, "", Start::Exited);

        remove_containers_of_ended_tests();
        assert!(
            exists(&container),
            "the purge removed a container of a file that is not a lock file"
        );
        assert!(path.exists(), "the purge removed a foreign file");
    }

    #[test]
    fn the_purge_keeps_created_and_running_containers_of_a_missing_lock_file() {
        let value = label_value("purge-missing-live");
        let missing = missing_lock_path(&value);
        let created = create_container_of(&missing, &value, "", Start::Created);
        let running = create_container_of(&missing, &value, "", Start::Running);

        remove_containers_of_ended_tests();
        assert!(exists(&created), "the purge removed a created container");
        assert!(exists(&running), "the purge removed a running container");
    }

    #[test]
    fn the_purge_removes_an_exited_container_of_a_missing_lock_file() {
        let value = label_value("purge-missing-exited");
        let missing = missing_lock_path(&value);
        let exited = create_container_of(&missing, &value, "", Start::Exited);

        remove_containers_of_ended_tests();
        assert!(!exists(&exited), "the purge kept an exited container");
    }

    #[test]
    fn the_sweep_list_holds_the_process_labels() {
        let value = label_value("referenced-process");
        let lock = create_owner_lock(&std::env::temp_dir()).unwrap();
        let process = lock.path.display().to_string();
        let _file = TempFile(lock.path.clone());
        let _container = create_container_of(&process, &value, "", Start::Created);

        let referenced = referenced_lock_files().expect("docker lists the containers");
        assert!(
            referenced.contains(&process),
            "the list lacks the lock file of a test process"
        );
    }

    #[test]
    fn reports_whether_the_removal_succeeded() {
        let value = label_value("removal-status");
        let container = create_container(&value, "", Start::Created);

        // `docker rm --force` accepts a missing container, but it rejects an id that looks like a flag.
        assert!(!remove_containers(&["-x".to_owned()]));
        assert!(exists(&container), "a failed removal touched a container");
        assert!(remove_containers(std::slice::from_ref(&container.0)));
        assert!(!exists(&container), "the removal kept the container");
    }

    /// A file that the test removes when it ends, also when an assertion fails.
    struct TempFile(PathBuf);

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[cfg(unix)]
    #[test]
    fn removes_the_container_of_a_dead_owner_whose_lock_file_is_read_only() {
        use std::os::unix::fs::PermissionsExt;

        let value = label_value("read-only");
        let lock = create_owner_lock(&std::env::temp_dir()).unwrap();
        let path = lock.path.clone();
        let _file = TempFile(path.clone());
        drop(lock);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o400)).unwrap();
        let container = create_container(&value, &path.display().to_string(), Start::Exited);

        // A child that another test thread spawns can hold the lock until its `exec`. Retry.
        for _ in 0..RELEASE_ATTEMPTS {
            remove_old_containers(&value);
            if !exists(&container) {
                break;
            }
            std::thread::sleep(RELEASE_PAUSE);
        }
        assert!(!exists(&container), "the cleanup kept a dead container");
    }

    #[test]
    fn keeps_the_lock_file_that_a_process_label_names() {
        let owned = label_value("lock-owned");
        let process_only = label_value("lock-process-only");
        let lock = create_owner_lock(&std::env::temp_dir()).unwrap();
        let path = lock.path.display().to_string();
        let _file = TempFile(lock.path.clone());
        // The first container names the lock file under the owner key. It is `exited`, so the
        // cleanup removes it. The second container names the file under the process key only.
        let owned_container = create_container(&owned, &path, Start::Exited);
        let created = create_container_of(&path, &process_only, "", Start::Created);
        let _guard = PURGE_GUARD.lock();
        drop(lock);

        // A child that another test thread spawns can hold the lock until its `exec`. Retry.
        for _ in 0..RELEASE_ATTEMPTS {
            remove_old_containers(&owned);
            if !exists(&owned_container) {
                break;
            }
            std::thread::sleep(RELEASE_PAUSE);
        }
        assert!(
            !exists(&owned_container),
            "the cleanup kept a dead container"
        );
        // Race: a purge of the `recipe-db` tests runs in another process. It can remove `created`
        // after the lock drops, and then no container names the file. So the file may go only
        // when `created` is gone.
        assert!(
            Path::new(&path).exists() || !exists(&created),
            "the cleanup removed a lock file that a process label names"
        );
    }

    #[test]
    fn removes_the_fixtures_of_a_dead_test_process() {
        let value = label_value("leftover");
        let lock = create_owner_lock(&std::env::temp_dir()).unwrap();
        let path = lock.path.display().to_string();
        let _file = TempFile(lock.path.clone());
        // The values of the other labels match no cleanup, as in the fixtures of the purge tests.
        let created = create_fixture(&path, "7", &value, "", Start::Created);
        let exited = create_fixture(&path, "relative.lock", &value, "", Start::Exited);

        remove_leftover_fixtures();
        assert!(
            exists(&created) && exists(&exited),
            "the cleanup removed a fixture of a live process"
        );

        drop(lock);
        for _ in 0..RELEASE_ATTEMPTS {
            remove_leftover_fixtures();
            if !exists(&created) && !exists(&exited) {
                break;
            }
            std::thread::sleep(RELEASE_PAUSE);
        }
        assert!(!exists(&created), "the cleanup kept a created fixture");
        assert!(!exists(&exited), "the cleanup kept an exited fixture");
    }

    #[test]
    fn the_fixture_cleanup_keeps_a_created_fixture_of_a_missing_lock_file() {
        let value = label_value("fixture-missing");
        let missing = missing_lock_path(&value);
        // The values of the other labels match no cleanup, as in the fixtures of the purge tests.
        let created = create_fixture(&missing, "7", &value, "", Start::Created);
        let exited = create_fixture(&missing, "relative.lock", &value, "", Start::Exited);

        remove_leftover_fixtures();
        assert!(exists(&created), "the cleanup removed a created fixture");
        assert!(!exists(&exited), "the cleanup kept an exited fixture");
    }

    #[test]
    fn names_the_lock_file_by_an_absolute_path() {
        let path = owner_lock_path(Path::new(".")).unwrap();
        assert!(path.is_absolute(), "the path is {}", path.display());
        assert!(!path.exists(), "the function created the file");
    }

    #[test]
    fn keeps_a_file_that_is_not_an_owner_lock_file() {
        let value = label_value("foreign-file");
        let path = std::env::temp_dir().join(format!("recipe-notes-{value}.txt"));
        std::fs::write(&path, "notes").unwrap();
        let _file = TempFile(path.clone());
        let container = create_container(&value, &path.display().to_string(), Start::Exited);

        remove_old_containers(&value);
        assert!(!exists(&container), "the cleanup kept a dead container");
        assert!(
            path.exists(),
            "the cleanup removed a file that is not a lock file"
        );
    }

    #[test]
    fn a_stopped_running_test_container_removes_itself() {
        let value = label_value("auto-remove");
        let container = create_container(&value, "", Start::Running);

        assert!(
            docker(&["stop", "--time", "0", &container.0])
                .status
                .success()
        );
        let mut gone = false;
        for _ in 0..RELEASE_ATTEMPTS {
            if !exists(&container) {
                gone = true;
                break;
            }
            std::thread::sleep(RELEASE_PAUSE);
        }
        assert!(gone, "the stopped container stays");
    }

    #[test]
    fn sweeps_only_old_unlocked_unreferenced_lock_files() {
        let dir = std::env::temp_dir().join(format!("recipe-sweep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let _dir = TempDir(dir.clone());
        let old = SystemTime::now() - 2 * SWEEP_MIN_AGE;
        let make = |name: &str, age: SystemTime| {
            let path = dir.join(name);
            let file = File::create(&path).unwrap();
            file.set_modified(age).unwrap();
            (path, file)
        };
        let (stale, _stale) = make("recipe-test-owner-stale.lock", old);
        let (fresh, _fresh) = make("recipe-test-owner-fresh.lock", SystemTime::now());
        let (named, _named) = make("recipe-test-owner-named.lock", old);
        let (other, _other) = make("recipe-notes.txt", old);
        let (held, held_file) = make("recipe-test-owner-held.lock", old);
        held_file.try_lock().unwrap();
        let referenced = vec![named.display().to_string()];

        sweep_owner_lock_files(&dir, &referenced);

        assert!(!stale.exists(), "the sweep kept a stale lock file");
        assert!(fresh.exists(), "the sweep removed a fresh lock file");
        assert!(
            named.exists(),
            "the sweep removed a file that a container names"
        );
        assert!(
            other.exists(),
            "the sweep removed a file that is not a lock file"
        );
        assert!(held.exists(), "the sweep removed a held lock file");
    }

    #[test]
    fn the_sweep_keeps_a_referenced_file_when_its_directory_is_not_normalized() {
        let dir = std::env::temp_dir().join(format!("recipe-sweep-dot-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let _dir = TempDir(dir.clone());
        let old = SystemTime::now() - 2 * SWEEP_MIN_AGE;
        let path = dir.join("recipe-test-owner-named.lock");
        File::create(&path).unwrap().set_modified(old).unwrap();
        // The owner label holds the absolute path. The sweep lists the directory as given.
        let referenced = vec![path.display().to_string()];

        sweep_owner_lock_files(&dir.join("."), &referenced);

        assert!(
            path.exists(),
            "the sweep removed a file that a container names"
        );
    }

    /// A directory that the test removes when it ends.
    struct TempDir(PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
