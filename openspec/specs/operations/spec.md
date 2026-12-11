# operations Specification

## Purpose
The operations capability describes how the recipe editor runs 24/7 on one Docker host. It covers the services, backups, health checks, timeouts, read-only mode, supervised jobs, and the event log.

## Requirements

### Requirement: Seven Compose services
The system SHALL run seven services on one Docker host: `proxy`, `backup-premigrate`, `migrate`, `app`, `db`, `backup`, and `walarchive`. The one-shot services `backup-premigrate` and `migrate` SHALL have `restart: no` (R04, A1).

#### Scenario: Start order of the services
- **GIVEN** the Compose file of the recipe editor
- **WHEN** the operator runs `docker compose up -d`
- **THEN** Docker starts `db` first and waits until `db` is healthy
- **AND** Docker runs `backup-premigrate` until it finishes, before `migrate` starts
- **AND** Docker starts `app` only after `migrate` finishes with exit code 0
- **AND** Docker starts `proxy` last

### Requirement: Healthcheck and restart policy
Every long-running service SHALL have a healthcheck and the restart policy `always`. The `app` service SHALL run the healthcheck `GET http://localhost:9000/readyz` every 10 seconds. Docker SHALL mark `app` unhealthy after 3 failed checks (R04, A1).

#### Scenario: Failed readiness checks
- **GIVEN** the service `app` with a readiness endpoint that returns `not ready`
- **WHEN** Docker runs the healthcheck of `app` and the check fails 3 times
- **THEN** Docker marks `app` unhealthy

### Requirement: HTTPS access through the proxy
Users SHALL reach the application over HTTPS through the `proxy` service. The `proxy` service SHALL handle TLS and redirect HTTP to HTTPS. Its HTTP site SHALL answer each path under `/export/` and under `/adapter/` with `403` and no redirect. In production, it SHALL read its certificate and key from secret files. It SHALL return `404` for `/healthz*` and `/readyz*` (A18, A55).

#### Scenario: Health path through the proxy
- **GIVEN** the service `proxy` in front of the service `app`
- **WHEN** a client sends `GET /healthz` to the public address
- **THEN** `proxy` returns `404`

#### Scenario: Readiness path through the proxy
- **GIVEN** the service `proxy` in front of the service `app`
- **WHEN** a client sends `GET /readyz?x=1` to the public address
- **THEN** `proxy` returns `404`

#### Scenario: Plain HTTP request
- **GIVEN** the service `proxy` with a site certificate
- **WHEN** a client sends `GET /login` over plain HTTP
- **THEN** `proxy` answers with a permanent redirect to the same path over HTTPS
- **AND** the answer holds CSP, `nosniff`, and `Referrer-Policy`, but no HSTS

#### Scenario: Plain HTTP request of an export path
- **GIVEN** the service `proxy` with a site certificate
- **WHEN** a client sends `GET /export/v1/machines/M12/recipes` over plain HTTP
- **THEN** `proxy` returns `403` without a `Location` header
- **AND** the request does not reach `app`

#### Scenario: Plain HTTP request of an adapter path
- **GIVEN** the service `proxy` with a site certificate
- **WHEN** a client sends `POST /adapter/v1/reports` over plain HTTP
- **THEN** `proxy` returns `403` without a `Location` header
- **AND** the request does not reach `app`

#### Scenario: HTMX request while the application restarts
- **GIVEN** the service `proxy` in front of the service `app`, and `app` does not answer
- **WHEN** a client sends a request with `HX-Request: true` to the public address
- **THEN** `proxy` returns `502` with `HX-Retarget: #error-panel` and `HX-Push-Url: false`
- **AND** the answer holds HSTS, CSP, `nosniff`, and `Referrer-Policy`, and no `Server` header

#### Scenario: Variant of a health path
- **GIVEN** the service `proxy` in front of the service `app`
- **WHEN** a client sends `GET /HEALTHZ`, `GET /healthz/`, or `GET /readyz%2F` to the public address
- **THEN** `proxy` returns `404` for each request

### Requirement: Pinned database image
The `db` service SHALL use a pinned PostgreSQL 16 image. The `initdb` run SHALL enable data checksums. It SHALL set the collation `C` for `lc-collate` and `C.UTF-8` for `lc-ctype` (A15).

#### Scenario: New database volume
- **GIVEN** an empty volume that the operator created with `docker volume create`
- **AND** the value `RECIPE_PGDATA_VOLUME` of `deploy/.env` names that volume
- **WHEN** the operator runs `docker compose up -d db`
- **THEN** the initdb run creates the cluster with data checksums enabled
- **AND** the initdb run sets the collation `C` for `lc-collate`

### Requirement: Forward-only migrations
Migrations SHALL be forward-only, and a changed checksum SHALL stop the migrator with an error. Only the service `migrate` SHALL hold the migrator secret. The service `app` SHALL NOT connect as `recipe_migrator` (R34).

#### Scenario: Changed migration file
- **GIVEN** the applied migration `0001_schema.sql` with a stored checksum
- **WHEN** the service `migrate` starts with a changed `0001_schema.sql`
- **THEN** the migrator stops with an error

### Requirement: Dump before a migration
The service `backup-premigrate` SHALL write a `pg_dump` with the suffix `_premigrate` before `migrate` applies a migration (R34).

#### Scenario: Dump before a release
- **GIVEN** a release with a new migration file
- **WHEN** the operator runs `docker compose up -d`
- **THEN** `backup-premigrate` writes the dump with the suffix `_premigrate`
- **AND** `migrate` runs after the dump finishes

### Requirement: Migrator lock and retries
The migrator SHALL take an advisory lock, so two migrators cannot run at the same time. It SHALL set `lock_timeout` to 2 seconds. It SHALL retry a migration that failed on SQLSTATE `55P03` up to 10 times, with a pause of 5 seconds (R31, R34).

#### Scenario: Lock timeout during a migration
- **GIVEN** a migration that waits longer than 2 seconds for a lock
- **WHEN** the service `migrate` runs the migration
- **THEN** the migrator runs the migration again after 5 seconds
- **AND** the migrator stops with an error after 10 failed retries

### Requirement: Application role check at startup
At startup, the service `app` SHALL check that `current_user` is `recipe_app`, is not a superuser, and owns no table. If a check fails, `app` SHALL refuse to serve (R30, R34).

#### Scenario: Application role is the migrator
- **GIVEN** the service `app` configured with the role `recipe_migrator`
- **WHEN** the service `app` starts
- **THEN** the role check fails
- **AND** `app` does not serve requests

### Requirement: First administrator
`recipe-server create-admin` SHALL read the login from `--login` and the password from stdin or from the file of `--password-file`. It SHALL connect as the role of `db.app_user`. It SHALL do nothing when an active Administrator exists. It SHALL check the password policy, set `must_change_password`, and write `UserCreated` with an empty actor (R21, R34, A23).

#### Scenario: First run of create-admin
- **GIVEN** a database with no active Administrator
- **WHEN** the operator runs `recipe-server create-admin` with the login `admin` and a password on stdin
- **THEN** the subcommand creates the Administrator `admin` with `must_change_password` set to true
- **AND** the audit log holds the action `UserCreated` with an empty actor

#### Scenario: Second run of create-admin
- **GIVEN** an active Administrator
- **WHEN** the operator runs `recipe-server create-admin` with a new login
- **THEN** the subcommand does nothing
- **AND** the subcommand writes one `INFO` line and exits with code 0

#### Scenario: Password outside the policy
- **GIVEN** a database with no active Administrator
- **WHEN** the operator runs `recipe-server create-admin` with the login `admin` and a password of 11 characters on stdin
- **THEN** the subcommand creates no user
- **AND** the subcommand writes one `ERROR` line with `E-IDN-006` and exits with code 1

#### Scenario: Password from a terminal
- **GIVEN** a database with no active Administrator
- **WHEN** the operator runs `recipe-server create-admin` with the login `admin` and stdin connected to a terminal
- **THEN** the subcommand reads no password, creates no user, and exits with code 1

#### Scenario: Password file with two lines
- **GIVEN** a password file with two lines
- **WHEN** the operator runs `recipe-server create-admin` with the login `admin` and `--password-file` set to that file
- **THEN** the subcommand creates no user and exits with code 1
- **AND** the output holds no line of the file

### Requirement: Durability settings of PostgreSQL
The `db` service SHALL set `fsync`, `synchronous_commit`, and `full_page_writes` to `on`. The `db` service SHALL set `wal_level` to `replica` and `archive_mode` to `off`, because `walarchive` streams WAL with `pg_receivewal` (R31, A35).

#### Scenario: Commit durability
- **GIVEN** the service `db` with the settings of this requirement
- **WHEN** a command commits a change
- **THEN** PostgreSQL writes the commit to disk before the client gets the result

### Requirement: Nightly dump
The service `backup` SHALL write a dump at 02:00 UTC every day to the `backups` volume. The dump SHALL exclude the data of `session` and `login_attempt`. The same run SHALL write the roles with `pg_dumpall --globals-only` and the row count of each table except these two. One SHA-256 manifest SHALL cover the files of the set. After a successful dump, the service SHALL delete the sets older than 30 days (R31, A16).

#### Scenario: Nightly dump run
- **GIVEN** the service `backup` and the clock at 02:00 UTC
- **WHEN** the dump run ends without an error
- **THEN** `backup` has written `recipe_<YYYYMMDD_HHMM>.dump`, the globals file, the counts file, and the manifest `recipe_<YYYYMMDD_HHMM>.dump.sha256` last
- **AND** `backup` deletes the sets older than 30 days only after the new set is complete

#### Scenario: Failed dump run
- **GIVEN** the service `backup` with sets older than 30 days and a database that does not answer
- **WHEN** the dump run fails
- **THEN** `backup` writes an `ERROR` event
- **AND** every old set stays

#### Scenario: Newest sets stay
- **GIVEN** a newest daily set and a newest `_premigrate` set, both older than 30 days
- **WHEN** a dump run deletes the old sets
- **THEN** both newest sets stay

#### Scenario: Name of the new set exists
- **GIVEN** a file in the `backups` volume with a name of the new set
- **WHEN** the dump run starts
- **THEN** `backup` writes an `ERROR` event
- **AND** no file in the `backups` volume changes

### Requirement: Continuous WAL archive
The service `walarchive` SHALL stream WAL to a bind mount on a second disk with `pg_receivewal`. It SHALL write a weekly base backup to the same disk. With the second disk, the recovery point objective SHALL be minutes, and the recovery time objective SHALL be 1 hour (R31, A35).

#### Scenario: Weekly base backup
- **GIVEN** the service `walarchive` with the second disk mounted
- **WHEN** the weekly base backup runs
- **THEN** `walarchive` writes the base backup to the second disk

### Requirement: Recovery point without the second disk
Without the second disk, the recovery point objective SHALL be 24 hours (A35).

#### Scenario: Host without the second disk
- **GIVEN** a host without the second disk
- **WHEN** the operator plans a recovery
- **THEN** the most recent recoverable state is up to 24 hours old

### Requirement: Restore test
The service `backup` SHALL run the restore test every Sunday at 05:00 UTC. It SHALL also run the test on demand before each release and in steps 5 and 6 of the upgrade procedure. The test SHALL check the manifest. It SHALL restore the newest set into a private scratch cluster and SHALL write one result line to the event log (R31, A16).

#### Scenario: Restore test before a release
- **GIVEN** a complete set in the `backups` volume
- **WHEN** the operator runs the restore test
- **THEN** the test restores the set into a scratch cluster that is not the production cluster
- **AND** the test writes the result to the event log
- **AND** a failed restore test writes an `ERROR` event

#### Scenario: Restore test after an upgrade
- **GIVEN** an upgrade whose migration adds a function to `restore-code.expected`
- **AND** the operator gives `backup` the image of the new release
- **WHEN** the operator runs `backup-now` and then the restore test
- **THEN** the test selects the `_now` set and passes

#### Scenario: Manifest mismatch
- **GIVEN** a set whose dump file differs from its manifest
- **WHEN** the restore test runs
- **THEN** the test restores nothing and writes an `ERROR` event

#### Scenario: Changed function body
- **GIVEN** a set whose dump holds a known function with a changed body
- **AND** no generated column of the dump calls that function
- **WHEN** the restore test runs
- **THEN** the test stops before the data load and writes an `ERROR` event
- **AND** the changed function does not run

#### Scenario: Unknown trigger in the dump
- **GIVEN** a set whose dump holds a trigger that `restore-code.expected` does not hold
- **WHEN** the restore test runs
- **THEN** the test stops before the data load and writes an `ERROR` event

#### Scenario: Changed trigger definition
- **GIVEN** a set whose dump holds a known trigger with a changed definition
- **WHEN** the restore test runs
- **THEN** the test stops before the row counts and writes an `ERROR` event

#### Scenario: Refused kind
- **GIVEN** a set whose dump holds an entry of the kind `PROCEDURE`
- **WHEN** the restore test runs
- **THEN** the test stops before the data load and writes an `ERROR` event
- **AND** the test restores nothing

#### Scenario: Aggregate, materialized view, or operator in the dump
- **GIVEN** a set whose dump holds an aggregate, a materialized view, or an operator
- **WHEN** the restore test runs
- **THEN** the test stops before the data load

#### Scenario: Changed check constraint or generated column
- **GIVEN** a set whose dump holds a `CHECK` constraint or a generated column with code that differs from `restore-code.expected`
- **WHEN** the restore test runs
- **THEN** the test stops before the data load

#### Scenario: Unknown event trigger in the dump
- **GIVEN** a set whose dump holds an event trigger that `restore-code.expected` does not hold
- **WHEN** the restore test runs
- **THEN** the test stops before the data load and writes an `ERROR` event

#### Scenario: Changed trigger after the post-data restore
- **GIVEN** a set whose dump holds a trigger with code or enabled state that differs from `restore-code.expected`
- **WHEN** the restore of `post-data` completes
- **THEN** the restore test fails

#### Scenario: Row counts, audit chain, and login roles
- **GIVEN** a complete set with a counts file
- **WHEN** the restore test runs
- **THEN** the test compares the row counts with the counts file
- **AND** the test runs the audit chain check
- **AND** the test logs in with each login role

### Requirement: Health endpoints on the internal port
The service `app` SHALL serve `/healthz` and `/readyz` on the internal port 9000 only. Both endpoints SHALL return the plain text `ok` with the status 200, or the plain text `not ready` with the status 503. They SHALL return no version, host name, or check detail (R30).

#### Scenario: Health endpoint on the public port
- **GIVEN** the public listener of the service `app` on port 8080
- **WHEN** a client sends `GET /readyz` to port 8080
- **THEN** the response has the status 404

#### Scenario: Status of a readiness failure
- **GIVEN** the service `app` whose database does not answer
- **WHEN** a client sends `GET /readyz` on port 9000
- **THEN** the response has the status 503 and the body `not ready`

### Requirement: Readiness check
The endpoint `/readyz` SHALL return `not ready` when a pooled connection cannot run `SELECT 1` within 2 seconds. It SHALL also return `not ready` when a migration of the binary is missing in the database, has another checksum, or when a failed migration row exists. A database with a newer migration SHALL stay ready. The endpoint SHALL cache its result for 5 seconds (R30, R34).

#### Scenario: Database does not answer
- **GIVEN** the service `db` that does not answer
- **WHEN** a client sends `GET /readyz` on port 9000
- **THEN** the endpoint returns `not ready`

#### Scenario: Previous image on a newer schema
- **GIVEN** a database with the migrations `0001` to `0007` and an `app` binary that holds `0001` to `0006`
- **WHEN** a client sends `GET /readyz` on port 9000
- **THEN** the endpoint returns `ok`

#### Scenario: Changed checksum of an applied migration
- **GIVEN** a database whose row of `0002` has a checksum that differs from the binary
- **WHEN** a client sends `GET /readyz` on port 9000
- **THEN** the endpoint returns `not ready`

### Requirement: Graceful shutdown
On `SIGTERM`, the service `app` SHALL stop accepting new connections and SHALL let requests in flight finish. After 30 seconds, `app` SHALL close the pool and exit with code 0. The Compose setting `stop_grace_period` of `app` SHALL be 40 seconds (R30).

#### Scenario: Shutdown with a request in flight
- **GIVEN** the service `app` with one request in flight
- **WHEN** Docker sends `SIGTERM` to `app`
- **THEN** `app` stops accepting new connections
- **AND** `/readyz` returns `not ready`
- **AND** `app` exits with code 0 after the request finishes or after 30 seconds

### Requirement: Request timeout
After 30 seconds, the service `app` SHALL stop an HTTP request and return `E-WEB-009`. This limit SHALL apply to every path except the export paths under `/export/v1/`, which keep their own limits (R30, ADR-0072).

#### Scenario: Slow request
- **GIVEN** an HTTP request to `app` on a path outside `/export/v1/`
- **WHEN** the request runs for more than 30 seconds
- **THEN** the response has the code `E-WEB-009`

#### Scenario: Export outlasts the request timeout
- **GIVEN** a request to a path under `/export/v1/` whose handler commits its `VersionExported` entry after 30 seconds
- **WHEN** the handler returns its answer
- **THEN** the client gets the answer of the handler
- **AND** the response does not have the code `E-WEB-009`

### Requirement: Statement timeout
A SQL statement that runs longer than 10 seconds SHALL stop and return `E-DB-002` (R30).

#### Scenario: Long statement
- **GIVEN** a SQL statement of a command
- **WHEN** the statement runs for more than 10 seconds
- **THEN** the command returns the code `E-DB-002`

### Requirement: Lock and pool timeouts
A lock wait longer than 2 seconds SHALL return `E-DB-001`. A wait for a pooled connection longer than 5 seconds SHALL return `E-DB-004` (R30).

#### Scenario: Lock wait
- **GIVEN** a command that waits for a row lock held by another transaction
- **WHEN** the wait lasts more than 2 seconds
- **THEN** the command returns the code `E-DB-001`

#### Scenario: Pool wait
- **GIVEN** all pooled connections of `app` in use
- **WHEN** a command waits for a connection for more than 5 seconds
- **THEN** the command returns the code `E-DB-004`

### Requirement: Panic in a request
A panic in an HTTP request on the public listener SHALL give `E-WEB-010` with the `request_id` of the request. The open transaction SHALL roll back, and the process SHALL keep serving requests (R30, A41). The health router has no `CatchPanicLayer`. A panic in a health request SHALL end only its connection. The connection task SHALL contain that panic (`reliability.md` §2.4 rule 6).

#### Scenario: Panic in a handler
- **GIVEN** a request on the public listener whose handler panics
- **WHEN** the panic occurs
- **THEN** the response has the code `E-WEB-010`
- **AND** the body holds the same `request_id` as the header `X-Request-Id`
- **AND** `app` serves the next request

#### Scenario: Panic on an export route
- **GIVEN** a request to a path under `/export/v1/` whose handler panics
- **WHEN** the panic occurs
- **THEN** the response is a JSON object with the code `E-WEB-010`, a message, and the `request_id`

### Requirement: Restart of a panicked job
A panic in a supervised job SHALL restart the job after 10 seconds (R30, A41).

#### Scenario: Panic in the job alerts
- **GIVEN** the job `alerts` that panics in one iteration
- **WHEN** 10 seconds pass after the panic
- **THEN** the job `alerts` runs again

### Requirement: Panic in a blocking task
A panic in a `spawn_blocking` task SHALL give `E-WEB-011` (R30, A41).

#### Scenario: Panic in password hashing
- **GIVEN** a `Login` request whose Argon2id hashing panics
- **WHEN** the `JoinError` reaches the use case
- **THEN** the response has the code `E-WEB-011`

### Requirement: Watchdog
The watchdog thread SHALL probe the internal health listener every 10 seconds. After 3 failed probes in 30 seconds, the watchdog SHALL stop the process with exit code 70. Docker SHALL restart the container (A41).

#### Scenario: Stalled runtime
- **GIVEN** the service `app` with a stalled runtime
- **WHEN** the watchdog gets 3 failed probes within 30 seconds
- **THEN** the watchdog writes one `ERROR` line
- **AND** the watchdog stops the process with exit code 70
- **AND** Docker restarts the container

### Requirement: Read-only mode start
The application SHALL enter read-only mode when the free space on `pgdata` falls below 5 %. It SHALL also enter read-only mode when the job `disk_check` cannot measure the free space on `pgdata` on a system with `statvfs`. This rule SHALL also hold for the first run at startup (R31, A24, ADR-0073).

#### Scenario: Low disk space
- **GIVEN** the free space on `pgdata` at 4 %
- **WHEN** the job `disk_check` measures the free space
- **THEN** the application enters read-only mode

#### Scenario: Unreadable data volume
- **GIVEN** the running service `app` with read-only mode off, and a `statvfs` call on `pgdata` that fails
- **WHEN** the job `disk_check` runs
- **THEN** the application enters read-only mode
- **AND** the event log holds one `WARN` line of the fault

#### Scenario: Unreadable data volume at startup
- **GIVEN** a `statvfs` call on `pgdata` that fails
- **WHEN** the service `app` starts and the first request is `POST /recipes`
- **THEN** the server opens its listeners
- **AND** the response has the code `E-WEB-006`

### Requirement: Read-only mode end
The application SHALL leave read-only mode without a restart when the free space on `pgdata` rises above 10 % (A24).

#### Scenario: Free space recovers
- **GIVEN** the application in read-only mode and the free space at 11 %
- **WHEN** the job `disk_check` measures the free space
- **THEN** the application leaves read-only mode without a restart

### Requirement: Disk space warning
The application SHALL write a `WARN` event every 10 minutes when the free space on `pgdata` falls below 15 % (A24).

#### Scenario: Warning threshold
- **GIVEN** the free space on `pgdata` at 14 %
- **WHEN** 10 minutes pass
- **THEN** the event log holds a `WARN` event about the free space

### Requirement: No write in read-only mode
In read-only mode, a command that gets `E-WEB-006` SHALL write nothing (A24).

#### Scenario: Write command in read-only mode
- **GIVEN** the application in read-only mode
- **WHEN** a ProcessEngineer runs `CreateRecipe` with the reference number `R-100`
- **THEN** the system creates no recipe `R-100`
- **AND** the system writes no audit entry

### Requirement: Supervised jobs
The application SHALL run the jobs `cleanup`, `disk_check`, `audit_chain_check`, `heartbeat`, `clock_check`, and `alerts` inside the service `app` (R30).

#### Scenario: Job list
- **GIVEN** the stopped service `app`
- **WHEN** the service `app` starts
- **THEN** the six supervised jobs run inside `app`

### Requirement: Job intervals
The job `disk_check` SHALL run every 30 seconds. The job `heartbeat` SHALL write `heartbeat.last_at` in `app_setting` every 5 minutes, with no audit entry (R30).

#### Scenario: Interval of the heartbeat job
- **GIVEN** the job `heartbeat` in the running state
- **WHEN** 5 minutes pass
- **THEN** the job writes `heartbeat.last_at` in `app_setting`
- **AND** the job writes no audit entry

### Requirement: Cleanup job
The job `cleanup` SHALL delete expired sessions and login attempts older than 24 hours. The job SHALL delete login attempts in batches of 5 000 rows. Each batch SHALL run in its own transaction, and the job SHALL write no audit entry (R30).

#### Scenario: Old login attempts
- **GIVEN** 12 000 login attempts older than 24 hours
- **WHEN** the job `cleanup` runs
- **THEN** the job deletes the login attempts in batches of 5 000 rows
- **AND** the job writes no audit entry

### Requirement: Event log format
The application SHALL write one JSON object per line to stdout. Each HTTP response SHALL carry the `request_id` in the header `X-Request-Id`. This includes the responses of the internal health router, which SHALL log the finish line of a request at the level `DEBUG` (R37).

#### Scenario: HTTP request logged
- **GIVEN** an HTTP request to the application
- **WHEN** the request finishes
- **THEN** the event log holds one JSON line with the field `request_id`
- **AND** the response holds the header `X-Request-Id` with the same value

#### Scenario: Health request
- **GIVEN** the service `app` with the log filter `info`
- **WHEN** Docker sends `GET /healthz` to port 9000
- **THEN** the response holds the header `X-Request-Id` and the security headers of `api.md` section 9
- **AND** the event log holds no line for the request

### Requirement: Log level by HTTP status
The application SHALL log an input error from a user, HTTP 4xx, at level `INFO`. It SHALL log an HTTP 5xx response at level `ERROR`. The finish line of the internal health router SHALL have the level `DEBUG` for every status (R35).

#### Scenario: Input error
- **GIVEN** a form with a value outside its process limit
- **WHEN** the request returns the status `422`
- **THEN** the event log holds an `INFO` line for the request

#### Scenario: Readiness failure
- **GIVEN** the service `app` whose database does not answer
- **WHEN** Docker sends `GET /readyz` to port 9000 and gets the status 503
- **THEN** the event log holds no `ERROR` line for the request

### Requirement: One log line per error
The application SHALL log each error once, in the HTTP mapping of `recipe-web` or at the loop boundary of a job. A job SHALL add the field `job` to the log line of its error (R35).

#### Scenario: Storage error in a request
- **GIVEN** a request whose use case returns a storage error
- **WHEN** the error reaches the HTTP mapping
- **THEN** the event log holds one `ERROR` line for the error
- **AND** no lower layer writes a log line for the error

### Requirement: Redaction in the event log
The event log SHALL NOT hold passwords, password hashes, session tokens, cookies, CSRF values, or secrets (R37).

#### Scenario: Login request logged
- **GIVEN** a `POST /login` request with a password
- **WHEN** the application logs the request
- **THEN** the log line holds no password and no password hash

### Requirement: Secrets as files
The services SHALL get every password and key as a Docker secret file. The application SHALL read a secret only through a `*_FILE` variable. The key files of `login_hmac_key` and `csrf_signing_key` SHALL hold the newest key first. The server SHALL sign with the first key and SHALL accept every key in the file. After a rotation, the operator SHALL keep the old key for 24 hours (R04, R34).

#### Scenario: Key rotation
- **GIVEN** the key file of `csrf_signing_key` with a new key on the first line and the old key on the second line
- **WHEN** a browser sends a pre-session CSRF cookie that the old key signed
- **THEN** the server accepts the cookie
- **AND** the server signs each new cookie with the new key

### Requirement: Clock skew warning
The job `clock_check` SHALL compare the clock of `app` with the clock of `db` at startup and every hour. The job SHALL write a `WARN` event when the difference is above 5 seconds (R37).

#### Scenario: Skew of 7 seconds
- **GIVEN** a clock difference of 7 seconds between `app` and `db`
- **WHEN** the job `clock_check` runs
- **THEN** the event log holds a `WARN` event about the clock skew

### Requirement: Alert conditions
The job `alerts` SHALL check the alert conditions of `reliability.md` section 3.7 every 60 seconds. For each active condition, the job SHALL write one `WARN` line with the field `alert` (R37, ADR-0073, ADR-0075).

#### Scenario: Panic count above the limit
- **GIVEN** 4 panic events within 10 minutes
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert`

#### Scenario: Audit chain break of the last night
- **GIVEN** a `security_event` row of the kind `audit_chain_broken` that is 20 hours old
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert` for the audit chain check

#### Scenario: Old audit chain break
- **GIVEN** a newest `security_event` row of the kind `audit_chain_broken` that is 30 hours old
- **WHEN** the job `alerts` runs
- **THEN** the event log holds no alert for the audit chain check

#### Scenario: Unreadable backup directory
- **GIVEN** a backup directory that the job cannot read
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line of the fault
- **AND** the event log holds one `WARN` line with the field `alert` for the dump age

#### Scenario: Unreadable disk mount
- **GIVEN** a `statvfs` call on the mount of `walarchive` that fails
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line of the fault
- **AND** the event log holds one `WARN` line with the field `alert` `low_disk` and the field `volume` `walarchive`

#### Scenario: Two low volumes
- **GIVEN** free disk below `disk.warn_percent` on `backups` and on `walarchive`, and a webhook URL
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert` `low_disk` for each of the two volumes
- **AND** the job sends one `POST` with the body `{"alert":"low_disk"}`

#### Scenario: Audit chain break younger than 26 hours
- **GIVEN** a newest `security_event` row of the kind `audit_chain_broken` that is 25 hours old, which is younger than 26 hours
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert` for the audit chain check

### Requirement: Startup settings comparison
At startup, the server SHALL compare each of its configuration keys with the stored value in `app_setting` in one transaction. For each changed value, the server SHALL write one `SettingChanged` audit entry with `actor = None`. The comparison SHALL also run in read-only mode (A24, A34, A55).

#### Scenario: Changed separation of duties
- **GIVEN** the stored value `true` of `approval.separation_of_duties`
- **WHEN** the operator runs `docker compose up -d app` with `approval.separation_of_duties` set to `false`
- **THEN** the audit log holds one `SettingChanged` entry with the old value `true` and the new value `false`

#### Scenario: Comparison in read-only mode
- **GIVEN** free space on `pgdata` at 4 % and a changed value of `session.idle_timeout`
- **WHEN** the service `app` starts
- **THEN** the audit log holds one `SettingChanged` entry for `session.idle_timeout`
- **AND** every command except `Login`, `Logout`, `ExportVersion`, `ExportPlcConnection`, and `ReportLoadResult` returns `E-WEB-006`
- **AND** the status reports of the adapters apply

### Requirement: Failed startup settings comparison
If the startup settings comparison fails, the server SHALL write one `ERROR` line and SHALL NOT start (A34).

#### Scenario: Comparison transaction fails
- **GIVEN** a startup settings comparison whose transaction fails
- **WHEN** the service `app` starts
- **THEN** the server writes one `ERROR` line
- **AND** the server does not open its listeners

### Requirement: Storage error of a known constraint
The database can reject a duplicate key or a missing reference. Then the system SHALL return the domain error that the constraint name gives for the command. `reliability.md` section 1.1 lists these constraint names (R35, R36).

#### Scenario: Duplicate reference number found by the database
- **GIVEN** two requests that run `CreateRecipe` with the reference number `R-100` at the same time
- **WHEN** the database rejects the second insert with the constraint `recipe_reference_unique`
- **THEN** the system rejects the second command with `E-RCP-001`

#### Scenario: Missing parent unit found by the database
- **GIVEN** a request that runs `AddUnit` on `M12` with the parent path `U1`
- **WHEN** the database rejects the insert with the constraint `unit_parent_exists`
- **THEN** the system rejects the command with `E-PLT-003`

### Requirement: Storage error of an unknown constraint
When the database rejects a duplicate key of a constraint that the command does not know, the system SHALL return `E-DB-006`. When it rejects a missing reference of a constraint that the command does not know, the system SHALL return `E-DB-007` (R35, R36).

#### Scenario: Duplicate key of an unknown constraint
- **GIVEN** a command whose insert breaks a unique constraint that the command does not map
- **WHEN** the database rejects the insert
- **THEN** the system rejects the command with `E-DB-006`
- **AND** the transaction of the command writes nothing

#### Scenario: Missing reference of an unknown constraint
- **GIVEN** a command whose insert breaks a foreign key that the command does not map
- **WHEN** the database rejects the insert
- **THEN** the system rejects the command with `E-DB-007`
- **AND** the transaction of the command writes nothing

### Requirement: Roles from the database init script
The `db` init script SHALL create the roles `recipe_migrator`, `recipe_app`, `recipe_backup`, `recipe_replicator`, and `audit_owner`, and the database `recipe`, once, on an empty volume. It SHALL read each password from a secret file. It SHALL revoke `CONNECT` and `TEMPORARY` of `PUBLIC` on `recipe`, `postgres`, and `template1`. `recipe_app` SHALL NOT hold `pg_read_all_stats`. Only this script and `restore-volume` SHALL create a role in a production cluster (R04, R34, A1).

#### Scenario: First start on an empty volume
- **GIVEN** an empty volume of the service `db` and the four password secret files
- **WHEN** the service `db` starts for the first time
- **THEN** the five roles and the database `recipe` exist
- **AND** `PUBLIC` holds no `CONNECT` and no `TEMPORARY` privilege on `recipe`

#### Scenario: Replication role
- **GIVEN** the database `recipe` after the first start
- **WHEN** `recipe_replicator` connects to `recipe` as a normal session
- **THEN** the database rejects the connection
- **AND** `recipe_replicator` holds no privilege on any table

#### Scenario: Normal session on the maintenance database
- **GIVEN** the database `postgres` after the first start
- **WHEN** `recipe_app` or `recipe_replicator` connects to `postgres` as a normal session
- **THEN** the database rejects the connection

#### Scenario: Statistics of other sessions
- **GIVEN** a session of `recipe_app`
- **WHEN** the session reads the column `query` of `pg_stat_activity` for a session of another role
- **THEN** the column holds no statement text

#### Scenario: Cluster of the restore into a new volume
- **GIVEN** a volume that `restore-volume` filled from a backup set
- **WHEN** the service `db` starts on that volume for the first time
- **THEN** the init script does not run
- **AND** the roles and the database `recipe` are those of the set

### Requirement: Least privilege of the application role
The role `recipe_app` SHALL hold exactly the grants of `data-model.md` sections 5.2, 5.4, and 5.5. It SHALL NOT be a superuser, own a table, or switch to another role. An `UPDATE` of a column outside its grant SHALL fail with SQLSTATE `42501` before a trigger runs (R20, R29, R34).

#### Scenario: Update of a frozen version column
- **GIVEN** the approved version 2 of the recipe `R-100`
- **WHEN** `recipe_app` runs an `UPDATE` of `number`, `recipe_id`, `based_on_version_id`, or `row_version` of version 2
- **THEN** the database rejects the statement with SQLSTATE `42501`
- **AND** version 2 does not change

#### Scenario: Delete of a machine row
- **GIVEN** the live machine `M12`
- **WHEN** `recipe_app` runs a `DELETE` of the row of `M12`
- **THEN** the database rejects the statement with SQLSTATE `42501`
- **AND** the row of `M12` stays

#### Scenario: Role switch
- **GIVEN** a session of `recipe_app`
- **WHEN** the session runs `SET ROLE audit_owner`
- **THEN** the database rejects the statement

#### Scenario: Replication state as the application role
- **GIVEN** a session of `recipe_app` and the service `walarchive` that streams WAL
- **WHEN** the session runs `SELECT * FROM replication_state()`
- **THEN** the result has one row with `connected` set to true

### Requirement: Trigger code of a storage error
When a database trigger rejects a write, the system SHALL return the code at the start of the trigger message. The error SHALL carry the user message of that code. When a `CHECK` constraint without a trigger code rejects a write, the system SHALL return `E-DB-003`. A deadlock SHALL return `E-DB-001` (R35, R36).

#### Scenario: Parameter write in an approved version
- **GIVEN** the approved version 2 of the recipe `R-100`
- **WHEN** a write of a parameter row of version 2 reaches the database
- **THEN** the system rejects the write with `E-RCP-031`
- **AND** the transaction of the write changes nothing

#### Scenario: Check constraint without a trigger code
- **GIVEN** the live machine `M12`
- **WHEN** a write of the machine name with 201 characters reaches the database
- **THEN** the system rejects the write with `E-DB-003`

### Requirement: Idle transaction limit
The database SHALL end a session of `app` that stays idle inside an open transaction for more than 15 seconds. The open transaction SHALL roll back (R30).

#### Scenario: Idle transaction
- **GIVEN** a connection of `app` with an open transaction
- **WHEN** the connection sends no statement for more than 15 seconds
- **THEN** the database ends the session
- **AND** the transaction writes nothing

### Requirement: Configuration of the migrator
The subcommand `recipe-server migrate` SHALL read the connection values from its configuration and the password of `recipe_migrator` only from the file that `secrets.migrator_password_file` names. When it cannot read a value, it SHALL write one `ERROR` line and exit with code 1 before it connects (R34).

#### Scenario: Missing secret file
- **GIVEN** a configuration with `secrets.migrator_password_file` set to a path without a file
- **WHEN** the operator runs `recipe-server migrate`
- **THEN** the subcommand writes one `ERROR` line
- **AND** the subcommand exits with code 1 and applies no migration

#### Scenario: Migration of an empty database
- **GIVEN** the database `recipe` after the first start of `db` and a valid configuration
- **WHEN** the operator runs `recipe-server migrate`
- **THEN** the migrator applies every migration of the binary, from `0001_schema.sql` to `0006`, as `recipe_migrator`
- **AND** the subcommand exits with code 0

### Requirement: No row values in the log of a storage error
The log line of a storage error SHALL hold the error code and the messages of the error chain. It SHALL NOT hold the row values of a database detail. The database server SHALL log the errors of the application role without their detail (R35, R37).

#### Scenario: Not-null failure on a user row
- **GIVEN** a write of an `app_user` row that fails on a `NOT NULL` column
- **WHEN** the error reaches the HTTP mapping
- **THEN** the event log holds the code of the error
- **AND** the event log and the server log of `db` hold no `$argon2id$`

### Requirement: Health probe subcommand
The subcommand `recipe-server healthcheck` SHALL send `GET` to the internal listener and exit with code 0 only for the status 200. It SHALL read no secret, open no database connection, and end within 3 seconds. The Compose healthcheck of `app` SHALL use it (R30, A41).

#### Scenario: Ready application
- **GIVEN** the service `app` whose `/readyz` returns `ok`
- **WHEN** Docker runs `recipe-server healthcheck` in the container
- **THEN** the subcommand exits with code 0

#### Scenario: Listener does not answer
- **GIVEN** a process that accepts the connection on port 9000 and sends no answer
- **WHEN** the operator runs `recipe-server healthcheck`
- **THEN** the subcommand exits with code 1 after at most 3 seconds

### Requirement: Startup order of the server
At startup, `serve` SHALL check its configuration and both key files. Before it opens a listener, `serve` SHALL also measure the free space on `pgdata` and compare the settings. It SHALL open the internal listener before the public listener and before the watchdog counts a failed probe. When a step fails, `main` SHALL write one `ERROR` line and exit with code 1. This count excludes the line of the panic hook (R30, A24, A41, ADR-0061 (j)).

#### Scenario: Key file with a carriage return
- **GIVEN** the key file of `csrf_signing_key` with a carriage return
- **WHEN** the service `app` starts
- **THEN** the server writes one `ERROR` line that names the key and not its content
- **AND** the server opens no listener and exits with code 1

#### Scenario: Low disk at startup
- **GIVEN** free space on `pgdata` at 4 %
- **WHEN** the service `app` starts and the first request is `POST /recipes`
- **THEN** the response has the code `E-WEB-006`

### Requirement: Header and body read timeout
The service `app` SHALL close a connection that does not send its request headers within 10 seconds. It SHALL stop a request whose body does not arrive within 10 seconds and return `E-WEB-009` (R30).

#### Scenario: Slow request headers
- **GIVEN** a client that opens a connection to port 8080 and sends one header line
- **WHEN** 10 seconds pass without the end of the headers
- **THEN** the service `app` closes the connection

#### Scenario: Slow request body
- **GIVEN** a `POST /login` with a declared body of 100 bytes and 10 bytes sent
- **WHEN** 10 seconds pass without the rest of the body
- **THEN** the response has the code `E-WEB-009`

### Requirement: Health during the drain
During the drain after `SIGTERM`, the internal listener SHALL keep serving. `/healthz` SHALL return `ok`, and `/readyz` SHALL return `not ready`. The watchdog SHALL stop at the signal, so the process exits with code 0 (R30, A41). After both pools close, the internal listener SHALL stop and close its open connections at once (R30, A41).

#### Scenario: Drain with a slow request
- **GIVEN** the service `app` with one request in flight that runs for 20 seconds
- **WHEN** Docker sends `SIGTERM` to `app`
- **THEN** `/healthz` on port 9000 returns `ok` during the drain
- **AND** the client of the request gets its answer
- **AND** `app` exits with code 0

#### Scenario: Internal listener after the pool close
- **GIVEN** the service `app` after `SIGTERM` with an open connection on port 9000
- **WHEN** both pools close
- **THEN** the internal listener closes that connection at once
- **AND** `app` exits with code 0 within 40 seconds

### Requirement: Database connection without environment values
The subcommands `serve`, `migrate`, and `create-admin` SHALL refuse to start when a variable whose name starts with `PG` is set. Each SHALL write one `ERROR` line that names the variable and not its value, and exit with code 1. The server SHALL build its connections only from its configuration and secret files, without the password file of libpq. The TLS mode SHALL be `disable` inside the Compose network (R34, R38).

#### Scenario: Environment value of the password
- **GIVEN** the environment value `PGPASSWORD` with a wrong password and a valid password secret file
- **WHEN** the service `app` starts
- **THEN** the server writes one `ERROR` line that names `PGPASSWORD` and not its value
- **AND** the server opens no database connection and exits with code 1

#### Scenario: Environment value of the options
- **GIVEN** the environment value `PGOPTIONS` and a valid configuration
- **WHEN** the operator runs `recipe-server migrate`
- **THEN** the subcommand writes one `ERROR` line that names `PGOPTIONS`
- **AND** the subcommand exits with code 1 and applies no migration

### Requirement: Network isolation of the services
The Compose file SHALL connect only `proxy` to the network `edge`, which holds the published ports. It SHALL connect only `app` to the network `egress` for outbound calls. It SHALL connect the seven services to the network `backend` with `internal: true`. Each service SHALL drop every Linux capability and run with `no-new-privileges`. Only `proxy` SHALL get `NET_BIND_SERVICE` back (R04, R34).

#### Scenario: Network of the database
- **GIVEN** the Compose file of the recipe editor
- **WHEN** the operator reads the networks of the service `db`
- **THEN** `db` is only on the network `backend`
- **AND** the network `backend` has `internal: true`

#### Scenario: Outbound network of the application
- **GIVEN** the Compose file of the recipe editor
- **WHEN** the operator reads the members of the network `egress`
- **THEN** `app` is the only member
- **AND** no service publishes a port on `egress`

#### Scenario: Capabilities of the application
- **GIVEN** the running service `app`
- **WHEN** the operator reads the capabilities of the container
- **THEN** the container holds no Linux capability

### Requirement: Client rules of the database
The init script of the `db` service SHALL replace the catch-all line of `pg_hba.conf` of the image. The roles `recipe_migrator`, `recipe_app`, `recipe_backup`, and `recipe_replicator` SHALL connect only from the subnet of `backend`. The role `postgres` SHALL connect only through the local socket, and only from a process of the system user `postgres`. The healthcheck SHALL use the role name `pg_isready`, which no script creates. The server SHALL reject every other connection (R34, A1).

#### Scenario: Superuser over TCP
- **GIVEN** the database after the first start
- **WHEN** a client connects as `postgres` over TCP from the subnet of `backend`
- **THEN** the database rejects the connection

#### Scenario: Superuser through the socket
- **GIVEN** the database after the first start
- **WHEN** a process of the system user `postgres` in the container connects as `postgres` through the socket
- **THEN** the database accepts the connection without a password

#### Scenario: Superuser through the socket from another system user
- **GIVEN** the database after the first start
- **WHEN** a process of the system user `root` in the container connects as `postgres` through the socket
- **THEN** the database rejects the connection

#### Scenario: Healthcheck of the database
- **GIVEN** the running service `db`
- **WHEN** Docker runs the healthcheck of `db`
- **THEN** the healthcheck passes
- **AND** the log of `db` holds no `FATAL` line for the probe

### Requirement: Connect timeout of the migrator
The subcommand `recipe-server migrate` SHALL stop with one `ERROR` line and exit with code 1 when it cannot connect within 10 seconds (R30, R34).

#### Scenario: Database does not accept connections
- **GIVEN** a database host that accepts no connection
- **WHEN** the operator runs `recipe-server migrate`
- **THEN** the subcommand exits with code 1 after about 10 seconds

### Requirement: Image of the application
The image of `recipe-server` SHALL run as a user that is not root. It SHALL hold no shell and no package manager. The Compose file SHALL name each image of the project with a version tag and each external image with a pinned digest (R04, R34).

#### Scenario: User of the application container
- **GIVEN** the running service `app`
- **WHEN** the operator reads the user of the container
- **THEN** the user id is 65532

### Requirement: Disks of the backup and the WAL archive
The volumes `backups` and `walarchive` SHALL bind to directories on the second disk. The scripts of `backup` and `walarchive` SHALL refuse to start when the marker file of the disk is missing. The healthcheck of `backup` SHALL fail when the backup path is on the filesystem of `pgdata` (R31, A35).

#### Scenario: Backup path on the data filesystem
- **GIVEN** a `backups` volume on the same filesystem as `pgdata`
- **WHEN** Docker runs the healthcheck of `backup`
- **THEN** the healthcheck fails

#### Scenario: Second disk not mounted
- **GIVEN** a backup directory without the marker file
- **WHEN** the service `backup` starts
- **THEN** the service writes an `ERROR` line and writes no dump

### Requirement: Names of the backup sets
A reader of the backup sets SHALL count a set only by a manifest name that matches the grammar of `reliability.md` section 7.7. A temp name `.tmp-<name>` SHALL NOT count as a set. The retention SHALL NOT delete a name outside that grammar (R31, A35, ADR-0074).

#### Scenario: Temp files of a killed run
- **GIVEN** a backup directory on the second disk with the marker file
- **AND** the four files of one set, each only under its temp name `.tmp-<name>`
- **WHEN** Docker runs the healthcheck of `backup`
- **THEN** the healthcheck fails, because the directory holds no complete set

#### Scenario: Name outside the grammar of a set
- **GIVEN** a file `recipe_20260101_0200_copy.dump.sha256` older than 30 days in the backup directory
- **WHEN** the retention runs after a successful new set
- **THEN** the file stays in the backup directory

### Requirement: Dump on demand
The command `backup-now` in the running service `backup` SHALL write one complete set with the suffix `_now` and its manifest. Two runs SHALL NOT write at the same time (R31, A16).

#### Scenario: Dump before a maintenance
- **GIVEN** the running service `backup`
- **WHEN** the operator runs `docker compose exec backup backup-now`
- **THEN** a set with the suffix `_now` and its manifest exist in `backups`

### Requirement: Point-in-time recovery from the WAL archive
The service `walarchive` SHALL keep a verified base backup and the WAL segments after it. A recovery from the newest base backup and the WAL archive SHALL restore every transaction that the archive received. This includes the transactions of the partial last segment (R31, A35).

#### Scenario: Recovery after a committed change
- **GIVEN** a base backup, then a committed audit entry, and the WAL archive that received it
- **WHEN** the operator recovers a scratch cluster from the base backup and the WAL archive
- **THEN** the scratch cluster holds the audit entry
- **AND** the audit chain check passes on the scratch cluster

### Requirement: Alert of an export hash mismatch
The job `alerts` SHALL raise one alert when one or more exports returned `E-EXP-002` since its last run (R30, R37).

#### Scenario: Hash mismatch during an export
- **GIVEN** one export that returned `E-EXP-002` after the last run of the job `alerts`
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert` for the hash mismatch

### Requirement: Webhook of the alerts
When a webhook URL is set, the job `alerts` SHALL send one HTTPS `POST` with the condition name for each active condition of a run. It SHALL read the URL only from its secret file. A failed call SHALL write one `WARN` line without the URL and SHALL NOT stop the job. An empty secret file SHALL mean no webhook. A missing file at a set path, or a URL that does not use `https`, SHALL stop the start (R30, R37, ADR-0075).

#### Scenario: Webhook does not answer
- **GIVEN** a webhook URL whose host does not answer and an active alert condition
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line for the failed call without the URL
- **AND** the job runs again at its next interval

#### Scenario: Name of the condition in the body
- **GIVEN** an active condition "Free disk below `disk.warn_percent`" and a webhook URL
- **WHEN** the job `alerts` runs
- **THEN** the body of the `POST` is `{"alert":"low_disk"}`

#### Scenario: Missing webhook file
- **GIVEN** a set path of `alerts.webhook_url_file` and no file at that path
- **WHEN** the operator starts `recipe-server serve`
- **THEN** the process writes one `ERROR` line that names the key and not a URL
- **AND** the process exits with code 1

### Requirement: Alerts on a new installation
On a new installation, a missing dump SHALL raise no alert during 26 hours after the first start of `app`. A missing completed audit chain check SHALL raise no alert in the same time. An unreadable backup directory SHALL raise the alert of the dump age also in this time (R30, R37, ADR-0073).

#### Scenario: First hour after the installation
- **GIVEN** a new installation whose first start of `app` was 1 hour ago and no dump
- **WHEN** the job `alerts` runs
- **THEN** the event log holds no alert for the dump age

#### Scenario: Unreadable backup directory on a new installation
- **GIVEN** a new installation whose first start of `app` was 1 hour ago and a backup directory that the job cannot read
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert` for the dump age

### Requirement: Container limits
Each service SHALL have a hard memory limit without swap and a CPU limit. This includes the service `pitr-check` in the profile `pitr` and the services `restore-volume` and `pitr-volume` in the profile `restore`. The values SHALL equal the keys `container.*` of `reliability.md` section 7.11 (R30, R04).

#### Scenario: Memory limit of the application
- **GIVEN** the Compose file of the recipe editor
- **WHEN** the operator reads the limits of the service `app`
- **THEN** the memory limit and the memory with swap are both 512 MiB

#### Scenario: CPU limit of the recovery check
- **GIVEN** the Compose file of the recipe editor
- **WHEN** the operator reads the limits of the service `pitr-check`
- **THEN** the CPU limit is 0.5 and the memory limit and the memory with swap are both 512 MiB

#### Scenario: Limits of the restore into a new volume
- **GIVEN** the Compose file of the recipe editor
- **WHEN** the operator reads the limits of the service `restore-volume`
- **THEN** the CPU limit is 0.5 and the memory limit and the memory with swap are both 512 MiB

#### Scenario: Limits of the recovery into a new volume
- **GIVEN** the Compose file of the recipe editor
- **WHEN** the operator reads the limits of the service `pitr-volume`
- **THEN** the CPU limit is 0.5 and the memory limit and the memory with swap are both 512 MiB

### Requirement: Stack test in CI
CI SHALL build the images and start the stack from an empty state on `workflow_dispatch` and on a push to `main` (ADR-0094). `/readyz` SHALL return `ok` within 60 seconds. The job SHALL then run the backup, the restore test, the point-in-time recovery, and a stop of `app` with exit code 0 (R04, R30, R31).

#### Scenario: Trigger of the stack test
- **GIVEN** the workflow `ci.yml` and a push to a branch other than `main`
- **WHEN** the push arrives
- **THEN** the job `compose` does not start, and a developer starts it with `workflow_dispatch`

#### Scenario: Start from zero
- **GIVEN** a CI runner with no volume of the project
- **WHEN** the job creates an empty external data volume and starts the stack
- **THEN** `/readyz` of `app` returns `ok` within 60 seconds

### Requirement: Role grammar of the globals file
The restore test SHALL check each line of the globals file before any PostgreSQL tool runs. A line with a control character other than a tab SHALL stop the test, also between the restrict pair and inside a comment. Between the pair, a line SHALL be a comment, a blank line, or one statement of the role grammar. Any other line SHALL stop the test with an `ERROR` event that names the line number (R31, R38, A16).

#### Scenario: Globals file with a program call
- **GIVEN** a set whose globals file holds the line `COPY (SELECT 1) TO PROGRAM 'id';` between `\restrict` and `\unrestrict`
- **AND** the manifest of the set matches its files
- **WHEN** the restore test runs
- **THEN** the test stops before any PostgreSQL tool runs
- **AND** the test writes an `ERROR` event that names the role grammar and the line number

#### Scenario: Carriage return in a comment
- **GIVEN** a set whose globals file holds, between the pair, one line with the comment `-- note`, a carriage return byte, and `COPY (SELECT 1) TO PROGRAM 'id';`
- **WHEN** the restore test runs
- **THEN** the test stops before any PostgreSQL tool runs
- **AND** the test writes an `ERROR` event that names the control character

#### Scenario: Role setting outside the list
- **GIVEN** a set whose globals file holds the line `ALTER ROLE recipe_app SET session_preload_libraries TO 'x';`
- **WHEN** the restore test runs
- **THEN** the test stops before any PostgreSQL tool runs and writes an `ERROR` event

#### Scenario: Two statements on one line
- **GIVEN** a set whose globals file holds the line `CREATE ROLE a; COPY (SELECT 1) TO PROGRAM 'id';`
- **WHEN** the restore test runs
- **THEN** the test stops before any PostgreSQL tool runs and writes an `ERROR` event

#### Scenario: Globals file of the release
- **GIVEN** a set that `backup-once` wrote from a database after `01-roles.sh` and every migration
- **WHEN** the restore test runs
- **THEN** the globals file passes the check
- **AND** the test restores the roles and logs in with each login role

### Requirement: Guard function of an older volume
The upgrade of an older volume SHALL replace the audit guard function after `migrate` exits with code 0 and before the first new backup. The SHA-256 of the new function SHALL equal its line in the `restore-code.expected` of the new image. The rollback set `_premigrate` SHALL hold the old guard function (R31, A16).

#### Scenario: Upgrade of an older volume
- **GIVEN** a volume of the previous release and its newest complete set
- **WHEN** the operator runs the upgrade of the runbook with the manual superuser step
- **THEN** the set `_premigrate` holds the old guard function
- **AND** the restore test of the new image passes on the new `_now` set

#### Scenario: Migration failure before the guard step
- **GIVEN** a volume of the previous release
- **WHEN** `migrate` fails during the upgrade
- **THEN** the guard function stays old
- **AND** the restore test of the previous image passes on the newest set

### Requirement: External data volume
`compose.yaml` SHALL declare the volume `pgdata` as an external volume. The mandatory value `RECIPE_PGDATA_VOLUME` of `deploy/.env` SHALL name it and SHALL have no default. Compose SHALL NOT create or delete this volume. `deploy/.env` SHALL hold nine values (R31, R34, A1).

#### Scenario: Missing name of the data volume
- **GIVEN** a `deploy/.env` without the value `RECIPE_PGDATA_VOLUME`
- **WHEN** the operator runs `docker compose up -d`
- **THEN** Compose stops with an error
- **AND** no container of `db` starts

#### Scenario: Name without a volume
- **GIVEN** a value `RECIPE_PGDATA_VOLUME` that names no Docker volume
- **WHEN** the operator runs `docker compose up -d db`
- **THEN** Compose stops with an error
- **AND** no empty cluster starts

#### Scenario: Down with volumes
- **GIVEN** a running stack on the volume that `RECIPE_PGDATA_VOLUME` names
- **WHEN** a user runs `docker compose down -v`
- **THEN** the volume and its cluster stay on the host

#### Scenario: Values of the example file
- **GIVEN** the file `deploy/.env.example`
- **WHEN** the operator reads its values
- **THEN** the file holds nine values, and `RECIPE_PGDATA_VOLUME` is one of them

### Requirement: Client rules from one shared file
`01-roles.sh` and `restore-volume` SHALL write `pg_hba.conf` with one function of one shared file in `deploy/db/`. Both SHALL run the two `REVOKE` statements of the default databases from a second function of that file. A cluster of `restore-volume` SHALL have the client rules of a cluster of `01-roles.sh`. A failed write SHALL NOT publish a part of `pg_hba.conf` (R34, A1).

#### Scenario: Superuser over TCP on a restored cluster
- **GIVEN** the service `db` on a volume that `restore-volume` filled
- **WHEN** a client connects as `postgres` over TCP from the subnet of `backend`
- **THEN** the database rejects the connection

#### Scenario: Same lines in both clusters
- **GIVEN** a cluster of `01-roles.sh` and a cluster of `restore-volume` with the same value `COMPOSE_SUBNET`
- **WHEN** the operator compares their files `pg_hba.conf`
- **THEN** the two files hold the same lines in the same order

#### Scenario: Failed write of the client rules
- **GIVEN** a data directory with a file `pg_hba.conf` and a temp name that the function cannot write
- **WHEN** `write_hba_conf` runs
- **THEN** the function fails
- **AND** the file `pg_hba.conf` does not change

### Requirement: Service of the restore into a new volume
The one-shot service `restore-volume` SHALL have the profile `restore`, `network_mode: none`, the mount `backups:/backups:ro`, a tmpfs on `/run/pgpass`, and the one secret `backup_manifest_key`. With `compose.previous.yaml`, it SHALL mount no secret and no password. `docker compose up` SHALL NOT start it. The operator SHALL run a restore with the `recipe-pgtools` image of the schema of the set. The requirement "Check of the rollback set with the new image" gives the one exception (R31, R34).

#### Scenario: Start of the stack
- **GIVEN** the Compose file of the recipe editor
- **WHEN** the operator runs `docker compose up -d`
- **THEN** Docker starts no container of `restore-volume`

#### Scenario: Isolation of the restore service
- **GIVEN** the Compose file of the recipe editor
- **WHEN** the operator reads the service `restore-volume`
- **THEN** the service joins no network and mounts only the secret `backup_manifest_key`
- **AND** it mounts `backups` read-only

### Requirement: Restore into a new volume
Every restore into production SHALL write into a new, empty volume while `db` runs on the old volume. `restore-volume` SHALL refuse a target that is not empty and a stamp outside the grammar of the set names. It SHALL refuse a user other than uid 999 with the name `postgres`. It SHALL run the gates of steps 1 and 2 of `restore-test` before `initdb` runs. It SHALL write nothing to `/backups` (R31, R34).

#### Scenario: Target is the live volume
- **GIVEN** the running service `db` on its volume
- **WHEN** the operator runs `restore-volume` with that volume as the target
- **THEN** the script writes one `ERROR` line and exits with a code other than 0
- **AND** the cluster on that volume does not change

#### Scenario: Stamp outside the grammar
- **GIVEN** an empty new volume
- **WHEN** the operator runs `restore-volume` with the stamp `20261030_1200_old`
- **THEN** the script writes one `ERROR` line before any PostgreSQL tool runs

#### Scenario: Wrong user of the restore
- **GIVEN** an empty new volume
- **WHEN** `restore-volume` runs as a uid other than 999, or as uid 999 with a name other than `postgres`
- **THEN** the script writes one `ERROR` line before any PostgreSQL tool runs

#### Scenario: Manifest mismatch before the restore
- **GIVEN** a set whose dump file differs from its manifest
- **WHEN** the operator runs `restore-volume` for that set
- **THEN** the script stops before `initdb` runs
- **AND** no file of `/backups` changes

#### Scenario: Completed restore
- **GIVEN** a complete set that passed `restore-test` and an empty new volume
- **WHEN** `restore-volume` runs for that set
- **THEN** the last line is `restore volume completed` with the name of the set and the field `system_identifier`
- **AND** `pg_controldata` of the volume shows the state `shut down`

#### Scenario: No known password after the restore
- **GIVEN** the service `db` on a volume that `restore-volume` filled
- **WHEN** a login role connects with a password before the operator sets the passwords
- **THEN** the database rejects the login

### Requirement: Checks of a restored cluster
Before the clean shutdown, `restore-volume` SHALL compare six kinds of values with `restore-roles.expected`. They are the client rules, the access lists of three databases, the role attributes, the role memberships, the role settings, and the grants. It SHALL compare the configuration files and the top-level names of the data directory with the state after `initdb`. It SHALL keep that state in shell variables and SHALL NOT write it into `/run/pgpass`. A difference SHALL end the run (R31, R34).

#### Scenario: Changed role attribute
- **GIVEN** a globals file that passes the role grammar and gives `recipe_app` the attribute `CREATEROLE`
- **WHEN** `restore-volume` runs for that set
- **THEN** the script writes one `ERROR` line and exits with a code other than 0

#### Scenario: Changed configuration file
- **GIVEN** a dump whose code writes a line into `postgresql.auto.conf` during the restore
- **WHEN** `restore-volume` compares the configuration files
- **THEN** the script writes one `ERROR` line and exits with a code other than 0

#### Scenario: Changed copy in the tmpfs
- **GIVEN** a dump whose code changes `postgresql.auto.conf` and writes files into `/run/pgpass` during the restore
- **WHEN** `restore-volume` compares the configuration files
- **THEN** the script writes one `ERROR` line and exits with a code other than 0

#### Scenario: Extra name in the data directory
- **GIVEN** a restore that leaves a new file at the top of the data directory
- **WHEN** `restore-volume` compares the top-level names
- **THEN** the script writes one `ERROR` line and exits with a code other than 0

#### Scenario: Proof of the expected file
- **GIVEN** a cluster of `01-roles.sh` and every migration
- **WHEN** the storage test reads the values of `restore-roles.expected` from that cluster
- **THEN** the values equal the file after the test subnet replaces the placeholder

#### Scenario: Subnet of another length
- **GIVEN** the value `COMPOSE_SUBNET` `192.168.100.0/24` or `10.0.0.0/8`
- **WHEN** `restore-volume` compares the client rules of its cluster with `restore-roles.expected`
- **THEN** the comparison of the `HBA` lines passes

#### Scenario: No secret in the compared values
- **GIVEN** the file `restore-roles.expected` and the output of `restore-roles.sql`
- **WHEN** the storage test reads each line
- **THEN** no line holds a password hash and no line holds an OID

### Requirement: Volume switch
The switch SHALL delete the containers of `proxy`, `app`, `backup`, `walarchive`, and `db`. It SHALL NOT use `docker compose down` or `docker compose start`. Before `db` starts on the new volume, `pg_controldata` SHALL show the state `shut down` and the system identifier of the last line of `restore-volume` or `pitr-volume`. After the start of `app` and `backup`, `docker inspect` of each container SHALL show the new volume (R31, R34).

#### Scenario: Matching system identifier
- **GIVEN** a new volume that `restore-volume` filled, and `RECIPE_PGDATA_VOLUME` that names it
- **WHEN** the check of `pg_controldata` passes and the operator runs `docker compose up -d --no-deps db`
- **THEN** `docker inspect` of `db` shows the new volume
- **AND** the old volume does not change

#### Scenario: Mounts of app and backup after the switch
- **GIVEN** `db` on the new volume after the switch
- **WHEN** the operator starts `app` and `backup` with `docker compose up -d --no-deps`
- **THEN** `docker inspect` of `app` and of `backup` shows the new volume

#### Scenario: Wrong volume name
- **GIVEN** a value `RECIPE_PGDATA_VOLUME` that names a volume of another system identifier
- **WHEN** the operator runs the check of `pg_controldata`
- **THEN** the operator starts no `db` on that volume and deletes no volume
- **AND** the operator runs the switch back

#### Scenario: Old cluster not shut down
- **GIVEN** a switch whose first step deleted a `db` container that did not stop cleanly
- **WHEN** `pg_controldata` of the old volume shows a state other than `shut down`
- **THEN** the operator keeps the old volume name and runs `docker compose up -d --no-deps db`
- **AND** the operator runs the first step of the switch again before the name changes

### Requirement: Containers of app and backup in a restore into production
After `restore-test` passes and before the operator creates the new volume, a restore into production SHALL delete the containers of `app` and `backup` with `docker compose rm -s -f app backup`. After the delete, each start of `app` or `backup` in the restore SHALL use `docker compose up -d --no-deps`. The rollback after an upgrade SHALL keep its own first step (R31, R34).

#### Scenario: Restart of Docker during a restore
- **GIVEN** a restore into production after the delete of the containers of `app` and `backup`
- **WHEN** the Docker daemon starts again before the switch
- **THEN** Docker starts no container of `app` and no container of `backup`
- **AND** the old cluster gets no write of `app`, and no `backup-once` and no `restore-test` runs

#### Scenario: Failed fill of the new volume
- **GIVEN** a restore into production after the delete of the containers of `app` and `backup`
- **WHEN** `restore-volume` fails and the operator ends the attempt
- **THEN** the operator creates `app` and `backup` again with `docker compose up -d --no-deps`

#### Scenario: Rollback restore
- **GIVEN** a rollback with the `_premigrate` set
- **WHEN** the operator starts the restore
- **THEN** the operator deletes the container of `backup` with `docker compose rm -s -f backup` before the check of the set
- **AND** the operator deletes `app` only after that check passes

#### Scenario: Restart of Docker during a rollback restore
- **GIVEN** a rollback after the delete of the container of `backup`
- **WHEN** the Docker daemon starts again before the switch
- **THEN** Docker starts no container of `backup`
- **AND** no `backup-once` and no `restore-test` runs on the old volume

### Requirement: Volume switch after a recovery from the WAL archive
The switch SHALL compare the new volume with the last line of `pitr-volume`. After a recovery from the WAL archive, the timeline SHALL also equal that line, and the switch SHALL need no state of the old volume. The switch SHALL refuse a volume with the file `pitr-drill` (R31, R34).

#### Scenario: Switch after a recovery from the WAL archive
- **GIVEN** a new volume that `pitr-volume` filled, and an old volume that `pg_controldata` cannot read
- **WHEN** the operator runs the switch
- **THEN** the change log holds the word `unreadable` for the old volume
- **AND** `db` starts on the new volume after the identifier and the timeline match

#### Scenario: Old timeline on the new volume name
- **GIVEN** a value `RECIPE_PGDATA_VOLUME` that names the old volume of a recovery, with the same system identifier and the old timeline
- **WHEN** the operator runs the check of `pg_controldata`
- **THEN** the operator starts no `db` on that volume and deletes no volume

#### Scenario: Drill volume on the new volume name
- **GIVEN** a value `RECIPE_PGDATA_VOLUME` that names a volume with the file `pitr-drill`
- **WHEN** the operator runs the check of the switch
- **THEN** the operator starts no `db` on that volume and deletes no volume

### Requirement: Switch back
A switch back SHALL use the steps of the switch with the old volume name. The first switch wrote two values into the change log of the site. The system identifier and the timeline of the old volume SHALL equal these values. An entry without a timeline SHALL need the system identifier only. When this check fails, the operator SHALL start no `db` and delete no volume (R31, R34).

#### Scenario: Switch back to the old volume
- **GIVEN** a switch to a new volume and the change log entry of the old volume
- **WHEN** the operator runs the switch back
- **THEN** `db` runs on the old volume with the data of the time before the switch
- **AND** `walarchive` starts before `app`

#### Scenario: Failed check of a switch back
- **GIVEN** an old volume whose system identifier differs from the change log entry
- **WHEN** the operator runs the switch back
- **THEN** no container of `db` starts
- **AND** both volumes stay on the host

#### Scenario: Switch back after a recovery from the WAL archive
- **GIVEN** a recovery from the WAL archive, and a change log entry of the old volume with its timeline
- **WHEN** the operator runs the switch back to a volume whose timeline differs from that entry
- **THEN** no container of `db` starts
- **AND** both volumes stay on the host

#### Scenario: Change log entry without a timeline
- **GIVEN** a change log entry of the old volume from before ADR-0106, with the system identifier and no timeline
- **WHEN** the operator runs the switch back and the identifier matches
- **THEN** `db` starts on the old volume

### Requirement: WAL line after a switch
Every switch SHALL start a new WAL line before `app` starts. The operator SHALL move the old segments, the `.partial` file, the timeline history files, the base backups, and `/wal/.system-identifier` into a target directory. The first base backup of the new line SHALL pass its checks before the first write of `app` (R31, A35).

#### Scenario: WAL line after a restore
- **GIVEN** a switch to a volume that `restore-volume` filled
- **WHEN** the operator starts `walarchive` after the move of the old files
- **THEN** `/wal` holds only segments of the new cluster
- **AND** the flush check and the WAL check pass before `app` starts

#### Scenario: Old base backups after a switch
- **GIVEN** a WAL line after a switch
- **WHEN** `basebackup-once` keeps the newest base backups and runs `pg_archivecleanup`
- **THEN** `/wal/base` holds no base backup of the old cluster

#### Scenario: WAL line after a recovery from the WAL archive
- **GIVEN** a switch to a volume that `pitr-volume` filled, and a history file of an earlier timeline in `/wal`
- **WHEN** the operator moves the old files and starts `walarchive`
- **THEN** `/wal` holds no segment and no history file of the old WAL line
- **AND** `/wal` holds the history file of the new timeline after the stream starts

### Requirement: System identifier guard of the WAL archive
`walarchive-entry` and `basebackup-once` SHALL read `/wal/.system-identifier` before they write to `/wal`. When the file is missing and no segment exists, they SHALL write the identifier of the server into it. When the file is missing next to a segment, they SHALL refuse to start. They SHALL also refuse a file with another identifier and a malformed file. In a gap of the WAL stream, the file and the history files SHALL stay in `/wal` (R31, A35).

#### Scenario: First start of the WAL archive
- **GIVEN** a directory `/wal` with no segment and no file `.system-identifier`
- **WHEN** `walarchive-entry` starts
- **THEN** the file `/wal/.system-identifier` holds the system identifier of `db`
- **AND** `pg_receivewal` starts

#### Scenario: Segments without the file
- **GIVEN** a directory `/wal` with a segment and no file `.system-identifier`
- **WHEN** `walarchive-entry` or `basebackup-once` starts
- **THEN** the script writes one `ERROR` line and writes no file to `/wal`

#### Scenario: Another system
- **GIVEN** a file `/wal/.system-identifier` that holds an identifier other than that of `db`
- **WHEN** `walarchive-entry` or `basebackup-once` starts
- **THEN** the script writes one `ERROR` line and writes no file to `/wal`

#### Scenario: Same system
- **GIVEN** a file `/wal/.system-identifier` that holds the identifier of `db`
- **WHEN** `walarchive-entry` starts
- **THEN** `pg_receivewal` starts and continues after the newest complete segment

#### Scenario: Gap of the WAL stream
- **GIVEN** a gap of the WAL stream, and the operator moved the segments and the `.partial` file out of `/wal`
- **WHEN** `walarchive-entry` starts on the same cluster
- **THEN** `/wal/.system-identifier` still holds the identifier of `db`
- **AND** `pg_receivewal` starts

#### Scenario: Failed read of the server identifier
- **GIVEN** a replication connection to `db` that fails with an error of libpq
- **WHEN** `walarchive-entry` starts
- **THEN** the script writes one `ERROR` line with the field `detail`, which holds the cleaned first line of that error
- **AND** the script writes no file to `/wal`

#### Scenario: Malformed identifier file
- **GIVEN** a file `/wal/.system-identifier` that is empty, holds a CR, or holds a character other than a digit
- **WHEN** `walarchive-entry` or `basebackup-once` starts
- **THEN** the script writes one `ERROR` line with the message of a malformed file
- **AND** the script writes no file to `/wal`

### Requirement: Timeline guard of the WAL archive
`walarchive-entry` and `basebackup-once` SHALL refuse to start when a segment in `/wal` has a timeline other than the timeline of the server (R31, A35).

#### Scenario: Segment of another timeline
- **GIVEN** a file `/wal/.system-identifier` that holds the identifier of `db`, and a segment of timeline 1 while `db` runs on timeline 2
- **WHEN** `walarchive-entry` or `basebackup-once` starts
- **THEN** the script writes the `ERROR` line `segments of another timeline are in the WAL archive`
- **AND** the script writes no file to `/wal`

### Requirement: Identifier file of an existing installation
An existing installation SHALL write `/wal/.system-identifier` once, before `walarchive` first starts with an image that has the guard. The step SHALL run only when the file is missing. It SHALL compare the identifier of `db` with the system identifier in the page header of the newest complete segment. Without a complete segment, it SHALL read the page header of the newest `.partial` file. A difference SHALL stop the step, and the step SHALL write no file (R31, A35).

#### Scenario: Existing installation before the guard
- **GIVEN** a directory `/wal` with segments of `db` and no file `.system-identifier`
- **WHEN** the operator pipes the system identifier of `db` into a new container of the previous image, before the upgrade replaces `db`
- **THEN** `/wal/.system-identifier` holds the identifier of `db`
- **AND** `walarchive-entry` of the new image starts `pg_receivewal`

#### Scenario: Segments of another system before the guard
- **GIVEN** a directory `/wal` whose newest complete segment holds a system identifier other than that of `db`, and no file `.system-identifier`
- **WHEN** the operator pipes the system identifier of `db` into a new container of the previous image
- **THEN** the step writes one `ERROR` line and stops
- **AND** no file `/wal/.system-identifier` exists

#### Scenario: Only a partial file of db
- **GIVEN** a directory `/wal` with a `.partial` file of `db`, no complete segment, and no file `.system-identifier`
- **WHEN** the operator pipes the system identifier of `db` into a new container of the previous image
- **THEN** `/wal/.system-identifier` holds the identifier of `db`

#### Scenario: Partial file without a long header
- **GIVEN** a directory `/wal` with no complete segment and a `.partial` file whose first page has no long page header
- **WHEN** the operator pipes the system identifier of `db` into a new container of the previous image
- **THEN** the step writes one `ERROR` line and stops
- **AND** no file `/wal/.system-identifier` exists

#### Scenario: No segment and no partial file
- **GIVEN** a directory `/wal` with no complete segment, no `.partial` file, and no file `.system-identifier`
- **WHEN** the operator pipes the system identifier of `db` into a new container of the previous image
- **THEN** the step writes one `ERROR` line and stops
- **AND** no file `/wal/.system-identifier` exists

#### Scenario: Identifier file before the upgrade
- **GIVEN** a directory `/wal` that already holds the file `.system-identifier`
- **WHEN** the upgrade reaches the step of the identifier file
- **THEN** the step does not run, and the file does not change

### Requirement: Position and form of the identifier step
The step of the identifier file SHALL run before the upgrade replaces `db`. It SHALL run in a new container of the previous image with `docker compose run`. It SHALL NOT use `docker compose exec` into the old `walarchive` container (R31, A35).

#### Scenario: Step before the replacement of db
- **GIVEN** an installation of 0.1.0 with segments in `/wal` and no file `.system-identifier`
- **WHEN** the upgrade reaches `docker compose up -d backup-premigrate`, which replaces `db`
- **THEN** `/wal/.system-identifier` already holds the identifier of `db`

#### Scenario: Old walarchive in a restart loop
- **GIVEN** a directory `/wal` with segments of `db`, no file `.system-identifier`, and an old `walarchive` container that restarts in a loop
- **WHEN** the operator pipes the system identifier of `db` into a new container of the previous image
- **THEN** `/wal/.system-identifier` holds the identifier of `db`

### Requirement: Data volume at the upgrade
Before the name check, the operator SHALL install the new release in a new directory `deploy/`. `deploy/.env` SHALL hold `RECIPE_PGDATA_VOLUME` before the first Compose command. The name check SHALL stop the upgrade when `pgdata` is not `external: true`, or when its name differs from `RECIPE_PGDATA_VOLUME` or from the volume of the running `db`. A new `db` container SHALL mount the same volume and SHALL have the same system identifier (R31, R34).

#### Scenario: Wrong existing volume at the upgrade
- **GIVEN** a running `db` on its volume and a value `RECIPE_PGDATA_VOLUME` that names another existing volume
- **WHEN** the operator runs the name check of the upgrade
- **THEN** the upgrade stops before any Compose command that starts or replaces a container
- **AND** `db` keeps its container and its volume

#### Scenario: Files of the previous release at the name check
- **GIVEN** a running `db` of release 0.1.0 and the `compose.yaml` of 0.1.0, which declares `pgdata` without `external: true`
- **WHEN** the operator runs the name check of the upgrade
- **THEN** the upgrade stops before any Compose command that starts or replaces a container

#### Scenario: Name other than the value of the environment file
- **GIVEN** a `compose.yaml` whose external volume `pgdata` has a name other than `RECIPE_PGDATA_VOLUME`
- **WHEN** the operator runs the name check of the upgrade
- **THEN** the upgrade stops before any Compose command that starts or replaces a container

#### Scenario: Replacement of the database at the first upgrade
- **GIVEN** a stack of release 0.1.0 and a passed name check
- **WHEN** the upgrade runs `docker compose up -d backup-premigrate`, and Compose replaces `db`
- **THEN** the new `db` container mounts the same volume
- **AND** `pg_control_system()` returns the same `system_identifier` as before the upgrade

### Requirement: Restore test before the upgrade
Before the upgrade replaces `db`, `restore-test` SHALL run in a new container of the previous image with `docker compose run --rm --no-deps backup`. It SHALL NOT use `docker compose exec` into the old `backup` container (R31).

#### Scenario: Old backup in a restart loop
- **GIVEN** an old `backup` container of 0.1.0 that restarts in a loop, and a complete set of the old schema
- **WHEN** the operator runs the restore test of the upgrade with the previous tag
- **THEN** the test runs in a new container and names the newest complete set
- **AND** `db` keeps its container

### Requirement: Tag of a data volume
Each start of `db` or `app` on a data volume SHALL use the `compose.yaml` and the tag that fit that volume. The `db` image of that `compose.yaml` SHALL have the PostgreSQL major version of the volume. ADR-0083 SHALL permit the `app` image of that tag on the schema of the volume. The change log of the site SHALL hold the tag of each volume that a switch leaves (R31, R34).

#### Scenario: Failed restore in a rollback
- **GIVEN** a rollback restore of a `_premigrate` set, a `deploy/.env` with the previous tag, and an old volume with the newer schema
- **WHEN** `restore-volume` fails before the switch sets the new name
- **THEN** the operator sets the new tag in `deploy/.env` again
- **AND** `app` and `backup` start with the new tag on the old volume

#### Scenario: Switch back after a rollback restore
- **GIVEN** a switch of a rollback restore and a change log that holds the new tag next to the old volume
- **WHEN** the operator runs the switch back
- **THEN** `deploy/.env` holds the new tag before `db` starts
- **AND** `walarchive`, `app`, and `backup` start with the new tag on the old volume

#### Scenario: Restart of the old cluster in a major upgrade
- **GIVEN** a major upgrade, and an old volume whose state is not `shut down` after the first step of the switch
- **WHEN** the operator starts `db` again on the old volume
- **THEN** the command runs in the directory `deploy/` of the old release
- **AND** `db` starts with the image of the old major version

### Requirement: Delete rule of the old volume
No script and no retention SHALL delete the old `pgdata` volume or the target directory of a switch. The operator SHALL delete them only after three conditions. A `restore-test` passed on a set of the new cluster. The flush check and the WAL check passed on the new line. The switch is older than `volume_switch.keep_min_age` (R31).

#### Scenario: Retention after a switch
- **GIVEN** a switch of 3 days ago and the target directory of that switch
- **WHEN** the retention of `backup-once` and of `basebackup-once` runs
- **THEN** the old volume and every file of the target directory stay

### Requirement: Major upgrade release without migration
CI SHALL compare the major version of the `db` image with the previous release tag. When the major version changes, CI SHALL fail on each file of `migrations/` that the previous tag does not hold (R34).

#### Scenario: New migration in a major upgrade release
- **GIVEN** a branch that changes the major version of the `db` image and adds a migration file
- **WHEN** CI runs
- **THEN** the step of the migration list fails and names the new file

#### Scenario: New migration with the same major version
- **GIVEN** a branch that adds a migration file and keeps the major version of the `db` image
- **WHEN** CI runs
- **THEN** the step of the migration list passes

### Requirement: Restore and switch test in CI
CI SHALL run the job `restore-switch` on `workflow_dispatch` and on a push to `main` (ADR-0094). The job SHALL restore a set into a new volume, switch, start a new WAL line, start `app`, and check the restored data. It SHALL compare `postgresql.conf` and `postgresql.auto.conf` of the cluster of `restore-volume` with the cluster of `01-roles.sh`. Then it SHALL switch back to the old volume (R04, R31).

#### Scenario: Restore and switch on a real stack
- **GIVEN** a stack with data, a passed `backup-now`, and a passed `restore-test`
- **WHEN** the job runs `restore-volume`, the switch, and the new WAL line, and starts `app`
- **THEN** `/readyz` returns `ok`, a login succeeds, and the hash of an export equals the hash before the restore
- **AND** the row counts equal the counts file of the set, and the audit chain check passes

#### Scenario: Refused targets
- **GIVEN** the running stack of the job
- **WHEN** the job runs `restore-volume` on the live volume, and `docker compose up` with a missing external volume
- **THEN** both commands fail, and the live cluster does not change

#### Scenario: Switch back in CI
- **GIVEN** the stack after the switch
- **WHEN** the job runs the switch back
- **THEN** `db` serves the data of the time before the switch

#### Scenario: Configuration files of both clusters
- **GIVEN** the old cluster of `01-roles.sh` and the new cluster of `restore-volume`, each after a clean stop
- **WHEN** the job compares their files `postgresql.conf` and `postgresql.auto.conf`
- **THEN** the files of both clusters are equal

### Requirement: Service of the recovery from the WAL archive
The one-shot service `pitr-volume` SHALL fill a new, empty volume from a base backup and the WAL archive. It SHALL have the profile `restore`, no network, no secret, and a read-only mount of `/wal`. It SHALL hold the lock `/wal/.lock` until it exits. A failed step SHALL write one `ERROR` line, end with a code other than 0, and change no file outside the new volume (R31, A35).

#### Scenario: Volume that is not empty
- **GIVEN** a target volume that holds a file
- **WHEN** the operator runs `pitr-volume`
- **THEN** the script writes one `ERROR` line before any PostgreSQL tool runs
- **AND** the volume does not change

#### Scenario: Lock held by another run
- **GIVEN** a run of `basebackup-once` that holds `/wal/.lock`
- **WHEN** the operator runs `pitr-volume`
- **THEN** the script writes one `ERROR` line and copies nothing

#### Scenario: Base backup of another system
- **GIVEN** a base backup whose system identifier differs from `/wal/.system-identifier`
- **WHEN** `pitr-volume` checks the copy
- **THEN** the script writes one `ERROR` line and starts no server

#### Scenario: Wrong user
- **GIVEN** a container that runs the script as a uid other than 999, or as uid 999 with a name other than `postgres`
- **WHEN** the operator runs `pitr-volume`
- **THEN** the script writes one `ERROR` line before any PostgreSQL tool runs

### Requirement: Target of a recovery from the WAL archive
Without a target time, `pitr-volume` SHALL recover to the end of the WAL archive, including the `.partial` file. With `--target-time`, it SHALL accept only a UTC time of the grammar of ADR-0106 (a). It SHALL stop the recovery before the first commit at or after that time. It SHALL select the newest base backup whose end time lies at or before the target. A base backup without an end time SHALL count with its start time in UTC (R31, A35).

#### Scenario: Recovery to the end of the archive
- **GIVEN** a base backup, then a commit of an audit entry, and the WAL archive that holds the commit only in the `.partial` file
- **WHEN** `pitr-volume` runs without a target time
- **THEN** the new volume holds the audit entry

#### Scenario: Recovery to a target time
- **GIVEN** a commit of an audit entry A, then a target time, then a commit of an audit entry B
- **WHEN** `pitr-volume` runs with that target time
- **THEN** the new volume holds the entry A and does not hold the entry B

#### Scenario: Target after the end of the archive
- **GIVEN** a target time after the newest commit in the WAL archive
- **WHEN** `pitr-volume` runs with that target time
- **THEN** the script writes one `ERROR` line and ends with a code other than 0

#### Scenario: Bad target time
- **GIVEN** a target time without the suffix `Z`, or with a date that is not a date
- **WHEN** the operator runs `pitr-volume` with it
- **THEN** the script writes one `ERROR` line before any PostgreSQL tool runs

#### Scenario: Target inside the run of a base backup
- **GIVEN** a base backup A, a newer base backup B, and a target time after the start of B and before its end time
- **WHEN** `pitr-volume` runs with that target time
- **THEN** the script selects the base backup A

#### Scenario: Fault without an audit entry
- **GIVEN** a manual statement as a superuser, and its start time in the change log of the site
- **WHEN** `pitr-volume` runs with that start time as the target time
- **THEN** the new volume does not hold the change of that statement

### Requirement: End time of a base backup
`basebackup-once` SHALL write the file `backup_end_time` into the temp directory of each base backup after `pg_verifybackup` passes and before the rename. The file SHALL hold one UTC time at or after the end of the base backup. A check of a copy with `pg_verifybackup` SHALL ignore that file, and the copy SHALL then lose it (R31, A35).

#### Scenario: Published base backup
- **GIVEN** a run of `basebackup-once` whose `pg_verifybackup` passes
- **WHEN** the run renames the temp directory
- **THEN** the base backup holds the file `backup_end_time` with one time of the grammar of ADR-0106 (a)

#### Scenario: Copy of a base backup
- **GIVEN** a base backup with the file `backup_end_time`
- **WHEN** `pitr-check` or `pitr-volume` checks its copy
- **THEN** `pg_verifybackup` passes
- **AND** the copy does not hold the file `backup_end_time`

### Requirement: Checks of a recovered cluster
After the promotion, `pitr-volume` SHALL check the recovered cluster before the clean stop. A failed check SHALL end the run. The checks SHALL cover the end of the replay, the timeline, the audit chain, and an optional marker entry. The checks SHALL also cover the configuration files and the roles of ADR-0103 (m). The last line SHALL hold the values of ADR-0106 (d) (R31, R29, A35).

#### Scenario: Break of the audit chain
- **GIVEN** a recovered cluster whose audit chain check finds a break
- **WHEN** `pitr-volume` runs its checks
- **THEN** the script writes one `ERROR` line and ends with a code other than 0

#### Scenario: Missing marker entry
- **GIVEN** values of `PITR_MARKER_SEQ` and `PITR_MARKER_HASH` that no row of the recovered `audit_log` holds
- **WHEN** `pitr-volume` runs its checks
- **THEN** the script writes one `ERROR` line and ends with a code other than 0

#### Scenario: Recovery setting in a configuration file
- **GIVEN** a recovered cluster whose `postgresql.auto.conf` differs from the copy of the base backup
- **WHEN** `pitr-volume` runs its checks
- **THEN** the script writes one `ERROR` line and ends with a code other than 0

#### Scenario: Completed recovery
- **GIVEN** a recovered cluster that passes every check
- **WHEN** `pitr-volume` stops the server
- **THEN** `pg_controldata` shows `shut down`
- **AND** the last line `pitr volume completed` holds the system identifier, the new timeline, the newest audit entry, and `heartbeat.last_at`

### Requirement: End of the replay
Without a target time, the end of the replay SHALL be the end of the archived records. After the record at the end of the replay, the newest segment SHALL hold only zero bytes. A clean end SHALL pass without a `WARN` line (R31, A35, ADR-0217).

#### Scenario: Gap in the archive
- **GIVEN** a WAL archive with a missing segment between the base backup and the newest segment
- **WHEN** `pitr-volume` runs without a target time
- **THEN** the script writes the `ERROR` line `the recovery ended before the end of the WAL archive`

#### Scenario: Damaged record in the newest segment
- **GIVEN** a WAL archive whose newest segment holds a damaged record before the newest commit
- **WHEN** `pitr-volume` runs without a target time and without `db`
- **THEN** the script writes the `ERROR` line `the recovery ended before the end of the WAL archive`
- **AND** the script ends with a code other than 0 and writes no line `pitr volume completed`

#### Scenario: Clean end of the archive
- **GIVEN** a WAL archive whose newest segment holds only zero bytes after its last complete record
- **WHEN** `pitr-volume` runs without a target time and without `db`
- **THEN** the check of the end passes and writes no `WARN` line

#### Scenario: End before the expected position
- **GIVEN** a value `PITR_EXPECTED_LSN` after the end of the recovery
- **WHEN** `pitr-volume` runs without a target time
- **THEN** the script writes the `ERROR` line `the recovery ended before the end of the WAL archive`

### Requirement: Zero tail and torn last record
A record length of 0 SHALL pass only when the newest file holds only zero bytes after it. A newest file that is shorter than the segment size SHALL end the run. A torn last record with only zero bytes after it SHALL pass with one `WARN` line. That line SHALL say that the newest record may be lost (R31, A35, ADR-0221).

#### Scenario: Torn last record after a crash
- **GIVEN** a WAL archive whose newest segment ends with a torn record and only zero bytes after it
- **WHEN** `pitr-volume` runs without a target time and without `db`
- **THEN** the check of the end passes and writes one `WARN` line that says that the newest record may be lost
- **AND** the recovered cluster holds every commit before the torn record

#### Scenario: Non-zero bytes after a zero length
- **GIVEN** a WAL archive whose newest segment holds a record length of 0 at the end of the replay
- **AND** a non-zero byte after that length in the newest file
- **WHEN** `pitr-volume` runs without a target time and without `db`
- **THEN** the script writes the `ERROR` line `the recovery ended before the end of the WAL archive`
- **AND** the script ends with a code other than 0 and writes no line `pitr volume completed`

#### Scenario: Newest file shorter than the segment size
- **GIVEN** a WAL archive whose newest file is shorter than the segment size
- **WHEN** `pitr-volume` runs without a target time and without `db`
- **THEN** the script writes the `ERROR` line `the recovery ended before the end of the WAL archive`
- **AND** the script ends with a code other than 0 and writes no line `pitr volume completed`

### Requirement: Order of a recovery from the WAL archive
A recovery of production from the WAL archive SHALL first delete the containers of `app` and `backup`. If `db` runs, the operator SHALL read the marker entry, and the flush check SHALL pass before the delete of `walarchive`. `pitr-volume` SHALL fill a new volume before the switch. The new WAL line SHALL start before `app`. The operator SHALL truncate `session` and `login_attempt` before `app` starts. Later starts of `app` and `backup` SHALL use `docker compose up -d --no-deps` (R31, R34, A35).

#### Scenario: Recovery after the loss of the pgdata disk
- **GIVEN** a `db` that does not start, and an intact WAL archive disk
- **WHEN** the operator runs the recovery without a target time
- **THEN** `db` runs on the new volume with every commit that the archive received, when no torn last record crosses into an existing next segment
- **AND** with such a torn record, the script writes the `ERROR` line `the recovery ended before the end of the WAL archive` (ADR-0221 (d))
- **AND** the operator runs the recovery again with `--target-time` before the newest commit, and the recovered cluster holds no commit after that time
- **AND** `walarchive` streams the new WAL line before `app` starts

#### Scenario: Revoked session after the recovery point
- **GIVEN** a session that the old cluster deleted after the recovery point
- **WHEN** the operator truncates `session` before the start of `app`
- **THEN** the session token of that session does not authenticate

#### Scenario: Restart of Docker during a recovery
- **GIVEN** a recovery after `docker compose rm -s -f app backup`
- **WHEN** the Docker daemon starts again before the start of `app`
- **THEN** Docker starts no container of `app` and no container of `backup`
- **AND** no audit entry of `app` reaches the old cluster

### Requirement: Recovery drill
The runbook SHALL give a recovery drill. The drill SHALL run `pitr-volume` with a target time and `--drill` on a drill volume while the stack runs. The drill SHALL change no volume of production and no file of `/wal`. The free space of the target disk SHALL stay at or above `disk.warn_percent`. After each upgrade, the operator SHALL record the time of the fill and of the last base backup (R31, R34).

#### Scenario: Drill during operation
- **GIVEN** a running stack and a target time two `heartbeat.interval` before the start of the drill
- **WHEN** the operator runs the drill
- **THEN** `pitr-volume` passes and prints the time of the fill
- **AND** `db` and `walarchive` keep running on their volumes

#### Scenario: Drill without enough free space
- **GIVEN** a `pgdata` disk whose free space after the copy is below `disk.warn_percent`
- **WHEN** the operator runs the drill
- **THEN** the script writes one `ERROR` line and copies nothing

#### Scenario: Switch to a drill volume
- **GIVEN** a drill volume with the file `pitr-drill`
- **WHEN** the operator runs the switch to that volume
- **THEN** the operator starts no `db` on that volume and deletes no volume

### Requirement: Recovery test in CI
CI SHALL run the job `pitr-recovery` where the job `compose` runs. The job SHALL kill `db` with `SIGKILL` after the archive flushed a marker commit. It SHALL recover with `pitr-volume`, switch, and start `app`. A login with the password of the marker commit SHALL pass. The time from the kill to the start of `app` SHALL stay at or below 1 hour. The job SHALL also prove the refusals of a gap, a target after the archive, and a drill volume (R31, A35).

#### Scenario: Recovery point after a crash
- **GIVEN** a commit of `ChangeOwnPassword` in the `.partial` file only, and a `db` killed with `SIGKILL`
- **WHEN** the job recovers into a new volume and starts `app`
- **THEN** a login with the new password passes

#### Scenario: Target time in CI
- **GIVEN** the marker 1, a target time, and the marker 2
- **WHEN** the job runs the drill with that target time
- **THEN** the newest audit entry of the drill volume is the marker 1

#### Scenario: Recovery time above the objective
- **GIVEN** a run whose time from the kill to the start of `app` is above 1 hour
- **WHEN** the job ends
- **THEN** the job fails and names the time of each step

#### Scenario: Unreadable old volume in CI
- **GIVEN** an old volume without `global/pg_control` after the kill
- **WHEN** the job runs the switch
- **THEN** the change log file holds the word `unreadable` for the old volume
- **AND** `db` starts on the new volume

#### Scenario: New WAL line after the recovery
- **GIVEN** the cluster of the new volume and its new WAL line
- **WHEN** the job runs `basebackup-once`, a new marker commit, and `pitr-check`
- **THEN** `pitr-check` passes

### Requirement: No password in the log of the init script
The `db` init script SHALL turn off three logs in its session before its first statement with a password. They are the statement log, the error statement log, and the slow-statement log. The log of `db` SHALL hold no password of a role that the script creates. This SHALL also hold for a role statement above the slow-statement limit (R34, R37, A1, ADR-0123).

#### Scenario: Slow role statement on the first start
- **GIVEN** an empty volume of the service `db` and a server option that logs every statement with its duration
- **WHEN** the init script creates the login roles and the init ends
- **THEN** the log of `db` holds a duration line
- **AND** the log of `db` holds no line with `PASSWORD` followed by a quote or by `E` and a quote
- **AND** the log of `db` holds no password of a login role

#### Scenario: Order of the settings in the script
- **GIVEN** the text of the init script
- **WHEN** a test reads each statement that holds a password
- **THEN** each such statement comes after the three settings of the session
- **AND** no such statement comes after a change of the database connection

### Requirement: No open transaction in a released connection
The pool of `app` SHALL ask the database for an open transaction when a connection goes back to the pool. The question SHALL use a protocol that shows no open transaction on a healthy connection. The pool SHALL close a connection that holds an open transaction or that cannot answer. The next user of the pool SHALL get a connection without an open transaction (R29, R30, A15, ADR-0124).

#### Scenario: Released connection with an open transaction
- **GIVEN** a pool of `app` with one connection
- **AND** a client that sends `BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY` on that connection and releases it without a `COMMIT` or a `ROLLBACK`
- **WHEN** the client acquires a connection from the pool again
- **THEN** the database shows no open transaction on that connection
- **AND** the connection is not read-only

#### Scenario: Normal release
- **GIVEN** a pool of `app` with one connection
- **WHEN** a client runs a command that commits and then a query, and releases the connection after each of them
- **THEN** each acquire gets the same database session

### Requirement: Stop after the end of an accept loop
The service `app` SHALL wait for the stop signal and for the end of each accept loop at the same time. When an accept loop ends before the stop signal, `app` SHALL run the graceful shutdown and write one `ERROR` line that names the listener. Then `app` SHALL exit with code 70. Docker SHALL restart the container (R30, A41, ADR-0125).

#### Scenario: An accept loop ends before the signal
- **GIVEN** the service `app` after a complete start
- **WHEN** the accept loop of the public listener ends before the stop signal
- **THEN** `app` runs the steps of the graceful shutdown in their order
- **AND** `/readyz` returns `not ready`
- **AND** `app` writes one `ERROR` line that names the public listener
- **AND** `app` exits with code 70
- **AND** Docker restarts the container

#### Scenario: An accept loop panics
- **GIVEN** the service `app` after a complete start
- **WHEN** the accept loop of the internal listener panics
- **THEN** `app` runs the steps of the graceful shutdown in their order
- **AND** the `ERROR` line names the internal listener and tells that the loop panicked
- **AND** the shutdown writes no `WARN` line for that loop
- **AND** `app` exits with code 70

#### Scenario: A start step fails
- **GIVEN** the service `app` during its start
- **WHEN** a start step fails
- **THEN** `app` writes one `ERROR` line
- **AND** `app` exits with code 1

### Requirement: Coverage gate on production code
CI SHALL measure the line coverage of each crate on production code only. A file of a test module SHALL NOT count. An inline test module in `src/` SHALL fail the gate. A production file with a path that the default filter of the coverage tool drops SHALL fail the gate. A crate below 80 % SHALL fail the gate. A crate with a production file and no line in the report SHALL also fail the gate (R30, R34).

#### Scenario: Test helper file does not count
- **GIVEN** a crate with a test-only module `fixtures` in `src/`
- **WHEN** the coverage gate reads the report
- **THEN** the lines of the file of `fixtures` do not count for the crate

#### Scenario: Inline test module
- **GIVEN** a file in `src/` with a `#[cfg(test)]` module that has a body in the same file
- **WHEN** the coverage gate runs
- **THEN** the gate fails and names the file and the line

#### Scenario: Production file with a test file name
- **GIVEN** a production module `unit_tests` in `src/plant/` without a test-only attribute
- **WHEN** the coverage gate runs
- **THEN** the gate fails and names the file `unit_tests.rs`

#### Scenario: Production file in an examples directory
- **GIVEN** a production file `src/examples/mod.rs` without a test-only attribute
- **WHEN** the coverage gate runs
- **THEN** the gate fails and names the file `src/examples/mod.rs`

#### Scenario: Crate missing from the report
- **GIVEN** the crate `recipe-export` with production files in `src/`
- **AND** a coverage report that holds no file of `recipe-export`
- **WHEN** the coverage gate reads the report
- **THEN** the gate fails and names `recipe-export`

### Requirement: Coverage gate classifies a file by its declarations
The coverage gate SHALL count a file as test code only when every declaration that reaches it is test-gated. The gate SHALL compare the decoded value of a string literal in a `cfg` predicate (R30, R34).

#### Scenario: File with a test declaration and a production declaration
- **GIVEN** `src/lib.rs` with `#[cfg(test)] pub mod common;` and `src/main.rs` with `mod common;`
- **AND** a report with 10 covered lines in the other files and 90 uncovered lines in `common.rs`
- **WHEN** the coverage gate reads the report
- **THEN** the lines of `common.rs` count for the crate
- **AND** the gate fails with 10 %

#### Scenario: Raw string literal in a cfg predicate
- **GIVEN** a module `fixtures` with `#[cfg(feature = r"memory")]` in `src/`
- **WHEN** the coverage gate reads the report
- **THEN** the lines of the file of `fixtures` do not count for the crate

#### Scenario: Other string value in a cfg predicate
- **GIVEN** a module `fixtures` with `#[cfg(feature = "memory2")]` in `src/`
- **WHEN** the coverage gate reads the report
- **THEN** the lines of the file of `fixtures` count for the crate

### Requirement: Grant test covers PUBLIC
The grant test SHALL compare the rights of `PUBLIC` on the schema `public` and on its tables, sequences, columns, and functions with a checked-in list. A default right that no `REVOKE` revoked SHALL count. A difference SHALL fail the test (R31, R38).

#### Scenario: New function without a revoke
- **GIVEN** a migration that creates a function and does not revoke `EXECUTE` from `PUBLIC`
- **WHEN** the grant test runs
- **THEN** the test fails and names the function with the right `EXECUTE`

#### Scenario: One right of each kind
- **GIVEN** a test database where `PUBLIC` gets `SELECT` on a table, `UPDATE` on a column, `USAGE` on a sequence, and `USAGE` on the schema `public`
- **WHEN** the grant test compares the rights with the list
- **THEN** the difference names each of the four rights

#### Scenario: Revoked function
- **GIVEN** the function `replication_state()` with `EXECUTE` revoked from `PUBLIC`
- **WHEN** the grant test runs
- **THEN** the test finds no right of `PUBLIC` on `replication_state()`

### Requirement: CI rejects a table-rewriting migration
CI SHALL check every file in `migrations/` on each pull request. A statement that changes a column type, adds a column with a volatile default, or sets `NOT NULL` without a current valid `CHECK (... IS NOT NULL)` SHALL fail the job. A `serial` or identity column SHALL count as a volatile default. A `DO` block SHALL also fail the job. Only a table that an unconditional `CREATE TABLE` in the same file creates SHALL be exempt. A listed exception with its ADR SHALL pass (R30, R31, R34).

#### Scenario: Change of a column type
- **GIVEN** a new migration with `ALTER TABLE audit_log ALTER COLUMN action TYPE TEXT`
- **WHEN** the CI job checks the migrations
- **THEN** the job fails and names the file and the statement

#### Scenario: Volatile default
- **GIVEN** a new migration that adds a column to `recipe` with the default `gen_random_uuid()`
- **WHEN** the CI job checks the migrations
- **THEN** the job fails

#### Scenario: Serial or identity column
- **GIVEN** the table `recipe` from an earlier migration
- **WHEN** a new migration runs `ALTER TABLE recipe ADD COLUMN s bigserial` or `ALTER TABLE recipe ADD COLUMN s bigint GENERATED ALWAYS AS IDENTITY`
- **THEN** the job fails

#### Scenario: Not null after a valid check
- **GIVEN** an earlier migration that adds `CHECK (note IS NOT NULL) NOT VALID` to `recipe` and then runs `VALIDATE CONSTRAINT` on it
- **WHEN** a new migration sets `NOT NULL` on `recipe.note`
- **THEN** the job passes

#### Scenario: Not null after a dropped check
- **GIVEN** a valid `CHECK (note IS NOT NULL)` on `recipe` that a later migration drops
- **WHEN** a new migration sets `NOT NULL` on `recipe.note`
- **THEN** the job fails

#### Scenario: DO block
- **GIVEN** a new migration with a `DO` block
- **AND** no listed exception for that file
- **WHEN** the CI job checks the migrations
- **THEN** the job fails and names the file and the line of the block

#### Scenario: Conditional create of an existing table
- **GIVEN** the table `recipe` from an earlier migration
- **AND** a new migration with `CREATE TABLE IF NOT EXISTS recipe` and then a change of a column type of `recipe`
- **WHEN** the CI job checks the migrations
- **THEN** the job fails

#### Scenario: Shipped migrations
- **GIVEN** the migrations `0001` to `0010`
- **WHEN** the CI job checks the migrations
- **THEN** the job passes

### Requirement: Rewrite check resolves bodies, tables, and check names
The rewrite check SHALL count a form inside the body of a function or a procedure. A temporary table SHALL NOT exempt a table of the schema `public`. A check with a name that the script cannot know for certain SHALL NOT count as a valid check (R30, R31, R34).

#### Scenario: Form inside a function body
- **GIVEN** the table `recipe` from an earlier migration
- **AND** a new migration with a function whose body changes a column type of `recipe`
- **WHEN** the CI job checks the migrations
- **THEN** the job fails, also when the file does not call the function

#### Scenario: Temporary table with the name of a table of public
- **GIVEN** the table `public.recipe` from an earlier migration
- **AND** a new migration with `CREATE TEMP TABLE recipe (note TEXT)` and then `ALTER TABLE public.recipe ALTER COLUMN note TYPE INTEGER USING 1`
- **WHEN** the CI job checks the migrations
- **THEN** the job fails

#### Scenario: Not null after an unnamed check
- **GIVEN** an earlier migration with `CREATE TABLE recipe (note TEXT CHECK (length(note) < 10))` and then `ALTER TABLE recipe ADD CHECK (note IS NOT NULL)`
- **AND** a new migration that drops the constraint `recipe_note_check1` and then sets `NOT NULL` on `recipe.note`
- **WHEN** the CI job checks the migrations
- **THEN** the job fails

### Requirement: Load test in CI
CI SHALL run the Load level of `reliability.md` §6 against the Compose stack on `workflow_dispatch` and on a push to `main`. A login flood SHALL send 200 concurrent `POST /login` requests with random logins. The result SHALL hold exactly 200 answers with finite times, and no request SHALL wait more than 5 seconds. A failed bound SHALL fail the check on both images. A missing measurement SHALL fail the job of either leg (R30, R31).

#### Scenario: Trigger of the load test
- **GIVEN** the workflow `ci.yml` and a pull request
- **WHEN** CI runs for the pull request
- **THEN** the job `load` does not start
- **AND** the job `load` starts on a push to `main` and on `workflow_dispatch`

#### Scenario: Slow request in the flood
- **GIVEN** a flood result in which one request waits 6 seconds
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the bound of 5 seconds
- **AND** only the job of the leg `musl` fails

#### Scenario: Missing measurement on the leg cc-debian13
- **GIVEN** the leg `cc-debian13` without the flood report `load-flood.json`
- **WHEN** the job requires the values of each leg
- **THEN** the job of the leg `cc-debian13` fails

#### Scenario: Incomplete flood result
- **GIVEN** a flood result with 199 answers
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the count of 200 answers
- **AND** only the job of the leg `musl` fails

### Requirement: Pass rule of the login flood
At least one request SHALL get `503 E-WEB-009` from the Argon2 semaphore, or the `401` count SHALL be in the budget range. This range is from `login.ip_budget` to `login.ip_budget` + `argon2.permits` - 1. A `401` count above that range SHALL fail the check, also with `503` answers. For a failed check with a report, only the leg `musl` SHALL fail its job and block a release. A failed check without a report SHALL fail the job of either leg (ADR-0128 (i), ADR-0240 (j), ADR-0241 (d), R30, R31).

#### Scenario: Login flood within its bounds
- **GIVEN** the Compose stack of the job `load` with the Argon2 semaphore of 4 permits
- **AND** a new container `app` with 1 CPU and no failed login in `login_attempt`
- **WHEN** the job sends 200 concurrent `POST /login` requests with random logins through Caddy
- **THEN** the result holds 200 answers, and no request waits more than 5 seconds
- **AND** at most 103 requests get `401`
- **AND** at least one request gets `503 E-WEB-009`, or from 100 to 103 requests get `401` and the others get `429`

#### Scenario: Flood without a semaphore answer
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with 99 answers `401`, 101 answers `429`, and no `503` answer
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the missing `503` and the range from 100 to 103
- **AND** only the job of the leg `musl` fails

#### Scenario: Flood without a semaphore answer above the budget range
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result of the leg `musl` with 104 answers `401`, 96 answers `429`, and no `503` answer
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails and names the upper bound of 103
- **AND** the job of the leg `musl` fails

#### Scenario: Too many failed logins with a semaphore answer
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with 104 answers `401`, 96 answers `503`, and 96 permit log lines
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the upper bound of 103
- **AND** only the job of the leg `musl` fails

#### Scenario: Failed check on the leg cc-debian13
- **GIVEN** a flood result of the leg `cc-debian13` with 104 answers `401` and 96 answers `429`
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the step of the flood fails and names the upper bound of 103
- **AND** the job of the leg `cc-debian13` does not block a release

### Requirement: Report and notice of the login flood
A failed read of the app log or an exit status of `oha` other than 0 SHALL fail the check. When the check writes a report, the report and the step summary SHALL name the path of the flood. Only a passed check without a `503` answer SHALL write a notice (ADR-0240, R30, R31).

#### Scenario: Budget filled before the permit timeout
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with exactly 200 answers: 101 answers `401` and 99 answers `429`
- **AND** no permit log line
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** no request waits more than 5 seconds, and `oha` reports no error and exits with the status 0
- **AND** the job reads the log of `app` for the time window of the flood
- **WHEN** the job checks the result
- **THEN** the check passes
- **AND** the step summary names the path `budget` and holds the notice "budget filled before the permit timeout"

#### Scenario: Unread app log on the budget path
- **GIVEN** a flood result with 101 answers `401`, 99 answers `429`, and no `503` answer
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** the job cannot read the log of `app` for the time window of the flood
- **WHEN** the job checks the result
- **THEN** the check fails and names the unread log
- **AND** the report holds `"permit_log_count": null` and no mismatch of that count
- **AND** the step summary holds no notice

#### Scenario: Failed oha run with budget counts
- **GIVEN** a flood result with 101 answers `401`, 99 answers `429`, and no `503` answer
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** `oha` exits with the status 7
- **WHEN** the job checks the result
- **THEN** the check fails, and the report keeps the metrics and the path `budget`
- **AND** the step summary holds no notice

### Requirement: Cause of each 503 answer of the flood
The count of `503` answers of the flood SHALL equal the count of `E-WEB-009` log lines with the cause "password hash permit". The job SHALL read only the log lines of `app` in the time window of the flood. A different count SHALL fail the check on both images. For a failed check with a report, only the leg `musl` SHALL fail its job. A failed check without a report SHALL fail the job of either leg (ADR-0241 (d), R30).

#### Scenario: Each 503 answer comes from the semaphore
- **GIVEN** a flood result with three `503` answers
- **AND** three log lines of `E-WEB-009` with the cause "password hash permit" in the time window of the flood
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** each other bound of the check passes
- **WHEN** the job checks the result
- **THEN** the check of the cause passes, and the check passes

#### Scenario: Matching cause with a slow request
- **GIVEN** a flood result with three `503` answers and one request that waits 6 seconds
- **AND** three log lines of `E-WEB-009` with the cause "password hash permit" in the time window of the flood
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** each bound other than the bound of 5 seconds and the bound of the cause passes
- **WHEN** the job checks the result
- **THEN** the check of the cause passes
- **AND** the check fails on both images and names only the bound of 5 seconds
- **AND** only the job of the leg `musl` fails

#### Scenario: Cause mismatch with a slow request
- **GIVEN** a flood result with three `503` answers and one request that waits 6 seconds
- **AND** two log lines of `E-WEB-009` with the cause "password hash permit" in the time window of the flood
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** each bound other than the bound of 5 seconds and the bound of the cause passes
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the bound of 5 seconds and both counts
- **AND** only the job of the leg `musl` fails

#### Scenario: A 503 answer without the semaphore cause
- **GIVEN** a flood result with three `503` answers and two log lines of `E-WEB-009` with the cause "password hash permit"
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names both counts
- **AND** only the job of the leg `musl` fails

### Requirement: Memory of the container app under load
The load job SHALL read the memory of the container `app` after the timings, after the flood, and six times in the value leg. The container SHALL stay under its memory limit of 512 MiB, with no OOM kill and no restart. On the musl leg, a failed bound SHALL fail the job, except in the `value-round-1` reading. The `cc-debian13` leg SHALL report the bounds of every reading. A missing memory value SHALL fail both legs (R30, R31, A26).

#### Scenario: Memory limit exceeded
- **GIVEN** a load run of the musl leg in which the kernel kills a process of `app` for its memory limit
- **AND** the reading of that kill is not the `value-round-1` reading
- **WHEN** the job checks the memory of `app`
- **THEN** the job fails and names the OOM kill

#### Scenario: Restart of the container
- **GIVEN** a load run of the musl leg in which the container `app` has a restart count of 1
- **AND** the reading of that count is not the `value-round-1` reading
- **WHEN** the job checks the memory of `app`
- **THEN** the job fails and names the restart

#### Scenario: Peak at the memory limit
- **GIVEN** a memory reading of the musl leg other than the `value-round-1` reading with `memory.peak` equal to 512 MiB
- **WHEN** the job checks the memory of `app`
- **THEN** the job fails and names the limit of 512 MiB

#### Scenario: Missing memory value
- **GIVEN** a memory reading of either leg in which `memory.peak` is `unavailable`, also the `value-round-1` reading
- **WHEN** the job checks the memory of `app`
- **THEN** the job fails and names the missing value

#### Scenario: Round 1 reading at the memory limit
- **GIVEN** a `value-round-1` reading with `memory.peak` equal to 512 MiB
- **AND** that reading has an `oom_kill` count of 1 and a restart count of 1
- **WHEN** the job checks the memory of `app`
- **THEN** the check of the memory does not fail on that reading
- **AND** the job reports the peak, the count `oom_kill`, and the restart count of that reading

#### Scenario: Value reading at the memory limit on the cc-debian13 leg
- **GIVEN** the `cc-debian13` leg and a `value-round-2` reading with an `oom_kill` count of 1
- **WHEN** the job checks the memory of `app`
- **THEN** the job does not fail on that reading
- **AND** the job reports the peak, the count `oom_kill`, and the restart count of that reading

### Requirement: Tests of the CI scripts on a pull request
Each pull request SHALL run the unit tests and the structure checks of `deploy/ci/` in the job `ci-scripts`. A failed test or check SHALL fail the job (R31).

#### Scenario: CI script tests on a pull request
- **GIVEN** the workflow `ci.yml` and a pull request
- **WHEN** CI runs for the pull request
- **THEN** the job `ci-scripts` runs each unit test `deploy/ci/test_*.py` and the structure checks of `deploy/ci/check.sh`

#### Scenario: Failed unit test of a CI script
- **GIVEN** a pull request in which one test `deploy/ci/test_*.py` fails
- **WHEN** the job `ci-scripts` runs
- **THEN** the job fails

### Requirement: Request times at the size budget
The job of the load test SHALL seed a draft at the size budget on the Compose stack through the HTTP routes. The draft SHALL have 4 000 parameters, 256 000 leaves, and 32 000 limit rows before the first timing. `ApproveVersion`, `CreateVersion`, and the version page SHALL each finish in less than 10 seconds. A slower request or a request that is not successful SHALL fail the job (R30, A26).

#### Scenario: Version at the size budget
- **GIVEN** a draft with 4 000 parameters, 256 000 leaves, and 32 000 limit rows that the administrator edited
- **WHEN** a second user runs `ApproveVersion` on the draft
- **AND** the job runs `CreateVersion` from the `Approved` version
- **AND** the job opens the version page of the `Approved` version
- **THEN** each of the three requests finishes in less than 10 seconds

#### Scenario: Seed below the planned counts
- **GIVEN** a seeded draft with 31 999 limit rows
- **WHEN** the job checks the counts of the draft
- **THEN** the job fails before the first timing and names the count of limit rows

#### Scenario: Slow approval
- **GIVEN** a timing result in which `ApproveVersion` takes 10 seconds
- **WHEN** the job checks the result
- **THEN** the job fails and names `ApproveVersion` and the bound of 10 seconds

### Requirement: End-to-end smoke on the Compose stack
The job `compose` SHALL run a browser smoke suite through Caddy after its stack checks and before the stop of `app`. The suite SHALL create a machine, a recipe, and a parameter, and set limits. A second user who did not edit the draft SHALL approve it. The suite SHALL then export the version and check its content hash and its content. Then the suite SHALL check the audit page (R04, R08, R09, R20, R27, A34).

#### Scenario: Flow of the smoke suite
- **GIVEN** the Compose stack of the job `compose` after its stack checks
- **WHEN** the smoke suite runs the flow through Caddy
- **THEN** the second user approves the draft, and the version gets the status `Approved`
- **AND** the export returns `200` with `loadable` set to `true`
- **AND** the SHA-256 of the RFC 8785 form of the hashed body equals `content_sha256`
- **AND** the document holds the machine code and the reference number of the run and the version number `1`
- **AND** the document holds one parameter `SPEED` with the type `INT` and the value `50`
- **AND** that parameter holds one limit with the minimum `0` and the maximum `100`
- **AND** the audit page shows the entry of the approval

#### Scenario: Export that lost its parameter
- **GIVEN** an export document with a correct `content_sha256` and no parameter `SPEED`
- **WHEN** the content check of the smoke suite reads the document
- **THEN** the check fails and names the missing parameter
- **AND** the check also fails when a limit or the value differs from the value that the suite set

#### Scenario: Approval by the editor of the draft
- **GIVEN** a draft that the first user edited in the smoke suite
- **WHEN** the first user sends the approval of the draft
- **THEN** the approval fails with `E-RCP-015`
- **AND** the draft keeps the status `Draft`

#### Scenario: Failed smoke step
- **GIVEN** a smoke run in which one step fails
- **WHEN** the job `compose` reads the result
- **THEN** the job fails, and the trace of the failed test is a CI artifact

### Requirement: Passwords of the smoke suite
Each password that the smoke suite sets, other than the one-time password that the page shows, SHALL come from an environment variable. No step that types a password SHALL write a trace. No password SHALL be in the repository or in a CI artifact (R20, A34).

#### Scenario: Password missing from the environment
- **GIVEN** the smoke suite and no value in one of its password variables
- **WHEN** the suite starts
- **THEN** the suite stops before the first request and names the variable

#### Scenario: Steps that type a password
- **GIVEN** a smoke run in which a step after the setup project fails
- **WHEN** the job `compose` uploads the traces
- **THEN** no trace holds a step of the setup project `smoke-login`

#### Scenario: Password in a CI artifact
- **GIVEN** a trace or a report file of the smoke run that holds the value of a password
- **WHEN** the job scans the files before the upload
- **THEN** the job fails and uploads no file of the smoke run

### Requirement: Time limit of the disk measurement
One measurement of the free space of a volume SHALL end after `health.disk_check_interval` at most. A measurement that reaches this limit SHALL count as an unreadable volume. While a call of a volume that reached the limit still runs, a new measurement of that volume SHALL count as unreadable at once. It SHALL start no second call. A volume SHALL hold at most one stalled call for each job that measures it (R31, A24, ADR-0161).

#### Scenario: Stalled data volume
- **GIVEN** the running service `app` with read-only mode off, and a `statvfs` call on `pgdata` that does not return
- **WHEN** the job `disk_check` runs
- **THEN** the run ends within `health.disk_check_interval`
- **AND** the application enters read-only mode

#### Scenario: Data volume still stalled at the next run
- **GIVEN** a `statvfs` call on `pgdata` that still runs after the limit of the previous run
- **WHEN** the job `disk_check` runs again
- **THEN** the run starts no second `statvfs` call on `pgdata`
- **AND** the application stays in read-only mode

#### Scenario: Two jobs measure a stalled data volume
- **GIVEN** a data volume `pgdata` whose `statvfs` calls do not return
- **WHEN** the jobs `disk_check` and `alerts` both start a measurement of `pgdata` before the limit of the other
- **THEN** each job holds one stalled `statvfs` call on `pgdata`
- **AND** the next run of each job starts no new `statvfs` call on `pgdata`

#### Scenario: Data volume answers again
- **GIVEN** the application in read-only mode after a stalled `statvfs` call on `pgdata`, and that call is over
- **WHEN** the job `disk_check` runs and the free space on `pgdata` is above `disk.resume_percent`
- **THEN** the application leaves read-only mode

### Requirement: CI rejects a migration that locks or rewrites an existing table
CI SHALL fail a migration that adds a stored generated column, a primary key, or an exclusion constraint. A `CHECK`, foreign key, or domain constraint without `NOT VALID` SHALL fail. So SHALL a unique constraint without `USING INDEX` and an index without `CONCURRENTLY`. `VACUUM FULL`, `CLUSTER`, `LOCK TABLE`, `VALIDATE CONSTRAINT` of a domain, and a change of tablespace, logging, or access method SHALL fail. An object that the same file creates and a listed exception SHALL pass (R30, R31, R34).

#### Scenario: Stored generated column
- **GIVEN** the table `recipe` from an earlier migration
- **WHEN** a new migration runs `ALTER TABLE recipe ADD COLUMN n INTEGER GENERATED ALWAYS AS (1) STORED`
- **THEN** the job fails and names the file and the statement

#### Scenario: Check or foreign key without NOT VALID
- **GIVEN** the tables `recipe` and `machine` from an earlier migration
- **WHEN** a new migration adds `CHECK (note <> '')` to `recipe` without `NOT VALID`, or adds a column with an inline `REFERENCES machine (id)`
- **THEN** the job fails

#### Scenario: Check with NOT VALID and a later validation
- **GIVEN** the table `recipe` from an earlier migration
- **WHEN** a new migration adds `CHECK (note <> '') NOT VALID` to `recipe` and a later migration runs `VALIDATE CONSTRAINT` on it
- **THEN** the job passes

#### Scenario: Index without CONCURRENTLY
- **GIVEN** the table `audit_log` from an earlier migration
- **WHEN** a new migration runs `CREATE INDEX audit_log_x ON audit_log (occurred_at)`
- **THEN** the job fails
- **AND** the job also fails for `CREATE INDEX IF NOT EXISTS` without a listed exception

#### Scenario: Index with CONCURRENTLY
- **GIVEN** the table `recipe` from an earlier migration
- **WHEN** a new migration that starts with `-- no-transaction` runs `CREATE INDEX CONCURRENTLY recipe_x ON recipe (name)`
- **THEN** the job passes

#### Scenario: Unique constraint with and without USING INDEX
- **GIVEN** the table `recipe` and an index that `CREATE UNIQUE INDEX CONCURRENTLY recipe_x` built in an earlier migration
- **WHEN** a new migration runs `ALTER TABLE recipe ADD CONSTRAINT recipe_u UNIQUE (name)`
- **THEN** the job fails
- **AND** the job passes for `ALTER TABLE recipe ADD CONSTRAINT recipe_u UNIQUE USING INDEX recipe_x`

#### Scenario: Primary key and exclusion constraint
- **GIVEN** the table `recipe` and an index that `CREATE UNIQUE INDEX CONCURRENTLY recipe_x` built in an earlier migration
- **WHEN** a new migration runs `ALTER TABLE recipe ADD PRIMARY KEY USING INDEX recipe_x` or adds an exclusion constraint to `recipe`
- **THEN** the job fails for each statement

#### Scenario: Statements that rewrite or lock a whole table
- **GIVEN** the table `recipe` from an earlier migration
- **WHEN** a new migration runs `VACUUM FULL recipe`, `CLUSTER recipe`, `LOCK TABLE recipe`, or `ALTER TABLE recipe` with `SET TABLESPACE t`, `SET LOGGED`, `SET UNLOGGED`, or `SET ACCESS METHOD heap`
- **THEN** the job fails for each statement

#### Scenario: VACUUM FULL or CLUSTER without a table name
- **GIVEN** any set of earlier migrations
- **WHEN** a new migration runs `VACUUM FULL` or `CLUSTER` without a table name
- **THEN** the job fails, also when the same file creates a table

#### Scenario: Domain constraint
- **GIVEN** the domain `short_text` from an earlier migration
- **WHEN** a new migration runs `ALTER DOMAIN short_text ADD CONSTRAINT c CHECK (length(VALUE) < 10)` or `ALTER DOMAIN short_text SET NOT NULL`
- **THEN** the job fails for each statement
- **AND** the job passes for `ALTER DOMAIN short_text ADD CONSTRAINT c CHECK (length(VALUE) < 10) NOT VALID`
- **AND** the job fails for `ALTER DOMAIN short_text VALIDATE CONSTRAINT c`, because the form is `domain validate`

#### Scenario: Table that the same file creates
- **GIVEN** a new migration with an unconditional `CREATE TABLE note_tag (id UUID)`
- **WHEN** the same file adds a stored generated column, a `CHECK` without `NOT VALID`, a primary key, and an index without `CONCURRENTLY` on `note_tag`
- **THEN** the job passes

#### Scenario: Form inside a function body
- **GIVEN** the table `recipe` from an earlier migration
- **WHEN** a new migration creates a function whose body runs `CREATE INDEX recipe_x ON recipe (name)`
- **THEN** the job fails, also when the file does not call the function

#### Scenario: Shipped migrations with the listed index
- **GIVEN** the migrations `0001` to `0010`
- **AND** the listed exception for the index of `0006_operations.sql` with ADR-0069
- **WHEN** the CI job checks the migrations
- **THEN** the job passes

### Requirement: Result file of a weekly backup check
Each run of `restore-test` and `basebackup-once` that holds its lock SHALL write its result file at its end. The file SHALL hold the result `passed` or `failed` and the end time in UTC. It SHALL hold no path and no secret. A reader SHALL never see a partial file. A run without the marker file or without its lock SHALL write no result file (R31, A16, A35, ADR-0151).

#### Scenario: Restore test that passes
- **GIVEN** a complete set in the `backups` volume and a scratch cluster that restores it
- **WHEN** `restore-test` ends with the exit code 0
- **THEN** `/backups/restore-test.result` holds the result `passed` and the end time of the run

#### Scenario: Restore test that fails
- **GIVEN** a complete set whose row counts differ from the restored tables
- **WHEN** `restore-test` ends with an exit code other than 0
- **THEN** `/backups/restore-test.result` holds the result `failed` and the end time of the run

#### Scenario: Base backup with a failed check
- **GIVEN** a new base backup that `pg_verifybackup` rejects
- **WHEN** `basebackup-once` ends
- **THEN** `/wal/base-backup.result` holds the result `failed` and the end time of the run
- **AND** the run deletes no base backup and no WAL segment

#### Scenario: Run without its lock
- **GIVEN** a restore test that holds the lock of the restore test
- **WHEN** a second `restore-test` starts
- **THEN** the second run writes no result file

### Requirement: Result of a run that a signal ends
A run of `restore-test` or `basebackup-once` that holds its lock and gets a `TERM`, `INT`, or `HUP` signal SHALL write the result `failed`. It SHALL never write the result `passed` (R31, ADR-0151).

#### Scenario: Base backup that a signal ends
- **GIVEN** a `basebackup-once` run that holds the lock of the WAL archive
- **WHEN** the run gets a `TERM` signal
- **THEN** `/wal/base-backup.result` holds the result `failed`

### Requirement: Read right in the WAL archive directory
The top directory of `walarchive` SHALL have the mode `0711`. `app` SHALL open the result file by its name and SHALL NOT list the names in that directory (R31, A35, ADR-0151).

#### Scenario: Mode of the WAL archive directory
- **GIVEN** a WAL archive disk with the marker file and a top directory with the mode `0700`
- **WHEN** `walarchive-entry` starts
- **THEN** the top directory has the mode `0711`

### Requirement: Alerts of the restore test and the base backup
The job `alerts` SHALL test the conditions `restore_test` and `base_backup` after `backup_age`. A condition SHALL be active on the result `failed` and on a result older than its limit of `reliability.md` §7.11. A missing file SHALL make it active after the start grace. A passed result inside the limit SHALL keep it inactive (R31, R37, A16, A35, ADR-0151).

#### Scenario: Passed result inside the limit
- **GIVEN** `/backups/restore-test.result` with the result `passed` and an end time 2 days ago
- **WHEN** the job `alerts` runs
- **THEN** the event log holds no alert `restore_test`

#### Scenario: Failed result
- **GIVEN** `/wal/base-backup.result` with the result `failed` and an end time 1 hour ago
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert` `base_backup`
- **AND** the webhook gets the body `{"alert":"base_backup"}`

#### Scenario: Result older than the limit
- **GIVEN** `/backups/restore-test.result` with the result `passed` and an end time 9 days ago
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert` `restore_test`

#### Scenario: Missing result after the start grace
- **GIVEN** an installation whose first start of `app` was 30 days ago and no file `/wal/base-backup.result`
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert` `base_backup`

#### Scenario: Missing result on a new installation
- **GIVEN** a new installation whose first start of `app` was 1 day ago and no file `/backups/restore-test.result`
- **WHEN** the job `alerts` runs
- **THEN** the event log holds no alert `restore_test`

### Requirement: Read fault of a result file
A result file that the job `alerts` cannot read or parse SHALL make its condition active. This rule SHALL also apply during the start grace. The job SHALL write one `WARN` line of the fault (R31, R37, ADR-0073, ADR-0151).

#### Scenario: Malformed result file
- **GIVEN** `/backups/restore-test.result` with the result `ok`
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line of the fault
- **AND** the event log holds one `WARN` line with the field `alert` `restore_test`

#### Scenario: Read fault during the start grace
- **GIVEN** a new installation whose first start of `app` was 1 day ago
- **AND** a file `/wal/base-backup.result` that `app` cannot read
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line of the fault
- **AND** the event log holds one `WARN` line with the field `alert` `base_backup`

### Requirement: Comparison time of a result
The job `alerts` SHALL compare a result time with `database_now` plus the time of the run up to the end of the read. A result time later than that comparison time by more than `alerts.interval` SHALL make the condition active (R31, ADR-0093, ADR-0151).

#### Scenario: Result written during the reads of the run
- **GIVEN** reads of the run that take 50 seconds before the read of `/backups/restore-test.result`
- **AND** a result `passed` with an end time 100 seconds after the database time of the snapshot
- **WHEN** the job `alerts` runs
- **THEN** the event log holds no alert `restore_test`

#### Scenario: Result time ahead of the clock
- **GIVEN** a result `passed` with an end time ahead of the comparison time by more than `alerts.interval`
- **WHEN** the job `alerts` runs
- **THEN** the event log holds one `WARN` line with the field `alert` `restore_test`

### Requirement: Time limit of the reads of the backup volumes
One scan of the backup directory and one read of a result file SHALL each end after `health.disk_check_interval` at most. A read that reaches this limit SHALL count as a read fault. While a call of a path that reached the limit still runs, a new read of it SHALL count as a read fault at once. It SHALL start no second call. A path SHALL hold at most one stalled call for each job that reads it. A free-space measurement of the path is a separate call (R30, R31, ADR-0133, ADR-0151, ADR-0161).

#### Scenario: Stalled backup directory
- **GIVEN** a scan of the backup directory that does not return
- **WHEN** the job `alerts` runs
- **THEN** the run ends within `health.disk_check_interval` plus the time of the other conditions
- **AND** the event log holds one `WARN` line with the field `alert` `backup_age`

#### Scenario: Backup directory still stalled at the next run
- **GIVEN** a scan of the backup directory that still runs after the limit of the previous run
- **WHEN** the job `alerts` runs again
- **THEN** the run starts no second scan of the backup directory
- **AND** the event log holds one `WARN` line with the field `alert` `backup_age`

### Requirement: CI rejects an added column of a constrained domain
CI SHALL fail a migration that adds a column to a table of an earlier file with a constrained domain type. A domain with a `CHECK` or a `NOT NULL` is constrained. A domain over such a domain SHALL count. The form SHALL count also without a default. A domain that the same file creates SHALL NOT give an exemption. A table that the same file creates and a listed exception SHALL pass (R30, R31, R34).

#### Scenario: Domain with a check in the same file
- **GIVEN** the table `recipe` from an earlier migration
- **WHEN** a new migration runs `CREATE DOMAIN pos_int AS INTEGER CHECK (VALUE > 0)` and then `ALTER TABLE recipe ADD COLUMN weight pos_int`
- **THEN** the job fails and names the file, the line, and the form `add column of a constrained domain`

#### Scenario: Constrained domain from an earlier migration
- **GIVEN** the table `recipe` and the domain `code_text AS TEXT NOT NULL` from an earlier migration
- **WHEN** a new migration runs `ALTER TABLE recipe ADD COLUMN code code_text`
- **THEN** the job fails

#### Scenario: Domain over a constrained domain
- **GIVEN** the table `recipe` and the domain `pos_int AS INTEGER CHECK (VALUE > 0)` from an earlier migration
- **WHEN** a new migration runs `CREATE DOMAIN weight_int AS pos_int` and then `ALTER TABLE recipe ADD COLUMN weight weight_int`
- **THEN** the job fails

#### Scenario: Constraint that a later statement adds to a domain
- **GIVEN** the table `recipe` and the domain `label AS TEXT` from an earlier migration
- **AND** a later migration that runs `ALTER DOMAIN label ADD CONSTRAINT c CHECK (VALUE <> '') NOT VALID`
- **WHEN** a new migration runs `ALTER TABLE recipe ADD COLUMN tag label`
- **THEN** the job fails

#### Scenario: Domain without a constraint
- **GIVEN** the table `recipe` and the domain `label AS TEXT` from an earlier migration
- **WHEN** a new migration runs `ALTER TABLE recipe ADD COLUMN tag label`
- **THEN** the job passes

#### Scenario: Table that the same file creates
- **GIVEN** a new migration with an unconditional `CREATE TABLE note_tag (id UUID)` and `CREATE DOMAIN pos_int AS INTEGER CHECK (VALUE > 0)`
- **WHEN** the same file runs `ALTER TABLE note_tag ADD COLUMN weight pos_int`
- **THEN** the job passes

#### Scenario: Form inside a function body
- **GIVEN** the table `recipe` and the domain `pos_int AS INTEGER CHECK (VALUE > 0)` from an earlier migration
- **WHEN** a new migration creates a function whose body runs `ALTER TABLE recipe ADD COLUMN weight pos_int`
- **THEN** the job fails, also when the file does not call the function

#### Scenario: Shipped migrations
- **GIVEN** the migrations `0001` to `0011` and the listed exceptions of `0006_operations.sql` and `0011_plc_type_rules.sql`
- **WHEN** the CI job checks the migrations
- **THEN** the job passes

### Requirement: CI rejects an added column of a domain with a volatile default
CI SHALL fail an added column without its own default when the domain type of the column has a volatile default. The rule SHALL apply to a table of an earlier file. A domain without its own default over such a domain SHALL count. A table that the same file creates and a listed exception SHALL pass (R30, R31, R34).

#### Scenario: Domain with a volatile default
- **GIVEN** the table `recipe` and the domain `row_key AS UUID DEFAULT gen_random_uuid()` from an earlier migration
- **WHEN** a new migration runs `ALTER TABLE recipe ADD COLUMN key row_key`
- **THEN** the job fails and names the file, the line, and the form `volatile default`

#### Scenario: Domain with a default that is not volatile
- **GIVEN** the table `recipe` and the domain `count_int AS INTEGER DEFAULT 0` from an earlier migration
- **WHEN** a new migration runs `ALTER TABLE recipe ADD COLUMN amount count_int`
- **THEN** the job passes

### Requirement: Coverage report accounts for each production file

The coverage gate SHALL build its source inventory from the tracked files under `crates/*/src/`, not from the report. Each required production file SHALL have one report entry with a positive line count. A missing or zero-line required file SHALL fail the gate with exit 1 before the percentage check. An untracked Rust file under `crates/*/src/` SHALL also fail with exit 1. A report entry for an untracked Rust file SHALL fail with exit 2 (R30, R34).

#### Scenario: One module is absent from a passing crate report
- **GIVEN** a crate with the executable production modules `lib.rs` and `risk.rs`
- **AND** a report that covers every line of `lib.rs` and holds no entry for `risk.rs`
- **WHEN** the coverage gate reads the report
- **THEN** the gate exits with code 1 and names `risk.rs`
- **AND** the gate does not show the crate as complete

#### Scenario: A tracked production file is missing from the report
- **GIVEN** a new tracked production file `crates/recipe-export/src/extra.rs` with an executable function
- **AND** a report that holds every other production file and no entry for `extra.rs`
- **WHEN** the coverage gate reads the report
- **THEN** the gate exits with code 1 and names `crates/recipe-export/src/extra.rs`

#### Scenario: A required file has zero lines
- **GIVEN** a required production file with an executable function
- **AND** a report entry for that file with a line count of 0
- **WHEN** the coverage gate reads the report
- **THEN** the gate exits with code 1 and names the file

#### Scenario: An untracked source file exists
- **GIVEN** an untracked file `crates/recipe-app/src/draft.rs` that Git does not ignore
- **AND** the report holds no entry for that file
- **WHEN** the coverage gate builds the source inventory
- **THEN** the gate exits with code 1 and names `crates/recipe-app/src/draft.rs`

#### Scenario: A report names an untracked file
- **GIVEN** an untracked file `crates/recipe-app/src/draft.rs` that Git does not ignore
- **AND** a report entry for `crates/recipe-app/src/draft.rs` with a positive line count
- **WHEN** the coverage gate reads the report
- **THEN** the gate exits with code 2
- **AND** it names `crates/recipe-app/src/draft.rs` as untracked
- **AND** it prints no percentage

### Requirement: Coverage exceptions have reviewable evidence

The coverage gate SHALL detect a declaration-only file from its source and SHALL NOT need a policy entry for it. A policy entry SHALL name an exact path, source hash, configuration, reason, and evidence, and SHALL apply only to a file of another configuration. A missing report entry alone SHALL NOT justify an entry. A stale, unused, duplicate, or wildcard entry SHALL fail the gate with exit 2 (R31, R34).

#### Scenario: A declaration module has no executable code
- **GIVEN** a module file that holds only `mod` and `pub use` declarations and doc comments
- **AND** no policy entry and no report entry for that file
- **WHEN** the coverage gate reconciles the inventory
- **THEN** it lists the file as declaration-only
- **AND** it adds no covered line and no total line for the file

#### Scenario: An executable function changes a declaration module
- **GIVEN** a declaration-only module file
- **WHEN** a change adds an executable function to the file
- **AND** the report holds no entry for the file
- **THEN** the gate classifies the file as required
- **AND** the gate exits with code 1 and names the file

#### Scenario: A module belongs to another target
- **GIVEN** a policy entry with the current source hash of a target-gated module
- **AND** a report without an entry for that module
- **WHEN** the coverage gate reconciles the inventory
- **THEN** the summary names the module and the configuration of the entry
- **AND** the summary makes no coverage claim for that module

#### Scenario: A policy entry has a stale hash
- **GIVEN** a policy entry with a source hash that differs from the current file
- **WHEN** the coverage gate reads the policy
- **THEN** the gate exits with code 2 and names the entry

### Requirement: Coverage input cannot inflate totals silently

The coverage gate SHALL resolve report paths against one recorded root and SHALL NOT match a path suffix. A duplicate entry, an invalid counter, a path traversal, or an unknown path under `crates/*/src/` SHALL fail with exit 2. A report with more than one export object SHALL also fail with exit 2. The gate SHALL list third-party paths and SHALL NOT count them (R30, R38).

#### Scenario: A file occurs twice
- **GIVEN** two report entries for the same normalised workspace path
- **WHEN** the gate reads the report
- **THEN** it exits with code 2 and does not add both counters

#### Scenario: A third-party path contains a crates directory
- **GIVEN** a report path outside the root that ends with `crates/recipe-domain/src/lib.rs`
- **WHEN** the gate resolves the path against the root
- **THEN** it lists the path as third-party code
- **AND** it does not add the lines of that path to `recipe-domain`

#### Scenario: A legacy report has no inventory file
- **GIVEN** a report with `cargo_llvm_cov.manifest_path` and no inventory file
- **WHEN** the gate reads the report
- **THEN** it uses the directory of `manifest_path` as the root

#### Scenario: Counters exceed their valid range
- **GIVEN** a Boolean, negative, non-integer, or non-finite counter, or a covered count above its total
- **WHEN** the gate reads the report
- **THEN** it exits with code 2 without a percentage

### Requirement: Coverage results show the distance to full line coverage

The coverage gate SHALL keep the 80 % line floor per crate. It SHALL show the uncovered lines of each crate to the separate goal of 100 % lines. The `Coverage` CI job SHALL give the gate the full JSON report and the inventory. The job SHALL keep the report as an artifact for 14 days, also after a failed step (R30, R34).

#### Scenario: Valid measurement stays below the goal
- **GIVEN** a complete measurement with 90 % lines in each crate
- **WHEN** CI applies the gate
- **THEN** the gate exits with code 0
- **AND** the summary shows the uncovered lines of each crate without a claim that the goal is complete

#### Scenario: A crate is below the floor
- **GIVEN** a complete measurement with one crate at 79 % lines
- **WHEN** CI applies the gate
- **THEN** the gate exits with code 1 and names the crate

#### Scenario: The gate fails in CI
- **GIVEN** a `Coverage` job with a gate step that exits with a nonzero code
- **WHEN** the job ends
- **THEN** the job fails
- **AND** the artifact holds the full report of that revision

### Requirement: Check with the release toolchain on a pull request
Each pull request SHALL check the package `recipe-server` with `cargo check --release` in the job `release-toolchain`. The job SHALL use the toolchain version that `deploy/Dockerfile` sets in `RUSTUP_TOOLCHAIN` (ADR-0064 (d)). An error of the check SHALL fail the job (R31, R34).

#### Scenario: Release toolchain check on a pull request
- **GIVEN** the workflow `ci.yml` and a pull request
- **WHEN** CI runs for the pull request
- **THEN** the job `release-toolchain` checks `recipe-server` with the version of `RUSTUP_TOOLCHAIN` in `deploy/Dockerfile`

#### Scenario: Code that needs a newer toolchain
- **GIVEN** a pull request with code that passes `cargo check` with the current stable toolchain and fails it with the version of `deploy/Dockerfile`
- **WHEN** the job `release-toolchain` runs
- **THEN** the job fails

#### Scenario: No pinned version in the image file
- **GIVEN** a `deploy/Dockerfile` without exactly one version in `RUSTUP_TOOLCHAIN`
- **WHEN** the job `release-toolchain` runs
- **THEN** the job fails before the check

### Requirement: Password files of the database init script
The `db` init script SHALL stop before its first change in each of four cases. The cases are a password file that is empty or holds a carriage return, a NUL byte, or more than one line (R04, R38, A1).

#### Scenario: Password file with a NUL byte
- **GIVEN** an empty volume of the service `db` and a password file of `recipe_app` that holds a NUL byte
- **WHEN** the init script runs
- **THEN** the script writes one line that names the file and exits with code 1
- **AND** the script creates no role and does not change `pg_hba.conf`

### Requirement: Tag of the backup manifest
Each run of `backup-once` SHALL write the tag file `recipe_<stamp>.dump.sha256.hmac` for its set. The tag SHALL be HMAC-SHA-256 with the first key of the secret `backup_manifest_key` over the message of ADR-0174 (f). The run SHALL compute each hash of the manifest from a file of the run before its publish. The run SHALL publish the tag file before the manifest. A run that cannot write the tag SHALL publish no manifest (R31, A16).

#### Scenario: Nightly run with a tag
- **GIVEN** the service `backup` with a valid key file and the clock at 02:00 UTC
- **WHEN** the dump run ends without an error
- **THEN** the set holds the tag file `recipe_<stamp>.dump.sha256.hmac`
- **AND** the run publishes the tag file before the manifest
- **AND** the tag covers the label `recipe-backup-manifest-v1`, one line feed, and the bytes of the manifest

#### Scenario: Manifest from the files of the run
- **GIVEN** a dump run that hashed its temp dump
- **WHEN** a test changes a byte of the published dump before the run writes the manifest
- **THEN** the manifest holds the hash of the bytes that `pg_dump` wrote

#### Scenario: Missing key file
- **GIVEN** the service `backup` without the file `/run/secrets/backup_manifest_key`
- **WHEN** a dump run starts
- **THEN** the run writes one `ERROR` line before `pg_dump` runs
- **AND** no manifest of a new set exists
- **AND** every old set stays

#### Scenario: Key file on the backup disk
- **GIVEN** a key file on the same filesystem as `/backups`
- **WHEN** a dump run starts
- **THEN** the run writes one `ERROR` line and publishes no file

#### Scenario: Tag file is no set
- **GIVEN** a tag file `recipe_20261115_0200.dump.sha256.hmac` without its manifest
- **WHEN** a reader of the backup sets lists the complete sets
- **THEN** the reader does not count the tag file as a set

### Requirement: Key of the backup manifest
The key SHALL be the Docker secret `backup_manifest_key` on the host, outside the backup disk. Only `backup`, `backup-premigrate`, and `restore-volume` of `compose.yaml` SHALL mount it. Each line of the key file SHALL hold one key as 64 lower-case hex characters. The file SHALL hold at most `backup_manifest.max_keys` lines. A check SHALL accept a tag of each key line. A script SHALL stop with one `ERROR` line on a bad key file (R34, R38).

#### Scenario: Key file with a carriage return
- **GIVEN** a key file whose key line ends with a carriage return
- **WHEN** `backup-once` or `restore-test` checks the key file
- **THEN** the script writes one `ERROR` line and exits with a code other than 0

#### Scenario: Key line of the wrong length
- **GIVEN** a key file whose line holds 63 or 65 hex characters
- **WHEN** a script checks the key file
- **THEN** the script writes one `ERROR` line that holds no character of the line

#### Scenario: Empty key file, empty line, or NUL byte
- **GIVEN** a key file that is empty, ends with two line feeds, or holds a NUL byte
- **WHEN** a script checks the key file
- **THEN** the script writes one `ERROR` line and exits with a code other than 0

#### Scenario: Three key lines
- **GIVEN** a key file with three valid key lines
- **WHEN** a script checks the key file
- **THEN** the script writes one `ERROR` line and exits with a code other than 0

#### Scenario: Rotation with two key lines
- **GIVEN** a set that the old key signed and a key file with the new key first and the old key second
- **WHEN** a dump run ends and the operator runs `restore-volume` for the older set
- **THEN** the new set has the key id of the new key
- **AND** the tag check of the older set passes

#### Scenario: Start of the backup service without a valid key
- **GIVEN** the service `backup` with a missing key file
- **WHEN** the container starts
- **THEN** `backup-entry` writes one `ERROR` line and supercronic does not start

#### Scenario: Mounts of the key
- **GIVEN** the Compose file of the recipe editor
- **WHEN** a reader lists the services that mount `backup_manifest_key`
- **THEN** the list is `backup`, `backup-premigrate`, and `restore-volume`

### Requirement: Protection of the manifest key
An `ERROR` line about the key file SHALL hold no byte of the file. No script SHALL put the key into an argument list, an environment value, or a shell variable. An image without the tag check SHALL NOT get the key (R34, R38).

#### Scenario: Error line without key bytes
- **GIVEN** a key file whose line holds 63 hex characters
- **WHEN** `backup-once` checks the key file
- **THEN** stdout and stderr hold no character of that line

#### Scenario: Previous image without the tag check
- **GIVEN** an upgrade from an image without `/etc/pgtools/manifest-tag.pl`
- **WHEN** the previous image runs `restore-test` or `restore-volume`
- **THEN** its container has no file `/run/secrets/backup_manifest_key`

### Requirement: Tag check before a restore
`restore-test` and `restore-volume` SHALL check the tag of the selected set before any PostgreSQL tool reads a file of the set. A missing tag file, a malformed tag line, an unknown key id, or a different tag SHALL stop the run. No option SHALL skip the check. `restore-test` SHALL NOT select an older set after a bad tag (R31, R38, A16).

#### Scenario: Set with a manifest computed without the key
- **GIVEN** a newest set whose dump and manifest a writer changed without the key
- **WHEN** the restore test runs
- **THEN** the test writes one `ERROR` line before any PostgreSQL tool runs
- **AND** the result file holds `failed`

#### Scenario: Missing tag file
- **GIVEN** a newest set without its tag file
- **WHEN** the restore test runs
- **THEN** the test stops before any PostgreSQL tool runs
- **AND** the test does not select an older set

#### Scenario: Tag of another key
- **GIVEN** a newest set whose tag file comes from a key that the key file does not hold
- **WHEN** the restore test runs
- **THEN** the test stops before any PostgreSQL tool runs

#### Scenario: Restore into a new volume with a bad tag
- **GIVEN** a set whose tag does not match its manifest and an empty new volume
- **WHEN** the operator runs `restore-volume` for that set
- **THEN** the script stops before `initdb` runs
- **AND** no file of `/backups` changes

#### Scenario: Valid tag
- **GIVEN** a complete set that `backup-once` wrote with the current key
- **WHEN** the restore test runs
- **THEN** the tag check passes and the test continues with the manifest check
- **AND** the real `pg_restore` restores the set

### Requirement: Reads of the set before the tag check
Before the tag check passes, `restore-test` and `restore-volume` SHALL read only the manifest, the tag file, and the key file. The check SHALL read a private copy of the manifest and of the tag file. Each later check of the manifest SHALL read the same private copy (R31, R38).

#### Scenario: Bad tag and unreadable set files
- **GIVEN** a set with a bad tag whose dump, globals file, and counts file are directories
- **WHEN** the restore test runs
- **THEN** the test stops with the `ERROR` line of the tag check
- **AND** no `ERROR` line names a read fault of the dump, the globals file, or the counts file

#### Scenario: Manifest change after the tag check
- **GIVEN** a set with a valid tag
- **WHEN** a writer changes the manifest on the disk after the tag check
- **THEN** the manifest check reads the private copy and not the changed file

### Requirement: Check of a set without a restore
`restore-volume --check-only <stamp>` SHALL run the checks of the set up to the globals file and then stop. It SHALL run no PostgreSQL tool, need no target volume, and write no file outside its work directory. A fault SHALL stop it with the same `ERROR` line as a full restore and an exit code other than 0 (R31, R38).

#### Scenario: Check of a valid set
- **GIVEN** a `_premigrate` set with a valid tag and no target volume
- **WHEN** the operator runs `restore-volume --check-only <stamp>` with the new image
- **THEN** the command writes one `INFO` line and exits with the code 0
- **AND** no `initdb` runs

#### Scenario: Check of a set with a bad tag
- **GIVEN** a `_premigrate` set whose dump a writer changed without the key
- **WHEN** the operator runs `restore-volume --check-only <stamp>`
- **THEN** the command writes one `ERROR` line and exits with a code other than 0
- **AND** the rollback stops before the previous image runs

### Requirement: Rolled-back backup service
While `deploy/.env` holds the tag of a previous image without the tag check, `COMPOSE_FILE` SHALL name `compose.yaml` and `compose.previous.yaml`. With these files, `backup` SHALL run the nightly dump and no `restore-test` (R31, R34).

#### Scenario: Schedule after a rollback
- **GIVEN** a rollback to a previous image without `/etc/pgtools/manifest-tag.pl`
- **WHEN** the service `backup` of that image starts
- **THEN** its crontab holds the line of `backup-once` and no line of `restore-test`
- **AND** its container has no file `/run/secrets/backup_manifest_key`

#### Scenario: Failed upgrade
- **GIVEN** a failed command 1 or 2 of the upgrade, and a previous image without the tag check
- **WHEN** the operator sets the previous tag and `COMPOSE_FILE` in `deploy/.env` and runs `docker compose up -d --no-deps --force-recreate backup`
- **THEN** the new container of `backup` runs no `restore-test`
- **AND** it has no file `/run/secrets/backup_manifest_key`

### Requirement: Exit from the rolled-back backup service
Each edit that writes a tag with the tag check into `deploy/.env` SHALL delete `COMPOSE_FILE` from it and SHALL run `unset COMPOSE_FILE`. After the rollback step that sets the new tag again, the operator SHALL create the container of `backup` again. Step 2 of the next upgrade SHALL NOT create it again. Command 1 of step 5 SHALL then create it with the new image and the key (R31, R34).

#### Scenario: Exit from the rolled-back state
- **GIVEN** `deploy/.env` with the previous tag and `COMPOSE_FILE`
- **WHEN** the operator sets a tag with the tag check, deletes `COMPOSE_FILE`, runs `unset COMPOSE_FILE`, and creates the container of `backup` again
- **THEN** the new container has the file `/run/secrets/backup_manifest_key`
- **AND** `backup-entry` starts supercronic

#### Scenario: Exit in the next upgrade
- **GIVEN** a copied `deploy/.env` with the previous tag and `COMPOSE_FILE` in step 2 of the next upgrade
- **WHEN** the operator sets the new tag, deletes `COMPOSE_FILE`, and runs `unset COMPOSE_FILE`
- **THEN** `docker compose --profile restore config` shows `backup_manifest_key` on the three services
- **AND** the running container of `backup` stays unchanged until command 1 of step 5

### Requirement: Exit in the switch back
Step 3 of the switch back SHALL run the exit from the rolled-back backup service. It SHALL do so only when the tag of the old volume has the tag check. The exit SHALL always write the tag of the old volume. After the rollback of §7.10 step 6, that tag is the new tag. Only after a failed upgrade is it the previous tag. The switch back SHALL NOT create `backup` again at that step, because its last step creates `backup` (R31, R34).

#### Scenario: Exit in the switch back
- **GIVEN** `deploy/.env` with the previous tag and `COMPOSE_FILE` after command 2 of the rollback, and an old volume of the new tag
- **WHEN** step 3 of the switch back writes the new tag, deletes `COMPOSE_FILE`, and runs `unset COMPOSE_FILE`
- **THEN** the last step of the switch back creates `backup` with the file `/run/secrets/backup_manifest_key`
- **AND** no step of the switch back runs `--force-recreate`

### Requirement: Failed rollback restore after a failed upgrade
The rollback step that sets the new tag again SHALL apply only to the rollback of §7.10 step 6. After a failed upgrade, a failed check or a failed restore of the `_premigrate` set SHALL keep the previous tag in `deploy/.env`. It SHALL keep `COMPOSE_FILE` there only when the probe found no tag check. The operator SHALL then start only `backup` again (R31, R34, ADR-0238).

#### Scenario: Failed check after a failed upgrade
- **GIVEN** `deploy/.env` with the previous tag after a failed command 1 or 2 of the upgrade, and `COMPOSE_FILE` when the probe found no tag check
- **WHEN** `restore-volume --check-only <stamp>` of the `_premigrate` restore exits with a code other than 0
- **THEN** `deploy/.env` keeps the previous tag and each line `COMPOSE_FILE` that it holds
- **AND** the operator starts only `backup` again with the previous image
- **AND** the running `app` of the previous image stays unchanged

#### Scenario: Failed full restore after a failed upgrade
- **GIVEN** `deploy/.env` with the previous tag after a failed command 1 or 2 of the upgrade, and `COMPOSE_FILE` when the probe found no tag check
- **AND** a pass of the check
- **WHEN** `restore-volume <stamp>` of the `_premigrate` set exits with a code other than 0
- **THEN** `deploy/.env` keeps the previous tag and each line `COMPOSE_FILE` that it holds
- **AND** the operator runs `docker compose rm -s -f app`
- **AND** the operator starts only `backup` again with the previous image
- **AND** `app` stays stopped

#### Scenario: Failed upgrade with the probe result check
- **GIVEN** a failed upgrade whose probe of the previous image printed `check`
- **WHEN** the operator reads the state of `deploy/.env` in the runbook or in `reliability.md` §7.10
- **THEN** `deploy/.env` holds the previous tag and no line `COMPOSE_FILE`

#### Scenario: Runbook text test of the state after a failed upgrade
- **GIVEN** a copy of the runbook or of `reliability.md` that drops the probe condition of `COMPOSE_FILE` from a pinned sentence
- **AND** another copy that changes one of the three sentences of `reliability.md` §7.10 step 6 on an image without the tag check
- **AND** another copy whose state sentence permits `COMPOSE_FILE` after either probe result, or whose item has a sentence that negates it
- **WHEN** the CI job runs `deploy/ci/test_failed_upgrade_state_text.py`
- **THEN** the test fails for each copy

### Requirement: Stopped app after a failed rollback restore
After a failed upgrade and a failed `_premigrate` restore, the operator SHALL delete the container of `app` with `docker compose rm -s -f app`. `app` SHALL stay stopped until a forward correction, a new restore, or `pitr-volume`. The operator SHALL start it earlier only after a check that the old schema works with the previous image. The switch back after a failed upgrade SHALL follow the same rule. Its check after the start SHALL inspect only `backup` and the WAL stream in `db` (R31, R34).

#### Scenario: Switch back after a failed upgrade
- **GIVEN** `deploy/.env` with the previous tag and `COMPOSE_FILE` after a failed command 1 or 2 of the upgrade
- **AND** a failed switch of the `_premigrate` restore
- **WHEN** the switch back returns `db` to the old volume
- **THEN** the last step of the switch back starts only `backup` with the previous image
- **AND** `app` and `proxy` stay stopped
- **AND** the check after the start inspects only `backup` and checks the WAL stream with a query in `db`

#### Scenario: Reboot after a failed full restore
- **GIVEN** a failed upgrade and a failed `restore-volume <stamp>` of the `_premigrate` set
- **WHEN** the operator runs `docker compose rm -s -f app` and the host then restarts Docker
- **THEN** no container of `app` exists, so Docker starts no `app` on the schema of the failed `migrate`

### Requirement: Checks while app stays stopped
While `app` stays stopped after a failed rollback restore after a failed upgrade, no job `alerts` runs. The operator SHALL then check the WAL stream in `db` and a complete daily set once a day. The check SHALL accept only `recipe_<day>_[0-9][0-9][0-9][0-9].dump.sha256` of the current UTC day. The operator SHALL run the checks after `backup.time` plus `backup.max_age_alert` minus 24 h. At the later start of `app`, the operator SHALL wait until the alert `replication` is inactive (R31, R34).

#### Scenario: Checks while app stays stopped
- **GIVEN** `app` stopped after a failed rollback restore after a failed upgrade
- **WHEN** the time of the day is after `backup.time` plus `backup.max_age_alert` minus 24 h
- **THEN** the operator checks that `pg_stat_replication` in `db` shows one row with the state `streaming` and a `flush_lsn`
- **AND** the operator checks that a complete daily set has a stamp with the current UTC day

#### Scenario: Foreign name in the dump check
- **GIVEN** `app` stopped after a failed rollback restore after a failed upgrade
- **AND** `/backups` holds only the file `recipe_<day>_abcd.dump.sha256` for the current UTC day `<day>`
- **WHEN** the operator runs the dump check, which sets `LC_ALL=C` for the match
- **THEN** the dump check gives a fault

#### Scenario: Later start of app
- **GIVEN** `app` stopped after a failed rollback restore after a failed upgrade, and the confirmation that the schema works with the previous image
- **WHEN** the operator starts `app`
- **THEN** the operator waits until the alert `replication` is inactive

### Requirement: Check of the rollback set with the new image
In the rollback of ADR-0174 (aj), the operator SHALL first delete the container of `backup` with `docker compose rm -s -f backup`. Then the operator SHALL run `restore-volume --check-only <stamp>` with the new image on a set of the previous schema. Only after a pass SHALL the operator delete the container of `app` with `docker compose rm -s -f app` and run `restore-volume <stamp>` with the previous image (R31, R34).

#### Scenario: Pass of the check of the rollback set
- **GIVEN** a rollback with the `_premigrate` set and no container of `backup`
- **WHEN** `restore-volume --check-only <stamp>` of the new image exits with the code 0
- **THEN** the operator runs `docker compose rm -s -f app` before `restore-volume <stamp>` of the previous image
- **AND** a later restart of Docker starts no `app` on the old volume

### Requirement: Container of app in a major upgrade
Step 1 of a major upgrade SHALL delete the container of `app` with `docker compose rm -s -f app` before the dump of the `_now` set. After the delete, each start of `app` in the major upgrade SHALL use `docker compose up -d --no-deps app`. This rule SHALL also apply when a step before the switch fails (R31, R34).

#### Scenario: Restart of Docker before the switch of a major upgrade
- **GIVEN** a major upgrade after the delete of the container of `app`
- **WHEN** the Docker daemon starts again before the switch
- **THEN** Docker starts no container of `app`
- **AND** the old cluster gets no write of `app` after the dump of the `_now` set

#### Scenario: Failed step before the switch of a major upgrade
- **GIVEN** a major upgrade after the delete of the container of `app`
- **WHEN** a step before the switch fails
- **THEN** the operator creates `app` again with `docker compose up -d --no-deps app` in the directory of the old release
- **AND** `app` serves again on the old volume

#### Scenario: Host reboot inside the window of a major upgrade
- **GIVEN** a major upgrade after the delete of the container of `app` and before the start of `app`
- **WHEN** the operator runs the runbook section "After a host reboot"
- **THEN** the section does not wait for `app` and `proxy`
- **AND** the operator continues the major upgrade at the step where it stopped

### Requirement: Container of walarchive in a recovery
Step 4 of a recovery from the WAL archive SHALL delete the container of `walarchive` with `docker compose rm -s -f walarchive`. After the delete, each start of `walarchive` in the recovery SHALL use `docker compose up -d --no-deps walarchive`. To end a failed attempt, the operator SHALL first return to the directory `deploy/` of `<tag>` with `RECIPE_VERSION` set to `<tag>`. Only then SHALL the operator create `walarchive` again (R31, R34, A35).

#### Scenario: Restart of Docker after the delete of walarchive
- **GIVEN** a recovery after `docker compose rm -s -f walarchive`
- **WHEN** the Docker daemon starts again before step 10 or the end of a failed attempt creates `walarchive` again
- **THEN** Docker starts no container of `walarchive`
- **AND** the `.partial` file in `/wal` stays unchanged

#### Scenario: Failed attempt after the delete of walarchive
- **GIVEN** a recovery after `docker compose rm -s -f walarchive`
- **WHEN** a value of the last line of `pitr-volume` does not fit and the operator ends the attempt
- **THEN** the operator creates `walarchive` again with `docker compose up -d --no-deps walarchive`

#### Scenario: Failed attempt with a recovery tag that differs from the tag
- **GIVEN** a recovery that runs step 6 in the directory of a `<recovery tag>` that differs from `<tag>`
- **WHEN** the operator ends the attempt after the delete of `walarchive`
- **THEN** the operator changes into the directory `deploy/` of `<tag>` and sets `RECIPE_VERSION` to `<tag>` before `docker compose up -d --no-deps walarchive`
- **AND** the new container of `walarchive` runs the `recipe-pgtools` image of `<tag>`

#### Scenario: Refused drill volume in the switch of a recovery
- **GIVEN** a recovery after `docker compose rm -s -f walarchive` and a new volume with the file `pitr-drill`
- **WHEN** step 8 refuses the volume before sub-step 1 of the switch
- **THEN** the operator does not switch and ends the attempt as in step 7
- **AND** the operator creates `walarchive` again in the directory `deploy/` of `<tag>`

### Requirement: STRING encoding of a stored machine after the upgrade
The upgrade SHALL give each stored machine the `STRING` encoding `Latin1`. The upgrade SHALL not change a stored value, a stored `content_sha256`, or a stored `scope_sha256`. ADR-0202 SHALL add no byte to a document of a `Latin1` machine. Only ADR-0201 (i) SHALL change `loadable` of a stored version. The migrations SHALL not rewrite the table `machine` and SHALL not scan it under an exclusive lock (R31, ADR-0157, ADR-0201, ADR-0202).

#### Scenario: Upgrade of a database with a CODESYS machine
- **GIVEN** a database of the previous release with the machine `M9` on `CodesysIec` and the approved version 2 of `R-100` on `M9`
- **AND** no stored value of version 2 breaks the `WSTRING` rule of ADR-0201
- **WHEN** the operator runs `recipe-server migrate` of this release
- **THEN** `M9` has the encoding `Latin1`
- **AND** the v1 document and the v2 document of each unit of version 2 have the bytes of the previous release (ADR-0202 (j2))

#### Scenario: Upgrade with a stored WSTRING outside the Basic Multilingual Plane
- **GIVEN** a database of the previous release with the approved version 2 of `R-100` on the `TwinCat3` machine `M8`
- **AND** version 2 holds the `WSTRING(10)` value `"A😀"`
- **WHEN** the operator runs `recipe-server migrate` of this release
- **THEN** the documents of version 2 hold `loadable` with the value `false` (ADR-0201 (i))
- **AND** the hashed bodies, `content_sha256`, and `scope_sha256` of version 2 do not change

#### Scenario: Previous release after a rollback
- **GIVEN** a database after the migrations of this release
- **WHEN** the previous release runs `CreateMachine` for a `CodesysIec` machine
- **THEN** the system creates the machine with the encoding `Latin1`

### Requirement: Ops query parts of the CODESYS and TwinCAT rules
The ops queries of `deploy/db/` SHALL list the stored rows that break a rule of this change before an upgrade. `check-platform-ranges.sql` SHALL hold the part `iec_wide_text`. `check-identifier-rules.sql` SHALL hold the parts `iec_reserved_struct_name`, `iec_keyword_member_name`, and `codesys_one_member_struct` (R31, ADR-0201, ADR-0203, ADR-0204).

#### Scenario: Stored WSTRING outside the Basic Multilingual Plane
- **GIVEN** a stored `WSTRING` value `"A😀"` on a `TwinCat3` machine
- **WHEN** the operator runs `check-platform-ranges.sql`
- **THEN** the part `iec_wide_text` lists the value

#### Scenario: Stored reserved struct name and keyword member
- **GIVEN** a stored struct `VERSION@1` on a `TwinCat3` machine and a stored member `END_IF` on a `CodesysIec` machine
- **WHEN** the operator runs `check-identifier-rules.sql`
- **THEN** the part `iec_reserved_struct_name` lists the struct
- **AND** the part `iec_keyword_member_name` lists the member

#### Scenario: Stored one-member struct on CODESYS
- **GIVEN** a stored struct with one member on a `CodesysIec` machine and a stored struct with one member on a `TwinCat3` machine
- **WHEN** the operator runs `check-identifier-rules.sql`
- **THEN** the part `codesys_one_member_struct` lists only the struct of the `CodesysIec` machine

### Requirement: Rollback on the newer schema after the upgrade
On a rollback to 0.8.0, the runbook SHALL permit the previous image on the newer schema only when three counts are 0. The counts are the `Utf8` machines, the audit entries `MachineStringEncodingSet`, and the audit entries of the seven load actions of ADR-0227. The runbook SHALL name the query of the first two counts. When a count is not 0, the operator SHALL roll forward or restore the `_premigrate` set. The restore loses each write since the dump (R31, ADR-0202, ADR-0227, ADR-0229, ADR-0238).

#### Scenario: Rollback with no change of an encoding
- **GIVEN** a database after the migrations of this release with no `Utf8` machine, no entry `MachineStringEncodingSet`, and no entry of the seven load actions
- **WHEN** the operator runs the query of the runbook section "Roll back on the newer schema"
- **AND** the operator runs the query of `docs/ops/adapter-account.md`, section "Roll back the code"
- **THEN** the queries give `utf8_machines` 0, `encoding_entries` 0, and `load_entries` 0
- **AND** the runbook permits the previous image on the newer schema

#### Scenario: Rollback with a Utf8 machine
- **GIVEN** a `CodesysIec` machine with the encoding `Utf8` and the stored `STRING` value `"é"`
- **WHEN** the operator runs the query of the runbook section "Roll back on the newer schema"
- **THEN** the query gives `utf8_machines` 1
- **AND** the runbook tells the operator to roll forward or to restore the `_premigrate` set

#### Scenario: Rollback after a change back to Latin1
- **GIVEN** a machine whose encoding changed from `Latin1` to `Utf8` and back to `Latin1`
- **WHEN** the operator runs the query of the runbook section "Roll back on the newer schema"
- **THEN** the query gives `utf8_machines` 0 and `encoding_entries` 2
- **AND** the runbook does not permit the previous image on the newer schema

### Requirement: Checks before a plant adds a CODESYS machine
The runbook SHALL name the checks of A51 and A52 before a plant adds a `CodesysIec` machine. The editor SHALL not check the compiler or the CODESYS version (R31, A51, A52, ADR-0199, ADR-0200).

#### Scenario: CODESYS version below V3.5 SP16
- **GIVEN** a controller project with CODESYS V3.5 SP15
- **WHEN** the operator follows the runbook section "Check the CODESYS version and the LREAL size before you add a CodesysIec machine"
- **THEN** the runbook tells the operator to update the project before the plant adds the machine

#### Scenario: LREAL of four bytes
- **GIVEN** a CODESYS target that compiles `LREAL` with a symbol size of 4 bytes
- **WHEN** the operator follows the same runbook section
- **THEN** the runbook tells the operator not to add the machine

### Requirement: Failed stop of a scratch server
`restore-test` and `pitr-check` SHALL delete the directory of a scratch cluster only after a successful stop of its server. A failed stop SHALL keep the directory, write one `ERROR` line, and end the run with a code other than 0. A failed stop of a stale scratch server SHALL end the run before `initdb` (R30, R31, R35, ADR-0218).

#### Scenario: Failed stop at the end of a restore test
- **GIVEN** a restore test whose scratch server does not stop
- **WHEN** the trap of `restore-test` runs
- **THEN** the directory of the scratch cluster stays
- **AND** the script writes one `ERROR` line and ends with a code other than 0

#### Scenario: Failed stop of a stale scratch server
- **GIVEN** a stale scratch directory of an earlier restore test whose server does not stop
- **WHEN** `restore-test` starts
- **THEN** the stale directory stays and the script runs no `initdb`
- **AND** the result of the run is `failed`

#### Scenario: Failed stop after a passed WAL check
- **GIVEN** a `pitr-check` run that writes `pitr check passed` and whose scratch server does not stop
- **WHEN** the trap of `pitr-check` runs
- **THEN** the directory of the scratch cluster stays
- **AND** the script ends with a code other than 0

### Requirement: Manifest time ahead of the clock
For each complete set that it reads, `backup-health` SHALL treat a manifest time later than its clock by more than `alerts.interval` as untrusted. An untrusted time SHALL fail the healthcheck. A time ahead of the clock by `alerts.interval` or less SHALL count as age 0 (R31, R35, ADR-0093, ADR-0219).

#### Scenario: Manifest time far ahead of the clock
- **GIVEN** the newest manifest with a modification time 61 seconds after the clock of `backup`
- **WHEN** `backup-health` runs
- **THEN** the healthcheck fails

#### Scenario: Manifest time a little ahead of the clock
- **GIVEN** the newest manifest with a modification time 60 seconds after the clock of `backup`, and every other check passes
- **WHEN** `backup-health` runs
- **THEN** the healthcheck passes

#### Scenario: Older set ahead of the clock
- **GIVEN** an older complete set with a manifest time 61 seconds after the clock of `backup`, and a newest set that passes every check
- **WHEN** `backup-health` runs
- **THEN** the healthcheck fails

### Requirement: Allocator of the musl build
The binary of `recipe-server` SHALL use `mimalloc` as its global allocator with its default options
on each target with `target_env = "musl"`. The target of the shipped image is
`x86_64-unknown-linux-musl`. A build of the binary for another C library SHALL keep the system
allocator. Only `recipe-server` SHALL depend on `mimalloc`. No file of `deploy/` SHALL set or pass
an environment variable whose name starts with `MIMALLOC_` in any letter case. A failed rule SHALL
fail CI (R30, R34).

#### Scenario: The musl build links the allocator
- **GIVEN** the workspace of a pull request
- **WHEN** the job `Dependency policy` reads the dependency tree of `recipe-server` for the target
  `x86_64-unknown-linux-musl`
- **THEN** the tree names `mimalloc` with `recipe-server` as its dependent
- **AND** `crates/recipe-server/src/main.rs` holds one `#[global_allocator]` on one static of type
  `mimalloc::MiMalloc`, under `#[cfg(target_env = "musl")]`

#### Scenario: The gnu build keeps the system allocator
- **GIVEN** the workspace of a pull request
- **WHEN** the job `Dependency policy` reads the dependency tree of `recipe-server` for the target
  `x86_64-unknown-linux-gnu`
- **THEN** the tree names no `mimalloc`

#### Scenario: A musl tree without the allocator
- **GIVEN** a dependency tree of the musl target that names no `mimalloc`
- **WHEN** the CI check reads the tree
- **THEN** the check fails and names the missing allocator of the musl build

#### Scenario: A global allocator without the musl condition
- **GIVEN** a `main.rs` with `#[global_allocator]` and no `#[cfg(target_env = "musl")]` above it
- **WHEN** the CI check reads the file
- **THEN** the check fails and names the missing condition

#### Scenario: A global allocator of another type
- **GIVEN** a `main.rs` with `#[cfg(target_env = "musl")]` and `#[global_allocator]` above
  `static GLOBAL: std::alloc::System = std::alloc::System;`
- **AND** the dependency `mimalloc` stays in the musl tree
- **WHEN** the CI check reads the file
- **THEN** the check fails and names the type of the static

#### Scenario: An unwind test without its global allocator
- **GIVEN** a `tests/mimalloc_unwind.rs` without its `#[global_allocator]` static
- **WHEN** the CI check reads the file
- **THEN** the check fails and names the file

#### Scenario: A lint attribute on the allocator static
- **GIVEN** a `main.rs` with `#[allow(dead_code)]` or `#[expect(dead_code)]` on the static
- **WHEN** the CI check reads the file
- **THEN** the check fails

#### Scenario: A library crate depends on the allocator
- **GIVEN** a workspace in which `recipe-web` depends on `mimalloc`
- **WHEN** CI runs `cargo deny --locked check`
- **THEN** the check fails and names the banned edge of `mimalloc`

#### Scenario: An allocator option in a Compose file
- **GIVEN** a `compose.yaml` that sets `MIMALLOC_PURGE_DELAY=0` in the environment of `app`
- **WHEN** the CI check reads the files of `deploy/`
- **THEN** the check fails and names the variable and its file

#### Scenario: A comment names an allocator option
- **GIVEN** a script of `deploy/` with a comment line that names `MIMALLOC_PURGE_DELAY`
- **AND** no other line of `deploy/` names a variable whose name starts with
  `MIMALLOC_` in any letter case
- **WHEN** the CI check reads the files of `deploy/`
- **THEN** the check passes

### Requirement: Features of the allocator crates
The musl build SHALL resolve exactly the default features of `mimalloc` and no feature of
`libmimalloc-sys`, with and without `--all-features`. A failed rule SHALL fail CI (R30, R34).

#### Scenario: A feature of the allocator crates
- **GIVEN** a musl build in which `libmimalloc-sys` resolves a feature
- **WHEN** the CI check reads `cargo metadata` for the musl target
- **THEN** the check fails and names the crate and its features

### Requirement: Unwind proof with the allocator of the musl build
The CI job `musl-unwind` SHALL run an integration test of `recipe-server` on the target
`x86_64-unknown-linux-musl`. It SHALL run the test once in the dev profile and once in the release
profile. The test SHALL declare `mimalloc::MiMalloc` as its global allocator. It SHALL show that a
panic inside `CatchPanicLayer` unwinds. A failed test, a missing test, or a missing step SHALL fail
CI (R30, A41).

#### Scenario: A panic unwinds with the allocator of the musl build
- **GIVEN** the test binary of `crates/recipe-server/tests/mimalloc_unwind.rs` for the musl target.
  The test builds it in the dev profile and in the release profile.
  It has `mimalloc::MiMalloc` as its global allocator
- **WHEN** a request reaches a service that allocates, holds a value with a `Drop`, and panics
  inside `CatchPanicLayer`
- **THEN** the layer answers `500`
- **AND** the `Drop` of the value runs
- **AND** a second request to a normal service answers `200`

#### Scenario: The mode finds too few passed tests
- **GIVEN** a run of the mode of `deploy/ci/rust-tests.sh` in which one of the two profiles reports
  fewer passed tests than the file holds
- **WHEN** the mode reads the test output
- **THEN** the mode fails and names the expected count and the profile

#### Scenario: The step leaves the job
- **GIVEN** a `ci.yml` in which the job `musl-unwind` has no step that runs the mode
- **WHEN** `deploy/ci/check.sh` reads `ci.yml`
- **THEN** the check fails and names the missing step

### Requirement: Memory of the value bodies under load
The load job SHALL run two rounds of four parallel value requests, each round on its own new container `app`. On the musl leg, `memory.peak` of `app` after round 2 SHALL stay below `soak.memory_ceiling`, with no OOM kill and no restart. The job SHALL report the round 1 reading without a gate on its peak, OOM counts, or restarts. The `cc-debian13` leg SHALL report these values. A missing or invalid memory value SHALL fail both legs (R30, R31, A26).

#### Scenario: Round 2 below the ceiling
- **GIVEN** the musl leg and four drafts on four machines, each with the parameter `BIG`
- **WHEN** both rounds pass, each round on its own new container `app`
- **AND** `memory.peak` of `app` after round 2 is below 384 MiB
- **THEN** the job passes
- **AND** the summary shows the container ID, the peak, and the run statistic of each round

#### Scenario: Round 1 reports its peak without a gate
- **GIVEN** a round 1 reading of the musl leg with `memory.peak` equal to 384 MiB
- **AND** correct answers in both rounds and a round 2 reading below 384 MiB
- **WHEN** the job checks the memory of `app`
- **THEN** the job does not fail on the round 1 reading
- **AND** the summary shows the peak of round 1

#### Scenario: Round 2 at the ceiling on the musl leg
- **GIVEN** a round 1 reading of the musl leg below 384 MiB and a round 2 reading with `memory.peak` equal to 384 MiB
- **WHEN** the job checks the memory of `app`
- **THEN** the job fails and names the ceiling of 384 MiB
- **AND** the failure names round 2

#### Scenario: Round 1 ends without answers
- **GIVEN** a value leg in which an OOM kill in round 1 ends the four requests without a status
- **WHEN** the step `value-check` runs
- **THEN** the job fails and names round 1 and the request without a status
- **AND** the summary shows the peak and the OOM counts of the round 1 reading

#### Scenario: One container for both rounds
- **GIVEN** a round 1 reading and a round 2 reading with the same container ID
- **WHEN** the job checks the memory of `app`
- **THEN** the job fails and names the container ID

#### Scenario: Peak at the ceiling on the cc-debian13 leg
- **GIVEN** a reading of the value leg of the `cc-debian13` leg with `memory.peak` equal to 384 MiB
- **WHEN** the job checks the memory of `app`
- **THEN** the step of the check reports the ceiling of 384 MiB
- **AND** the leg continues to the step "Require the values from each leg"

#### Scenario: OOM kill in the value leg
- **GIVEN** a round 2 reading of the musl leg with an `oom_kill` count of 1
- **WHEN** the job checks the memory of `app`
- **THEN** the job fails and names the count `oom_kill`

#### Scenario: Missing memory value of the value leg
- **GIVEN** a reading of the value leg in which `memory.peak` is `unavailable`
- **WHEN** the step "Require the values from each leg" runs
- **THEN** that leg fails, also when it is the `cc-debian13` leg
- **AND** the failure names the missing value

### Requirement: Rounds of the value bodies
Each request of a round SHALL go to its own draft, and both rounds SHALL use the same four drafts. In each round, `anon` of `app` SHALL rise by at least 4 × the body length over the baseline of that round. A round 1 body SHALL have 16 MiB − 64 KiB to 16 MiB, SHALL get `422` for `description_en`, and SHALL write nothing. A round 2 body SHALL be the write form, SHALL get `303`, and SHALL increase the `row_version` of its draft (R30, R31, A26).

#### Scenario: Round 1 refuses the full-size bodies
- **GIVEN** four drafts on four machines and four round 1 bodies in the window
- **WHEN** the job sends the four bodies in parallel
- **AND** `anon` of `app` rises by at least 4 × the body length over the baseline of round 1
- **THEN** each request gets `422` with the first field line `E-WEB-008` under `description_en`
- **AND** the `row_version` of each draft equals its value in the state file

#### Scenario: Wrong refusal in round 1
- **GIVEN** a value leg in which one round 1 request gets `422` with a first field line of the field `form`
- **WHEN** the leg checks round 1
- **THEN** the leg fails before round 2 and names the field `form`

#### Scenario: Round 2 writes the write forms
- **GIVEN** the four drafts after round 1 and four round 2 bodies
- **AND** each round 2 body is the write form, the pinned valid edit form of the fixture
- **WHEN** the job sends the four bodies in parallel
- **AND** `anon` of `app` rises by at least 4 × the body length over the baseline of round 2
- **THEN** each request gets `303` with the `Location` of the parameter page of its key
- **AND** the `row_version` of each draft is larger than before the leg

#### Scenario: Round 2 value in PostgreSQL
- **GIVEN** the value of the round 2 body, with 32 array levels and 4 096 leaves
- **WHEN** the store writes the value into a `parameter` row of PostgreSQL
- **THEN** the check `parameter_value_size` accepts the row

#### Scenario: Refused round 2 body in the pre-check
- **GIVEN** a pre-check in which the round 2 body to `LOAD-V5` gets `409`
- **WHEN** the leg checks the pre-check
- **THEN** the leg fails before it replaces `app` and names the status
- **AND** the leg keeps the reading `value-precheck`
- **AND** the summary shows the OOM counts and the restart count of that reading

#### Scenario: Wrong redirect in the pre-check
- **GIVEN** a pre-check in which the round 2 body to `LOAD-V5` gets `303` with a `Location` of another page
- **WHEN** the leg checks the pre-check
- **THEN** the leg fails before it replaces `app` and names the `Location`

#### Scenario: Bodies that do not reach the barrier
- **GIVEN** a server that reads only one value body at a time
- **WHEN** the job sends the four round 1 bodies in parallel
- **THEN** the job fails and names the request that did not reach the barrier

#### Scenario: Bodies that do not overlap in the server
- **GIVEN** four requests of a round at the barrier and a rise of `anon` of `app` below 4 × the body length
- **WHEN** the job checks the reading of the barrier
- **THEN** the job fails with the text "the bodies did not overlap"
- **AND** the failure names the round

#### Scenario: Written round 1 body
- **GIVEN** a value leg in which one round 1 request gets `303`
- **WHEN** the leg checks round 1
- **THEN** the leg fails before round 2 and names the status of that request

#### Scenario: Refused round 2 request
- **GIVEN** a value leg in which one round 2 request gets `409`
- **WHEN** the job checks the answers
- **THEN** the job fails and names the status of that request

#### Scenario: Redirect to the login page
- **GIVEN** a value leg in which one round 2 request gets `303` with the `Location` `/login`
- **WHEN** the job checks the answers
- **THEN** the job fails and names the `Location` of that request

### Requirement: Peak memory of a grid answer
A grid answer SHALL hold at most two of its parts at the same time. The parts are the row model, the HTML of the form, and the HTML of the page. A valid save SHALL build no sent grid. For each grid answer of the largest valid parameter of A26, route tests SHALL pin the length and the peak heap. They SHALL also pin the SHA-256 (R30, R31, A26).

#### Scenario: Edit page of the largest valid parameter
- **GIVEN** the parameter with 32 type levels, 16 384 `LDT` leaves, leaf paths of 128 bytes, and a limit per element at each array level
- **WHEN** the ProcessEngineer `anowak` opens its edit page
- **THEN** the page holds 32 mode rows and 16 384 leaf rows
- **AND** the page length and its SHA-256 equal the pins of the route test
- **AND** the peak heap of the request is at most the pin of the route test

#### Scenario: Refused form of the largest valid parameter
- **GIVEN** the parameter `BIG` of the scalar type `LDT`
- **AND** its edit form with the type of the largest valid parameter and 4 600 000 characters in `description_en`
- **AND** the form goes without `HX-Request` in the language `pl`
- **WHEN** the server refuses the form
- **THEN** the server returns `422` with a line for `description_en`
- **AND** the page length and its SHA-256 equal the pins of the route test
- **AND** the peak heap of the request is at most the pin of the route test

#### Scenario: Save that answers 303
- **GIVEN** the edit form of the largest valid parameter with valid fields, sent to `/definition` without `HX-Request`
- **WHEN** the server saves the form
- **THEN** the server returns `303` and builds no grid

#### Scenario: HTMX success of a definition save
- **GIVEN** the edit form of the largest valid parameter with valid fields, sent to `/definition` with `HX-Request`
- **WHEN** the server saves the form
- **THEN** the server returns `200` with the clean form out of band
- **AND** the server builds no grid of the sent fields

### Requirement: Largest anon of round 2
In round 2, the value leg SHALL keep its reads of `anon` of `app` after the first read at or above the overlap threshold. It SHALL stop them at the end of the record window or at the barrier deadline, and then release the barrier. `load-value.json` and the job summary SHALL record the largest read and its margin. This record SHALL NOT change the result of the overlap check (R30, R31).

#### Scenario: Round 2 records the largest anon
- **GIVEN** the musl leg and four round 2 requests at the barrier
- **AND** a first read of `anon` at the threshold and a larger read in the record window
- **WHEN** the value leg ends the record window and releases the barrier
- **THEN** `load-value.json` holds the larger read and its margin over the sum of the reference and the four body lengths
- **AND** the job summary shows both values for round 2

#### Scenario: Record window ends before the barrier deadline
- **GIVEN** a round 2 with a first read at the threshold more than one record window before the barrier deadline
- **WHEN** the record window ends
- **THEN** the value leg stops the reads and releases the barrier at the end of the record window
- **AND** the record holds no read after the end of the record window

#### Scenario: The record does not change the overlap check
- **GIVEN** a round 2 with a first read of `anon` at the threshold and smaller reads after it
- **WHEN** the step `value-check` runs
- **THEN** the overlap check of round 2 passes
- **AND** the recorded largest read equals the first read

#### Scenario: Barrier deadline in the record window
- **GIVEN** a round 2 with a first read at the threshold less than one record window before the barrier deadline
- **WHEN** the barrier deadline arrives
- **THEN** the value leg stops the reads and releases the barrier
- **AND** the overlap check of round 2 passes
- **AND** the record holds the largest read before the deadline

#### Scenario: Failed read in the record window
- **GIVEN** a round 2 with a first read at the threshold
- **AND** a later read in the record window that fails or times out
- **AND** a larger valid read after the failed read
- **WHEN** the record window ends
- **THEN** the value leg releases the barrier
- **AND** the overlap check of round 2 passes
- **AND** the record holds the larger valid read

#### Scenario: Round 2 without a crossing
- **GIVEN** a round 2 with valid reads of `anon` before the barrier deadline, each below the threshold
- **WHEN** the step `value-check` runs
- **THEN** the only overlap failure of the leg is "the bodies did not overlap"
- **AND** the largest read and its margin are `null`

#### Scenario: Round 2 without a valid read
- **GIVEN** a round 2 with no valid read of `anon` before the barrier deadline
- **WHEN** the step `value-check` runs
- **THEN** the leg reports the failure "round 2 barrier_anon is missing or invalid"
- **AND** the largest read and its margin are `null`

#### Scenario: Round 2 with a missed barrier
- **GIVEN** a round 2 in which the request `LOAD-V1` did not reach the barrier
- **WHEN** the step `value-check` runs
- **THEN** the leg reports the failure "round 2: request LOAD-V1 did not reach the barrier"
- **AND** the largest read and its margin are `null`

#### Scenario: Shape of the values without a crossing
- **GIVEN** a `load-value.json` in which round 2 has `null` for the largest read and its margin
- **WHEN** the step "Require the values from each leg" runs
- **THEN** the step accepts both values

#### Scenario: Round 1 keeps the release at the first read
- **GIVEN** a round 1 with a first read of `anon` at the threshold
- **WHEN** the value leg reads that value
- **THEN** the value leg releases the barrier with no record window
- **AND** `load-value.json` holds no largest read for round 1

#### Scenario: Missing largest read of round 2
- **GIVEN** a round 2 batch `load-value-answers-2.json` with a `barrier_anon` that gives an `overlap_margin` of 0 or more and no largest read
- **WHEN** the step `value-check` runs
- **THEN** the `load-value.json` that the step writes holds a failure that names the missing value
- **AND** the job summary shows that failure

### Requirement: Third rollback count at each site
The third rollback count is the count of the audit entries of the seven load actions of ADR-0227. The runbook SHALL link to the query of `docs/ops/adapter-account.md`, section "Roll back the code", for the third count. The operator SHALL run the third count at each site, also at a site without an adapter (R31, ADR-0227, ADR-0229).

#### Scenario: Link from the runbook to the third count
- **GIVEN** the runbook section "Roll back on the newer schema"
- **WHEN** the operator reads the steps before the start of the previous `app`
- **THEN** the steps name the three counts
- **AND** the step that names the seven load actions links to `docs/ops/adapter-account.md`, section "Roll back the code"

#### Scenario: Rollback with a load entry of an earlier adapter run
- **GIVEN** a site with no adapter now, no `Utf8` machine, and no entry `MachineStringEncodingSet`
- **AND** one entry `RecipeLoadRequested` from an earlier or a test adapter run
- **WHEN** the operator runs the query of `docs/ops/adapter-account.md`, section "Roll back the code"
- **THEN** the query gives `load_entries` 1
- **AND** the runbook does not permit the previous image on the newer schema
- **AND** the runbook tells the operator to roll forward or to restore the `_premigrate` set

### Requirement: Stop of the adapters and the app before the rollback counts
Before the three counts of the requirement "Rollback on the newer schema after the upgrade", the operator SHALL stop each adapter of the site. Before these counts, the operator SHALL also stop and delete the `app` container at each site (R31, ADR-0229).

#### Scenario: Stop before the counts
- **GIVEN** the runbook section "Roll back on the newer schema"
- **WHEN** the operator reads the steps before the counts
- **THEN** one step tells the operator to stop each adapter at a site with an adapter
- **AND** one step runs `docker compose rm -s -f app` with no condition on an adapter

### Requirement: Rollback counts of the modes and the PLC symbols
The image 0.9.0 SHALL run on the schema of this change only when the counts `driver_records` and `symbol_parameters` are 0. A rollback to 0.9.0 SHALL use only these two counts. The three counts of ADR-0229 SHALL apply only to a rollback to 0.8.0. Before the counts, the operator SHALL stop each adapter and delete the `app` container. When a count is not 0, the operator SHALL roll forward or restore the `_premigrate` set (R31, ADR-0229, A56).

#### Scenario: Rollback with no new mode and no symbol
- **GIVEN** a database after the migrations of this change with S7 records in `S7Comm` only, no record in `RestApi`, and no parameter with a symbol
- **WHEN** the operator runs the query of the runbook for the two counts
- **THEN** the query gives `driver_records` 0 and `symbol_parameters` 0
- **AND** the runbook permits the previous image on the newer schema

#### Scenario: Rollback with an S7 record in OPC UA
- **GIVEN** the record of `M5` with the platform `S7_1500` in the mode `OpcUa`
- **WHEN** the operator runs the query of the runbook for the two counts
- **THEN** the query gives `driver_records` 1
- **AND** the runbook tells the operator to roll forward or to restore the `_premigrate` set

#### Scenario: Rollback with a symbol in a draft
- **GIVEN** a draft with one parameter with the symbol `MAIN.Speed`, and no other symbol
- **WHEN** the operator runs the query of the runbook for the two counts
- **THEN** the query gives `symbol_parameters` 1
- **AND** the runbook does not permit the previous image on the newer schema

#### Scenario: Rollback to 0.9.0 with a Utf8 machine
- **GIVEN** a database after the migrations of this change with one `Utf8` machine, no record in a new mode, and no symbol
- **WHEN** the operator follows the runbook for a rollback to 0.9.0
- **THEN** the runbook asks only for the two counts of this change, and both are 0
- **AND** the runbook permits the image 0.9.0 on the newer schema

#### Scenario: Stop before the two counts
- **GIVEN** the runbook section "Roll back on the newer schema"
- **WHEN** the operator reads the steps before the two counts
- **THEN** one step tells the operator to stop each adapter
- **AND** one step runs `docker compose rm -s -f app`

#### Scenario: Previous image reads a record in a new mode
- **GIVEN** the record of `M8` in the mode `RestApi`
- **WHEN** the image 0.9.0 reads the record of `M8`
- **THEN** the image answers `500 E-DB-008`
- **AND** the image writes nothing

### Requirement: Migrations of the modes and the PLC symbols
The migrations of this change SHALL change no existing row and SHALL rewrite no table. They SHALL add each changed or new check as `NOT VALID` and make it valid in a later file. The unique index of the symbol SHALL use `CREATE UNIQUE INDEX CONCURRENTLY` in its own file (R31, A56).

#### Scenario: Upgrade of a volume of 0.9.0
- **GIVEN** a volume of 0.9.0 with S7 records, IEC records, and approved versions
- **WHEN** the operator runs the migrations of this change
- **THEN** each S7 record shows the mode `S7Comm`, and each IEC record keeps its mode
- **AND** each approved version exports with its stored `content_sha256`

#### Scenario: Migration check of CI
- **GIVEN** the migration files of this change
- **WHEN** the CI job runs `deploy/ci/migration_rewrite.py`
- **THEN** the check passes

### Requirement: Drop step of the symbol index
Before each attempt, the migrator SHALL run a drop step under the advisory lock of `sqlx`. The migrations of the attempt SHALL run under the same lock. The drop step SHALL drop the index `parameter_plc_symbol_ci_unique` when the index is INVALID. The drop step SHALL also drop that index when it is VALID and `_sqlx_migrations` has no row of its version with `success` true. The migration of the index then builds it again (R31, A56, ADR-0233).

#### Scenario: Retry after a lock timeout of the index build
- **GIVEN** an attempt of the migrator that failed in the build of the index, for example on `55P03`
- **AND** the INVALID index `parameter_plc_symbol_ci_unique` that the attempt left
- **WHEN** the cause of the failure ends and the migrator runs again
- **THEN** the migration passes and records the file of the index
- **AND** `pg_index.indisvalid` of `parameter_plc_symbol_ci_unique` is true

#### Scenario: Next run after a stop before the record of the index
- **GIVEN** an attempt of the migrator that stopped after the build of the index and before the insert into `_sqlx_migrations`
- **AND** the VALID index `parameter_plc_symbol_ci_unique` with no row of its version in `_sqlx_migrations`
- **WHEN** the migrator runs again
- **THEN** the drop step drops the index, and the migration builds it again
- **AND** the migration records the file of the index
- **AND** `pg_index.indisvalid` of `parameter_plc_symbol_ci_unique` is true

### Requirement: Adapter step of a rollback to 0.9.0
On each rollback to 0.9.0, the operator SHALL keep each adapter stopped until `app` of 0.9.0 runs. Before an adapter starts again, the operator SHALL set it back to the v1 connection route. Else the adapter SHALL stay stopped until a release with the v2 connection route runs. This step SHALL apply after both counts at 0 and after each `_premigrate` restore to 0.9.0. It SHALL be no condition of the rollback (R31, A55, ADR-0232, ADR-0234).

#### Scenario: Rollback to 0.9.0 with both counts at 0
- **GIVEN** an adapter that reads the v2 connection route
- **AND** the counts `driver_records` 0 and `symbol_parameters` 0
- **WHEN** the operator starts the image 0.9.0 on the newer schema
- **THEN** the runbook keeps the adapter stopped until `app` of 0.9.0 runs
- **AND** the runbook tells the operator to set the adapter back to the v1 connection route before it starts again

#### Scenario: Rollback to 0.9.0 with the _premigrate set after a count that is not 0
- **GIVEN** an adapter that reads the v2 connection route
- **AND** the count `driver_records` 1
- **WHEN** the operator restores the `_premigrate` set and starts `app` of 0.9.0
- **THEN** the runbook tells the operator to set the adapter back to the v1 connection route before it starts again

#### Scenario: Rollback to 0.9.0 with the _premigrate set after a failed upgrade step
- **GIVEN** an adapter that reads the v2 connection route
- **AND** a failed step of the upgrade to 0.10.0
- **WHEN** the operator restores the `_premigrate` set with the runbook section "Roll back with the _premigrate set" and starts `app` of 0.9.0
- **THEN** the runbook keeps each adapter stopped
- **AND** the runbook tells the operator to set the adapter back to the v1 connection route before it starts again

#### Scenario: Adapter step is no condition of the rollback
- **GIVEN** an adapter that the operator cannot set back to the v1 connection route
- **AND** the counts `driver_records` 0 and `symbol_parameters` 0
- **WHEN** the operator follows the runbook for a rollback to 0.9.0
- **THEN** the runbook permits the image 0.9.0 on the newer schema
- **AND** the adapter stays stopped until a release with the v2 connection route runs

### Requirement: Adapter entry of the production recovery sections
The runbook sections "Restore into production" and "Recover from the WAL archive" SHALL hold a text before step 1. At a site with an adapter, the text SHALL send the operator to the section "Restore the database" of `docs/ops/adapter-account.md` first. It SHALL say where the operator continues in each document. The step numbers SHALL NOT change (R31, A55).

#### Scenario: Operator starts from the runbook
- **GIVEN** a site with an adapter that runs a load request
- **WHEN** the operator opens the runbook section "Restore into production" to restore the database
- **THEN** a text before step 1 sends the operator to `adapter-account.md#restore-the-database` first
- **AND** the operator stops every adapter and every load in steps 1 to 3 of that section before step 1 of the restore

#### Scenario: Operator comes from the adapter how-to
- **GIVEN** an operator at step 4 of the section "Restore the database" of `adapter-account.md`
- **WHEN** the operator opens the runbook section "Recover from the WAL archive"
- **THEN** the text before step 1 tells the operator to continue at step 1
- **AND** the text tells the operator to go back to step 5 of the adapter section after the last step

#### Scenario: Runbook text test
- **GIVEN** a copy of the runbook with one recovery section that lacks one of three texts
- **AND** the three texts are the link, "come from step 4", and "step 5 of that section"
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails and names the section

### Requirement: Key file check of the upgrade
Before step 1, the upgrade section SHALL tell the operator to check `plc_credential_key` in the prepared shell of `root`. The check SHALL print `exit 0` or `exit 1`, also with `set -e`. Only `exit 0` SHALL pass. A failed check SHALL stop the upgrade, keep `app` running, and lead to step 1 of the new-key section. Each path of the PLC key file in a command of the upgrade or the new-key section SHALL use `${RECIPE_SECRETS_DIR:?}` (R31, R34, A47, ADR-0238, ADR-0242).

#### Scenario: Steps of the key block before step 1
- **GIVEN** a key file that passes the check before step 1
- **WHEN** the operator continues the upgrade section
- **THEN** the operator does steps 1 to 3 of the block "Key file of step 6" before step 1
- **AND** after another output of these steps, the operator corrects the cause and runs the check and the steps again
- **AND** when the operator cannot correct the cause, the check counts as failed

#### Scenario: Output of the check without an exit line
- **GIVEN** an output of the check before step 1 without `exit`
- **WHEN** the operator reads the output
- **THEN** the operator prepares the shell of `root` again with its command and runs the check again

#### Scenario: Missing key file
- **GIVEN** a host of the start release without the file `plc_credential_key` in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator starts the upgrade section
- **THEN** the check before step 1 prints `exit 1` and stops the upgrade
- **AND** `.env`, the images, and the database do not change, and no command writes a new key

#### Scenario: Existing key file
- **GIVEN** a host of the start release with a valid file `plc_credential_key`
- **WHEN** the operator follows the check before step 1 and the block "Key file of step 6"
- **THEN** the check prints `exit 0`
- **AND** the block checks the form, the owner, and the mode of the file and changes no byte of it

#### Scenario: Check in a shell without the variable
- **GIVEN** a shell without the variable `RECIPE_SECRETS_DIR`
- **WHEN** the operator runs the check before step 1 without the command of the shell
- **THEN** the shell prints an error and no line `exit`, and no file changes
- **AND** the runbook tells the operator to prepare the shell of `root` with its command and to run the check again

#### Scenario: Stale RECIPE_SECRETS_DIR before step 1
- **GIVEN** a host of the start release whose `.env` names a directory with a valid file `plc_credential_key`
- **AND** the shell of the operator holds an older `RECIPE_SECRETS_DIR` that names another directory without that file
- **WHEN** the operator prepares the shell of `root` and runs the check before step 1
- **THEN** the check prints `exit 0`
- **AND** the operator runs no step of the new-key section

#### Scenario: Empty key file in a shell with errexit
- **GIVEN** a shell with `set -e` and an empty file `plc_credential_key`
- **WHEN** the operator runs the check before step 1
- **THEN** the check prints `exit 1`, and no file changes

#### Scenario: Symbolic link at the key name before step 1
- **GIVEN** a host of the start release whose name `plc_credential_key` is a symbolic link to a file with a valid key
- **WHEN** the operator runs the check before step 1, also in a shell with `set -e`
- **THEN** the check prints `exit 1`, and no file changes
- **AND** the operator runs no step of the block "Key file of step 6" and goes to step 1 of the new-key section

#### Scenario: Key file that the form check cannot read before step 1
- **GIVEN** a key file that passes the check before step 1
- **AND** the form check of step 2 of the block "Key file of step 6" prints `unreadable` on each try
- **WHEN** the operator cannot correct the cause
- **THEN** the operator does the steps of a failed check and keeps `app` running
- **AND** step 1 of the new-key section moves the file into a kept directory before a restore

#### Scenario: Runbook text test of the key check
- **GIVEN** a copy of the runbook with a changed check before step 1
- **AND** the check tests another file, has no stop, has no link to the secret copies, or prints no exit status
- **AND** another copy whose check has no test of a symbolic link
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails for each copy

#### Scenario: Runbook text test of the instruction before step 1
- **GIVEN** a copy of the runbook without the sentence "Before step 1, run the check of the PLC credential key"
- **AND** that sentence is the line before the fence of the check
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py`
- **THEN** the test fails

#### Scenario: Runbook text test of the key block
- **GIVEN** a copy of the block "Key file of step 6" with the command `openssl rand` or the text `SettingChanged`
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails

#### Scenario: Runbook text test of the commands that name the key
- **GIVEN** a copy of the runbook whose step 6 of "Upgrade" writes into `plc_credential_key` with `>`
- **AND** another copy with a fence line that reads the key file with `dd`
- **AND** another copy with `/proc/1/root`, `SYS_PTRACE`, or a link to the fragment of the withdrawn recovery
- **AND** another copy without the line of the new-key section in the table of contents
- **AND** another copy with a command that names `plc_credential_key` in an indented code block or in a fence inside a block quote
- **AND** another copy with a line that ends with `\` before a line of the allow-list
- **WHEN** the CI job runs `deploy/ci/test_plc_key_commands_text.py`
- **THEN** the test fails for each copy

### Requirement: New PLC credential key after a lost key
The runbook SHALL hold the section "Create a new PLC credential key". Its step 1 SHALL restore only the file `plc_credential_key` of one copy at a time, at most once per copy, as a regular file. Steps 1 to 3 of the block "Key file of step 6" SHALL check it. It SHALL restore no other file of a copy. Only when no copy passes and the owner agrees SHALL the section create a new key. It SHALL list each live machine with a stored PLC password (R31, R34, A47, ADR-0238, ADR-0242).

#### Scenario: Output moved in the section
- **GIVEN** a step of the section "Create a new PLC credential key" that prints `moved`
- **WHEN** the operator reads the output
- **THEN** the operator gives the owner the name of the kept directory

#### Scenario: Return points of the section
- **GIVEN** an operator who follows the section "Create a new PLC credential key"
- **WHEN** a step of the section sends the operator back to a return point
- **THEN** the return point names its directory `deploy/` and the command that prepares the shell of `root` there
- **AND** after a stop in the block "Key file of step 6", the return point is step 1 of that block

#### Scenario: A copy holds the key
- **GIVEN** a host without the file `plc_credential_key` and a copy of the secret files that holds it
- **WHEN** the operator follows step 1 of the section "Create a new PLC credential key"
- **THEN** the operator restores only the file `plc_credential_key` of that copy
- **AND** the operator checks it with steps 1 to 3 of the block "Key file of step 6"
- **AND** no other file of `RECIPE_SECRETS_DIR` and no line of `deploy/.env` changes
- **AND** the operator gives the owner the name of each kept directory
- **AND** the operator creates no new key
- **AND** the operator goes back to the place that step 6 of the section names

#### Scenario: A copy that fails its check
- **GIVEN** a copy of the secret files whose file `plc_credential_key` fails step 2 of the block "Key file of step 6"
- **WHEN** the operator follows step 1 of the section "Create a new PLC credential key"
- **THEN** the operator tries the next copy and does not restore that copy again
- **AND** when no copy passes, step 4 runs only after the owner agrees to a new key

#### Scenario: A copy that the form check cannot read
- **GIVEN** a restored file `plc_credential_key` whose form check in step 1 of the section prints `unreadable`
- **WHEN** the operator follows step 1 of the section "Create a new PLC credential key"
- **THEN** the operator corrects the cause and checks the same file again, with no second restore of that copy
- **AND** the operator does not do step 4 of the block "Key file of step 6"
- **AND** when the operator cannot correct the cause, the copy fails
- **AND** when no copy passes, the owner gets the name and the output of each copy that failed before step 4

#### Scenario: A restore that gives an error
- **GIVEN** a copy of the secret files on a disk that is not mounted
- **WHEN** the restore of the key file of that copy in step 1 of the section gives an error
- **THEN** the operator corrects the cause, frees the name `plc_credential_key` again, and restores the same copy again
- **AND** that restore does not count as the one try of the copy
- **AND** when the operator cannot correct the cause, the copy fails, and the operator tries the next copy

#### Scenario: No copy holds the key
- **GIVEN** a host without the file `plc_credential_key` and no copy of the secret files that holds it
- **WHEN** the operator follows the section "Create a new PLC credential key"
- **THEN** the operator creates a new key and gets the list of live machines with a stored PLC password
- **AND** the operator runs the key check again at the place where it failed
- **AND** after the upgrade, a person with `MachineManage` enters the PLC password again for each listed machine

#### Scenario: Bad key file in the block of step 6
- **GIVEN** an upgrade after step 5 whose form check of the block "Key file of step 6" prints `invalid`
- **AND** no copy of the secret files holds the key
- **WHEN** the operator follows step 4 of that block to the section "Create a new PLC credential key"
- **THEN** step 3 of the section moves the bad file into a kept directory, and step 4 creates a new key
- **AND** step 6 of the section tells the operator to change into the directory `deploy/` of the new release
- **AND** step 6 of the section tells the operator to run the command of the section in that directory
- **AND** step 6 of the section sends the operator back to step 1 of the block and not to step 1 of "Upgrade"
- **AND** no step of that path checks the tag in `.env`

#### Scenario: Runbook text test of the lost-key section
- **GIVEN** a copy of the section "Create a new PLC credential key" that differs in one line from the text of the design
- **AND** another copy whose step 6 goes back to the block without the change into the directory of the new release
- **AND** another copy whose step 1 restores the whole copy of the secret files, or runs step 4 of the block
- **AND** another copy without the notice to the owner after the output `moved`
- **AND** another copy whose step 1 restores a file not as a regular file, or has no route after an error of the restore
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

### Requirement: Upgrade check before the merge of a release
The release steps of `CONTRIBUTING.md` SHALL hold one run of `.github/workflows/ci.yml` by `workflow_dispatch` with `upgrade_from=v<previous>` on the head commit of the release branch. The maintainer SHALL merge and tag only after the job "Upgrade an older volume" of that run passes. A new commit SHALL need a new dispatch (R34).

#### Scenario: Release of a new version
- **GIVEN** the maintainer of release `X.Y.Z` with the previous release tag `v<previous>`
- **WHEN** the maintainer follows the section "Release" of `CONTRIBUTING.md`
- **THEN** a step before the merge dispatches `ci.yml` on the head commit of the release branch with `upgrade_from=v<previous>`
- **AND** the step requires a green job "Upgrade an older volume" of that run before the merge and the tag

#### Scenario: New commit on the release branch
- **GIVEN** a green dispatch run on the release branch
- **WHEN** the release branch gets a new commit
- **THEN** the maintainer dispatches `ci.yml` again before the merge

#### Scenario: Failed upgrade check
- **GIVEN** a dispatch run with `upgrade_from=v<previous>` with a red job "Upgrade an older volume"
- **WHEN** the maintainer reads the next release step
- **THEN** the maintainer does not merge and does not tag the release

#### Scenario: Release step text test
- **GIVEN** a copy of the section "Release" with the dispatch after the merge or without the text "new dispatch"
- **WHEN** the CI job runs `deploy/ci/test_upgrade_path_text.py`
- **THEN** the test fails

### Requirement: Rollback from 0.10.1 to 0.10.0
The runbook SHALL keep the text of the rollback from 0.10.1 to 0.10.0 as a reference. It SHALL say that 0.10.1 adds no migration. This rollback SHALL skip every count and every adapter step, SHALL need no restore, and SHALL use the "Start steps of both rollbacks". It SHALL tell each person with an open connection form to load the connection page again. A paragraph directly before it SHALL say that it does not apply to a rollback from 0.10.2 or 0.10.3 (R31, R34, ADR-0238, ADR-0242, ADR-0246).

#### Scenario: Rollback with the start steps
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.1`
- **WHEN** the operator follows the runbook section "Rollback" for a rollback to 0.10.0
- **THEN** the runbook sends the operator to the subsection "Start steps of both rollbacks"
- **AND** `app` runs the image `recipe-server:0.10.0`, and `.env` keeps `RECIPE_VERSION=0.10.1`

#### Scenario: No count and no adapter step
- **GIVEN** a site with an adapter that reads the v2 connection route
- **AND** the data of the site hold exactly one PLC connection record of the platform `S7_1500` with the mode `OpcUa`
- **AND** the data hold no other record in `RestApi` or with an S7 mode
- **AND** the count `driver_records` of a rollback to 0.9.0 is therefore 1, but the operator runs no count query
- **WHEN** the operator follows the runbook for a rollback from 0.10.1 to 0.10.0
- **THEN** the runbook asks for no count and permits the image 0.10.0
- **AND** the adapter keeps the v2 connection route

#### Scenario: Rollback from 0.10.2
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.2`
- **WHEN** the operator reads the rollback text from 0.10.1 to 0.10.0
- **THEN** the paragraph directly before that text says that it does not apply to a rollback from 0.10.2
- **AND** the texts of the rollbacks to 0.9.0 and to 0.8.0 also say that they do not apply to a rollback from 0.10.2

#### Scenario: Rollback from 0.10.3
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.3`
- **WHEN** the operator reads the rollback text from 0.10.1 to 0.10.0
- **THEN** the paragraph directly before that text says that it does not apply to a rollback from 0.10.2 or 0.10.3
- **AND** the texts of the rollbacks to 0.9.0 and to 0.8.0 also say that they do not apply to a rollback from 0.10.3

#### Scenario: Runbook text test of the rollback text
- **GIVEN** a copy of the runbook without the rollback text to 0.10.0
- **AND** another copy whose rollback text to 0.10.0 holds a count, an adapter step, or an SQL fence
- **AND** another copy whose rollback text to 0.10.0 holds an adapter step as a sentence without a link
- **AND** another copy whose text from 0.10.0 to 0.9.0 says that it applies to a rollback from 0.10.1
- **AND** another copy whose text from 0.10.0 to 0.9.0 or from 0.9.0 to 0.8.0 does not name 0.10.2, or does not name 0.10.3
- **AND** another copy whose rollback text to 0.10.0 restores the `_premigrate` set or names 0.9.0 as the previous release
- **AND** another copy whose rollback text to 0.10.0 names a count or an adapter step in prose
- **AND** another copy whose adapter guide names a step of the section "Roll back the code" for the rollback from 0.10.1
- **WHEN** the CI job runs `deploy/ci/test_rollback_0_10_1_text.py`
- **THEN** the test fails for each copy

### Requirement: Rollback path of a release without a migration
For a release without a migration, the path selector of the runbook section "Rollback" SHALL permit the previous `app` on the newer schema. The lead of the section "Roll back on the newer schema" SHALL permit it too. The `_premigrate` restore SHALL stay the path of a migration that does not follow the expand pattern. The counts of a rollback to 0.9.0 and of a rollback to 0.8.0 SHALL apply only to these two rollbacks. The start steps SHALL keep the new tag in `.env` (R31, ADR-0083, ADR-0238).

#### Scenario: Path selector of a rollback to 0.10.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1` after an upgrade without a migration
- **WHEN** the operator selects the path in the runbook section "Rollback"
- **THEN** the runbook sends the operator to the section "Roll back on the newer schema", not to the `_premigrate` restore
- **AND** the entry condition of the subsection "Start steps of both rollbacks" asks for no count

#### Scenario: Runbook text test of the rollback path
- **GIVEN** a copy of the runbook whose path selector sends "every other case" to the `_premigrate` restore
- **AND** another copy whose subsection "Start steps of both rollbacks" starts "when every count of your rollback is 0" for each rollback
- **AND** another copy whose subsection "Start steps of both rollbacks" sets the previous tag in `.env`
- **AND** another copy whose subsection "Start steps of both rollbacks" negates its entry sentence or says "Do not keep the new tag in `.env`"
- **AND** another copy whose bullet of the `_premigrate` restore also permits a release without a migration or the rollback from 0.10.1
- **AND** another copy whose start command gives the previous tag to a service other than `app`
- **WHEN** the CI job runs `deploy/ci/test_rollback_path_text.py`
- **THEN** the test fails for each copy

### Requirement: Key check before the runbook of an older tag
Before the runbook of `v0.9.0` or `v0.10.0`, the operator SHALL check `plc_credential_key` in the prepared shell of `root`. It SHALL be a non-empty regular file, not a link. Each referral to these tags SHALL hold this check. A referral to `v0.10.1` or `v0.10.2` SHALL need none. Then steps 1 to 3 of the block "Key file of step 6" SHALL print `valid` and `400 65532`. A failed check SHALL stop the operator and lead to step 1 of the new-key section (R31, R34, ADR-0236, ADR-0238, ADR-0242, ADR-0246).

#### Scenario: Upgrade from 0.9.0 without a key file
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0`
- **AND** the file `plc_credential_key` is missing or empty in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.3
- **THEN** the check of the PLC credential key stops the operator before the runbook of tag `v0.10.0`
- **AND** the key check and the stop write no key and change no `.env`, no image, and no database
- **AND** the runbook sends the operator to step 1 of the section "Create a new PLC credential key"
- **AND** when a copy of the key file exists, that step restores and checks one copy at a time
- **AND** that step stops at the first copy that passes, or after each copy fails
- **AND** when no copy exists or each copy fails, a new key of that section needs the agreement of the owner

#### Scenario: Key file with CRLF line ends before the runbook of an older tag
- **GIVEN** an installation of 0.9.0 whose file `plc_credential_key` holds the key with CRLF line ends
- **WHEN** the operator runs the key check and steps 1 to 3 of the block "Key file of step 6"
- **AND** the next runbook is the runbook of tag `v0.10.0`
- **THEN** the key check prints `exit 0`, and the form check prints `invalid`
- **AND** the operator does not start the runbook of tag `v0.10.0` and goes to step 1 of the new-key section

#### Scenario: Symbolic link at the key name before the runbook of an older tag
- **GIVEN** an installation of 0.9.0 whose name `plc_credential_key` is a symbolic link to a file with a valid key
- **WHEN** the operator runs the key check
- **AND** the next runbook is the runbook of tag `v0.10.0`
- **THEN** the key check prints `exit 1`
- **AND** the operator runs no step of the block "Key file of step 6", so no `chown` or `chmod` changes the file of the link
- **AND** the operator does not start the runbook of tag `v0.10.0` and goes to step 1 of the new-key section
- **AND** step 1 of that section treats the file of the link as a copy of the key file

#### Scenario: Upgrade from 0.8.0 without a key file
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.8.0`
- **AND** the file `plc_credential_key` is missing in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator reads the runbook section "Upgrade" or the S7 record check section of 0.10.3
- **THEN** the check of the PLC credential key stops the operator before the runbook of tag `v0.9.0`
- **AND** no command writes a new key

#### Scenario: Upgrade from 0.10.0 with the runbook of tag v0.10.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.0`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.3
- **THEN** the runbook sends the operator to the runbook of tag `v0.10.1` without a key check of 0.10.3 before it
- **AND** the runbook says that the runbook of tag `v0.10.1` checks the file `plc_credential_key` itself
- **AND** the runbook tells the operator to prepare the shell of `root` before that runbook

#### Scenario: Upgrade from 0.10.1 with the runbook of tag v0.10.2
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.3
- **THEN** the runbook sends the operator to the runbook of tag `v0.10.2` without a key check of 0.10.3 before it
- **AND** the runbook says that the runbook of tag `v0.10.2` checks the file `plc_credential_key` itself
- **AND** the runbook tells the operator to prepare the shell of `root` before that runbook

#### Scenario: Upgrade from 0.7.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.7.1` and that has no file `plc_credential_key`
- **WHEN** the operator reads the S7 record check section of 0.10.3
- **THEN** the runbook sends the operator to the runbook of tag `v0.8.0` without a key check
- **AND** the key check applies before the later upgrades with the runbook of tag `v0.9.0` and `v0.10.0`
- **AND** the chain of that section ends with the runbook of tag `v0.10.2`

#### Scenario: Runbook text test of the key check of an older tag
- **GIVEN** a copy of the runbook without the key check sentence of the lead, or without the stop sentence after it
- **AND** another copy whose key check sentence lacks 0.8.0, says "skip the check", or whose stop sentence holds a negation
- **AND** another copy with a referral to the runbook of tag `v0.9.0` or `v0.10.0` in a paragraph without a key check
- **AND** another copy whose fence of the key check holds the command as a comment
- **AND** another copy with a key check sentence in the paragraph of the referral to tag `v0.8.0`
- **AND** another copy whose stop sentence names another check, or whose S7 key check applies only to a site with a key file
- **AND** another copy with one more sentence in the paragraph of the referral to tag `v0.8.0`, or with a changed probe sentence of `recipe-pgtools:0.10.2`
- **AND** another copy whose S7 key check sentence cites `ADR-0246 (a)` in place of `ADR-0242 (a)`
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py` and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy
- **AND** a referral to the runbook of tag `v0.10.1` or `v0.10.2` without a key check passes the test

### Requirement: Form check of the key file
The block "Key file of step 6" SHALL create no key and SHALL NOT expect a `SettingChanged` entry. It SHALL check the form with the parser rule of `app`. The form check SHALL print `valid` or `invalid`. On a read error, it SHALL print `unreadable` and exit with code 1. Step 4 of the section "Create a new PLC credential key" SHALL use the same form check (R31, R34, A47, ADR-0238).

#### Scenario: Valid key file
- **GIVEN** a host file `plc_credential_key` with 64 lower-case hex characters and a final line feed
- **WHEN** the operator follows the block "Key file of step 6"
- **THEN** the form check prints `valid`
- **AND** the block checks the owner and the mode of the file and changes no byte of it

#### Scenario: Key file with a line feed before the key
- **GIVEN** a host file `plc_credential_key` that holds a line feed and then 64 lower-case hex characters
- **WHEN** the operator runs the form check of the block "Key file of step 6"
- **THEN** the check prints `invalid`, and the operator stops the upgrade before `docker compose up`

#### Scenario: Key file that the shell cannot read
- **GIVEN** a directory with the name `plc_credential_key`
- **WHEN** the operator runs the form check of the block "Key file of step 6"
- **THEN** the check prints `unreadable` and exits with code 1
- **AND** the operator stops the upgrade and keeps `app` and every file

#### Scenario: Runbook text test of the form check
- **GIVEN** a copy of the block "Key file of step 6" whose form check differs from the command of ADR-0238 (p)
- **AND** another copy whose form check accepts a sample file that the parser of `app` refuses
- **AND** another copy with one more line in the block
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails for each copy
- **AND** the test compares the command with the approved text before it runs the command

#### Scenario: Runbook text test of the lead of the key block
- **GIVEN** a copy of the block "Key file of step 6" with one changed line before step 1
- **AND** another copy with one more line between the lead and step 1
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

### Requirement: Publication of a new PLC credential key
The section "Create a new PLC credential key" SHALL free the name `plc_credential_key` before it creates a key. It SHALL move an entry of that name into a new directory. It SHALL keep that entry and SHALL NOT overwrite it. It SHALL write the new key into a new private file and check its form. It SHALL set the owner `65532` and the mode `0400` and name the file with `ln -T`. Each command SHALL print a result word on success (R31, A47, ADR-0238).

#### Scenario: Free name
- **GIVEN** no file, directory, or link with the name `plc_credential_key` in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator runs steps 3 and 4 of the section "Create a new PLC credential key"
- **THEN** step 3 prints `free` and step 4 prints `created`
- **AND** the key file passes the form check and has the owner `65532` and the mode `0400`

#### Scenario: Key file with CRLF line ends
- **GIVEN** a file `plc_credential_key` with 64 lower-case hex characters and CRLF line ends
- **WHEN** the operator runs step 3
- **THEN** step 3 prints `moved` and the name of a new directory, and the file keeps its bytes in that directory
- **AND** the runbook tells the operator to keep that directory, to tell the owner its name, and to run step 3 again

#### Scenario: Name with an entry at step 4
- **GIVEN** a file, a directory, or a link with the name `plc_credential_key` before step 4
- **WHEN** the operator runs step 4
- **THEN** `ln` refuses the name, the command prints no word, and the entry does not change

#### Scenario: Shell without the variable
- **GIVEN** a shell without the variable `RECIPE_SECRETS_DIR`
- **WHEN** the operator runs step 3 or step 4
- **THEN** the shell prints an error, the command prints no word, and no file changes

#### Scenario: Runbook text test of the publication
- **GIVEN** a copy of the runbook whose step 3 or step 4 of the new-key section differs in one line from the design
- **AND** another copy with the heading "Recover the PLC credential key from the running app" or a file name `plc_credential_key.recovered.`
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

### Requirement: Failed migrate of a release without a migration
This rule applies to a failed `migrate` of a release without a migration. Part 4 of step 12 SHALL tell the operator to keep the running `app` and to restore no set. The operator SHALL then start again at step 1 in the directory of the running `app`. Each runbook text that offers a `_premigrate` restore after a failed `migrate` SHALL limit it to a release with a migration (R31, ADR-0083, ADR-0238, ADR-0242, ADR-0246).

#### Scenario: Failed migrate of 0.10.1
- **GIVEN** an upgrade from 0.10.0 to 0.10.1 with the runbook of tag `v0.10.1` whose `migrate` fails
- **WHEN** the operator does the parts of step 12 of that runbook
- **THEN** `app` of 0.10.0 keeps running, and the operator restores no `_premigrate` set
- **AND** the operator changes into the directory `deploy/` that started the running `app`, loads its `.env`, and starts the upgrade again at step 1

#### Scenario: Failed migrate of 0.10.2
- **GIVEN** an upgrade from 0.10.1 to 0.10.2 with the runbook of tag `v0.10.2` whose `migrate` fails
- **WHEN** the operator does the parts of step 12 of that runbook
- **THEN** `app` of 0.10.1 keeps running, and the operator restores no `_premigrate` set
- **AND** the operator prepares the shell of `root`, does the index steps of step 11, and starts the upgrade again at step 1

#### Scenario: Failed migrate of 0.10.3
- **GIVEN** an upgrade from 0.10.2 to 0.10.3 whose `migrate` fails
- **WHEN** the operator does the parts of step 12
- **THEN** `app` of 0.10.2 keeps running, and the operator restores no `_premigrate` set
- **AND** the operator prepares the shell of `root`, does the index steps of step 11, and starts the upgrade again at step 1

#### Scenario: Runbook text test of the failed migrate
- **GIVEN** a copy of the runbook without that sentence of part 4 of step 12, or with a negated form of it
- **AND** another copy whose part 4 offers the restore without the condition of a release with a migration
- **AND** another copy whose case "Step 11 fails" or whose lead of "Roll back with the _premigrate set" lacks that condition
- **AND** another copy with one more line in the list item "Step 11 fails", also after a blank line and a tab
- **AND** another copy with a changed condition before "Choose one of two actions", or with a third item in the path list of "Rollback"
- **AND** another copy whose lead of "Roll back with the _premigrate set" holds "Use this restore for 0.10.2 as well."
- **AND** another copy whose lead of "Roll back with the _premigrate set" holds "Use this restore for 0.10.3 as well."
- **AND** another copy whose first paragraph of "Roll back with the _premigrate set" holds a fourth restore condition
- **AND** another copy with a new paragraph "Use this restore after every failed upgrade." in that lead before "Use these placeholders"
- **AND** another copy with that paragraph after the last placeholder, directly before step 1
- **WHEN** the CI job runs `deploy/ci/test_rollback_path_text.py`, `deploy/ci/test_rollback_entry_text.py`, and `deploy/ci/test_premigrate_lead_text.py`
- **THEN** the test fails for each copy

### Requirement: Numeric validity of the flood result

The check SHALL write no report for an output of `oha` that is not valid by ADR-0241 (d) (R30, R31).

#### Scenario: Time with a negative sign in the flood result
- **GIVEN** an output of `oha` that the decoder of ADR-0241 (b) accepts
- **AND** the output passes the schema and has a total time above 0
- **AND** the output has the integer token `-0` as the time `latencyPercentiles.p99`
- **WHEN** the job checks the result
- **THEN** the check fails on both images, names the negative time, and writes no report
- **AND** the job of either leg fails

#### Scenario: Login rate that is not finite
- **GIVEN** an output of `oha` that the decoder of ADR-0241 (b) accepts
- **AND** the output passes the schema and has no time with a negative sign
- **AND** the output has a total time of `1e-307` seconds, 80 answers `401`, 20 answers `429`, and 100 answers `503`
- **WHEN** the job checks the result
- **THEN** the check fails on both images, names the login rate, and writes no report
- **AND** the job of either leg fails

#### Scenario: Duplicate member name in the flood result
- **GIVEN** an output of `oha` that `json.loads` decodes
- **AND** one object of the output holds the member name `p99` two times
- **WHEN** the job checks the result
- **THEN** the check fails on both images, names the duplicate field names, and writes no report
- **AND** the job of either leg fails

### Requirement: Start release of the upgrade to 0.10.3
The runbook SHALL permit the upgrade to 0.10.3 only from a running 0.10.2. Else it SHALL stop the upgrade. After a rollback on the newer schema, it SHALL say that `app` runs 0.10.2 and SHALL tell the operator to roll forward. An installation of 0.10.1 SHALL first upgrade with the directory `deploy/` and the runbook of tag `v0.10.2`. An installation of 0.10.0 SHALL first use the runbook of tag `v0.10.1`. The older chain of ADR-0242 SHALL stay (R31, R34, ADR-0246).

#### Scenario: Upgrade from 0.10.2
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.2`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.2`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook permits the upgrade to 0.10.3

#### Scenario: Upgrade from 0.10.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook stops the upgrade to 0.10.3
- **AND** the runbook tells the operator to upgrade to 0.10.2 first with the directory `deploy/` and the runbook of tag `v0.10.2`
- **AND** the referral to the runbook of tag `v0.10.2` names 0.10.1 as the start release of that upgrade
- **AND** the runbook tells the operator to prepare the shell of `root` before that runbook

#### Scenario: Upgrade from 0.10.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.0`
- **WHEN** the operator reads the lead of the runbook section "Upgrade"
- **THEN** the runbook tells the operator to upgrade to 0.10.1 first with the directory `deploy/` and the runbook of tag `v0.10.1`
- **AND** the runbook tells the operator to prepare the shell of `root` before that runbook
- **AND** the runbook names the index steps of step 11 for a failed `migrate` of that runbook
- **AND** the runbook names the same index steps after exit code 0 of `migrate` of that runbook

#### Scenario: Upgrade from 0.9.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0`
- **WHEN** the operator reads the lead of the runbook section "Upgrade"
- **THEN** the runbook tells the operator to upgrade to 0.10.0 first with the runbook of tag `v0.10.0`
- **AND** the runbook tells the operator to run the check of the PLC credential key before that upgrade

#### Scenario: Upgrade from 0.8.0 with a valid key file
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.8.0`
- **AND** its file `plc_credential_key` passes the key check and steps 1 to 3 of the block "Key file of step 6"
- **WHEN** the operator reads the lead of the runbook section "Upgrade"
- **THEN** the runbook tells the operator to upgrade to 0.9.0 first with the runbook of tag `v0.9.0`
- **AND** then to 0.10.0 with the runbook of tag `v0.10.0`, and then to 0.10.1 with the runbook of tag `v0.10.1`
- **AND** then to 0.10.2 with the runbook of tag `v0.10.2`

#### Scenario: Upgrade after a rollback on the newer schema
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.2` after a rollback on the newer schema
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.3`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook says that `app` runs 0.10.2 and stops the upgrade to 0.10.3
- **AND** the runbook tells the operator to roll forward with `docker compose up -d --no-deps app`

#### Scenario: Runbook text test of the start release
- **GIVEN** a copy of the runbook whose section "Upgrade" names 0.10.1 as the start release
- **AND** another copy whose lead lacks the upgrade from 0.10.0 to 0.10.1 with the runbook of tag `v0.10.1`
- **AND** another copy whose start sentence lacks `ADR-0246 (a)`
- **WHEN** the CI job runs `deploy/ci/test_upgrade_path_text.py` and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy

#### Scenario: Runbook text test of the start release values
- **GIVEN** a copy of the runbook with one changed value of the start release in the section "Upgrade"
- **AND** the value is the target of the lead, the release of step 2, or the state of `app` after a rollback
- **AND** another copy has a changed value in a skip of the S7 record check, the probe image, or an image of step 12
- **AND** another copy names the probe result `no-check` for `recipe-pgtools:0.10.2`
- **AND** another copy without the sentence "That runbook checks the file `plc_credential_key` itself before its step 1." after the referral to tag `v0.10.2`
- **AND** another copy with that sentence in the paragraph of tag `v0.9.0` and not after the referral to tag `v0.10.1`
- **AND** another copy whose lead or S7 chain names a wrong tag for one upgrade, such as tag `v0.10.0` for the upgrade from 0.8.0
- **AND** another copy whose lead swaps the tags `v0.9.0` and `v0.10.0`, or whose S7 chain swaps the upgrades to 0.9.0 and to 0.10.0
- **AND** another copy whose lead swaps the tags `v0.10.1` and `v0.10.2`
- **AND** another copy whose referral to the runbook of tag `v0.10.1` does not name 0.10.0
- **AND** another copy whose referral to the runbook of tag `v0.10.2` does not name 0.10.1
- **AND** another copy whose step 2 reads `.env.example`, or names `RECIPE_VERSION=0.10.20` or `recipe-server:0.10.20` as the output
- **AND** another copy whose step 2 runs its commands in the directory `deploy/` of the new release
- **AND** another copy with a fourth line in the first paragraph of step 2 that reads `.env.example`
- **AND** another copy with a separate paragraph of step 2 after the roll-forward line that reads `.env.example`
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py` and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy

### Requirement: Rollback from 0.10.2 to 0.10.1
The runbook SHALL keep the text of the rollback from 0.10.2 to 0.10.1 as a reference. It SHALL say that 0.10.2 adds no migration. This rollback SHALL skip every count and every adapter step and SHALL need no restore. It SHALL name each page whose save or form link 0.10.1 can refuse and tell how to load it again. A paragraph directly before it SHALL say that it does not apply to a rollback from 0.10.3 (R31, R34, ADR-0242, ADR-0246).

#### Scenario: Rollback with the start steps
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.2`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.2`
- **WHEN** the operator follows the runbook section "Rollback" for a rollback to 0.10.1
- **THEN** the runbook asks for no count and sends the operator to the subsection "Start steps of both rollbacks"
- **AND** `app` runs the image `recipe-server:0.10.1`, and `.env` keeps `RECIPE_VERSION=0.10.2`

#### Scenario: Open page after the rollback
- **GIVEN** a person with a machine page that 0.10.2 rendered with the field `machine_id`
- **WHEN** the operator follows the runbook for a rollback from 0.10.2 to 0.10.1
- **THEN** the rollback text names the machine page, the unit tree page, the unit page, and the new unit form
- **AND** it names the type list, the type page, the type form, and the new recipe page
- **AND** the rollback text tells the operator that each person with one of these pages open loads that page again

#### Scenario: Open form with machine_id in its address after the rollback
- **GIVEN** a person with the type form that a link of 0.10.2 opened with the query value `machine_id` in its address
- **WHEN** the operator follows the runbook for a rollback from 0.10.2 to 0.10.1
- **THEN** the rollback text says that 0.10.1 can refuse a reload of that form
- **AND** the rollback text tells the person to load the page with the form link again and to open the form from there

#### Scenario: No adapter step
- **GIVEN** a site with an adapter that reads the v2 connection route
- **WHEN** the operator follows the runbook and the adapter guide for a rollback from 0.10.2 to 0.10.1
- **THEN** the section "Roll back the code" of the adapter guide says that this rollback uses no step of that section
- **AND** the adapter keeps its route

#### Scenario: Rollback from 0.10.3
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.3`
- **WHEN** the operator reads the rollback text from 0.10.2 to 0.10.1
- **THEN** the paragraph directly before that text says that it does not apply to a rollback from 0.10.3

#### Scenario: Runbook text test of the rollback text of 0.10.2
- **GIVEN** a copy of the runbook without the rollback text from 0.10.2 to 0.10.1
- **AND** another copy whose rollback text of 0.10.2 holds a count, an SQL fence, or one more sentence
- **AND** another copy whose list of open pages lacks one page, or whose text lacks the sentence on a reload of a form
- **AND** another copy without the paragraph that keeps the text of 0.10.1 as a reference
- **AND** another copy with one more paragraph between that reference paragraph and the text of 0.10.1
- **AND** another copy whose lead of the section "Roll back on the newer schema" lacks the rollback from 0.10.2
- **AND** another copy whose adapter guide lacks the sentence of the rollback from 0.10.2
- **AND** another copy whose adapter paragraph of 0.10.2 says "Switch each adapter to v1" in place of "Each adapter keeps its route."
- **AND** another copy whose adapter guide lacks the related-ADR item of ADR-0242, or names another link in it
- **WHEN** the CI job runs `deploy/ci/test_rollback_0_10_2_text.py`
- **THEN** the test fails for each copy

### Requirement: Prepared shell of the key check
Before each key check and each upgrade with an older runbook, the operator SHALL prepare one shell of `root` with one command and use it. That command SHALL unset `RECIPE_SECRETS_DIR`, change into the directory `deploy/` of the label `com.docker.compose.project.working_dir` of the running `app`, and load its `.env`. It SHALL print `loaded` only when each part passes and the variable is not empty. Else the operator SHALL run no key check and no older runbook (R31, R34, ADR-0242).

#### Scenario: Stale RECIPE_SECRETS_DIR before the runbook of tag v0.10.0
- **GIVEN** an installation of 0.9.0 whose `.env` names a `RECIPE_SECRETS_DIR` without the file `plc_credential_key`
- **AND** the shell of the operator holds an older `RECIPE_SECRETS_DIR` that names another directory with a valid key file
- **WHEN** the operator follows the lead of the runbook section "Upgrade" of 0.10.3
- **THEN** the command of the shell prints `loaded` and the directory of the running `app`
- **AND** the key check in that shell prints `exit 1` and stops the operator before the runbook of tag `v0.10.0`

#### Scenario: Stale RECIPE_SECRETS_DIR before the runbook of tag v0.10.1
- **GIVEN** an installation of 0.10.0 whose `.env` names a `RECIPE_SECRETS_DIR` with a valid file `plc_credential_key`
- **AND** the shell of the operator holds an older `RECIPE_SECRETS_DIR` that names another directory without that file
- **WHEN** the operator follows the lead of the runbook section "Upgrade" of 0.10.3 to the runbook of tag `v0.10.1`
- **THEN** the operator prepares the shell of `root` before that runbook and does that runbook in that shell
- **AND** the key check of that runbook prints `exit 0`, and no step of its new-key section moves the key file

#### Scenario: Failed load of .env
- **GIVEN** a shell whose `RECIPE_SECRETS_DIR` names a directory with a valid key file
- **AND** the directory `deploy/` of the running `app` has no `.env` that the shell can load
- **WHEN** the operator runs the command of the shell
- **THEN** the command prints `not loaded`
- **AND** the operator does not use a value of `RECIPE_SECRETS_DIR` that the shell keeps
- **AND** the operator runs no key check and no runbook of an older tag
- **AND** the operator does not go to the new-key section, because the stop is not a failed key check

#### Scenario: Empty setting in .env
- **GIVEN** an empty shell, and a `.env` of the running `app` without a value of `RECIPE_SECRETS_DIR`
- **WHEN** the operator runs the command of the shell
- **THEN** the command prints `not loaded`
- **AND** the operator runs no key check, corrects the cause, and runs the command again

#### Scenario: No single container of app
- **GIVEN** a host with no running container of `app`, or with two containers of `app` in the project `recipe-editor`
- **WHEN** the operator runs the command of the shell
- **THEN** the command prints `not loaded` and changes no directory

#### Scenario: Second shell of root
- **GIVEN** an operator who prepared one shell of `root` and then opens a second shell for the key check
- **WHEN** the operator follows the runbook section "Upgrade" of 0.10.3
- **THEN** the runbook tells the operator to prepare that second shell with the command before the check

#### Scenario: Runbook text test of the prepared shell
- **GIVEN** a copy of the runbook without the text of the shell before the line of the key check
- **AND** another copy whose text of the shell stands after the fence of the key check
- **AND** another copy whose command lacks `unset RECIPE_SECRETS_DIR`, the label `com.docker.compose.project.working_dir`, or the test of an empty value
- **AND** another copy whose command loads the `.env` of the directory `deploy/` of the new release
- **AND** another copy whose first sentence lacks "each upgrade with the runbook of an older tag"
- **AND** another copy whose paragraph "When the output has no line `exit`" sends the operator to `. ./.env` in place of the command
- **AND** another copy whose command lacks the compare with the mount `/run/secrets/login_hmac_key`
- **AND** another copy whose text after the fence lacks the sentence on a value that the shell keeps
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

#### Scenario: Runbook text test of the shell at each handoff
- **GIVEN** a copy of the runbook whose lead paragraph of tag `v0.10.1` or of tag `v0.10.2` lacks the sentence of the shell
- **AND** another copy whose lead of the S7 record check section lacks the paragraph of the shell after the chain
- **AND** another copy whose fence of the key check holds the command as a comment while the fence of the shell comes first
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py` and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy
- **AND** a copy with the correct fence of the shell before the correct fence of the key check passes the test

### Requirement: Secrets mount check of the prepared shell
The command of the prepared shell SHALL print `loaded` only when `$RECIPE_SECRETS_DIR/login_hmac_key` equals the host path of the mount `/run/secrets/login_hmac_key` of the running `app`. After `not loaded`, the operator SHALL NOT use a value of `RECIPE_SECRETS_DIR` that the shell keeps. The operator SHALL correct the cause and run the command again (R31, R34, ADR-0242).

#### Scenario: .env names another directory than the live mount
- **GIVEN** a running `app` that mounts the file `login_hmac_key` of one directory
- **AND** the `.env` of its directory `deploy/` names another directory with a valid file `plc_credential_key`
- **WHEN** the operator runs the command of the shell
- **THEN** the command prints `not loaded`
- **AND** the operator runs no key check and no runbook of an older tag

#### Scenario: Partial load of .env
- **GIVEN** a `.env` of the running `app` that sets `RECIPE_SECRETS_DIR` and then holds a line that the shell cannot read
- **WHEN** the operator runs the command of the shell
- **THEN** the command prints `not loaded`, and the shell can keep the value that it read
- **AND** the runbook tells the operator not to use that value

### Requirement: Prepared shell at the entries of the new-key section
The section "Create a new PLC credential key" SHALL prepare its shell of `root` for the place where the check failed. Before step 1 of "Upgrade" or before an older runbook, it SHALL use the command of the prepared shell. After a stop in step 6 of "Upgrade", it SHALL run a command in the new directory `deploy/`. That command SHALL unset `RECIPE_SECRETS_DIR`, load `.env`, and do the tests of the prepared shell. Its step 6 SHALL use the same commands (R31, R34, ADR-0238, ADR-0242).

#### Scenario: Stale RECIPE_SECRETS_DIR at the entry of the new-key section
- **GIVEN** a key check that failed before step 1 of the runbook section "Upgrade"
- **AND** a new shell of `root` whose `RECIPE_SECRETS_DIR` names another directory with a valid file `plc_credential_key`
- **WHEN** the operator starts the section "Create a new PLC credential key"
- **THEN** the operator prepares the shell with the command before step 1 of "Upgrade"
- **AND** after `not loaded`, the operator runs no step of the section, so step 3 moves no key file

#### Scenario: Stop in the text block "Key file of step 6"
- **GIVEN** a stop of step 6 of "Upgrade" in step 4 of the text block "Key file of step 6"
- **WHEN** the operator starts the section "Create a new PLC credential key"
- **THEN** the operator runs the command of that section in the directory `deploy/` of the new release
- **AND** the operator continues only after `loaded` and that directory

#### Scenario: Runbook text test of the entries of the new-key section
- **GIVEN** a copy of the runbook whose lead of the new-key section loads `.env` with `. ./.env`
- **AND** another copy whose command of that section lacks `unset RECIPE_SECRETS_DIR` or the compare with the mount
- **AND** another copy whose first or second item of step 6 of that section loads `.env` with `. ./.env`
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

### Requirement: Index steps of each upgrade
Step 11 of the runbook section "Upgrade" SHALL hold index steps for `parameter_plc_symbol_ci_unique`. A query SHALL print `true`, `false`, or `absent`. After `absent`, the operator SHALL create the index. After `false`, the operator SHALL drop it. After each statement, the operator SHALL run the query again. The index steps SHALL end only after `true`. Each upgrade SHALL do them after exit code 0 of `migrate` (R31, ADR-0233, ADR-0242, ADR-0246).

#### Scenario: Valid index
- **GIVEN** an upgrade from 0.10.2 whose `migrate` exits with code 0 and whose index is valid
- **WHEN** the operator does the index steps of step 11
- **THEN** the query prints `true`, and the operator runs no statement on the index

#### Scenario: Absent index after exit code 0
- **GIVEN** a database of 0.10.2 without the index `parameter_plc_symbol_ci_unique`, for example after a failed `migrate` that dropped an INVALID index
- **WHEN** `migrate` of 0.10.3 exits with code 0 and the operator does the index steps of step 11
- **THEN** the query prints `absent`, and the operator runs the create command of step 11
- **AND** the next query prints `true`

#### Scenario: INVALID index after a failed create
- **GIVEN** a create of the index that failed and left it INVALID
- **WHEN** the operator runs the query again
- **THEN** the query prints `false`, and the operator runs `DROP INDEX CONCURRENTLY IF EXISTS` on the index
- **AND** the next query prints `absent`, and the operator creates the index again

### Requirement: Commands of the index steps
Step 11 SHALL give the create and the drop of the index steps as `psql` commands, because the host holds only `deploy/`. The SQL of the create command SHALL equal the statement of migration `0023`. The case "Step 11 fails" SHALL send an index error after exit code 0 of `migrate` to sub-step 5 of the index steps. It SHALL NOT send it to step 12 (R31, ADR-0233, ADR-0242).

#### Scenario: Absent index on a host with only the directory deploy/
- **GIVEN** a host that holds only the directory `deploy/` of the new release
- **AND** the query of the index steps prints `absent`
- **WHEN** the operator does sub-step 3 of the index steps
- **THEN** the operator runs the create command of step 11 and needs no file of `migrations/`
- **AND** the next query prints `true`

#### Scenario: Error of an index command after exit code 0 of migrate
- **GIVEN** an upgrade from 0.10.2 whose `migrate` exits with code 0
- **AND** a command of the index steps gives an error
- **WHEN** the operator reads the case "Step 11 fails"
- **THEN** the runbook sends the operator to sub-step 5 of the index steps and not to step 12
- **AND** the operator corrects the cause and runs the query again, or keeps `app` running and tells the owner

#### Scenario: Runbook text test of the commands of the index steps
- **GIVEN** a copy of the runbook whose create command differs from the statement of migration `0023`
- **AND** the copy names another column, lacks `WHERE` or `UNIQUE`, or names `public.parameter`
- **AND** another copy whose step 11 lacks the drop command
- **AND** another copy whose case "Step 11 fails" lacks the sentence of the index steps
- **WHEN** the CI job runs `deploy/ci/test_index_steps_text.py`
- **THEN** the test fails for each copy

### Requirement: Index steps after a failed migrate
After a failed `migrate` of 0.10.3, part 4 of step 12 SHALL say that no migration changes the schema. Its skip sentence SHALL name only the restore of part 4. It SHALL send the operator to the index steps of step 11 before the sentence of the new start at step 1. The leads of "Upgrade" and of the S7 record check section SHALL name them for a failed `migrate` of tag `v0.10.1` (R31, ADR-0233, ADR-0238, ADR-0242, ADR-0246).

#### Scenario: Failed migrate of 0.10.2 after a drop of the INVALID index
- **GIVEN** an upgrade from 0.10.1 to 0.10.2 with the runbook of tag `v0.10.2` whose `migrate` drops the INVALID index `parameter_plc_symbol_ci_unique` and then fails
- **WHEN** the operator does part 4 of step 12 of that runbook
- **THEN** the runbook says that no migration changes the schema
- **AND** the runbook tells the operator to prepare the shell of `root` and to do the index steps of step 11
- **AND** the runbook tells the operator to start the upgrade again at step 1 only after these steps

#### Scenario: Failed migrate of 0.10.3 after a drop of the INVALID index
- **GIVEN** an upgrade from 0.10.2 to 0.10.3 whose `migrate` drops the INVALID index `parameter_plc_symbol_ci_unique` and then fails
- **WHEN** the operator does part 4 of step 12
- **THEN** the runbook says that no migration changes the schema
- **AND** the runbook tells the operator to prepare the shell of `root` and to do the index steps of step 11
- **AND** the runbook tells the operator to start the upgrade again at step 1 only after these steps

#### Scenario: Failed migrate of the upgrade to 0.10.1 after a drop of the INVALID index
- **GIVEN** an installation of 0.10.0 that follows the lead of 0.10.3 to the runbook of tag `v0.10.1`
- **AND** the `migrate` of that runbook drops the INVALID index `parameter_plc_symbol_ci_unique` and then fails
- **WHEN** the operator does part 4 of step 12 of that runbook
- **THEN** the lead of 0.10.3 names the index steps of its step 11 for the time before the new start of that runbook
- **AND** the index is valid before that runbook starts again at step 1

#### Scenario: Runbook text test of the index steps
- **GIVEN** a copy of the runbook whose step 11 lacks the query, the value `absent`, or the step after `false`
- **AND** another copy whose part 4 says "The schema stays unchanged" or "skip this part too"
- **AND** another copy whose part 4 starts the upgrade again at step 1 before the index steps, or lacks the index steps
- **AND** another copy whose lead paragraph of tag `v0.10.1` or whose paragraph after the S7 chain lacks the sentence of the index steps
- **WHEN** the CI job runs `deploy/ci/test_rollback_path_text.py`, `deploy/ci/test_index_steps_text.py`, and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy

### Requirement: Upper bound of the session timeouts at startup
`serve` SHALL refuse at startup a value of `session.idle_timeout` or `session.absolute_timeout` whose count of microseconds does not fit in a `bigint`. It SHALL write one `ERROR` line that names the key, and it SHALL exit with code 1 before it opens a listener (R30, R35).

#### Scenario: Absolute timeout above the bigint limit
- **GIVEN** the environment variable `RECIPE_SESSION__ABSOLUTE_TIMEOUT` with the value `10000000000000`
- **WHEN** the operator starts `serve`
- **THEN** the server writes one `ERROR` line that names `session.absolute_timeout`
- **AND** the server exits with code 1 and opens no listener

#### Scenario: Accepted idle timeout
- **GIVEN** the environment variable `RECIPE_SESSION__IDLE_TIMEOUT` with the value `604800`
- **WHEN** the operator starts `serve`
- **THEN** the settings check accepts `session.idle_timeout`

### Requirement: CI run of each push to main
Each push of a new commit to `main` SHALL get its own run of the workflows `ci.yml` and `playwright.yml`. A later push SHALL not cancel or replace that run, also when the run waits in the queue. All commits of one pull request SHALL share one concurrency group, and a new commit SHALL cancel the older run. A manual run SHALL not cancel a run that is in progress (R34).

#### Scenario: Three merges in a short time
- **GIVEN** a running CI run of the merge commit `A` on `main`
- **WHEN** the merge commits `B` and `C` reach `main` before that run ends
- **THEN** `B` and `C` each get a complete CI run and a complete browser run

#### Scenario: New commit on a pull request
- **GIVEN** a running CI run of a pull request
- **WHEN** a new commit reaches that pull request
- **THEN** the new run has the concurrency group of the older run
- **AND** GitHub cancels the older run of that pull request

#### Scenario: Two manual runs on one branch
- **GIVEN** a running manual CI run of the branch `release/x`
- **WHEN** a person starts a second manual run of `release/x`
- **THEN** the first run continues to its end

### Requirement: Rollback from 0.10.3 to 0.10.2
The runbook SHALL hold a text for the rollback from 0.10.3 to 0.10.2. The text SHALL say that release 0.10.3 adds no migration. The rollback SHALL skip every count and every adapter step and SHALL need no restore. The operator SHALL start `app` of 0.10.2 with the subsection "Start steps of both rollbacks". The text SHALL name no page, because 0.10.3 changes no form (R31, R34, ADR-0246).

#### Scenario: Rollback with the start steps
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.3`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.3`
- **WHEN** the operator follows the runbook section "Rollback" for a rollback to 0.10.2
- **THEN** the runbook asks for no count and sends the operator to the subsection "Start steps of both rollbacks"
- **AND** `app` runs the image `recipe-server:0.10.2`, and `.env` keeps `RECIPE_VERSION=0.10.3`

#### Scenario: Open page after the rollback
- **GIVEN** a person with a page that 0.10.3 rendered
- **WHEN** the operator follows the runbook for a rollback from 0.10.3 to 0.10.2
- **THEN** the rollback text of 0.10.3 names no page and tells no person to load a page again

#### Scenario: No adapter step
- **GIVEN** a site with an adapter that reads the v2 connection route
- **WHEN** the operator follows the runbook and the adapter guide for a rollback from 0.10.3 to 0.10.2
- **THEN** the section "Roll back the code" of the adapter guide says that this rollback uses no step of that section
- **AND** the adapter keeps its route

#### Scenario: Runbook text test of the rollback text of 0.10.3
- **GIVEN** a copy of the runbook without the rollback text from 0.10.3 to 0.10.2
- **AND** another copy whose rollback text of 0.10.3 holds a count, an SQL fence, or one more sentence
- **AND** another copy without the paragraph that keeps the text of 0.10.2 as a reference
- **AND** another copy with one more paragraph between that reference paragraph and the text of 0.10.2
- **AND** another copy whose lead of the section "Roll back on the newer schema" lacks the rollback from 0.10.3
- **AND** another copy whose adapter guide lacks the sentence of the rollback from 0.10.3
- **AND** another copy whose adapter guide lacks the related-ADR item of ADR-0246, or names another link in it
- **WHEN** the CI job runs `deploy/ci/test_rollback_0_10_2_text.py`
- **THEN** the test fails for each copy

### Requirement: Index steps after a successful migrate of tag v0.10.1
The lead of "Upgrade" and the S7 record check section SHALL name the index steps of step 11 for an installation of 0.10.0. The operator SHALL do them after exit code 0 of `migrate` of the runbook of tag `v0.10.1`. They SHALL replace the index steps of that runbook. Then the operator SHALL continue that runbook after its step 11. The host SHALL need no file of `migrations/` (R31, ADR-0233, ADR-0242, ADR-0246).

#### Scenario: Exit code 0 of the upgrade to 0.10.1 after a drop of the INVALID index
- **GIVEN** an installation of 0.10.0 that follows the lead of 0.10.3 to the runbook of tag `v0.10.1`
- **AND** a host that holds only the directory `deploy/`
- **AND** the `migrate` of that runbook drops the INVALID index `parameter_plc_symbol_ci_unique` and exits with code 0
- **WHEN** the operator reaches step 11 of that runbook
- **THEN** the lead of 0.10.3 sends the operator to the index steps of its step 11
- **AND** the operator does not use the index steps of that runbook
- **AND** the operator runs the create command of step 11 of 0.10.3 and needs no file of `migrations/`
- **AND** the query prints `true` before the operator continues that runbook after its step 11

#### Scenario: Valid index after exit code 0 of the upgrade to 0.10.1
- **GIVEN** an upgrade with the runbook of tag `v0.10.1` whose `migrate` exits with code 0 and whose index is valid
- **WHEN** the operator does the index steps of step 11 of 0.10.3
- **THEN** the query prints `true`, and the operator runs no statement on the index

#### Scenario: Runbook text test of the index steps after exit code 0 of tag v0.10.1
- **GIVEN** a copy of the runbook whose lead paragraph of tag `v0.10.1` lacks the sentence of the index steps after exit code 0
- **AND** another copy whose paragraph after the S7 chain lacks that sentence
- **AND** another copy without the sentence "Then continue that runbook after its step 11." in one of these two paragraphs
- **WHEN** the CI job runs `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy
