# Tasks

Marks: `[opus]` is new normative text (Opus). `[sonnet]` is a Sonnet task. `[mechanical]` is copy work for Haiku. Run every command from the root of the implementation worktree. Each task takes at most 2 hours.

## Order and shared files

- The owner decided the points 1 to 18 of `design.md` on 2026-11-30. D1 to D14 apply them. `design.md` has no open question.
- Implementation starts only after the owner approves this file. Rebase the branch on `main` first.
- Task 1.1 checks the numbers of D12 and D13 on `main`. Every later task uses the numbers of task 1.1.
- Group 1 comes first, because the ADRs and the documents are the authority of the code. Tasks 1.1, 1.2, 1.3, 1.10, and 1.4 run in this order.
- A test of the workspace compares some document rows with the code. Such a row goes into the task of its code, and that task writes the document first.
- These rows are §1.2 of `reliability.md` (task 2.1) and the SQL blocks of `data-model.md` §3.12, §3.18, §5.2, and §8 (tasks 4.1 to 4.5).
- Tasks 1.5 and 1.6 share `domain-model.md`. Tasks 1.7 and 1.8 share `api.md`. Run the tasks of each file one after the other.
- Group 2 comes before groups 3 to 8, because they use the domain types and the error codes. Tasks 2.2 to 2.4 share `crates/recipe-domain/src/plant/connection/`. Tasks 2.5 to 2.8 share the parameter types. Run the tasks of each set one after the other.
- Tasks 2.3 and 2.6 change public domain types, so the other crates stop compiling. The tasks 2.9 to 2.11 and 2.12 to 2.15 repair them, one crate in each task.
- Run group 2 in this order: 2.1, 2.2, 2.3, 2.9, 2.10, 2.11, 2.4, 2.5, 2.6, 2.12, 2.13, 2.14, 2.15, 2.7, 2.8. In this file, each repair task stands after its parent task.
- A repair task ends with `cargo check -p <crate> --all-targets` green. The workspace check can pass only after the last crate, so tasks 2.11 and 2.15 end with `cargo check --workspace --all-targets` green.
- Group 3 comes before groups 5 and 6. Group 4 comes before group 5, because the adapters of `recipe-db` need the column and the checks.
- Tasks 4.1 and 4.2 write the one file `0021_plc_comm_driver.sql`, `grants.expected`, and the two `deploy/pgtools/*.expected` files. Tasks 4.1 to 4.3 each update `deploy/pgtools/restore-code.expected`. Run tasks 4.1 to 4.5 one after the other.
- No task edits the migrations `0001` to `0020`. They shipped, and `sqlx` stops on a changed checksum.
- Tasks 5.2 to 5.5 share the parameter statements of `recipe-db`. Run them one after the other.
- Tasks 6.1 to 6.4 share the parameter use cases of `recipe-app`. Run them one after the other. Tasks 6.5 and 6.6 share the connection use cases. They can run in parallel to tasks 6.1 to 6.4.
- Group 7 needs task 2.8. Task 7.3 needs task 7.2. Group 8 needs groups 6 and 7.
- Tasks 8.1 and 8.2 share `crates/recipe-web/src/pages/export_api/`. Tasks 8.3 to 8.5 share the parameter pages and templates. Tasks 8.1, 8.3, 8.4, and 8.6 share both `.ftl` bundles. Run each shared set one after the other.
- Task 9.1 needs group 4. Task 9.2 runs after task 1.8, because `how-to-check-an-export-document.md` is accurate only after `api.md` §6.1 names the field.
- Each browser task of group 10 runs before the web task that makes it pass, so its first run fails. Task 10.1 runs before task 8.6, and task 10.2 runs before task 8.3.
- The browser tests create their own machines and parameters through the forms. No browser task needs the seed of `examples/dev_server.rs`.

## 1. ADR and documents

- [x] 1.1 (docs/adr) [opus] Write the body of `docs/adr/0230-communication-modes-of-a-plc-connection.md` in the shape of ADR-0154. Its status is "Proposed" until task 11.2.
  - Write the Context and the owner decisions 1 to 3, 7, 11, and 12.
  - Write D1, D2, D3 with its grammar, the `driver_records` count of D10, and the rejected options of D1.
  - Write the scope of owner decision 11: a rollback to 0.9.0 uses only the two counts of this change.
  - Name the call on `http://` credentials and the strict grammar of D3 as calls that the owner saw and kept (owner decision 17).
  - Write the exception to ADR-0041 of owner decision 16: the answer of `E-PLT-055` clears the field `address`.
  - Check on `main` that ADR-0230 to ADR-0233, A56, I29, and the codes of D13 are free. Replace a taken number in this change.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^Status: Proposed' docs/adr/0230-*.md` gives 1.
- [x] 1.2 (docs/adr) [opus] Write the body of `docs/adr/0231-plc-symbol-of-a-parameter.md`.
  - Write the owner decisions 4 to 6 and 8, and D4 to D7.
  - Write the `symbol_parameters` count of D10 and the rejected options of D6 and D7.
  - Name the ASCII grammar, the limit 255, and the case rule as calls that the owner saw and kept.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^Status: Proposed' docs/adr/0231-*.md` gives 1.
- [x] 1.3 (docs/adr) [opus] Write the body of `docs/adr/0232-connection-document-v2.md` with the owner decisions 9 and 14, D8, and the code `E-PLT-056`.
  - Write the order of the v1 route: the check of `E-PLT-056` runs after `E-PLT-027` and before `cipher.open`.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^Status: Proposed' docs/adr/0232-*.md` gives 1.
- [x] 1.4 (docs/adr) [mechanical] Add the "Amended by" notes of D12 to the Status lines of eleven ADRs.
  - These are ADR-0019, ADR-0031, ADR-0041, ADR-0050, ADR-0109, ADR-0154, ADR-0156, ADR-0202, ADR-0207, ADR-0227, and ADR-0229.
  - Add the four rows to the index of `docs/adr/README.md`. Add ADR-0230 to ADR-0232 to the decision map rows "Pages of machines, units, and UDT types" and "Export".
  - Add ADR-0233 to the decision map row "Deployment, migrations, backup, panic policy, health", next to ADR-0031.
  - Red test: none, because the task writes no code.
  - Check: `grep -c 'ADR-023[0123]' docs/adr/README.md` gives at least 4.
- [x] 1.5 (docs/architecture) [sonnet] Write the new row A56 and the changed rows A31 and A53 of D12 in `overview.md` §9. Update the rows R03 and R14 of §7.
  - Copy the three rows into `domain-model.md` §8 with the same text.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^| A56 ' docs/architecture/overview.md` gives 1. The `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.
- [x] 1.6 (docs/architecture) [sonnet] Update `domain-model.md` §2.1, §2.2, §3, §5.1, §5.2, and §7 with D1, D3, D4, D5, and D13.
  - §2.1: the mode table of each platform, the shapes `S7Comm` and `Endpoint`, the order of the `for_platform` checks, and `PlcSymbol`.
  - §3: the symbol in I3 and the new invariant I29. §5: the new errors of `SetPlcConnection`, `AddParameter`, `UpdateParameterDefinition`, and `ExportPlcConnection`. §7: the terms "PLC symbol" and "communication mode".
  - §5 of `ExportPlcConnection`: the v1 call checks `E-PLT-056` after `E-PLT-027` and before `cipher.open`.
  - §5 of `SetPlcConnection`: the modes `S7Comm` and `ModbusTcp` give the password plan `Clear`.
  - Red test: none, because the task writes no code.
  - Check: `grep -c 'I29' docs/architecture/domain-model.md` gives at least 2.
- [x] 1.7 (docs/architecture) [sonnet] Update `api.md` §2.2 (the mode field), §2.6 (the field `plc_symbol`), and §2.7 (the v2 connection route and `E-PLT-056`).
  - Red test: none, because the task writes no code.
  - Check: `grep -c '/export/v2/machines/{code}/connection' docs/architecture/api.md` gives at least 2.
- [x] 1.8 (docs/architecture) [sonnet] Update `api.md` §6.1, §6.3, §6.4, §6.5, and §10 with D6, D7, and D8.
  - §6.1 and §6.4 get the optional field `parameters[].plc_symbol` and its hash rule. §6.5 gets the field table of the document v2. §10 gets the duty of the adapter for a parameter without a symbol.
  - Red test: none, because the task writes no code.
  - Check: `grep -c 'plc_symbol' docs/architecture/api.md` gives at least 4.
- [x] 1.9 (docs/architecture) [sonnet] Update `data-model.md` §1.2, §1.3, §6, and §10 with D1, D4, and D11.
  - §1.2 maps `PlcSymbol` and the new shape names. §1.3 gets the limit 255. §6 gets the new errors of the rows of D11. §10 names the key `plc_symbol`.
  - Replace the rollback sentence of §3.18 on `plc_connection_shape` with a link to D10 of ADR-0230.
  - The row `SetPlcConnection` of §6 reads and writes `password_sealed` by the mode, not by the platform (D1).
  - The row `ExportPlcConnection` of §6 gives the order of the v1 route: `E-PLT-027`, then `E-PLT-056`, then `cipher.open`.
  - Red test: none, because the task writes no code.
  - Check: `grep -c 'plc_symbol' docs/architecture/data-model.md` gives at least 3.
- [x] 1.10 (docs/adr, docs/architecture) [opus] Write the body of `docs/adr/0233-drop-of-an-invalid-leftover-concurrent-index.md` with the owner decisions 13, 15, and 17 and the repair step of D9.
  - Write the rejected options: a second statement in the `-- no-transaction` file, two migration files, and `IF NOT EXISTS`.
  - Add the repair step to the migrator text of `reliability.md` §5, next to the rule on `-- no-transaction` files.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^Status: Proposed' docs/adr/0233-*.md` gives 1. The `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.

## 2. Domain

- [x] 2.1 (recipe-domain) [sonnet] Add the rows `E-PLT-055`, `E-PLT-056`, and `E-RCP-059` of D13 to `reliability.md` §1.2. Then add the three variants and their rows in `error_codes.rs`.
  - Red test: the test that compares `error_codes.rs` with `reliability.md` §1.2 names the three new codes. It fails before the variants exist.
  - Check: `cargo test -p recipe-domain --all-features --locked error_codes`.
- [x] 2.2 (recipe-domain) [sonnet] Add `S7Comm` and `RestApi` to `CommMode` and the mode list of each platform of D1 and D2.
  - Red test: `CommMode::parse("RestApi")` gives `RestApi`. The mode list of each S7 platform, `S7_300` included, holds `S7Comm` and `OpcUa`. Both fail before the change.
  - Check: `cargo test -p recipe-domain --all-features --locked comm_mode`.
- [x] 2.3 (recipe-domain) [sonnet] Change `PlcConnection` to the shapes `S7Comm` and `Endpoint`, and apply the mode rules of D1 in `for_platform`.
  - Red test: an `S7_300` request and an `S7_1500` request with all fields of `OpcUa` build an `Endpoint`. A rack with `OpcUa` gives `E-PLT-028`.
  - A port with `S7Comm` on `S7_300` gives `E-PLT-028`. A slot on `TwinCat3` gives `E-PLT-022`.
  - The test also covers an empty mode on S7 (`S7Comm`) and `S7Comm` on `TwinCat3` (`E-PLT-025`).
  - The test also covers `Ads` and `RestApi` on `S7_1500`. Both give `E-PLT-025`.
  - Each mode without credentials gives `PasswordPlan::Clear` (D1). Today an S7 shape has no plan.
  - Red test: the domain case of the scenario "Change of an S7 record from OPC UA to S7 comm". An `S7_1500` request in `S7Comm` gives `Clear`, so the stored password of the `OpcUa` record goes.
  - The same test covers a `ModbusTcp` request on `CodesysIec`, which also gives `Clear`.
  - Check: `cargo test -p recipe-domain --all-features --locked connection`.
- [x] 2.9 (recipe-app) [mechanical] Repair each use of `PlcConnection::S7` and `PlcConnection::Iec` in `recipe-app` after task 2.3. There are about 26 sites.
  - Map `S7` to `S7Comm` and `Iec` to `Endpoint`. Keep the behavior. Tasks 3.2 and 6.6 change the behavior later.
  - Red test: none, because the task changes no behavior. A test of the old S7 plan can fail after task 2.3. Record its name for task 6.6.
  - Check: `cargo check -p recipe-app --all-targets`.
- [x] 2.10 (recipe-db) [mechanical] Repair each use of the two old shapes in `recipe-db` after task 2.9. There are about 4 sites.
  - Keep the behavior. A row with a mode on S7 still gives `E-DB-008` until task 5.1.
  - Red test: none, because the task changes no behavior.
  - Check: `cargo check -p recipe-db --all-targets`.
- [x] 2.11 (recipe-web) [mechanical] Repair each use of the two old shapes in `recipe-web` after task 2.10. There are about 15 sites.
  - Keep the behavior. Task 8.6 changes the form later.
  - Red test: none, because the task changes no behavior.
  - Check: `cargo check --workspace --all-targets` is green.
- [x] 2.4 (recipe-domain) [sonnet] Add the address grammar of `RestApi` of D3 (`E-PLT-055`) and its credential rule.
  - The form pattern of D3 is one `static` regex. A unit test compiles it. The host part goes through `PlcHost::parse`.
  - Write the table of cases of D3 in the test. Tasks 3.2 and 4.2 run the same cases.
  - Red test, accepted: `https://10.0.0.9:8443/api`, `https://10.0.0.8/api`, `http://plc-8.local`, and a path with `%2F`.
  - Red test, refused with `E-PLT-055`: `10.0.0.8/api`, `HTTPS://10.0.0.8/api`, `https://adapter:secret@10.0.0.8/api`, `https://10.0.0.8/api?token=abc`, and `https://10.0.0.8/api#main`.
  - Also refused: the ports `0`, `65536`, and `080`, an IPv6 literal, `https://999.1.1.1/`, and a path with `@`.
  - The `Display` text and the `Debug` text of the error hold no part of the address.
  - Red test of the credentials: a login without a password gives `E-PLT-023`. Neither login nor password stores a record.
  - Check: `cargo test -p recipe-domain --all-features --locked connection`.
- [x] 2.5 (recipe-domain) [sonnet] Add the value object `PlcSymbol` with one `parse` and the grammar of D4.
  - Red test: the cases of the spec "PLC symbol of a parameter", the limits 255 and 256, and a leading space. A `proptest` case compares the case fold with the ASCII rule of `lower()`.
  - Check: `cargo test -p recipe-domain --all-features --locked plc_symbol`.
- [x] 2.6 (recipe-domain) [sonnet] Add the optional symbol to the parameter definition and to the draft add and update rules. Two symbols that differ only in case give `DuplicatePlcSymbol` (I29).
  - The field `plc_symbol: Option<PlcSymbol>` goes into `StoredParameter` of `crates/recipe-domain/src/recipe/draft/parameter.rs`. Repair the struct literals of `recipe-domain` in this task.
  - Red test: a draft with `MAIN.Speed` refuses `main.speed` on add and on update with `E-RCP-059`. A deleted symbol frees the text.
  - Check: `cargo test -p recipe-domain --all-features --locked draft`.
- [x] 2.12 (recipe-app) [mechanical] Add `plc_symbol: None` to each struct literal of `StoredParameter` in `recipe-app` after task 2.6. Repair also each other site that task 2.6 breaks. Keep the behavior. Task 3.1 and group 6 set real values later.
  - Red test: none, because the task changes no behavior.
  - Check: `cargo check -p recipe-app --all-targets`.
- [x] 2.13 (recipe-db) [mechanical] Add `plc_symbol: None` to each struct literal of `StoredParameter` in `recipe-db` after task 2.12. Repair also each other site that task 2.6 breaks. Group 5 reads the column later.
  - Red test: none, because the task changes no behavior.
  - Check: `cargo check -p recipe-db --all-targets`.
- [x] 2.14 (recipe-export) [mechanical] Add `plc_symbol: None` to each struct literal of `StoredParameter` in `recipe-export` after task 2.13. Repair also each other site that task 2.6 breaks.
  - Red test: none, because the task changes no behavior.
  - Check: `cargo check -p recipe-export --all-targets`.
- [x] 2.15 (recipe-web) [mechanical] Add `plc_symbol: None` to each struct literal of `StoredParameter` in `recipe-web` after task 2.14. Repair also each other site that task 2.6 breaks.
  - Red test: none, because the task changes no behavior.
  - Check: `cargo check --workspace --all-targets` is green.
- [x] 2.7 (recipe-domain) [sonnet] Add the symbol to the definition diff of ADR-0050.
  - Red test: two definitions that differ only in the symbol give one changed definition with the old and the new text.
  - Check: `cargo test -p recipe-domain --all-features --locked diff`.
- [x] 2.8 (recipe-domain) [sonnet] Add the optional `plc_symbol` to the export parameter, the hashed body v1, and the scope hashed body v2 of D7.
  - Red test: build the hashed body from the golden document of `R-100` v3, which has no symbol. Its SHA-256 equals the `content_sha256` of that document.
  - Do not compare the hashed body with the bytes of the golden document, because the document holds more fields than the body.
  - A version with a symbol holds the field in both bodies.
  - Check: `cargo test -p recipe-domain --all-features --locked export`.

## 3. Ports and in-memory adapters

- [x] 3.1 (recipe-app) [sonnet] Add the symbol to the parameter rows of the ports and to the in-memory adapters. These are the draft writes, the copy, the reads, and the diff reads.
  - Add the pair `("plc_symbol", ...)` next to `("s7_address", ...)` in `crates/recipe-app/src/memory/recipe/parameter_image.rs`.
  - Red test: the in-memory copy of a version with a symbol keeps the symbol. The in-memory diff reports a changed symbol.
  - Check: `cargo test -p recipe-app --all-features --locked memory`.
- [x] 3.2 (recipe-app) [sonnet] Map the shapes `S7Comm` and `Endpoint` in the in-memory connection store `crates/recipe-app/src/memory/plc_connection.rs`.
  - Change three rules of `fits()` and `credentials_fit()`, so that they equal the checks of task 4.2:
  - Rule 1: an S7 platform permits `Endpoint` with `OpcUa`. Red test: the store keeps an `S7_1500` record with `OpcUa` and gives it back with the same fields.
  - Rule 2: `RestApi` has the credential rule of `Ads`. Red test: a `RestApi` row with a login and no password is refused.
  - Rule 3: the address of `RestApi` follows the grammar of D3. Red test: the table of cases of task 2.4 gives the same answers.
  - Check: `cargo test -p recipe-app --all-features --locked plc_connection`.

## 4. Migrations

- [x] 4.1 (recipe-db) [sonnet] Write the parameter part of `migrations/0021_plc_comm_driver.sql` of D9: the column, the check `parameter_plc_symbol_format` as `NOT VALID`, and the column grant.
  - Write the blocks of `data-model.md` §3.12 and §5.2 first. Update `grants.expected` and `deploy/pgtools/restore-roles.expected`.
  - Add the row of `parameter_plc_symbol_format` to `deploy/pgtools/restore-code.expected`. Its hash covers the text with `NOT VALID` until task 4.3.
  - §3.12 is in the comparison with `0001`. Add two pieces to `PIECES_AFTER_0001` in `crates/recipe-db/tests/storage/support/document.rs`: the column and the check. The count goes from 9 to 11.
  - Do not edit the migrations `0001` to `0020`.
  - Red test: the grant test and a check test with an empty symbol fail before the migration.
  - Check: `cargo test -p recipe-db --all-features --locked grants`, `cargo test -p recipe-db --all-features --locked plc_symbol`, and `cargo test -p recipe-db --all-features --locked schema`.
- [ ] 4.2 (recipe-db) [sonnet] Write the `plc_connection` part of `0021_plc_comm_driver.sql`: the three changed checks and `plc_connection_rest_address` of D9, all `NOT VALID`.
  - `plc_connection_rest_address` is the conjunction of D3: the form pattern, and the rule of `plc_connection_host_format` on the host part.
  - Write the block of `data-model.md` §3.18 first. Update the rows of the four checks in `deploy/pgtools/restore-code.expected`.
  - Change `crates/recipe-db/tests/storage/schema.rs`. `PLC_CONNECTION_CHECKS` gets `plc_connection_rest_address`, so its count goes from 13 to 14.
  - The test `migration_0012_creates_the_table_of_section_3_18` compares the ten unchanged checks with `0012` only.
  - A new test compares the three changed checks and the new check with `0021`. Each must be `NOT VALID` there, as in the test of `0009`.
  - The count of the constraints of §3.18 equals the count of `0012` plus 1.
  - Do not edit the migrations `0001` to `0020`.
  - Red test: the seven scenarios of the spec "Database rule of the communication modes". The OPC UA rows of `S7_300` and `S7_1500` fail before the migration.
  - Red test: the table of cases of task 2.4 gives the same answers as the domain. A row of each old shape stays valid.
  - Check: `cargo test -p recipe-db --all-features --locked plc_connection` and `cargo test -p recipe-db --all-features --locked schema`.
- [ ] 4.3 (recipe-db) [sonnet] Write `migrations/0022_plc_comm_driver_validate.sql`, which makes the five checks valid. Update the list of `data-model.md` §8.
  - Update the five rows of `deploy/pgtools/restore-code.expected` again. Take the final hashes from the valid state, without `NOT VALID`.
  - Do not edit the migrations `0001` to `0020`.
  - Red test: a test reads `pg_constraint.convalidated` of the five checks and requires `true`. It fails before the file.
  - Check: `cargo test -p recipe-db --all-features --locked convalidated` and `python3 -I -B deploy/ci/migration_rewrite.py migrations`.
- [ ] 4.4 (recipe-db) [sonnet] Write `migrations/0023_parameter_plc_symbol_unique.sql` with `-- no-transaction` and the one index statement of D4, without `IF NOT EXISTS`. Add the index to `data-model.md` §3.12 and §8.
  - Add the index as a piece to `PIECES_AFTER_0001`. The count goes from 11 to 12. `restore-code.expected` holds no index, so it does not change.
  - Do not edit the migrations `0001` to `0020`.
  - Red test: an `INSERT` of `MAIN.SPEED` next to `MAIN.Speed` in one version fails with a unique violation. Two versions with the same symbol pass.
  - Check: `cargo test -p recipe-db --all-features --locked plc_symbol`, `cargo test -p recipe-db --all-features --locked schema`, and `python3 -I -B deploy/ci/migration_rewrite.py migrations`.
- [ ] 4.5 (recipe-db) [sonnet] Add the repair step of D9 to `crates/recipe-db/src/migrator.rs`: the list `CONCURRENT_INDEXES` and the step before `migrator.run` in each attempt.
  - Write the repair step into `data-model.md` §8 first, next to the rule on `-- no-transaction` files.
  - The step takes the lock with `Migrate::lock`, drops each listed INVALID or unrecorded index, and maps a failure so that `55P03` gets a retry.
  - Red test 1 in `crates/recipe-db/tests/storage/migrate.rs`: after `migrate`, `pg_index.indisvalid` of `parameter_plc_symbol_ci_unique` is true.
  - Red test 2: a second connection holds an open transaction that wrote a `parameter` row. `migrate` with `retries` 0 fails with `E-DB-001` and leaves an INVALID index.
  - The test then ends the transaction and runs `migrate` again. The migration passes, the index is valid, and `_sqlx_migrations` holds the version 23.
  - When the `55P03` case is not stable, use this fallback for test 2. Drop the index and the row of the version 23, and add two symbols that differ only in case.
  - Then run the index statement by hand. It fails with `23505` and leaves an INVALID index. Delete one symbol, run `migrate`, and require a valid index.
  - Red test 3: delete the row of the version 23 from `_sqlx_migrations` and keep the valid index. `migrate` passes and the index is valid.
  - A unit test compares `CONCURRENT_INDEXES` with the `-- no-transaction` files of `migrations/`.
  - Check: `cargo test -p recipe-db --all-features --locked migrate` and `python3 -I -B deploy/ci/migration_rewrite.py migrations`.

## 5. Storage adapters

- [ ] 5.1 (recipe-db) [sonnet] Map the new shapes in `transaction/plc_connection.rs`. `S7Comm` writes `comm_mode` null. A row with a mode on S7 reads as `Endpoint`.
  - The statements that read `password_sealed` select it by the mode, not by `plc_platform IN ('CodesysIec', 'TwinCat3')`.
  - Red test: a round trip of an `S7_1500` record with `OpcUa`, of an `S7Comm` record, and of a `RestApi` record. Each reads back with the same fields.
  - The test also reads the sealed password of the `OpcUa` record of `S7_1500`, and it keeps `db_number` equal to the machine.
  - Change the comment at the top of `transaction/plc_connection.rs`. It says that only an IEC row reads `password_sealed`. The new text names the rule on the mode.
  - Check: `cargo test -p recipe-db --all-features --locked plc_connection`.
- [ ] 5.2 (recipe-db) [sonnet] Write the symbol in `draft_writes.rs` for `AddParameter` and `UpdateParameterDefinition`. Map the unique violation of the index to `DuplicatePlcSymbol` as the second line.
  - Red test: a concurrent insert of a duplicate symbol past the domain check gives `E-RCP-059` and no partial write.
  - The image `to_jsonb(p)` now holds `"plc_symbol": null` for a parameter without a symbol. Update the image fixtures of the audit tests of `recipe-db`.
  - Check: `cargo test -p recipe-db --all-features --locked draft_writes`.
- [ ] 5.3 (recipe-db) [sonnet] Add `plc_symbol` to the column lists of the copy `INSERT ... SELECT` in `version_writes.rs`.
  - Red test: `CreateVersion` of a version with a symbol gives a draft with the same symbol. The test fails before the column list changes.
  - Check: `cargo test -p recipe-db --all-features --locked version_writes`.
- [ ] 5.4 (recipe-db) [sonnet] Read the symbol in `parameter_reads.rs` and `parameter_rows.rs`.
  - Add `plc_symbol` to `PAGE_COLUMNS` in `crates/recipe-db/tests/storage/contract/recipe_reads/parameter_reads.rs`. The count goes from 9 to 10.
  - Red test: the parameter query of a draft and of an approved version gives the stored symbol.
  - Check: `cargo test -p recipe-db --all-features --locked parameter_reads`.
- [ ] 5.5 (recipe-db) [sonnet] Add one `IS DISTINCT FROM` term for `plc_symbol` to the definition sum of `diff_reads.rs`.
  - Red test: two versions that differ only in the symbol give one changed parameter.
  - Check: `cargo test -p recipe-db --all-features --locked diff_reads`.

## 6. Use cases

- [x] 6.1 (recipe-app) [sonnet] Add the field `plc_symbol` to the requests of `AddParameter` and `UpdateParameterDefinition`. An empty text means no symbol.
  - Red test: the scenarios of the specs "PLC symbol of a parameter" and "Unique PLC symbol in a version".
  - Red test: the scenarios of the spec "Change of the PLC symbol in a draft".
  - The scenario "Symbol without an address on S7_300 in OPC UA" proves that I5 does not read the mode.
  - Check: `cargo test -p recipe-app --all-features --locked add_parameter` and `cargo test -p recipe-app --all-features --locked update_definition`.
- [x] 6.2 (recipe-app) [sonnet] Add the key `plc_symbol` to `columns` of `audit/diff.rs` and to the full row of a parameter.
  - Red test: the four scenarios of the spec "PLC symbol in the audit state of a parameter".
  - `parameter_image.rs` writes `plc_symbol` null for a parameter without a symbol, as `to_jsonb(p)` does. Update the image fixtures of the audit tests of `recipe-app`.
  - Add a test in `recipe-db` that compares the database image and the in-memory image of one parameter, with and without a symbol.
  - Check: `cargo test -p recipe-app --all-features --locked audit` and `cargo test -p recipe-db --all-features --locked audit`.
- [x] 6.3 (recipe-app) [sonnet] Keep the symbol in `CreateVersion` and `RebindTypeRevision`.
  - Red test: the scenario "Rebind keeps the symbol" and the scenario "Copy keeps the PLC symbol".
  - Check: `cargo test -p recipe-app --all-features --locked rebind` and `cargo test -p recipe-app --all-features --locked create_version`.
- [ ] 6.4 (recipe-app) [sonnet] Give the symbol in the approval preview and in the parameter queries.
  - Red test: the preview of a draft with a changed symbol holds the old and the new text.
  - Check: `cargo test -p recipe-app --all-features --locked approval_preview`.
- [x] 6.5 (recipe-app) [sonnet] Add the schema version to `ExportPlcConnection`. The v1 call refuses a record in a new mode with `E-PLT-056` before the audit insert.
  - The check runs in `crates/recipe-app/src/export/plc_connection.rs` after the read of the record and its `E-PLT-027`, and before `cipher.open`. Update the order in the doc comment of the use case.
  - Red test: a v1 read of an `S7_1500` record with `OpcUa` gives `E-PLT-056` and writes no audit entry. A v2 read writes one entry with the schema version `"2"`.
  - Red test of the order: a v1 read of that record with a ciphertext of another key gives `E-PLT-056`, not `E-WEB-014`.
  - Check: `cargo test -p recipe-app --all-features --locked plc_connection`.

- [x] 6.6 (recipe-app) [sonnet] Apply the password plan of D1 by the mode in `SetPlcConnection` and `GetPlcConnectionForm`. An S7 record in `OpcUa` keeps, replaces, and clears its password.
  - Red test: the scenario "Change of an S7 record from OPC UA to S7 comm". An empty password field of an `OpcUa` record of `S7_1500` keeps the stored password.
  - Make each test that task 2.9 recorded green again.
  - Change the comment of `crates/recipe-app/src/plant/set_plc_connection.rs` that says that an S7 record has no plan. The new text names the plan `Clear` of the modes without credentials.
  - Check: `cargo test -p recipe-app --all-features --locked set_plc_connection`.

## 7. Export schemas and golden files

- [x] 7.1 (recipe-export) [sonnet] Add the optional property `plc_symbol` with the pattern and `maxLength` of D4 to `export-v1.schema.json` and `export-v2.schema.json`.
  - Name `plc_symbol` as an exception in the `description` of each file, which says that a new field needs a new `schema_version` (D7).
  - Red test: a document with a symbol passes both files. A document with `plc_symbol` null fails. The test fails before the property exists.
  - Check: `cargo test -p recipe-export --all-features --locked schema`.
- [ ] 7.2 (recipe-export) [sonnet] Write the field in `document.rs` and add golden files of a v1 and a v2 document with a symbol.
  - Red test: the new golden files fail before the writer change. Every existing golden file stays byte for byte equal.
  - Check: `cargo test -p recipe-export --all-features --locked golden`.
- [x] 7.3 (e2e, deploy/ci) [sonnet] Add `plc_symbol` to the two hash rebuilders that copy a list of fields (D11).
  - `e2e/compose/support/jcs.ts`: add `plc_symbol` to `PARAMETER_FIELDS`. The function `pick` copies a field only when it is present.
  - `deploy/ci/upgrade_smoke.py`: copy `plc_symbol` only when the row has it. Keep `row[key]` for the other fields.
  - `check_export` also compares the body with `fixture_body()`. The case with a symbol therefore needs a fixture body with the symbol.
  - Red test: `e2e/tests/jcs.spec.ts` and `deploy/ci/test_upgrade_checks.py` each get a case with a symbol and a case without one. The case with a symbol fails before the change.
  - Check: `python3 -I -B deploy/ci/test_upgrade_checks.py` and `cd e2e && npm ci && npm test -- jcs`, with `E2E_PASSWORD` exported.

## 8. Web

- [ ] 8.1 (recipe-web) [sonnet] Map `E-PLT-055`, `E-PLT-056`, and `E-RCP-059` to their status, their fragment, and their field. Add their messages to both `.ftl` bundles.
  - `DuplicatePlcSymbol` gets the field `plc_symbol` in `pages/parameters/reply.rs`, as `DuplicateTag` gets `tag`.
  - Add `plc_symbol` to `INPUT_FIELDS` in `crates/recipe-web/src/error/view.rs`. The count goes from 46 to 47. Add the field label `field-plc-symbol` to both `.ftl` bundles.
  - Red test: the error mapping tests of the three codes fail before the mapping.
  - Check: `cargo test -p recipe-web --all-features --locked error`.
- [ ] 8.2 (recipe-web) [sonnet] Add the route `GET /export/v2/machines/{code}/connection` to `pages/export_api.rs`. Write the v2 body of D8 in `connection.rs`.
  - Red test: the scenarios of the specs "Connection document v2" and "Record in a new mode on the connection route v1".
  - The tests of the guard, of the read-only mode, and of `document_leak_tests.rs` cover the v2 route too.
  - Check: `cargo test -p recipe-web --all-features --locked export_api`.
- [ ] 8.3 (recipe-web) [sonnet] Add the field `plc_symbol` to the form of a new parameter and to the edit form. Change the request parsers, the templates, and both `.ftl` bundles.
  - Add `plc_symbol` to `PARAMETER_KEYS` in `crates/recipe-web/src/pages/parameters/fields.rs`. The count goes from 10 to 11.
  - In `pages/parameters/definition.rs`, add the field, a parser next to `fn s7_address`, and the field to `check()`.
  - Add the field to `templates/parameter-form.html` next to `field-s7-address`.
  - Red test: the scenarios "Symbol field on a TwinCAT machine", "Symbol field on an S7-300 machine", and "Duplicate symbol in the edit form".
  - Check: `cargo test -p recipe-web --all-features --locked parameters`.
- [ ] 8.4 (recipe-web) [sonnet] Show the symbol in the parameter summary and in the parameter table of a version. Also show it in the rows of the diff page and the approval preview.
  - Add the symbol to `templates/parameter-summary.html` next to `field-s7-address`.
  - Update `en-approval.ftl` and `pl-approval.ftl`.
  - Red test: the spec "PLC symbol on the diff page and the approval preview".
  - Red test: the scenario "Symbol in the parameter table of an approved version".
  - Check: `cargo test -p recipe-web --all-features --locked versions`.
- [ ] 8.5 (recipe-web) [sonnet] Add `plc_symbol` and the address of `RestApi` to `xss_coverage_tests/registry.rs`.
  - Red test: the registry test lists every text field of the forms and fails before the two fields join it.
  - Check: `cargo test -p recipe-web --all-features --locked xss`.
- [ ] 8.6 (recipe-web) [sonnet] Show the mode list and the fields of each mode in `machine-connection.html`. Show the mode on the machine page. Add the texts of the modes to both `.ftl` bundles.
  - The block `form` of `machine-connection.html` is also the out-of-band form of an error answer.
  - `machine-connection-saved.html` holds only the toast and the empty error panel. It needs no mode. `i18n/connection_texts_tests.rs` reads it with the form, so run that test.
  - Red test: the scenarios of the spec "Mode field of the connection form". The form of `S7_300` holds the mode list.
  - Red test of HTTP: `POST /machines/M8/connection` with `RestApi` and `https://adapter:secret@10.0.0.8/api` gives `422 E-PLT-055`.
  - The whole body of the answer holds no `adapter:secret`. The field `address` of the out-of-band form is empty (owner decision 16, ADR-0230).
  - Each other field of the form keeps its sent value (ADR-0041).
  - The same test covers a query and a fragment in the address.
  - Check: `cargo test -p recipe-web --all-features --locked connection`.
- [ ] 8.7 (recipe-web) [mechanical] Check the adapter conformance fixtures against the new schema files. Add one fixture of a version with a symbol.
  - Do not change `examples/dev_server.rs`. Its test `the_server_seeds_the_machine_m12_and_no_other_machine` requires one machine, and no browser task needs more seed data.
  - Red test: none, because the task copies fixture data.
  - Check: `cargo test -p recipe-web --all-features --locked --test adapter_conformance`.

## 9. Operations and guides

- [ ] 9.1 (recipe-db) [sonnet] Add the query of the counts `driver_records` and `symbol_parameters` to `docs/ops/runbook.md`, section "Roll back on the newer schema". Keep it apart from the other count queries.
  - Owner decision 11: add the heading `##### Counts of a rollback to 0.9.0` after the list of ADR-0229. Below it, write a list with these steps:
    1. Stop each adapter.
    2. Run `docker compose rm -s -f app`.
    3. Run the query of the two counts.
    4. Write the two results into the change log of the site.
    5. If both counts are 0, start the image 0.9.0 with the steps below the list.
    6. If a count is not 0, roll forward or restore the `_premigrate` set.
  - The new list does not ask for the three counts of ADR-0229. The current list keeps its scope "for a rollback from 0.9.0 to 0.8.0".
  - `rollback_query.rs` reads the first SQL block after `#### Roll back on the newer schema`. The new heading keeps that block first, so the existing test does not change.
  - Add a test in `crates/recipe-db/tests/storage/rollback_query.rs` that reads the first SQL block after the new heading and runs it.
  - Red test: the result has the two columns `driver_records` and `symbol_parameters`. The test fails before the block exists.
  - Red test: with one `S7_1500` record in `OpcUa` and one symbol, the query gives `driver_records` 1 and `symbol_parameters` 1.
  - Check: `cargo test -p recipe-db --all-features --locked rollback_query`.
- [x] 9.2 (docs/user) [sonnet] Name the field `plc_symbol` in five guides: `how-to-edit-a-parameter-in-a-draft.md`, `how-to-compare-two-versions.md`, and `how-to-approve-a-version.md`.
  - The other two guides are `reference-export-format.md` and `how-to-check-an-export-document.md`. The second says that a missing `plc_symbol` stays missing in the hashed body.
  - Run this task after task 1.8. The rebuild of `how-to-check-an-export-document.md` follows `api.md` §6.1.
  - Red test: none, because the task writes no code.
  - Check: the `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.

- [x] 9.3 (docs/ops) [sonnet] Add the v2 connection route, the modes, and the duty to read `plc_symbol` to `docs/ops/transfer-client.md`.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '/export/v2/machines/' docs/ops/transfer-client.md` gives at least 1. The `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.

## 10. Browser tests

- [ ] 10.1 (e2e) [sonnet] Add the mode cases to `e2e/tests/connection.spec.ts`: an `S7_1500` record with `OpcUa`, a `RestApi` record, and a field of another mode.
  - The cases include an `S7_300` record with `OpcUa`.
  - Red test: the first run fails at the missing mode list, before task 8.6. Record the failed run in the task. Task 8.6 makes it pass.
  - Check: `cd e2e && npm ci && npm test -- connection`, with `E2E_PASSWORD` exported.
- [ ] 10.2 (e2e) [sonnet] Add a parameter flow with a symbol to `e2e/tests/version-pages.spec.ts`. The flow covers add, duplicate refusal, and the symbol in the table of the version.
  - Red test: the first run fails at the missing field `plc_symbol`, before task 8.3. Record the failed run in the task. Tasks 8.3 and 8.4 make it pass.
  - Check: `cd e2e && npm ci && npm test -- version-pages`, with `E2E_PASSWORD` exported.

## 11. Checks of the whole change

- [ ] 11.1 (workspace, e2e) [mechanical] Run the local checks of `CONTRIBUTING.md`.
  - Red test: none, because the task writes no code.
  - Check: `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --all-features --locked`, `cargo fmt --all --check`, `cargo deny check`, and `cargo llvm-cov --workspace` with the gate of 80 % per crate.
  - Check: the `ste-lint.py` command of `CLAUDE.md` and `openspec validate plc-comm-driver --strict`.
  - Check: `cd e2e && npm ci && npm test`, with `E2E_PASSWORD` exported.
- [ ] 11.2 (docs/adr) [mechanical] Set the status of ADR-0230, ADR-0231, ADR-0232, and ADR-0233 to "Accepted" after the code review.
  - Red test: none, because the task writes no code.
  - Check: `grep -c '^Status: Accepted' docs/adr/023[0123]-*.md` gives 1 for each file.

## Workflow follow-up

- Run `code-review` (Opus, and Codex in parallel) after group 10, and resolve every CRITICAL, HIGH, and MEDIUM finding.
- Archive with `openspec-archive-change` after `cargo test` and `openspec validate` pass.
