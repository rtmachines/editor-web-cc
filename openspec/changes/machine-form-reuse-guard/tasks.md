# Tasks

The plan merges as its own docs pull request before the implementation. Each task leaves the workspace compiling and passes the three commands of `openspec/config.yaml` `operations.apply`. When a task changes a signature, it also updates every caller in the other crates. The groups run in the order of their numbers.

- Tasks 4.2, 5.2, 6.2, and 7.2 each change `crates/recipe-web/templates/machine.html`. Run them one after the other.
- Tasks 8.4 and 8.6 each change `crates/recipe-web/templates/unit.html`. Run them one after the other.
- Between a command task and its render task, the real page can send a form without `machine_id`. The browser suite runs only in task 15.1.
- Shared test tables also post to these routes: `COMMANDS` of `pages/plant_security_tests.rs`, `pages/plant_xss_tests.rs`, and `pages/plant_sweep_tests.rs`. Each command task updates its rows there and in `test_world.rs` or `test_kit.rs`.
- `pages/recipe_sweep_tests.rs`, `pages/recipe_xss_tests.rs`, and `pages/xss_coverage_tests/registry.rs` post to `POST /recipes`. Task 10.2 updates them.

## 1. Status of the decision

- [ ] 1.1 (docs/adr) [mechanical] After the owner approves this file, set the Status of ADR-0239 to "Accepted" and keep its amend note. Change its row in `docs/adr/README.md` the same way. Check: `openspec validate machine-form-reuse-guard --strict` passes, and ste-lint reports 0 hard violations on `docs/adr/`.

## 2. Error code

- [ ] 2.1 (recipe-domain, recipe-web, recipe-server) Write failing tests in `src/error_codes/tests.rs` and `src/plant/error/tests.rs` of `recipe-domain` for `PlantError::MachineFormMismatch { code }` with `E-PLT-059` and status 409. Then add the row below to `reliability.md` §1.2. Then add the variant, its row in `src/error_codes.rs`, and the sample in `crates/recipe-server/tests/error_registry/plant.rs`. Add the arm in `data_fields` of `recipe-web/src/error/plant.rs`, the status 409 in `src/error/status.rs`, and the text `error-E-PLT-059` in `i18n/pl.ftl` and `i18n/en.ftl` (`design.md` D5). Check: `cargo test --workspace --all-features --locked`.
  Row: `| E-PLT-059 | PlantError::MachineFormMismatch { code } | 409 | This form is for a different machine. Reload the page of machine {code} and enter the change again. |` (put each of the first two cells in backticks).

## 3. Shared parser of the web layer

- [ ] 3.1 (recipe-web) Write failing unit tests for one free function in `src/pages/form_fields.rs`. A missing text and the text `abc` each give `WebError::BadRequest` for `machine_id` with the reason reload. A hyphenated UUID gives its `MachineId`. Then move the body of `ConnectionRequest::machine` (`src/pages/machines/connection_request.rs`) into that function. Let `ConnectionRequest::machine` call it. Check: `cargo test -p recipe-web connection`.

## 4. Rename of a machine

- [ ] 4.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/rename_machine/tests.rs`: the id of another machine gives `E-PLT-059`. The name does not change, and the audit log gets no entry. An unknown code still gives `E-WEB-005`.
  - `recipe-web` `src/pages/machines/commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`. The name does not change.
  - Then add the function of `design.md` D3 to `src/plant/resolve.rs`, with unit tests for its three results. Add `machine: MachineId` to `RenameMachineInput`, and call the function in place of `live_machine_id`.
  - Add `machine_id: Option<String>` with `#[serde(default)]` to `NameFields`. Parse it with the function of task 3.1 after the form body, and pass it into the input.
  - Update every caller of the input: `recipe-app/src/memory/fixtures/scenarios.rs` and the `recipe-db` tests (`tests/storage/atomic/plant.rs`, `tests/storage/race/order.rs`, `tests/storage/rollback_query.rs`).
  - Add `machine_id` with the id of the seeded machine to every `recipe-web` test body of `POST /machines/{code}/rename`. Find them with `grep -rlnE 'machines/[^/"]*/rename' crates/recipe-web/src`. The unit and recipe rename routes keep their bodies.
  - Check: `cargo test --workspace --all-features --locked`.
- [ ] 4.2 (recipe-web) Write failing template tests. Three rename forms each hold the hidden field `machine_id` with the id of the machine. These are the form of `GET /machines/{code}`, the saved form of an HTMX rename, and the refused form of an empty name. Then give `RenameForm` the id. Render it in the block `rename_form` of `templates/machine.html`. `page.rs` passes the id of the shown machine, and `renamed` passes `RenameMachineOutput.machine`. Check: `cargo test -p recipe-web machine`.

## 5. Data block number

- [ ] 5.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/set_machine_data_block/tests.rs`: the id of another machine gives `E-PLT-059`, also with a number above the range of the platform. The number and the copy in the connection record do not change. The audit log gets no entry.
  - `recipe-web` `src/pages/machines/data_block_commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`.
  - Then add `machine: MachineId` to `SetMachineDataBlockInput`. Call the function of task 4.1 in `checked_number` before `check_data_block`.
  - Add `machine_id` to `DataBlockFields`, parse it with the function of task 3.1, and pass it into the input. Update the callers in `scenarios.rs` and in the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/data-block`. Find them with `grep -rlnE '/data-block"' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [ ] 5.2 (recipe-web) Write failing template tests. Three data block forms each hold the hidden field `machine_id`. These are the form of the page, the saved form, and the refused form of the number `abc`. Then give `DataBlockForm` the id and render it in the block `data_block_form`. The saved form takes `SetMachineDataBlockOutput.machine`. Check: `cargo test -p recipe-web data_block`.

## 6. STRING encoding

- [ ] 6.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/set_machine_string_encoding/tests.rs`: the id of another machine gives `E-PLT-059`, also with `Utf8` on an S7 platform. The encoding does not change, and the audit log gets no entry.
  - `recipe-web` `src/pages/machines/machine_string_encoding_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`.
  - Then add `machine: MachineId` to `SetMachineStringEncodingInput`. Call the function of task 4.1 in `checked_machine` before `check_string_encoding`.
  - Add `machine_id` to `StringEncodingFields`, parse it with the function of task 3.1, and pass it into the input. Update the callers in `scenarios.rs` and in `recipe-db` (`tests/storage/race/encoding_change.rs` and the other users).
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/string-encoding`. Find them with `grep -rlnE '/string-encoding"' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [ ] 6.2 (recipe-web) Write failing template tests. Three STRING encoding forms each hold the hidden field `machine_id`. These are the form of the page, the saved form, and the refused form of the encoding `Ascii`. Then give `StringEncodingForm` the id and render it in the block `string_encoding_form`. The empty out-of-band form of ADR-0202 (p) needs no field. Check: `cargo test -p recipe-web string_encoding`.

## 7. Archive of a machine

- [ ] 7.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/archive_machine/tests.rs`: the id of another machine gives `E-PLT-059`. The machine stays live, and the audit log gets no entry.
  - `recipe-web` `src/pages/machines/commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`. The machine stays live.
  - `recipe-web`: a role without `MachineManage` and without `machine_id` gets `403 E-WEB-002`, not `422` (ADR-0239 (c)).
  - Then add `machine: MachineId` to `ArchiveMachineInput` and call the function of task 4.1 in place of `live_machine_id`.
  - Add one struct with `csrf_token` and `machine_id` to `src/pages/form_fields.rs` (`design.md` D1). The machine archive route reads it in place of `TokenFields`.
  - The route calls `authorize` with `Operation::ArchiveMachine` before it reads the body, as `data_block_commands.rs` does.
  - Update the callers in `scenarios.rs`, `archive_machine/link_tests.rs`, and the `recipe-db` tests (`tests/storage/atomic/archive_machine_link.rs` and the other users).
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/archive`. Find them with `grep -rlnE 'machines/[^/"]*/archive' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [ ] 7.2 (recipe-web) Write a failing template test. The archive form of the machine page holds the hidden field `machine_id` with the id of the machine. Then add the macro `danger_machine` to `templates/components/danger.html` (`design.md` D2). Call it in `templates/machine.html` in place of `danger`. The macro `danger` and `templates/test/danger.html` do not change. Check: `cargo test -p recipe-web machine`.

## 8. Units

- [ ] 8.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/add_unit/tests.rs`: the id of another machine gives `E-PLT-059`, also with a segment that exists. No unit is added, and the audit log gets no entry.
  - `recipe-web` `src/pages/units/add_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`.
  - Then add `machine: MachineId` to `AddUnitInput` and call the function of task 4.1 in place of `live_machine_id`.
  - Add `machine_id` to `AddFields`, parse it with the function of task 3.1, and pass it into the input. Update the callers in `scenarios.rs` and in the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/units`. Find them with `grep -rlnE 'machines/[^/"]*/units"' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [ ] 8.2 (recipe-web) Write failing template tests. The add form of a unit holds the hidden field `machine_id` with the id of the machine. This applies to the form page, the form fragment, the refused form, and the out-of-band form of `unit-added.html`. Then render the field in `templates/unit-form.html`. The view takes the id from `UnitForm.machine`. Check: `cargo test -p recipe-web units`.
- [ ] 8.3 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/rename_unit/tests.rs`: the id of another machine gives `E-PLT-059` for the unit `U1`. The name does not change, and the audit log gets no entry.
  - `recipe-web` `src/pages/units/commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id` of the rename route.
  - Then add `machine: MachineId` to `RenameUnitInput` and call the function of task 4.1 in place of `live_machine_id`.
  - Add `machine_id` to `NameFields` of `src/pages/units/commands.rs`, parse it with the function of task 3.1, and pass it into the input. Update the callers in `scenarios.rs` and in the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/units/{path}/rename`. Find them with `grep -rlnE 'units/[^"]*/rename' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [ ] 8.4 (recipe-web) Write failing template tests. Three unit rename forms each hold the hidden field `machine_id`. These are the form of the unit page, the saved form of an HTMX rename, and the refused form of an empty name. Then give `RenameForm` of `src/pages/units/commands.rs` the id and render it in `templates/unit.html`. The rename route keeps the output of `unit_form` and passes `UnitForm.machine`. Check: `cargo test -p recipe-web units`.
- [ ] 8.5 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/archive_unit/tests.rs`: the id of another machine gives `E-PLT-059`. The unit and its sub-units stay live, and the audit log gets no entry.
  - `recipe-web` `src/pages/units/commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id` of the archive route.
  - `recipe-web`: a role without `UnitManage` and without `machine_id` gets `403 E-WEB-002`, not `422` (ADR-0239 (c)).
  - Then add `machine: MachineId` to `ArchiveUnitInput` and call the function of task 4.1 in place of `live_machine_id`.
  - The unit archive route calls `authorize` with `Operation::ArchiveUnit` first. Then it reads the struct of task 7.1 in place of `TokenFields`.
  - Update the callers in `scenarios.rs` and in the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/units/{path}/archive`. Find them with `grep -rlnE 'units/[^"]*/archive' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [ ] 8.6 (recipe-web) Write a failing template test. The archive form of the unit page holds the hidden field `machine_id` with the id of the machine. Then call the macro `danger_machine` of task 7.2 in `templates/unit.html` in place of `danger`. Check: `cargo test -p recipe-web units`.

## 9. UDT types

- [ ] 9.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/define_udt/tests.rs`: the id of another machine gives `E-PLT-059` for a new type and for a revision. No type changes, and the audit log gets no entry.
  - `recipe-web` `src/pages/types/form_rows_tests.rs`: the reader of pairs accepts the key `machine_id` once and refuses a second one (ADR-0039).
  - `recipe-web` `src/pages/types/define_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`, also with `add=1`.
  - Then add `machine: MachineId` to `DefineUdtInput` and call the function of task 4.1 in place of `live_machine_id`.
  - Let `src/pages/types/form_rows.rs` read `machine_id`. `run` of `src/pages/types/define.rs` parses it with the function of task 3.1 and passes it into the input.
  - Update the callers in `scenarios.rs`, `define_udt/name_tests.rs`, `define_udt/tests/*.rs`, and the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of the two UDT routes. Find them with `grep -rlnE '/types(/[^/"]*/revisions)?"' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [ ] 9.2 (recipe-web) Write failing template tests. The UDT form holds the hidden field `machine_id` with the id of the machine. This applies to the new form, the revision form, the answer of `add=1`, and the refused form. Then render the field in `templates/udt-form.html`. The view takes the id from `UdtForm.machine`. Check: `cargo test -p recipe-web types`.

## 10. Form of a new recipe

- [ ] 10.1 (recipe-domain, recipe-app, recipe-web, recipe-server) Write failing tests in `src/error_codes/tests.rs` and `src/plant/error/tests.rs` of `recipe-domain`. `PlantError::MachineNotFound` has no field and keeps `E-PLT-019` and status 404 (`design.md` D8).
  - Then change the row of `E-PLT-019` in `reliability.md` §1.2 to the row below. In the paragraph about `E-PLT-019` there, change `machine_code` to `machine_id`.
  - Change the variant, its row in `src/error_codes.rs`, and the sample in `crates/recipe-server/tests/error_registry/plant.rs`.
  - Change the arm in `data_fields` of `recipe-web/src/error/plant.rs` and the text `error-E-PLT-019` in `i18n/pl.ftl` and `i18n/en.ftl`.
  - `live_machine_of_field` of `CreateRecipe` returns the variant without a field. Update its tests.
  - Check: `cargo test --workspace --all-features --locked`.
  Row: `| E-PLT-019 | PlantError::MachineNotFound | 404 | The selected machine does not exist. Reload the page and select a machine again. |` (put each of the first two cells in backticks).
- [ ] 10.2 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/recipe/create_recipe/tests.rs`: an id of no machine gives `E-PLT-019`. The id of an archived machine gives `E-PLT-010` with the code of that machine.
  - The same test covers a new live machine with the code of the archived machine. No recipe and no audit entry appear.
  - `recipe-web` `src/pages/recipes/post_error_tests.rs`: a body with `machine_code` gets `422 E-WEB-008` with one line and no out-of-band form (ADR-0138).
  - The same file: an empty `machine_id` and `machine_id=abc` each get a line `E-WEB-008` under the select. No recipe appears.
  - Then replace `machine_code` of `CreateRecipeInput` with `machine: MachineId`. Remove `live_machine_of_field`. Lock the machine of the id as `design.md` D7 says.
  - Replace `machine_code` of `CreateFields` with `machine_id` and keep `deny_unknown_fields`. Map `MachineNotFound` and `MachineArchived` to the line of `machine_id`.
  - Update the callers: `scenarios.rs`, `src/test_support/recipes/approval.rs`, `platform_range_world.rs`, and the `recipe-db` tests.
  - The `recipe-db` tests are `tests/storage/atomic/recipe.rs`, `race/encoding_change.rs`, `rollback_query.rs`, `scenario/scene.rs`, and `stored_rules.rs`.
  - Replace `machine_code` with `machine_id` in every `recipe-web` test body of `POST /recipes`. Find them with `grep -rln 'machine_code' crates/recipe-web/src`. The adapter and export files keep their `machine_code`.
  - Check: `cargo test --workspace --all-features --locked`.
- [ ] 10.3 (recipe-web) Write failing template tests. Each option of the select of `GET /recipes/new` has the id of a live machine as its value. It shows the code and the name. The refused form selects the sent id, and its summary line links to `#machine_id`. Then change `NewRecipeForm` and `templates/recipe-new.html` (`design.md` D7). Check: `cargo test -p recipe-web recipes`.

## 11. Storage tests

- [ ] 11.1 (recipe-db) Write a test in `tests/storage/atomic/plant.rs`. It archives `M1` and creates a new `M1` on the same platform. Then it runs `RenameMachine`, `SetMachineDataBlock`, `SetMachineStringEncoding`, and `ArchiveMachine` with the id of the old `M1`. Each run gives `E-PLT-059`. The row of the new `M1`, its connection record, and the audit chain do not change. Prove the red step: the test fails when the function of task 4.1 skips the compare. Check: `cargo test -p recipe-db --test storage plant`.
- [ ] 11.2 (recipe-db) Write a second test in the same file. The new `M1` has the units `U1` and `U1.2` and the type `ST_Zone`. Then it runs `AddUnit`, `RenameUnit`, `ArchiveUnit`, and both modes of `DefineUdt` with the id of the old `M1`. Each run gives `E-PLT-059`. No unit, no type, and no audit entry changes. Check: `cargo test -p recipe-db --test storage plant`.
- [ ] 11.3 (recipe-db) Write a test in `tests/storage/atomic/recipe.rs`. It archives `M1` and creates a new `M1`. `CreateRecipe` with the id of the old `M1` gives `E-PLT-010`. The new `M1` gets no recipe, and the audit chain does not change. `CreateRecipe` with the id of the new `M1` creates the recipe on it. Check: `cargo test -p recipe-db --test storage recipe`.

## 12. Refused form after a reuse of the code

- [ ] 12.1 (recipe-web) Write failing route tests in a new file `src/pages/machines/machine_form_reuse_tests.rs`, in the pattern of `connection_reuse_tests.rs`.
  - Send a valid old form and an old form with a field fault of the web layer. The faults are an empty name, the number `abc`, and the encoding `Ascii`.
  - Send each form with and without `HX-Request`. Each answer is `409 E-PLT-059` and holds no form of the new machine and no value of it.
  - The HTMX answer has `HX-Retarget: #error-panel`, and the other answer is the error page.
  - Then add the compare of `design.md` D4 to the refusal path of the rename, data block, and STRING encoding routes. Check: `cargo test -p recipe-web machine_form_reuse`.
- [ ] 12.2 (recipe-web) Write failing route tests in a new file `src/pages/units/unit_form_reuse_tests.rs`. Send an old add form with the segment `x` and an old rename form with an empty name. Each answer is `409 E-PLT-059` and holds no unit form. Then compare `UnitForm.machine` with the sent id after the parse of `machine_id` in the add route and the rename route. Check: `cargo test -p recipe-web unit_form_reuse`.
- [ ] 12.3 (recipe-web) Write failing route tests in a new file `src/pages/types/udt_form_reuse_tests.rs`. Send an old UDT form with `add=1` and an old form with a bad member type, for a new type and a revision. Each answer is `409 E-PLT-059` and holds no UDT form. Then compare `UdtForm.machine` with the sent id after the parse of `machine_id` in `run`. Check: `cargo test -p recipe-web udt_form_reuse`.

## 13. Clients outside the workspace

- [ ] 13.1 (e2e) First show the red step: `cd e2e && npm test -- --grep udt` fails, because the seed requests get `422`. Then write a helper in `e2e/tests/support/` that reads `machine_id` from the page of a machine. Then add `machine_id` to each direct request to the routes of ADR-0239: `support/seed.ts`, `support/pages.ts`, and `udt-form.spec.ts`. Find them with `grep -rnE "post\([^)]*machines/" e2e/tests`. Also replace `machine_code` with `machine_id` in each `POST /recipes` of `support/seed.ts`, `support/pages.ts`, `version-pages.spec.ts`, and `machine-link.spec.ts`. Check: `cd e2e && npx playwright test --list` loads every spec. Task 15.1 runs the suite.
- [ ] 13.2 (deploy/ci) Write a failing test in `deploy/ci/test_load_seed.py`: the body of `POST /machines/M9000001/types` holds the `machine_id` of the form page. Then let `load_client.py` `form` keep `machine_id` of the selected form, as it keeps the CSRF token. `load_seed.py` sends it. `create_draft` also sends `machine_id` of the machine in place of `machine_code`, and its test checks the body. Check: `python3 -I -B deploy/ci/test_load_seed.py` and `bash deploy/ci/check.sh`.

## 14. Release notes

- [ ] 14.1 (CHANGELOG.md) [mechanical] Add three entries under `## [Unreleased]`. Do not change the section `[0.10.1]`.
  - Under `### Security`: a form under `/machines/{code}` whose `machine_id` names another machine gets `409 E-PLT-059` (`ADR-0239`). Name the rename, archive, data block, and STRING encoding forms, the unit forms, and the UDT form. The form of a new recipe names its machine by the id.
  - Under `### Changed`: these forms without `machine_id` get `422 E-WEB-008`, and the person reloads the page (`ADR-0239` (c)).
  - Under `### Changed`: `POST /recipes` takes `machine_id` in place of `machine_code`. A body with `machine_code` gets `422 E-WEB-008` (`ADR-0239` (i), (j)).
  - Check: ste-lint reports 0 hard violations on `CHANGELOG.md`.

## 15. Gates

- [ ] 15.1 (workspace) Run every CI gate and show the output of each command.
  - Every command of the section "Local checks" of `CONTRIBUTING.md`. These include `cargo fmt --all --check`, `cargo clippy`, `cargo test --workspace --all-features --locked`, both modes of `deploy/ci/rust-tests.sh`, `cargo doc` with `RUSTDOCFLAGS="-D warnings"`, `cargo deny --locked check`, and `deploy/ci/allocator_rule.py`.
  - The coverage gate of `ci.yml`: `tools/coverage-gate.py` on the report of `cargo llvm-cov`, 80 % lines per crate.
  - The ste-lint command of `CLAUDE.md` on the scope of ADR-0023 and ADR-0135.
  - `openspec validate --all --strict` and `bash deploy/ci/check.sh`.
  - The browser suite: `cd e2e && npm ci && E2E_PASSWORD=<12 to 128 characters> npm test`.
