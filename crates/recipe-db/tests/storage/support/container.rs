//! The PostgreSQL container of the storage tests (design D12).
//!
//! One container serves the whole test binary. A dedicated thread owns the container and its
//! runtime. Each `#[tokio::test]` has its own runtime, so no test runtime can own the container.
//! The tests get only plain connection data: a host, a port, and the test passwords.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{Sender, channel};
use std::sync::{LazyLock, Once, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use recipe_db::settings::{Connection, MigrateSettings, Password};
use sqlx::ConnectOptions as _;
use testcontainers::bollard::models::PortBinding;
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::AsyncRunner;
use testcontainers::{ContainerAsync, CopyTargetOptions, GenericImage, ImageExt};
use uuid::Uuid;

use super::session::options;

const IMAGE: &str = "postgres";
const IMAGE_TAG: &str = "16.15-bookworm";
const POSTGRES_PORT: u16 = 5432;
/// The database that `01-roles.sh` creates. The harness migrates it once and uses it as template.
pub const TEMPLATE_DATABASE: &str = "recipe";
/// The label that marks the containers of this test binary. The next run removes them.
const LABEL_KEY: &str = "org.recipe-editor.storage-tests";
const LABEL_VALUE: &str = "recipe-db";
/// The label that names the lock file of the process that owns a container. The cleanup removes
/// a container only when it can take this lock, because then the owner is dead.
const OWNER_LABEL_KEY: &str = "org.recipe-editor.test-owner";

/// The label key that the test containers of all crates share. The value is the absolute path of
/// the owner lock file of the test process. A value of another form is foreign and stays.
const TEST_PROCESS_LABEL_KEY: &str = "org.recipe-editor.test-process";
/// The label value of the container of the init log test. The harness cleanup never removes it.
pub(super) const LOG_LABEL_VALUE: &str = "recipe-db-init-log";
/// The server options that make PostgreSQL log the text and the duration of every statement.
pub(super) const LOG_EVERY_STATEMENT: [&str; 2] = ["-c", "log_min_duration_statement=0"];
/// The subnet that `01-roles.sh` writes into the lines of `pg_hba.conf`.
const COMPOSE_SUBNET: &str = "172.28.0.0/16";
const INITDB_ARGS: &str = "--data-checksums --lc-collate=C --lc-ctype=C.UTF-8";
/// The address that the published port binds to. No other host can reach the container.
const LOOPBACK: &str = "127.0.0.1";
/// The host port "0" asks Docker for a free port.
const FREE_HOST_PORT: &str = "0";
const MAX_CONNECTIONS: &str = "max_connections=200";
const INIT_SCRIPT_SOURCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../deploy/db/initdb/01-roles.sh"
);
const INIT_SCRIPT_TARGET: &str = "/docker-entrypoint-initdb.d/01-roles.sh";
/// The test-only init script with the host lines of the harness (ADR-0069 (u)). The tests of
/// `recipe-server` mount the same file.
const TEST_HOSTS_SOURCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/storage/support/02-test-hosts.sh"
);
/// The name sorts after `01-roles.sh`, so the image runs it second.
const TEST_HOSTS_TARGET: &str = "/docker-entrypoint-initdb.d/02-test-hosts.sh";
/// The shared file of the client rules (ADR-0103 (l)). The path is outside the init directory,
/// so the image never runs it. The init script sources it from the same path.
const CLUSTER_ACCESS_SOURCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../deploy/db/cluster-access.sh"
);
const CLUSTER_ACCESS_TARGET: &str = "/etc/recipe-db/cluster-access.sh";
const EXECUTABLE_MODE: u32 = 0o755;
const SECRET_MODE: u32 = 0o644;
/// The mode of a file that bash sources and never runs.
const SOURCED_MODE: u32 = 0o644;
/// The start returns at once. `wait_for_login` waits for the final start of the server.
/// The init scripts run on the Unix socket only, so a TCP login proves that they are done.
const START_GRACE_MILLIS: u64 = 100;
const START_TIMEOUT: Duration = Duration::from_secs(120);
const LOGIN_ATTEMPTS: u32 = 120;
const LOGIN_PAUSE: Duration = Duration::from_millis(500);
const LOG_TAIL_BYTES: usize = 4000;

/// The superuser password of this run: two random UUIDs, 64 hexadecimal characters.
static SUPERUSER_PASSWORD: LazyLock<String> =
    LazyLock::new(|| format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple()));

/// A login role of the test container, with its test password.
#[derive(Debug, Clone, Copy)]
pub enum Role {
    /// The PostgreSQL superuser. Only the harness uses it.
    Superuser,
    /// The owner of the schema.
    Migrator,
    /// The runtime role.
    App,
    /// The role of `pg_dump`.
    Backup,
    /// The role of the replication connection.
    Replicator,
}

impl Role {
    /// The roles whose password the init script reads from a secret file.
    pub const WITH_SECRET_FILE: [Role; 4] =
        [Role::Migrator, Role::App, Role::Backup, Role::Replicator];

    /// The name of the role in the database.
    pub const fn name(self) -> &'static str {
        match self {
            Role::Superuser => "postgres",
            Role::Migrator => "recipe_migrator",
            Role::App => "recipe_app",
            Role::Backup => "recipe_backup",
            Role::Replicator => "recipe_replicator",
        }
    }

    /// The test password of the role. The secret file holds it with a trailing newline.
    ///
    /// The superuser password is random for each run (review S2). The other roles keep a fixed
    /// test password, because only the database in the container checks them.
    pub fn password(self) -> &'static str {
        match self {
            Role::Superuser => SUPERUSER_PASSWORD.as_str(),
            Role::Migrator => "test-migrator-password",
            Role::App => "test-app-password",
            Role::Backup => "test-backup-password",
            Role::Replicator => "test-replicator-password",
        }
    }

    /// The path of the secret file in the container (`reliability.md` section 7.11).
    fn secret_path(self) -> String {
        let prefix = self.name().strip_prefix("recipe_").unwrap_or(self.name());
        format!("/run/secrets/{prefix}_password")
    }
}

/// The address of the test container as plain data.
#[derive(Debug, Clone)]
pub struct Server {
    /// The host name of the Docker host.
    pub host: String,
    /// The host port that maps to the port 5432 of the container.
    pub port: u16,
    /// The identifier of the container, for `docker exec` in the script tests.
    pub container_id: String,
}

impl Server {
    /// The connection data of a role for one database, in the form that `recipe-db` takes.
    pub fn target(&self, role: Role, database: &str) -> Connection {
        Connection {
            host: self.host.clone(),
            port: self.port,
            database: database.to_owned(),
            user: role.name().to_owned(),
            password: Password::from(role.password().to_owned()),
        }
    }
}

/// The lock file of this process and its absolute path. A static holds the file until the process
/// ends, so the OS frees the lock when the process dies, also after `SIGKILL`.
static OWNER: OnceLock<Result<(File, String), String>> = OnceLock::new();

/// Return the path of the owner lock file of this process. The first call creates and locks it.
fn owner_path() -> Result<&'static str, String> {
    OWNER
        .get_or_init(create_owner_lock)
        .as_ref()
        .map(|(_, path)| path.as_str())
        .map_err(Clone::clone)
}

/// Create a new lock file in the temporary directory and lock it.
///
/// The name holds the process identifier and the time, so no other process reuses it. The caller
/// keeps the returned file open for as long as it owns containers.
fn create_owner_lock() -> Result<(File, String), String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let name = format!("recipe-test-owner-{}-{nanos}.lock", std::process::id());
    let path: PathBuf = std::path::absolute(std::env::temp_dir().join(name))
        .map_err(|error| format!("Cannot resolve the owner lock path: {error}"))?;
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|error| format!("Cannot create the lock file {}: {error}", path.display()))?;
    file.try_lock()
        .map_err(|error| format!("Cannot lock the file {}: {error}", path.display()))?;
    let text = path
        .to_str()
        .ok_or_else(|| format!("The lock path {} is not UTF-8.", path.display()))?
        .to_owned();
    Ok((file, text))
}

type Outcome = Result<Server, String>;

static SERVER: OnceLock<Outcome> = OnceLock::new();

/// Return the container of this test binary. The first call starts it.
///
/// The call fails the test with a clear message when Docker is not available. It never skips.
pub fn server() -> &'static Server {
    let outcome = SERVER.get_or_init(start_container_thread);
    assert!(
        outcome.is_ok(),
        "{}",
        outcome.as_ref().err().map_or("", String::as_str)
    );
    outcome.as_ref().expect("checked above")
}

fn start_container_thread() -> Outcome {
    let (sender, receiver) = channel();
    std::thread::Builder::new()
        .name("storage-container".to_owned())
        .spawn(move || run_container_thread(&sender))
        .map_err(|error| format!("Cannot start the container thread: {error}"))?;
    receiver
        .recv()
        .map_err(|_| "The container thread ended without a result.".to_owned())?
}

/// Own the runtime and the container until the process ends.
///
/// Nothing drops a container that a static holds. The label lets the next run remove it.
fn run_container_thread(sender: &Sender<Outcome>) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            // The receiver is gone only when the process ends.
            let _ = sender.send(Err(format!("Cannot build the runtime: {error}")));
            return;
        }
    };
    match runtime.block_on(boot()) {
        Ok((server, container)) => {
            let _ = sender.send(Ok(server));
            let _keep_alive = (runtime, container);
            loop {
                std::thread::park();
            }
        }
        Err(message) => {
            let _ = sender.send(Err(message));
        }
    }
}

async fn boot() -> Result<(Server, ContainerAsync<GenericImage>), String> {
    remove_old_containers(LABEL_VALUE);
    sweep_stale_owner_locks();
    let (server, container) = start_container(LABEL_VALUE, &[]).await?;
    if let Err(message) = wait_for_login(&server, &container).await {
        let log = container.stderr_to_vec().await.unwrap_or_default();
        return Err(format!("{message}\n{}", tail(&log)));
    }
    prepare_template(&server).await?;
    Ok((server, container))
}

/// Start a container with the given label value and extra server options.
///
/// The call returns at once. The caller waits with `wait_for_login`.
pub(super) async fn start_container(
    label_value: &str,
    server_options: &[&str],
) -> Result<(Server, ContainerAsync<GenericImage>), String> {
    let request = container_request(label_value, server_options)?;
    let container = request.start().await.map_err(|error| {
        format!(
            "The storage tests need Docker. Cannot start {IMAGE}:{IMAGE_TAG}: {error}. \
             Start Docker and run the tests again."
        )
    })?;
    let host = container
        .get_host()
        .await
        .map_err(|error| format!("Cannot read the host of the container: {error}"))?
        .to_string();
    let port = container
        .get_host_port_ipv4(POSTGRES_PORT.tcp())
        .await
        .map_err(|error| format!("Cannot read the port of the container: {error}"))?;
    // The port is mapped on IPv4. On Windows, "localhost" tries IPv6 first and each connect is slow.
    let host = if host == "localhost" {
        "127.0.0.1".to_owned()
    } else {
        host
    };
    let server = Server {
        host,
        port,
        container_id: container.id().to_owned(),
    };
    Ok((server, container))
}

/// Migrate the database `recipe` once and close every connection to it.
///
/// `CREATE DATABASE ... TEMPLATE` fails while a session uses the template. No test connects
/// to `recipe` after this step.
async fn prepare_template(server: &Server) -> Result<(), String> {
    let target = server.target(Role::Migrator, TEMPLATE_DATABASE);
    recipe_db::migrate(&target, &MigrateSettings::default())
        .await
        .map_err(|error| format!("The migration into {TEMPLATE_DATABASE} failed: {error}"))?;
    let mut admin = options(server, Role::Superuser, "postgres")
        .connect()
        .await
        .map_err(|error| format!("The superuser cannot connect: {error}"))?;
    sqlx::query(
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
         WHERE datname = $1 AND pid <> pg_backend_pid()",
    )
    .bind(TEMPLATE_DATABASE)
    .execute(&mut admin)
    .await
    .map_err(|error| format!("Cannot close the sessions of {TEMPLATE_DATABASE}: {error}"))?;
    let open: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_stat_activity WHERE datname = $1")
        .bind(TEMPLATE_DATABASE)
        .fetch_one(&mut admin)
        .await
        .map_err(|error| format!("Cannot count the sessions of {TEMPLATE_DATABASE}: {error}"))?;
    if open == 0 {
        Ok(())
    } else {
        Err(format!("{open} sessions of {TEMPLATE_DATABASE} stay open."))
    }
}

/// Build the request of a test container.
///
/// `label_value` marks the container for `remove_old_containers`. `server_options` are extra
/// arguments after `postgres -c max_connections=200`.
fn container_request(
    label_value: &str,
    server_options: &[&str],
) -> Result<testcontainers::ContainerRequest<GenericImage>, String> {
    let script = read_script(INIT_SCRIPT_SOURCE)?;
    let test_hosts = read_script(TEST_HOSTS_SOURCE)?;
    let cluster_access = read_script(CLUSTER_ACCESS_SOURCE)?;
    let owner = owner_path()?;
    let mut request = GenericImage::new(IMAGE, IMAGE_TAG)
        .with_exposed_port(POSTGRES_PORT.tcp())
        .with_wait_for(WaitFor::millis(START_GRACE_MILLIS))
        .with_label(LABEL_KEY, label_value)
        .with_label(OWNER_LABEL_KEY, owner)
        .with_env_var("POSTGRES_PASSWORD", Role::Superuser.password())
        .with_env_var("POSTGRES_INITDB_ARGS", INITDB_ARGS)
        .with_env_var("COMPOSE_SUBNET", COMPOSE_SUBNET)
        .with_cmd(
            ["postgres", "-c", MAX_CONNECTIONS]
                .into_iter()
                .chain(server_options.iter().copied()),
        )
        .with_startup_timeout(START_TIMEOUT)
        .with_host_config_modifier(bind_to_loopback)
        .with_copy_to(
            CopyTargetOptions::new(INIT_SCRIPT_TARGET).with_mode(EXECUTABLE_MODE),
            script.into_bytes(),
        )
        .with_copy_to(
            CopyTargetOptions::new(TEST_HOSTS_TARGET).with_mode(EXECUTABLE_MODE),
            test_hosts.into_bytes(),
        )
        .with_copy_to(
            CopyTargetOptions::new(CLUSTER_ACCESS_TARGET).with_mode(SOURCED_MODE),
            cluster_access.into_bytes(),
        );
    for role in Role::WITH_SECRET_FILE {
        let content = format!("{}\n", role.password());
        request = request.with_copy_to(
            CopyTargetOptions::new(role.secret_path()).with_mode(SECRET_MODE),
            content.into_bytes(),
        );
    }
    Ok(request)
}

/// Publish the PostgreSQL port on the loopback address only, on a free host port (review S2).
///
/// `testcontainers` 0.28 binds a published port to every address. Its `HostConfig` modifier
/// runs after the defaults, so it replaces the port bindings with one that names `127.0.0.1`.
fn bind_to_loopback(host_config: &mut testcontainers::bollard::models::HostConfig) {
    let binding = PortBinding {
        host_ip: Some(LOOPBACK.to_owned()),
        host_port: Some(FREE_HOST_PORT.to_owned()),
    };
    host_config.port_bindings = Some(HashMap::from([(
        format!("{POSTGRES_PORT}/tcp"),
        Some(vec![binding]),
    )]));
}

/// Read an init script. A checkout with CRLF line endings must not break the shell script.
fn read_script(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map(|text| text.replace("\r\n", "\n"))
        .map_err(|error| format!("Cannot read the init script {path}: {error}"))
}

/// Wait until the server accepts a TCP login of the superuser.
///
/// A failed init script stops the container, so the loop ends at once in that case.
pub(super) async fn wait_for_login(
    server: &Server,
    container: &ContainerAsync<GenericImage>,
) -> Result<(), String> {
    let mut last_error = String::new();
    for _ in 0..LOGIN_ATTEMPTS {
        match options(server, Role::Superuser, "postgres").connect().await {
            Ok(_) => return Ok(()),
            Err(error) => last_error = error.to_string(),
        }
        if !container.is_running().await.unwrap_or(false) {
            return Err(format!(
                "The container stopped during the start. Last error: {last_error}"
            ));
        }
        tokio::time::sleep(LOGIN_PAUSE).await;
    }
    Err(format!(
        "The container does not accept a login. Last error: {last_error}"
    ))
}

/// Remove the containers with this label value whose owner process is dead.
///
/// A container names its owner by the lock file in its owner label. The owner holds the lock
/// until it dies, so a lock that this call can take proves a dead owner. A container without an
/// owner label comes from a binary before the lock and goes. A container whose lock file is
/// missing goes only when it is `exited` or `dead`. Another host or mount namespace may own a
/// `created`, `running`, `paused`, or `restarting` container.
/// A failure here is not an error. The start of the new container reports a missing Docker.
pub(super) fn remove_old_containers(label_value: &str) {
    let filter = format!("label={LABEL_KEY}={label_value}");
    let format = format!("{{{{.ID}}}}\t{{{{.State}}}}\t{{{{.Label \"{OWNER_LABEL_KEY}\"}}}}");
    let Ok(listing) = Command::new("docker")
        .args(["ps", "-a", "--filter", &filter, "--format", &format])
        .output()
    else {
        return;
    };
    for line in String::from_utf8_lossy(&listing.stdout).lines() {
        let mut fields = line.splitn(3, '\t');
        if let (Some(id), Some(state), Some(owner)) = (fields.next(), fields.next(), fields.next())
        {
            remove_if_orphaned(id, is_stopped(state), owner.trim());
        }
    }
}

/// Return whether a container state means that the container cannot run again without a start.
fn is_stopped(state: &str) -> bool {
    matches!(state, "exited" | "dead")
}

/// Remove one container when its owner is dead. The call holds the owner lock while it removes,
/// so two cleaners never act on the same container.
fn remove_if_orphaned(id: &str, is_stopped: bool, owner: &str) {
    if owner.is_empty() {
        force_remove(id);
        return;
    }
    match File::open(owner) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            if is_stopped {
                force_remove(id);
            }
        }
        Err(_) => {}
        Ok(probe) => {
            if probe.try_lock().is_ok() {
                force_remove(id);
                if is_owner_lock(owner) && !has_containers_of(owner) {
                    // A container with the file in its owner label or process label keeps the
                    // file, so its later purge still finds the lock. A failed removal or a failed
                    // listing keeps the file too. The next run finds the lock free and tries again.
                    let _ = std::fs::remove_file(owner);
                }
            }
        }
    }
}

/// Return whether the path names a file that `create_owner_lock` makes. A label that holds
/// another path never causes a deletion.
fn is_owner_lock(path: &str) -> bool {
    std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("recipe-test-owner-") && name.ends_with(".lock"))
}

/// A lock file must be older than this before the sweep removes it.
const SWEEP_MIN_AGE: Duration = Duration::from_secs(60);

static SWEEP: Once = Once::new();

/// Remove the stale owner lock files of the temporary directory. The call runs once per process.
///
/// A process that ends normally leaves its lock file, because `testcontainers` removes its
/// containers on drop. Call this after `remove_old_containers`.
pub(super) fn sweep_stale_owner_locks() {
    SWEEP.call_once(|| {
        if let Some(referenced) = referenced_lock_files() {
            sweep_owner_lock_files(&std::env::temp_dir(), &referenced);
        }
    });
}

/// Remove the lock files in `dir` that no process holds and no container names.
///
/// `referenced` lists the paths that the owner labels and the process labels of all containers
/// name. The sweep skips a file younger than `SWEEP_MIN_AGE`, so it never races with a new owner.
fn sweep_owner_lock_files(dir: &std::path::Path, referenced: &[String]) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.display().to_string();
        let is_old = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age >= SWEEP_MIN_AGE);
        // The label holds the absolute path, so the comparison uses that form.
        let absolute =
            std::path::absolute(&path).map_or_else(|_| name.clone(), |p| p.display().to_string());
        if !is_owner_lock(&name) || !is_old || referenced.contains(&absolute) {
            continue;
        }
        if let Ok(probe) = File::open(&path)
            && probe.try_lock().is_ok()
        {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// List the paths that the owner labels and the process labels of all test containers name.
/// Return `None` when `docker ps` fails, so the sweep does not run on a partial list.
fn referenced_lock_files() -> Option<Vec<String>> {
    let mut paths = label_values(OWNER_LABEL_KEY)?;
    paths.extend(label_values(TEST_PROCESS_LABEL_KEY)?);
    Some(paths)
}

/// List the values of one label key over all containers. Return `None` when `docker ps` fails.
fn label_values(key: &str) -> Option<Vec<String>> {
    let filter = format!("label={key}");
    let format = format!("{{{{.Label \"{key}\"}}}}");
    let listing = Command::new("docker")
        .args(["ps", "-a", "--filter", &filter, "--format", &format])
        .output()
        .ok()?;
    if !listing.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&listing.stdout)
            .lines()
            .map(str::to_owned)
            .collect(),
    )
}

/// Return whether any container still names this owner lock file in its owner label or in its
/// process label.
fn has_containers_of(owner: &str) -> bool {
    [OWNER_LABEL_KEY, TEST_PROCESS_LABEL_KEY]
        .into_iter()
        .any(|key| {
            let filter = format!("label={key}={owner}");
            let output = Command::new("docker")
                .args(["ps", "-aq", "--filter", &filter])
                .output();
            lists_containers(output)
        })
}

/// Return whether the output of `docker ps -aq` lists a container. A failed command returns
/// `true`, because the container may stay.
fn lists_containers(output: std::io::Result<std::process::Output>) -> bool {
    output.map_or(true, |output| {
        !output.status.success() || !output.stdout.iter().all(u8::is_ascii_whitespace)
    })
}

/// Remove one container with its volumes.
fn force_remove(id: &str) {
    let _ = Command::new("docker")
        .args(["rm", "--force", "--volumes", id])
        .output();
}

/// Return the last bytes of a log as text.
fn tail(log: &[u8]) -> String {
    let start = log.len().saturating_sub(LOG_TAIL_BYTES);
    String::from_utf8_lossy(log.get(start..).unwrap_or_default()).into_owned()
}

#[cfg(test)]
mod tests {
    use std::fs::TryLockError;

    use super::*;

    const RETRIES: u32 = 50;
    const RETRY_PAUSE: Duration = Duration::from_millis(100);

    /// A container that the test removes when it ends, also when an assertion fails.
    struct TestContainer(String);

    impl TestContainer {
        /// Create a container with the given labels. The container may also run.
        fn new(label_value: &str, owner: Option<&str>, run: bool) -> Self {
            remove_orphans_once();
            let process = owner_path().expect("the owner lock of this process");
            Self::build(label_value, owner, run, "sleep", &["300"], process)
        }

        fn build(
            label_value: &str,
            owner: Option<&str>,
            run: bool,
            entrypoint: &str,
            arguments: &[&str],
            process: &str,
        ) -> Self {
            let command = if run { "run" } else { "create" };
            let mut docker = Command::new("docker");
            docker.arg(command);
            if run {
                docker.args(["--detach", "--rm"]);
            }
            docker.args(["--label", &format!("{LABEL_KEY}={label_value}")]);
            docker.args(["--label", &format!("{TEST_PROCESS_LABEL_KEY}={process}")]);
            if let Some(owner) = owner {
                docker.args(["--label", &format!("{OWNER_LABEL_KEY}={owner}")]);
            }
            let output = docker
                .args(["--entrypoint", entrypoint])
                .arg(format!("{IMAGE}:{IMAGE_TAG}"))
                .args(arguments)
                .output()
                .expect("docker runs");
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            Self(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        }

        /// Create a container that starts, ends at once, and stays `exited`. It has no `--rm`,
        /// so Docker keeps it until the cleanup removes it.
        fn exited(label_value: &str, owner: Option<&str>) -> Self {
            remove_orphans_once();
            let process = owner_path().expect("the owner lock of this process");
            let container = Self::build(label_value, owner, false, "true", &[], process);
            start_and_wait(&container);
            container
        }

        fn state(&self) -> String {
            let output = Command::new("docker")
                .args(["inspect", "--format", "{{.State.Status}}", &self.0])
                .output()
                .expect("docker runs");
            String::from_utf8_lossy(&output.stdout).trim().to_owned()
        }

        fn exists(&self) -> bool {
            Command::new("docker")
                .args(["inspect", "--format", "{{.Id}}", &self.0])
                .output()
                .expect("docker runs")
                .status
                .success()
        }
    }

    /// Start a container and wait until it ends, so that it stays `exited`.
    ///
    /// A parallel purge may remove the exited container between the start and the wait. A failed
    /// command is an error only when the container still exists.
    fn start_and_wait(container: &TestContainer) {
        for step in ["start", "wait"] {
            let output = Command::new("docker")
                .args([step, &container.0])
                .output()
                .expect("docker runs");
            if !output.status.success() {
                assert!(!container.exists(), "docker {step} failed");
                return;
            }
        }
    }

    impl Drop for TestContainer {
        fn drop(&mut self) {
            force_remove(&self.0);
        }
    }

    static ORPHANS: Once = Once::new();

    /// Remove the test containers of dead processes. The call runs once per process.
    fn remove_orphans_once() {
        ORPHANS.call_once(remove_orphans);
    }

    /// Remove every test container whose owner process is dead. A killed test leaves such a
    /// container. The label value names the owner lock file of the process. A value that is not
    /// an absolute owner lock path is foreign, and the cleanup keeps its container.
    fn remove_orphans() {
        let filter = format!("label={TEST_PROCESS_LABEL_KEY}");
        let format =
            format!("{{{{.ID}}}}\t{{{{.State}}}}\t{{{{.Label \"{TEST_PROCESS_LABEL_KEY}\"}}}}");
        let Ok(listing) = Command::new("docker")
            .args(["ps", "-a", "--filter", &filter, "--format", &format])
            .output()
        else {
            return;
        };
        for line in String::from_utf8_lossy(&listing.stdout).lines() {
            let mut fields = line.splitn(3, '\t');
            if let (Some(id), Some(state), Some(owner)) =
                (fields.next(), fields.next(), fields.next())
            {
                remove_if_owner_dead(id, is_stopped(state), owner.trim());
            }
        }
    }

    /// Remove one container when the lock of its owner is free. A missing lock file removes only
    /// a stopped container, because another mount namespace may own a running one.
    fn remove_if_owner_dead(id: &str, is_stopped: bool, owner: &str) {
        if !std::path::Path::new(owner).is_absolute() || !is_owner_lock(owner) {
            return;
        }
        match File::open(owner) {
            Err(error) if error.kind() == ErrorKind::NotFound => {
                if is_stopped {
                    force_remove(id);
                }
            }
            Err(_) => {}
            Ok(probe) => {
                if probe.try_lock().is_ok() {
                    force_remove(id);
                }
            }
        }
    }

    fn unique_label(name: &str) -> String {
        format!("recipe-db-cleanup-test-{name}-{}", std::process::id())
    }

    #[test]
    fn cleanup_keeps_a_container_of_a_live_owner_and_removes_it_after_the_owner_ends() {
        let (lock, path) = create_owner_lock().expect("the owner lock");
        let label = unique_label("live");
        let container = TestContainer::new(&label, Some(&path), false);

        remove_old_containers(&label);
        assert!(
            container.exists(),
            "the cleanup removed a live owner's container"
        );

        drop(lock);
        // A parallel test may hold a forked child with the descriptor until its `exec`.
        for _ in 0..RETRIES {
            remove_old_containers(&label);
            if !container.exists() {
                break;
            }
            std::thread::sleep(RETRY_PAUSE);
        }
        assert!(
            !container.exists(),
            "the cleanup kept a dead owner's container"
        );
        assert!(!std::path::Path::new(&path).exists(), "the lock file stays");
    }

    #[test]
    fn a_held_owner_lock_refuses_a_second_lock() {
        let (lock, path) = create_owner_lock().expect("the owner lock");
        let other = File::open(&path).expect("the lock file exists");
        assert!(matches!(other.try_lock(), Err(TryLockError::WouldBlock)));
        drop(lock);
        // A parallel test may hold a forked child with the descriptor until its `exec`.
        let freed = (0..RETRIES).any(|_| {
            other.try_lock().is_ok() || {
                std::thread::sleep(RETRY_PAUSE);
                false
            }
        });
        assert!(freed, "the lock stays held after the owner ends");
        drop(other);
        std::fs::remove_file(&path).expect("remove the lock file");
    }

    #[test]
    fn cleanup_keeps_a_running_container_whose_lock_file_is_missing() {
        let label = unique_label("missing");
        let missing = std::env::temp_dir().join("recipe-test-owner-missing-file.lock");
        let container = TestContainer::new(&label, missing.to_str(), true);

        remove_old_containers(&label);

        assert!(
            container.exists(),
            "the cleanup removed a running container"
        );
    }

    #[test]
    fn cleanup_removes_a_container_without_an_owner_label() {
        let label = unique_label("unlabeled");
        let container = TestContainer::new(&label, None, false);

        remove_old_containers(&label);

        assert!(
            !container.exists(),
            "the cleanup kept a container without an owner"
        );
    }

    fn stop(container: &TestContainer) {
        let output = Command::new("docker")
            .args(["stop", "--time", "0", &container.0])
            .output()
            .expect("docker runs");
        assert!(output.status.success(), "docker stop failed");
    }

    fn missing_lock_path(name: &str) -> String {
        std::env::temp_dir()
            .join(format!(
                "recipe-test-owner-missing-{name}-{}.lock",
                std::process::id()
            ))
            .to_str()
            .expect("UTF-8 path")
            .to_owned()
    }

    #[test]
    fn cleanup_keeps_a_created_container_whose_lock_file_is_missing() {
        let label = unique_label("missing-created");
        let missing = missing_lock_path("created");
        let container = TestContainer::new(&label, Some(&missing), false);

        remove_old_containers(&label);

        assert!(
            container.exists(),
            "the cleanup removed a created container of a possible live owner"
        );
    }

    #[test]
    fn cleanup_removes_an_exited_container_whose_lock_file_is_missing() {
        let label = unique_label("missing-exited");
        let missing = missing_lock_path("exited");
        let container = TestContainer::exited(&label, Some(&missing));
        assert_eq!(
            container.state(),
            "exited",
            "the container must stay exited"
        );

        remove_old_containers(&label);

        assert!(
            !container.exists(),
            "the cleanup kept an exited container without a lock file"
        );
    }

    /// A lock file that no process holds. The test removes it when it ends.
    struct FreeLock(String);

    impl FreeLock {
        fn new(name: &str) -> Self {
            let path = missing_lock_path(name);
            File::create(&path).expect("create the lock file");
            Self(path)
        }
    }

    impl Drop for FreeLock {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn a_later_run_removes_the_test_containers_of_a_free_lock() {
        remove_orphans_once();
        let free = FreeLock::new("orphan-free");
        let created = TestContainer::build(
            &unique_label("orphan-created"),
            None,
            false,
            "sleep",
            &["300"],
            &free.0,
        );
        let missing = missing_lock_path("orphan-missing");
        // A running container with `--rm` ends by itself after 300 s, also after a killed run.
        let missing_running = TestContainer::build(
            &unique_label("orphan-missing-running"),
            None,
            true,
            "sleep",
            &["300"],
            &missing,
        );
        let missing_exited = TestContainer::build(
            &unique_label("orphan-missing-exited"),
            None,
            false,
            "true",
            &[],
            &missing,
        );
        start_and_wait(&missing_exited);
        let live = TestContainer::new(&unique_label("orphan-live"), None, false);

        remove_orphans();

        assert!(
            !created.exists(),
            "the cleanup kept a container of a free lock"
        );
        assert!(
            missing_running.exists(),
            "the cleanup removed a running container whose lock file is missing"
        );
        assert!(
            !missing_exited.exists(),
            "the cleanup kept an exited container whose lock file is missing"
        );
        assert!(
            live.exists(),
            "the cleanup removed a container of a held lock"
        );
    }

    #[test]
    fn the_cleanup_keeps_a_container_that_a_process_id_or_a_relative_path_labels() {
        remove_orphans_once();
        let mut child = Command::new("true").spawn().expect("start a child");
        let dead = child.id().to_string();
        child.wait().expect("wait for the child");
        let own = std::process::id().to_string();
        let relative = "recipe-test-owner-relative.lock";
        // A running container with `--rm` ends by itself after 300 s, also after a killed run.
        let containers = [dead.as_str(), own.as_str(), relative].map(|value| {
            TestContainer::build(
                &unique_label("foreign-value"),
                None,
                true,
                "sleep",
                &["300"],
                value,
            )
        });

        remove_orphans();

        for container in &containers {
            assert!(
                container.exists(),
                "the cleanup removed a container with a value that is not an owner lock path"
            );
        }
    }

    #[test]
    fn the_cleanup_keeps_a_container_of_a_held_lock_without_a_matching_process() {
        remove_orphans_once();
        let (lock, path) = create_owner_lock().expect("the owner lock");
        let container = TestContainer::build(
            &unique_label("held-other"),
            None,
            false,
            "sleep",
            &["300"],
            &path,
        );

        remove_orphans();

        let kept = container.exists();
        drop(lock);
        let _ = std::fs::remove_file(&path);
        assert!(kept, "the cleanup removed a container of a held lock");
    }

    #[test]
    fn the_sweep_list_names_the_file_of_a_process_label() {
        remove_orphans_once();
        // A held lock keeps the container from a parallel purge until the list is read.
        let (lock, path) = create_owner_lock().expect("the owner lock");
        let _container = TestContainer::build(
            &unique_label("listed"),
            None,
            false,
            "sleep",
            &["300"],
            &path,
        );

        let referenced = referenced_lock_files().expect("docker ps works");

        drop(lock);
        let _ = std::fs::remove_file(&path);
        assert!(
            referenced.contains(&path),
            "the list omits the file of a process label"
        );
    }

    #[test]
    fn a_file_that_only_a_process_label_names_counts_as_named() {
        remove_orphans_once();
        let (lock, path) = create_owner_lock().expect("the owner lock");
        let _container = TestContainer::build(
            &unique_label("named-by-process"),
            None,
            true,
            "sleep",
            &["300"],
            &path,
        );

        let named = has_containers_of(&path);

        drop(lock);
        let _ = std::fs::remove_file(&path);
        assert!(named, "a process label does not name the lock file");
    }

    #[test]
    fn the_start_of_a_fixture_accepts_a_container_that_a_purge_removed() {
        let container = TestContainer::build(
            &unique_label("purged-before-start"),
            None,
            false,
            "true",
            &[],
            owner_path().expect("the owner lock of this process"),
        );
        force_remove(&container.0);

        start_and_wait(&container);

        assert!(!container.exists(), "the purged container is back");
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_container_listing_counts_as_a_container_that_stays() {
        use std::os::unix::process::ExitStatusExt as _;
        let failed = std::process::Output {
            status: std::process::ExitStatus::from_raw(1 << 8),
            stdout: Vec::new(),
            stderr: b"daemon down".to_vec(),
        };
        assert!(
            lists_containers(Ok(failed)),
            "a failed docker ps returns false"
        );
    }

    #[test]
    fn cleanup_deletes_only_a_file_that_is_an_owner_lock() {
        let label = unique_label("foreign-file");
        let path = std::env::temp_dir().join(format!(
            "recipe-db-cleanup-foreign-{}.txt",
            std::process::id()
        ));
        std::fs::write(&path, "keep").expect("write the file");
        let container = TestContainer::new(&label, path.to_str(), false);

        remove_old_containers(&label);

        let kept = path.exists();
        std::fs::remove_file(&path).expect("remove the file");
        assert!(!container.exists(), "the cleanup kept the container");
        assert!(kept, "the cleanup deleted a file that is not an owner lock");
    }

    #[test]
    fn a_running_test_container_removes_itself_when_it_stops() {
        let label = unique_label("auto-remove");
        let container = TestContainer::new(&label, None, true);

        stop(&container);

        // Docker removes the container a moment after the stop.
        for _ in 0..RETRIES {
            if !container.exists() {
                break;
            }
            std::thread::sleep(RETRY_PAUSE);
        }
        assert!(!container.exists(), "the stopped container stays");
    }

    #[test]
    fn the_sweep_keeps_a_file_that_a_label_names_by_its_absolute_path() {
        let base =
            std::env::temp_dir().join(format!("recipe-db-sweep-label-{}", std::process::id()));
        std::fs::create_dir_all(&base).expect("create the directory");
        let _base = TempDir(base.clone());
        let named = base.join("recipe-test-owner-named.lock");
        let file = File::create(&named).expect("create the file");
        file.set_modified(SystemTime::now() - 2 * SWEEP_MIN_AGE)
            .expect("set the age");
        // The label holds the absolute path. The read of a directory with a `.` step gives
        // another text for the same file.
        let referenced = vec![
            std::path::absolute(&named)
                .expect("absolute")
                .display()
                .to_string(),
        ];

        sweep_owner_lock_files(&base.join("."), &referenced);

        assert!(
            named.exists(),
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

    #[test]
    fn sweeps_only_old_unlocked_unreferenced_lock_files() {
        let dir = std::env::temp_dir().join(format!("recipe-db-sweep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create the directory");
        let _dir = TempDir(dir.clone());
        let old = SystemTime::now() - 2 * SWEEP_MIN_AGE;
        let make = |name: &str, age: SystemTime| {
            let path = dir.join(name);
            let file = File::create(&path).expect("create the file");
            file.set_modified(age).expect("set the age");
            (path, file)
        };
        let (stale, _stale) = make("recipe-test-owner-stale.lock", old);
        let (fresh, _fresh) = make("recipe-test-owner-fresh.lock", SystemTime::now());
        let (named, _named) = make("recipe-test-owner-named.lock", old);
        let (other, _other) = make("recipe-notes.txt", old);
        let (held, held_file) = make("recipe-test-owner-held.lock", old);
        held_file.try_lock().expect("lock the file");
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
}
