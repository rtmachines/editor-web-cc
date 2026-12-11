# Recipe editor

The recipe editor is a Rust web application. It edits and versions the recipes of the machines of one production line. It stores typed parameters with process limits in PostgreSQL and records every change in an audit log. It exports an approved version as a JSON document with a content hash.

The application runs 24/7 on one on-premises Docker host. Caddy handles TLS. The server renders HTML with axum, askama, and HTMX, and PostgreSQL 16 stores the data. The editor never communicates with a PLC. Data safety has priority over performance.

## Status

This repository holds release 0.10.3. It has the route groups of `docs/architecture/api.md` section 2 and the Compose stack of `docs/architecture/reliability.md` section 7. It has the backup, the restore, the volume switch of ADR-0103, and the recovery from the WAL archive of ADR-0106.

The version page and the type page have the additions of ADR-0108. The export routes of ADR-0109 serve a transfer client with HTTP Basic authentication. The UI changes of ADR-0110 to ADR-0113 protect the data of a draft and show the read-only mode on each page. Release 0.7.0 adds the S7 range and address rules of ADR-0114 to ADR-0121. It also adds the runtime fixes and the test gates of ADR-0122 to ADR-0133. Release 0.7.1 adds the test of ADR-0134, the STE lint of the specs (ADR-0135), and 14 forms of the migration check (ADR-0136). Release 0.8.0 adds the PLC connection record of a machine (ADR-0154) and the data block number of a machine (ADR-0156). It also adds the per-platform type rules. ADR-0197 sets the upgrade path rules for a database of 0.7.1. Release 0.9.0 adds the CODESYS and TwinCAT type rules of ADR-0199 to ADR-0209 and the STRING encoding of a machine (ADR-0202). It also adds the adapter link of ADR-0227, the review fixes of ADR-0210 to ADR-0221, and the memory changes of ADR-0222 to ADR-0226. ADR-0229 sets the upgrade path from 0.8.0. Release 0.10.0 adds the communication modes of a machine (ADR-0230) and the PLC symbol of a parameter (ADR-0231). It also adds the connection document v2 (ADR-0232) and the preparation step of the migrator (ADR-0233). ADR-0234 sets the upgrade path from 0.9.0. Release 0.10.1 adds the machine identity and the stored-password rule of a connection save (ADR-0235). It also adds the key checks of an upgrade (ADR-0236, ADR-0237). ADR-0238 sets the upgrade path from 0.10.0. Release 0.10.2 names the machine by its id in the forms that name a machine (ADR-0239). It also adds the budget path of the login flood check and the numeric check of the `oha` output (ADR-0240, ADR-0241). ADR-0242 sets the upgrade path from 0.10.1. Release 0.10.3 aligns the architecture documents with the code (ADR-0243). It adds the leaf path check when the preview adds an array row (ADR-0244). It extends the saved notice to two more cases (ADR-0245). ADR-0246 sets the upgrade path from 0.10.2. The [changelog](CHANGELOG.md) lists every change.

## Known gaps of 0.10.3

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- The row A03 of the S7 layout reference table stays `Unverified`. A write or an approval refuses a parameter with an address in a `BOOL` array with three dimensions on an S7 platform (ADR-0187).
- The migration check passes some statements that ADR-0136 lists as residual risks.
- No test with a real transfer client or a real adapter over HTTPS ran. No test covers the v2 connection route over HTTPS (ADR-0232).
- The file `plc_credential_key` has no rotation. A lost key makes every stored PLC password unreadable, also the passwords of `RestApi` and of S7 `OpcUa` records (ADR-0154, ADR-0230).
- Release 0.10.3 cannot recover a lost PLC credential key from the running `app`. The runbook section "Create a new PLC credential key" restores the key from a copy or creates a new key (ADR-0236, ADR-0238).
- The GitHub releases up to `v0.7.1` hold no SHA-256 and no image ID. The step "Load the images" of the runbook stops for their image files.
- A machine with the string encoding `Utf8` gets no load (ADR-0227).
- Any `ExportClient` account can claim the load request of any machine. A reused machine code can bind a late report to the new machine (ADR-0227).
- A client can suppress one `forbidden` or `csrf_rejected` event. A password change can lose the session cookie. A clock ahead of a backup set keeps it untrusted (ADR-0216).
- The recovery check refuses, but does not name, a torn last record across WAL segments (ADR-0221).
- No soak run of `mimalloc` and no unwind proof of the shipped binary exist (ADR-0224).
- The parallel `GET` pages of a large grid have no bound (ADR-0225).
- The editor has no Generic platform yet. A later change can add it with its own driver choice (ADR-0230).
- The address grammar of the mode `RestApi` is narrower than RFC 3986. The editor accepts `RestApi` credentials with an `http://` address (ADR-0230).
- The uniqueness rule of the PLC symbol ignores case. A symbol may be a prefix of another symbol (ADR-0231).
- The commands that prepare the shell of `root` can print `loaded` after a failed assignment of `.env`. The shell then keeps the old value of that variable. The output `loaded` still proves the value of `RECIPE_SECRETS_DIR` (ADR-0242).
- The runbooks of the tags `v0.10.1` and `v0.10.2` load `.env` with `. ./.env` at several places. These loads have the same limit. The text of these tags does not change (ADR-0242, ADR-0246).
- On the way from 0.10.0, `migrate` of 0.10.1 can drop the index `parameter_plc_symbol_ci_unique` and end with exit code 0. The operator does the index steps of step 11 of the runbook of 0.10.3 after exit code 0 of that `migrate`. The operator does them also after a failed `migrate`. While the index is absent, the database does not enforce I29 (ADR-0233, ADR-0242, ADR-0246).
- The flood check of the job `load` can pass on the budget path. Such a run does not show the `503` path from end to end (ADR-0240).
- A working server can fail the flood check on the budget path when `oha` picks one login line four times. ADR-0240 uses 0.75 % per run as the upper limit of this case. The maintainer then runs the job again (ADR-0240).
- `serve` refuses a session timeout above 9 223 372 036 854 s. A `session.absolute_timeout` from about 2.1e11 s up to that bound passes the start check. PostgreSQL then refuses the timestamp of the check of an existing session. A `session.idle_timeout` from about 9.2225e12 s up to that bound also passes it.
- The start steps of both rollbacks check neither `/readyz` nor the image of `app`. A rollback can end with `app` in a restart loop. A restart loop of `app` ends the job `alerts`, so no alert comes.
- More operations gaps are in the section [Known gaps](docs/ops/runbook.md#known-gaps) of the runbook.

The section "Known gaps" of the [changelog](CHANGELOG.md) is the authority for this list.

## Documentation map

| Reader | Document |
|---|---|
| Users | [User guide](docs/user/README.md) |
| Operators | [Runbook](docs/ops/runbook.md), [Transfer client guide](docs/ops/transfer-client.md), [Adapter account guide](docs/ops/adapter-account.md) |
| Developers and reviewers | [Architecture overview](docs/architecture/overview.md), [Architecture Decision Records](docs/adr/README.md), [Reliability rules](docs/architecture/reliability.md) |
| Contributors | [Contribution rules](CONTRIBUTING.md) |

## Quick start for developers

Run these commands from the repository root. [CONTRIBUTING.md](CONTRIBUTING.md) lists the full set of local checks.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
```

The tests of `recipe-db` need Docker. They start their own PostgreSQL container with `testcontainers` (ADR-0101).

To see the pages in a browser without a database, run the development server. It uses in-memory adapters and loses all data when it stops.

1. Set the variable `RECIPE_DEV_PASSWORD` to a password of 12 to 128 characters.
2. Run `cargo run -p recipe-web --example dev_server`.
3. Open `http://127.0.0.1:8080/login`.
4. Log in as `admin` (Administrator), `engineer` (Process engineer), or `operator` (Operator) with the password of step 1.

The variable `RECIPE_DEV_PORT` changes the port 8080.

A development stack uses three Compose files. First, prepare the directories, the environment file `deploy/.env`, and the secret files as the section [Host preparation](docs/ops/runbook.md#host-preparation) of the runbook tells. Then run this command:

```bash
docker volume create "$RECIPE_PGDATA_VOLUME"
docker compose -f deploy/compose.yaml -f deploy/compose.build.yaml -f deploy/compose.dev.yaml up -d --build
```

The production start uses only `compose.yaml`. It is in the section [First start, first administrator, and image transfer](docs/ops/runbook.md#first-start-first-administrator-and-image-transfer) of the runbook.

## Workspace

The Cargo workspace has six crates in `crates/`.

| Crate | Role |
|---|---|
| `recipe-domain` | Entities, value objects, invariants, `Permission`, error codes, and the hashed export body. No I/O. |
| `recipe-app` | Use cases, ports (traits), permission checks, and audit entries. |
| `recipe-db` | PostgreSQL adapters with `sqlx`, the session store, and the unit of work. |
| `recipe-export` | Export JSON Schema, the JSON writer of the HTTP response, and golden tests. |
| `recipe-web` | axum routers, askama templates, HTMX fragments, i18n, security headers, and the session cookie. |
| `recipe-server` | Binary and library. Configuration, wiring, the supervised jobs, and the subcommands `serve`, `migrate`, `create-admin`, and `healthcheck`. |

Other paths: `migrations/` (forward-only SQL), `deploy/` (Compose, Caddy, and the backup scripts), and `openspec/` (specifications and changes). The directory `e2e/` holds the Playwright browser regression suite (ADR-0048), and `tools/` holds the STE lint and the coverage gate.
