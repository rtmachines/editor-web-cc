# Tasks

Marks: `[opus]` is new normative text (Opus). `[sonnet]` is a Sonnet task. `[mechanical]` is copy work for Haiku. Run every command from the root of the implementation worktree. Each task takes at most 2 hours.

## Order and shared files

- The owner decided the points 1 to 10 of `design.md` on 2026-11-30. D1 to D14 apply them. The one open question of `design.md` belongs to the release change.
- Implementation starts only after the owner approves this file. Rebase the branch on `main` first.
- Task 1.1 confirms the numbers of D12 and D13 on `main`. Every later task uses the numbers of task 1.1.
- Group 1 comes first, because the ADRs and the documents are the authority of the code. Tasks 1.1 to 1.4 run in this order.
- A test of the workspace compares some document rows with the code. Such a row goes into the task of its code, and that task writes the document first.
- These rows are §1.2 of `reliability.md` (task 2.1) and the SQL blocks of `data-model.md` §3.12, §3.18, §5.2, and §8 (tasks 4.1 to 4.4).
- Tasks 1.5 and 1.6 share `domain-model.md`. Tasks 1.7 and 1.8 share `api.md`. Run the tasks of each file one after the other.
- Group 2 comes before groups 3 to 8, because they use the domain types and the error codes. Tasks 2.2 to 2.4 share `crates/recipe-domain/src/plant/connection/`. Tasks 2.5 to 2.8 share the parameter types. Run the tasks of each set one after the other.
- Group 3 comes before groups 5 and 6. Group 4 comes before group 5, because the adapters of `recipe-db` need the column and the checks.
- Tasks 4.1 and 4.2 write the one file `0021_plc_comm_driver.sql`, `grants.expected`, and the two `deploy/pgtools/*.expected` files. Run tasks 4.1 to 4.4 one after the other.
- Tasks 5.2 to 5.5 share the parameter statements of `recipe-db`. Run them one after the other.
- Tasks 6.1 to 6.4 share the parameter use cases of `recipe-app`. Run them one after the other. Tasks 6.5 and 6.6 share the connection use cases. They can run in parallel to tasks 6.1 to 6.4.
- Group 7 needs task 2.8. Group 8 needs groups 6 and 7.
- Tasks 8.1 and 8.2 share `crates/recipe-web/src/pages/export_api/`. Tasks 8.3 to 8.5 share the parameter pages and templates. Tasks 8.1, 8.3, 8.4, and 8.6 share both `.ftl` bundles. Run each shared set one after the other.
- Task 9.1 needs group 4. Each browser task of group 10 runs before the web task that makes it pass, so its first run fails. Task 10.1 runs before task 8.6, and task 10.2 runs before task 8.3. Task 8.7 runs before group 10, because the browser suite uses the data of `examples/dev_server.rs`.

## 1. ADR and documents

- [ ] 1.1 (docs/adr) [opus] Write the body of `docs/adr/0230-communication-modes-of-a-plc-connection.md` in the shape of ADR-0154. Its status is "Proposed" until task 11.2.
  - Write the Context, the owner decisions 1 to 3 and 7, D1, D2, D3, the `driver_records` count of D10, and the rejected options of D1.
  - Name the call on `http://` credentials as a call that the owner saw and kept.
  - Confirm on `main` that ADR-0230 to ADR-0232, A56, I29, and the codes of D13 are free. Replace a taken number in this change.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^Status: Proposed' docs/adr/0230-*.md` gives 1.
- [ ] 1.2 (docs/adr) [opus] Write the body of `docs/adr/0231-plc-symbol-of-a-parameter.md`.
  - Write the owner decisions 4 to 6 and 8, and D4 to D7.
  - Write the `symbol_parameters` count of D10 and the rejected options of D6 and D7.
  - Name the ASCII grammar, the limit 255, and the case rule as calls that the owner saw and kept.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^Status: Proposed' docs/adr/0231-*.md` gives 1.
- [ ] 1.3 (docs/adr) [opus] Write the body of `docs/adr/0232-connection-document-v2.md` with the owner decision 9, D8, and the code `E-PLT-056`.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^Status: Proposed' docs/adr/0232-*.md` gives 1.
- [ ] 1.4 (docs/adr) [mechanical] Add the "Amended by" notes of D12 to the Status lines of ADR-0019, ADR-0050, ADR-0109, ADR-0154, ADR-0156, ADR-0202, ADR-0207, and ADR-0227.
  - Add the three rows to the index of `docs/adr/README.md`. Add ADR-0230 to ADR-0232 to the decision map rows "Pages of machines, units, and UDT types" and "Export".
  - Red test: none, because the task writes no code.
  - Check: `grep -c 'ADR-023[012]' docs/adr/README.md` gives at least 3.
- [ ] 1.5 (docs/architecture) [sonnet] Write the new row A56 and the changed rows A31 and A53 of D12 in `overview.md` §9. Update the rows R03 and R14 of §7.
  - Copy the three rows into `domain-model.md` §8 with the same text.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^| A56 ' docs/architecture/overview.md` gives 1. The `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.
- [ ] 1.6 (docs/architecture) [sonnet] Update `domain-model.md` §2.1, §2.2, §3, §5.1, §5.2, and §7 with D1, D3, D4, D5, and D13.
  - §2.1: the mode table of each platform, the shapes `S7Comm` and `Endpoint`, the order of the `for_platform` checks, and `PlcSymbol`.
  - §3: the symbol in I3 and the new invariant I29. §5: the new errors of `SetPlcConnection`, `AddParameter`, `UpdateParameterDefinition`, and `ExportPlcConnection`. §7: the terms "PLC symbol" and "communication mode".
  - Red test: none, because the task writes no code.
  - Check: `grep -c 'I29' docs/architecture/domain-model.md` gives at least 2.
- [ ] 1.7 (docs/architecture) [sonnet] Update `api.md` §2.2 (the mode field), §2.6 (the field `plc_symbol`), and §2.7 (the v2 connection route and `E-PLT-056`).
  - Red test: none, because the task writes no code.
  - Check: `grep -c '/export/v2/machines/{code}/connection' docs/architecture/api.md` gives at least 2.
- [ ] 1.8 (docs/architecture) [sonnet] Update `api.md` §6.1, §6.3, §6.4, §6.5, and §10 with D6, D7, and D8.
  - §6.1 and §6.4 get the optional field `parameters[].plc_symbol` and its hash rule. §6.5 gets the field table of the document v2. §10 gets the duty of the adapter for a parameter without a symbol.
  - Red test: none, because the task writes no code.
  - Check: `grep -c 'plc_symbol' docs/architecture/api.md` gives at least 4.
- [ ] 1.9 (docs/architecture) [sonnet] Update `data-model.md` §1.2, §1.3, §6, and §10 with D1, D4, and D11.
  - §1.2 maps `PlcSymbol` and the new shape names. §1.3 gets the limit 255. §6 gets the new errors of the rows of D11. §10 names the key `plc_symbol`.
  - Replace the rollback sentence of §3.18 on `plc_connection_shape` with a link to D10 of ADR-0230.
  - The row `SetPlcConnection` of §6 reads and writes `password_sealed` by the mode, not by the platform (D1).
  - Red test: none, because the task writes no code.
  - Check: `grep -c 'plc_symbol' docs/architecture/data-model.md` gives at least 3.

## 2. Domain

- [ ] 2.1 (recipe-domain) [sonnet] Add the rows `E-PLT-055`, `E-PLT-056`, and `E-RCP-059` of D13 to `reliability.md` §1.2. Then add the three variants and their rows in `error_codes.rs`.
  - Red test: the test that compares `error_codes.rs` with `reliability.md` §1.2 names the three new codes. It fails before the variants exist.
  - Check: `cargo test -p recipe-domain --all-features --locked error_codes`.
- [ ] 2.2 (recipe-domain) [sonnet] Add `S7Comm` and `RestApi` to `CommMode` and the mode list of each platform of D1 and D2.
  - Red test: `CommMode::parse("RestApi")` gives `RestApi`. The mode list of each S7 platform, `S7_300` included, holds `S7Comm` and `OpcUa`. Both fail before the change.
  - Check: `cargo test -p recipe-domain --all-features --locked comm_mode`.
- [ ] 2.3 (recipe-domain) [sonnet] Change `PlcConnection` to the shapes `S7Comm` and `Endpoint`, and apply the mode rules of D1 in `for_platform`.
  - Red test: an `S7_300` request and an `S7_1500` request with all fields of `OpcUa` build an `Endpoint`. A rack with `OpcUa` gives `E-PLT-028`.
  - A port with `S7Comm` on `S7_300` gives `E-PLT-028`. A slot on `TwinCat3` gives `E-PLT-022`.
  - The test also covers an empty mode on S7 (`S7Comm`) and `S7Comm` on `TwinCat3` (`E-PLT-025`).
  - Check: `cargo test -p recipe-domain --all-features --locked connection`.
- [ ] 2.4 (recipe-domain) [sonnet] Add the URL rule of `RestApi` (`E-PLT-055`) and its credential rule of D3.
  - Red test: the address `10.0.0.8/api` with `RestApi` gives `E-PLT-055`. A login without a password gives `E-PLT-023`. Neither login nor password stores a record.
  - Check: `cargo test -p recipe-domain --all-features --locked connection`.
- [ ] 2.5 (recipe-domain) [sonnet] Add the value object `PlcSymbol` with one `parse` and the grammar of D4.
  - Red test: the cases of the spec "PLC symbol of a parameter", the limits 255 and 256, and a leading space. A `proptest` case compares the case fold with the ASCII rule of `lower()`.
  - Check: `cargo test -p recipe-domain --all-features --locked plc_symbol`.
- [ ] 2.6 (recipe-domain) [sonnet] Add the optional symbol to the parameter definition and to the draft add and update rules. Two symbols that differ only in case give `DuplicatePlcSymbol` (I29).
  - Red test: a draft with `MAIN.Speed` refuses `main.speed` on add and on update with `E-RCP-059`. A deleted symbol frees the text.
  - Check: `cargo test -p recipe-domain --all-features --locked draft`.
- [ ] 2.7 (recipe-domain) [sonnet] Add the symbol to the definition diff of ADR-0050.
  - Red test: two definitions that differ only in the symbol give one changed definition with the old and the new text.
  - Check: `cargo test -p recipe-domain --all-features --locked diff`.
- [ ] 2.8 (recipe-domain) [sonnet] Add the optional `plc_symbol` to the export parameter, the hashed body v1, and the scope hashed body v2 of D7.
  - Red test: the hashed body of a version without a symbol equals the bytes of the golden file of `R-100` v3. A version with a symbol holds the field in both bodies.
  - Check: `cargo test -p recipe-domain --all-features --locked export`.

## 3. Ports and in-memory adapters

- [ ] 3.1 (recipe-app) [sonnet] Add the symbol to the parameter rows of the ports and to the in-memory adapters. These are the draft writes, the copy, the reads, and the diff reads.
  - Red test: the in-memory copy of a version with a symbol keeps the symbol. The in-memory diff reports a changed symbol.
  - Check: `cargo test -p recipe-app --all-features --locked memory`.
- [ ] 3.2 (recipe-app) [sonnet] Map the shapes `S7Comm` and `Endpoint` in the in-memory connection store.
  - Red test: the store keeps an `S7_1500` record with `OpcUa` and gives it back with the same fields.
  - Check: `cargo test -p recipe-app --all-features --locked plc_connection`.

## 4. Migrations

- [ ] 4.1 (recipe-db) [sonnet] Write the parameter part of `migrations/0021_plc_comm_driver.sql` of D9: the column, the check `parameter_plc_symbol_format` as `NOT VALID`, and the column grant.
  - Write the blocks of `data-model.md` §3.12 and §5.2 first. Update `grants.expected` and `deploy/pgtools/restore-roles.expected`.
  - Red test: the grant test and a check test with an empty symbol fail before the migration.
  - Check: `cargo test -p recipe-db --all-features --locked grants` and `cargo test -p recipe-db --all-features --locked plc_symbol`.
- [ ] 4.2 (recipe-db) [sonnet] Write the `plc_connection` part of `0021_plc_comm_driver.sql`: the three changed checks and `plc_connection_rest_address` of D9, all `NOT VALID`.
  - Write the block of `data-model.md` §3.18 first. Update `deploy/pgtools/restore-code.expected`.
  - Red test: the five scenarios of the spec "Database rule of the communication modes". The OPC UA rows of `S7_300` and `S7_1500` fail before the migration.
  - A row of each old shape stays valid.
  - Check: `cargo test -p recipe-db --all-features --locked plc_connection`.
- [ ] 4.3 (recipe-db) [sonnet] Write `migrations/0022_plc_comm_driver_validate.sql`, which validates the five checks. Update the list of `data-model.md` §8.
  - Red test: a test reads `pg_constraint.convalidated` of the five checks and requires `true`. It fails before the file.
  - Check: `cargo test -p recipe-db --all-features --locked convalidated` and `python3 -I -B deploy/ci/migration_rewrite.py migrations`.
- [ ] 4.4 (recipe-db) [sonnet] Write `migrations/0023_parameter_plc_symbol_unique.sql` with `-- no-transaction` and the one index statement of D4. Add the index to `data-model.md` §3.12 and §8.
  - Red test: an `INSERT` of `MAIN.SPEED` next to `MAIN.Speed` in one version fails with a unique violation. Two versions with the same symbol pass.
  - Check: `cargo test -p recipe-db --all-features --locked plc_symbol`.

## 5. Storage adapters

- [ ] 5.1 (recipe-db) [sonnet] Map the new shapes in `transaction/plc_connection.rs`. `S7Comm` writes `comm_mode` null. A row with a mode on S7 reads as `Endpoint`.
  - The statements that read `password_sealed` select it by the mode, not by `plc_platform IN ('CodesysIec', 'TwinCat3')`.
  - Red test: a round trip of an `S7_1500` record with `OpcUa`, of an `S7Comm` record, and of a `RestApi` record. Each reads back with the same fields.
  - The test also reads the sealed password of the `OpcUa` record of `S7_1500`, and it keeps `db_number` equal to the machine.
  - Check: `cargo test -p recipe-db --all-features --locked plc_connection`.
- [ ] 5.2 (recipe-db) [sonnet] Write the symbol in `draft_writes.rs` for `AddParameter` and `UpdateParameterDefinition`. Map the unique violation of the index to `DuplicatePlcSymbol` as the second line.
  - Red test: a concurrent insert of a duplicate symbol past the domain check gives `E-RCP-059` and no partial write.
  - Check: `cargo test -p recipe-db --all-features --locked draft_writes`.
- [ ] 5.3 (recipe-db) [sonnet] Add `plc_symbol` to the column lists of the copy `INSERT ... SELECT` in `version_writes.rs`.
  - Red test: `CreateVersion` of a version with a symbol gives a draft with the same symbol. The test fails before the column list changes.
  - Check: `cargo test -p recipe-db --all-features --locked version_writes`.
- [ ] 5.4 (recipe-db) [sonnet] Read the symbol in `parameter_reads.rs` and `parameter_rows.rs`.
  - Red test: the parameter query of a draft and of an approved version gives the stored symbol.
  - Check: `cargo test -p recipe-db --all-features --locked parameter_reads`.
- [ ] 5.5 (recipe-db) [sonnet] Add one `IS DISTINCT FROM` term for `plc_symbol` to the definition sum of `diff_reads.rs`.
  - Red test: two versions that differ only in the symbol give one changed parameter.
  - Check: `cargo test -p recipe-db --all-features --locked diff_reads`.

## 6. Use cases

- [ ] 6.1 (recipe-app) [sonnet] Add the field `plc_symbol` to the requests of `AddParameter` and `UpdateParameterDefinition`. An empty text means no symbol.
  - Red test: the scenarios of three specs: "PLC symbol of a parameter", "Unique PLC symbol in a version", and "Change of the PLC symbol in a draft".
  - The scenario "Symbol without an address on S7_300 in OPC UA" proves that I5 does not read the mode.
  - Check: `cargo test -p recipe-app --all-features --locked add_parameter` and `cargo test -p recipe-app --all-features --locked update_definition`.
- [ ] 6.2 (recipe-app) [sonnet] Add the key `plc_symbol` to `columns` of `audit/diff.rs` and to the full row of a parameter.
  - Red test: the three scenarios of the spec "PLC symbol in the audit state of a parameter".
  - Check: `cargo test -p recipe-app --all-features --locked audit`.
- [ ] 6.3 (recipe-app) [sonnet] Keep the symbol in `CreateVersion` and `RebindTypeRevision`.
  - Red test: the scenario "Rebind keeps the symbol" and the scenario "Copy keeps the PLC symbol".
  - Check: `cargo test -p recipe-app --all-features --locked rebind` and `cargo test -p recipe-app --all-features --locked create_version`.
- [ ] 6.4 (recipe-app) [sonnet] Give the symbol in the approval preview and in the parameter queries.
  - Red test: the preview of a draft with a changed symbol holds the old and the new text.
  - Check: `cargo test -p recipe-app --all-features --locked approval_preview`.
- [ ] 6.5 (recipe-app) [sonnet] Add the schema version to `ExportPlcConnection`. The v1 call refuses a record in a new mode with `E-PLT-056` before the audit insert.
  - Red test: a v1 read of an `S7_1500` record with `OpcUa` gives `E-PLT-056` and writes no audit entry. A v2 read writes one entry with the schema version `"2"`.
  - Check: `cargo test -p recipe-app --all-features --locked plc_connection`.

- [ ] 6.6 (recipe-app) [sonnet] Apply the password plan of D1 by the mode in `SetPlcConnection` and `GetPlcConnectionForm`. An S7 record in `OpcUa` keeps, replaces, and clears its password.
  - Red test: the scenario "Change of an S7 record from OPC UA to S7 comm". An empty password field of an `OpcUa` record of `S7_1500` keeps the stored password.
  - Check: `cargo test -p recipe-app --all-features --locked set_plc_connection`.

## 7. Export schemas and golden files

- [ ] 7.1 (recipe-export) [sonnet] Add the optional property `plc_symbol` with the pattern and `maxLength` of D4 to `export-v1.schema.json` and `export-v2.schema.json`.
  - Name `plc_symbol` as an exception in the `description` of each file, which says that a new field needs a new `schema_version` (D7).
  - Red test: a document with a symbol passes both files. A document with `plc_symbol` null fails. The test fails before the property exists.
  - Check: `cargo test -p recipe-export --all-features --locked schema`.
- [ ] 7.2 (recipe-export) [sonnet] Write the field in `document.rs` and add golden files of a v1 and a v2 document with a symbol.
  - Red test: the new golden files fail before the writer change. Every existing golden file stays byte for byte equal.
  - Check: `cargo test -p recipe-export --all-features --locked golden`.

## 8. Web

- [ ] 8.1 (recipe-web) [sonnet] Map `E-PLT-055`, `E-PLT-056`, and `E-RCP-059` to their status, their fragment, and their field. Add their messages to both `.ftl` bundles.
  - `DuplicatePlcSymbol` gets the field `plc_symbol` in `pages/parameters/reply.rs`, as `DuplicateTag` gets `tag`.
  - Red test: the error mapping tests of the three codes fail before the mapping.
  - Check: `cargo test -p recipe-web --all-features --locked error`.
- [ ] 8.2 (recipe-web) [sonnet] Add the route `GET /export/v2/machines/{code}/connection` to `pages/export_api.rs`. Write the v2 body of D8 in `connection.rs`.
  - Red test: the scenarios of the specs "Connection document v2" and "Record in a new mode on the connection route v1".
  - The tests of the guard, of the read-only mode, and of `document_leak_tests.rs` cover the v2 route too.
  - Check: `cargo test -p recipe-web --all-features --locked export_api`.
- [ ] 8.3 (recipe-web) [sonnet] Add the field `plc_symbol` to the form of a new parameter and to the edit form. Change the request parsers, the templates, and both `.ftl` bundles.
  - Red test: the scenarios "Symbol field on a TwinCAT machine", "Symbol field on an S7-300 machine", and "Duplicate symbol in the edit form".
  - Check: `cargo test -p recipe-web --all-features --locked parameters`.
- [ ] 8.4 (recipe-web) [sonnet] Show the symbol in the parameter summary and in the parameter table of a version. Also show it in the rows of the diff page and the approval preview.
  - Update `en-approval.ftl` and `pl-approval.ftl`.
  - Red test: the spec "PLC symbol on the diff page and the approval preview" and the scenario "Symbol in the parameter table of an approved version".
  - Check: `cargo test -p recipe-web --all-features --locked versions`.
- [ ] 8.5 (recipe-web) [sonnet] Add `plc_symbol` and the address of `RestApi` to `xss_coverage_tests/registry.rs`.
  - Red test: the registry test lists every text field of the forms and fails before the two fields join it.
  - Check: `cargo test -p recipe-web --all-features --locked xss`.
- [ ] 8.6 (recipe-web) [sonnet] Show the mode list and the fields of each mode in `machine-connection.html`. Show the mode on the machine page. Add the texts of the modes to both `.ftl` bundles.
  - Red test: the scenarios of the spec "Mode field of the connection form". The form of `S7_300` holds the mode list.
  - Check: `cargo test -p recipe-web --all-features --locked connection`.
- [ ] 8.7 (recipe-web) [mechanical] Add a parameter with a symbol and an `S7_1500` record with `OpcUa` to `examples/dev_server.rs`. Check the adapter conformance fixtures against the new schema files.
  - Red test: none, because the task copies fixture data. The browser tasks of group 10 use the data.
  - Check: `cargo test -p recipe-web --all-features --locked --test adapter_conformance` and `cargo test -p recipe-web --all-features --locked --example dev_server`.

## 9. Operations and guides

- [ ] 9.1 (recipe-db) [sonnet] Add the query of the counts `driver_records` and `symbol_parameters` to `docs/ops/runbook.md`, section "Roll back on the newer schema". Keep it apart from the other count queries.
  - Add a test next to `crates/recipe-db/tests/storage/rollback_query.rs` that reads the query from the runbook.
  - Red test: on a database with one `S7_1500` record with `OpcUa` and one symbol, the query gives `driver_records` 1 and `symbol_parameters` 1. The test fails before the query exists.
  - Check: `cargo test -p recipe-db --all-features --locked rollback_query`.
- [ ] 9.2 (docs/user) [sonnet] Name the field `plc_symbol` in five guides: `how-to-edit-a-parameter-in-a-draft.md`, `how-to-compare-two-versions.md`, and `how-to-approve-a-version.md`.
  - The other two guides are `reference-export-format.md` and `how-to-check-an-export-document.md`. The second says that a missing `plc_symbol` stays missing in the hashed body.
  - Red test: none, because the task writes no code.
  - Check: the `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.

- [ ] 9.3 (docs/ops) [sonnet] Add the v2 connection route, the modes, and the duty to read `plc_symbol` to `docs/ops/transfer-client.md`.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '/export/v2/machines/' docs/ops/transfer-client.md` gives at least 1. The `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.

## 10. Browser tests

- [ ] 10.1 (e2e) [sonnet] Add the mode cases to `e2e/tests/connection.spec.ts`: an `S7_1500` record with `OpcUa`, a `RestApi` record, and a field of another mode.
  - The cases include an `S7_300` record with `OpcUa`.
  - Red test: the first run fails at the missing mode list, before task 8.6. Record the failed run in the task. Task 8.6 makes it pass.
  - Check: `cd e2e && npm ci && npm test -- connection`, with `E2E_PASSWORD` exported.
- [ ] 10.2 (e2e) [sonnet] Add a parameter flow with a symbol to `e2e/tests/version-pages.spec.ts`: add, duplicate refusal, and the symbol in the table of the version.
  - Red test: the first run fails at the missing field `plc_symbol`, before task 8.3. Record the failed run in the task. Tasks 8.3 and 8.4 make it pass.
  - Check: `cd e2e && npm ci && npm test -- version-pages`, with `E2E_PASSWORD` exported.

## 11. Checks of the whole change

- [ ] 11.1 (workspace, e2e) [mechanical] Run the local checks of `CONTRIBUTING.md`.
  - Red test: none, because the task writes no code.
  - Check: `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --all-features --locked`, `cargo fmt --all --check`, `cargo deny check`, and `cargo llvm-cov --workspace` with the gate of 80 % per crate.
  - Check: the `ste-lint.py` command of `CLAUDE.md` and `openspec validate plc-comm-driver --strict`.
  - Check: `cd e2e && npm ci && npm test`, with `E2E_PASSWORD` exported.
- [ ] 11.2 (docs/adr) [mechanical] Set the status of ADR-0230, ADR-0231, and ADR-0232 to "Accepted" after the code review.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^Status: Accepted' docs/adr/023[012]-*.md` gives 1 for each file.

## Workflow follow-up

- Run `code-review` (Opus, and Codex in parallel) after group 10, and correct every CRITICAL, HIGH, and MEDIUM finding.
- Archive with `openspec-archive-change` after `cargo test` and `openspec validate` pass.
