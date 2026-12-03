# Tasks

The plan merges as its own docs pull request before the implementation. Each task leaves the workspace compiling and passes the three commands of `openspec/config.yaml` `operations.apply`. When a task changes a signature, it also updates every caller in the other crates. The groups run in the order of their numbers.

## 1. Status of the decisions

- [x] 1.1 (docs/adr) [mechanical] After the owner approves this file, set the Status of ADR-0235 to "Accepted" and keep its amend notes. Change its row in `docs/adr/README.md` the same way. Check: `openspec validate fix-review-2026-12-02 --strict` and ste-lint report no fault.
- [x] 1.2 (docs/adr) [mechanical] After the owner approves this file, set the Status of ADR-0236 to "Accepted" and keep its amend note. Change its row in `docs/adr/README.md` the same way. Check: ste-lint reports 0 hard violations on `docs/adr/`.

## 2. W-01: machine identity of the connection form

- [x] 2.1 (recipe-domain, recipe-web, recipe-server) Write failing tests in `src/error_codes/tests.rs` and `src/plant/error/tests.rs` of `recipe-domain` for `PlantError::ConnectionMachineMismatch { code }` with `E-PLT-057`. Then add the row below to `reliability.md` §1.2. Then add the variant, its row in `src/error_codes.rs`, and the sample in `crates/recipe-server/tests/error_registry/plant.rs`. Add the arm in `data_fields` of `recipe-web/src/error/plant.rs`, the status 409 in `src/error/status.rs`, and the text `error-E-PLT-057` in `i18n/pl.ftl` and `i18n/en.ftl`. Check: `cargo test --workspace --all-features --locked`.
  Row: `| E-PLT-057 | PlantError::ConnectionMachineMismatch { code } | 409 | This connection form is for a different machine. Reload the page of machine {code} and enter the settings again. |` (put each of the first two cells in backticks).
- [x] 2.2 (recipe-app, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/set_plc_connection/tests.rs`: an input with the id of another machine gives `E-PLT-057` before every field fault. No write and no audit entry occur.
  - `recipe-web` template tests: the form of `GET /machines/{code}/connection/edit`, the saved form, and the refused form hold the hidden field `machine_id`. A refused form of the live machine also keeps the sent `row_version`.
  - `recipe-web` route tests: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`.
  - Then add `machine: MachineId` to `SetPlcConnectionInput` and compare it in `read_unlocked`. Add `machine_id: Option<String>` with `#[serde(default)]` to `ConnectionRequest`, as `design.md` D1 says.
  - Parse it after `row_version`, pass it from `connection_save.rs` into the input, and render it in the three forms. Add `machine_id` to every test body of the connection route and update every user of the input in `recipe-db`.
- [x] 2.3 (recipe-db) Write a test in `tests/storage/atomic/plc_connection.rs`. It archives `M1`, creates a new `M1`, and saves its record with a password. Then it saves with the id of the old `M1` and `row_version` 1. It expects `E-PLT-057`, the same record and password, and the same audit chain. Prove the red step: the test fails when `read_unlocked` skips the compare.
- [x] 2.4 (recipe-web) Write failing route tests for a reuse of the code. Send a valid old form and an old form with the port `0`, each with and without `HX-Request`. Each answer is `409 E-PLT-057` and holds no `form#connection-form` and no field of the new machine. The HTMX answer has `HX-Retarget: #error-panel`, and the other answer is the error page. Then compare the sent id in `refuse`.

## 3. W-02: stored password on a new connection target

- [x] 3.1 (recipe-domain, recipe-web, recipe-server) Write failing tests in `src/error_codes/tests.rs` and `src/plant/error/tests.rs` of `recipe-domain` for `PlantError::PasswordForNewTarget { code }` with `E-PLT-058`. Then add the row below to `reliability.md` §1.2. Then add the variant, its row in `src/error_codes.rs`, and the sample in `crates/recipe-server/tests/error_registry/plant.rs`. Add the arm in `data_fields` of `recipe-web/src/error/plant.rs`, the status 422 in `src/error/status.rs`, and the text `error-E-PLT-058` in `i18n/pl.ftl` and `i18n/en.ftl`. Check: `cargo test --workspace --all-features --locked`.
  Row: `| E-PLT-058 | PlantError::PasswordForNewTarget { code } | 422 | The connection of machine {code} has a new mode, host, port, or address. Enter the password again. |` (put each of the first two cells in backticks).
- [x] 3.2 (recipe-domain, recipe-app) Write the failing tests first.
  - `recipe-domain`: a table test for `PlcConnection::for_platform` in `src/plant/connection/`. The same connection target keeps, and a new login keeps. A new mode, host, port, or address with a mode and a login that use a password gives `E-PLT-058` on `password`.
  - The same table: `Ads` and `RestApi` without a login on a changed target give `Clear`. A new password replaces, a mode without credentials clears, and no stored password gives `E-PLT-023`.
  - `recipe-app` `src/plant/set_plc_connection/tests.rs`: a stored `OpcUa` record with a password, a new host, and an empty password field give `AppError::Plants` with `E-PLT-058`. No write and no audit entry occur.
  - Then let the stored password state carry the connection target of the stored record. Compare the four values in `password_plan`, where the mode and the login decide `uses_password`. Never compare the whole shape `Endpoint`, because it holds the login.
  - Update the callers: `read_unlocked` keeps the stored record and passes its target. The readers in `recipe-db/src/transaction/plc_connection.rs` and `recipe-app/src/memory/plc_connection.rs` pass the target of their own row.
  - Change each existing Rust test that keeps a stored password on a changed target, so that it sends the password again.
- [x] 3.3 (recipe-db, recipe-app) Write a test that reads an existing `OpcUa` record with a login and a stored password. Read it through the PostgreSQL reader of the form and of the connection document, and through the in-memory reader. Each read gives no `E-DB-008` and the password state "stored". Prove the red step: the test fails when a reader passes another host as its target.
- [x] 3.4 (recipe-db, recipe-app) Write a failing race test in `tests/storage/race/plc_connection.rs` for the scenario "Save between the unlocked read and the lock". Save S holds its locks at the gate. Request R reads `row_version` 4 without a lock, sends 5, and waits for the machine lock. The test opens the gate after it sees the wait in `pg_stat_activity`. R gets `E-WEB-013`. The record keeps the host and the password of S, and the audit log has no entry of R. Then keep the `row_version` of the unlocked read in `Unlocked` and compare it in `lock_for_write`.
- [ ] 3.5 (recipe-web) Write a failing route test. The `422` answer of a new host with an empty password field holds the line `E-PLT-058` under the password input and no password text. Then map the field `password` in `target_of` of `connection_save.rs`.
- [x] 3.6 (recipe-web) Write a failing template test. The form of a record with a stored password shows the new hint of `design.md` D2 in `en` and its Polish text in `pl`. Then change `connection-password-stored` in `i18n/en.ftl` and `i18n/pl.ftl`. Polish text: "System przechowuje hasło. Zostaw pole puste, aby je zachować przy tym samym trybie, hoście, porcie i adresie."
- [ ] 3.7 (e2e) Run `e2e/tests/connection.spec.ts` on the dev stack. Change each test that keeps a stored password on a changed target, so that it sends the password again. Check: `cd e2e && npm ci && E2E_PASSWORD=<12 to 128 characters> npx playwright test tests/connection.spec.ts`.

## 4. W-03: adapter entry of the production recovery sections

- [x] 4.1 (deploy/ci) Write a failing test class in `deploy/ci/test_runbook_text.py` in the pattern of `RollbackCountRunbookTests`, as `design.md` D3 says. It reads "Restore into production" and "Recover from the WAL archive" before step 1. Each needs the link `adapter-account.md#restore-the-database`, the text "come from step 4", and the text "step 5 of that section". Add a positive case and one negative case for each missing text. Check: `python3 -I -B deploy/ci/test_runbook_text.py` fails.
- [x] 4.2 (docs/ops) [mechanical] Add one paragraph before step 1 of each of the two sections, as `design.md` D3 says. Do not change a step number. Check: `bash deploy/ci/check.sh` passes. Also check that ste-lint reports 0 hard violations on `docs/ops/runbook.md`.

## 5. W-04: key file of the upgrade from 0.9.0

- [x] 5.1 (deploy/ci) Write a failing test in `deploy/ci/test_runbook_text.py` for the check before step 1 of the section "Upgrade". The check holds `test -s "$RECIPE_SECRETS_DIR/plc_credential_key"`, a text that stops the upgrade, and the link `#copy-the-backups-off-site`. Add negative cases: another file, no stop, and no link. Check: `python3 -I -B deploy/ci/test_runbook_text.py` fails.
- [x] 5.2 (deploy/ci) Write a failing test for the block "Key file of step 6". The block holds no `openssl rand` and no `SettingChanged`. It still holds `chown`, `chmod`, and the size and form checks. Add a negative case for each rule. Check: `python3 -I -B deploy/ci/test_runbook_text.py` fails.
- [x] 5.3 (docs/ops) [mechanical] Write the check before step 1 and the block of step 6 again. Follow `design.md` D4 and ADR-0236 (a), (b). Check: `bash deploy/ci/check.sh` passes. Also check that ste-lint reports 0 hard violations on `docs/ops/runbook.md`.
- [x] 5.4 (deploy/ci) Write a failing test for the runbook section "Create a new PLC credential key". It holds the search of every copy of the secret files and the link to the section "Create the secret files". It also holds a query with `password_sealed IS NOT NULL` and the restart at the check before step 1. The new password entry with `MachineManage` comes after that restart. Add a negative case for each rule. Check: `python3 -I -B deploy/ci/test_runbook_text.py` fails.
- [x] 5.5 (docs/ops) [mechanical] Write the section "Create a new PLC credential key", as ADR-0236 (c), (d), and (da) say. Add it to the table of contents of the runbook. Link to it from the stop text of the check before step 1. Check: `bash deploy/ci/check.sh` passes. Also check that ste-lint reports 0 hard violations on `docs/ops/runbook.md`.

## 6. W-08: release step of the upgrade check

- [x] 6.1 (deploy/ci) Write a failing test in `deploy/ci/test_upgrade_path_text.py`, as `design.md` D5 says. It reads the section "Release" of `CONTRIBUTING.md`. The dispatch with `upgrade_from=v<previous>` comes before the merge, and the merge comes before the tag. The text holds "head commit", "Upgrade an older volume", and "new dispatch". Add negative cases: the dispatch after the merge, and no "new dispatch". Check: `python3 -I -B deploy/ci/test_upgrade_path_text.py` fails.
- [x] 6.2 (CONTRIBUTING.md) [mechanical] Add the sub-items of `design.md` D5 to step 2 of the section "Release", before its merge sentence. Do not renumber a step. Check: `bash deploy/ci/check.sh` passes. Also check that ste-lint reports 0 hard violations on `CONTRIBUTING.md`.

## 7. W-10: midway-failure test of the adapter report

- [x] 7.1 (recipe-db) Add a helper to `tests/storage/support/fault.rs` that asserts `StorageError::Other` with a given SQLSTATE. In `tests/storage/machine_link_store_lease.rs`, replace `drop(error)` with that assertion and the SQLSTATE `P0099`. Run the test and see it fail on the current probe, which raises `P0001`. Then change the probe, as `design.md` D6 says. Check: `cargo test -p recipe-db --test storage machine_link_store_lease`.

## 8. Release notes

- [x] 8.1 (CHANGELOG.md) [mechanical] Add the entries of W-01, W-02, W-03, W-04 with the new lost-key section, and W-08 under `## [Unreleased]`. Check: ste-lint reports 0 hard violations on `CHANGELOG.md`.

## 9. Gates

- [ ] 9.1 (workspace) Run every CI gate and show the output of each command.
  - Every command of the section "Local checks" of `CONTRIBUTING.md`. These include `cargo fmt --all --check`, `cargo clippy`, `cargo test --workspace --all-features --locked`, both modes of `deploy/ci/rust-tests.sh`, `cargo doc` with `RUSTDOCFLAGS="-D warnings"`, `cargo deny --locked check`, and `deploy/ci/allocator_rule.py`.
  - The same section also gives the coverage gate of `ci.yml`: `tools/coverage-gate.py` on the report of `cargo llvm-cov`, 80 % lines per crate.
  - It also gives the ste-lint command on the scope of ADR-0023 and ADR-0135.
  - `cargo doc --workspace --no-deps --all-features --locked`, as the job of `ci.yml` runs it.
  - `openspec validate --all --strict` and `bash deploy/ci/check.sh`.
  - The browser suite for the changed `e2e/` test: `cd e2e && npm ci && E2E_PASSWORD=<12 to 128 characters> npm test`.
