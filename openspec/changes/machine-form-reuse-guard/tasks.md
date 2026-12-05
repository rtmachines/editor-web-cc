# Tasks

The plan merges as its own docs pull request before the implementation. Each task leaves the workspace compiling and passes the three commands of `openspec/config.yaml` `operations.apply`. One exception has the approval of the owner (2026-12-05): after task 10.2, the tests of `recipe-db` compile again only after task 10.3. When a task changes a signature, it also updates every caller in the other crates. The groups run in the order of their numbers.

- Tasks 4.3, 5.2, 6.2, and 7.2 each change `crates/recipe-web/templates/machine.html`. Run them one after the other.
- Tasks 8.4 and 8.6 each change `crates/recipe-web/templates/unit.html`. Run them one after the other.
- Task 10.2 leaves the tests of `recipe-db` without a build. Task 10.3 runs right after it and restores the build of the workspace.
- Between a command task and its render task, the real page can send a form without `machine_id`. The browser suites run only in task 15.1.
- These shared test tables post to the routes of ADR-0239. Each command task updates its rows in them:
  - `COMMANDS` of `crates/recipe-web/src/pages/plant_security_tests.rs`, `crates/recipe-web/src/pages/plant_xss_tests.rs`, and `crates/recipe-web/src/pages/plant_sweep_tests.rs`.
  - `crates/recipe-web/src/pages/machines/test_world.rs`, `crates/recipe-web/src/pages/units/test_world.rs`, and `crates/recipe-web/src/pages/types/test_kit.rs`.
  - For `POST /recipes`: `crates/recipe-web/src/pages/recipe_sweep_tests.rs` and `crates/recipe-web/src/pages/recipe_xss_tests.rs`.
- The guard test of `crates/recipe-web/src/pages/xss_coverage_tests/` needs a row for each deserialized field. Each task that adds a field to a `Deserialize` struct adds its row to `registry.rs`. The UDT reader of pairs gets no row (`design.md` D1).

## 1. Status of the decision

- [x] 1.1 (docs/adr) [mechanical] After the owner approves this file, set the Status of ADR-0239 to "Accepted". Keep its amend notes of ADR-0235, ADR-0168, and ADR-0037. Change its row in `docs/adr/README.md` the same way. Check: `openspec validate machine-form-reuse-guard --strict` passes, and ste-lint reports 0 hard violations on `docs/adr/`.

## 2. Error code

- [x] 2.1 (recipe-domain, recipe-web, recipe-server) Write the failing tests first.
  - `recipe-domain` `src/error_codes/tests.rs` and `src/plant/error/tests.rs`: `PlantError::MachineFormMismatch { code }` has `E-PLT-059` and status 409.
  - `recipe-web` `src/pages/draft_reply/refusal_tests.rs`: `domain_line` returns `None` for `MachineFormMismatch` (`design.md` D4).
  - Then add the row below to `reliability.md` §1.2. Then add the variant, its row in `src/error_codes.rs`, and the sample in `crates/recipe-server/tests/error_registry/plant.rs`.
  - Add the arm in `data_fields` of `recipe-web/src/error/plant.rs` and the status 409 in `src/error/status.rs`. Add the text `error-E-PLT-059` to `i18n/pl.ftl` and `i18n/en.ftl` (`design.md` D5).
  - Let `domain_line` of `src/pages/draft_reply.rs` return `None` for the new variant.
  - Check: `cargo test --workspace --all-features --locked`.
  Row: `| E-PLT-059 | PlantError::MachineFormMismatch { code } | 409 | This form is for a different machine. Reload the page of machine {code} and enter the change again. |` (put each of the first two cells in backticks).

## 3. Shared parts

- [x] 3.1 (recipe-web) Write failing unit tests for one free function in `src/pages/form_fields.rs`. A missing text and the text `abc` each give `WebError::BadRequest` for `machine_id` with the reason reload. A hyphenated UUID gives its `MachineId`. The line of the error has the label `field-machine-id` and no link, and `has_input("machine_id")` is false (ADR-0239 (n)). Then move the body of `ConnectionRequest::machine` (`src/pages/machines/connection_request.rs`) into that function. Let `ConnectionRequest::machine` call it. Move the cover `PLC_MACHINE_ID` of `xss_coverage_tests/registry.rs` to a `Parsed` cover of the new function. Check: `cargo test -p recipe-web connection` and `cargo test -p recipe-web xss_coverage`.
- [x] 3.2 (recipe-app) Write a failing test in `src/memory/core/tests.rs`. A hook of the memory store runs at a chosen trigger. The trigger is a chosen read of a machine by code, or the commit of a chosen unit of work. It archives the machine and creates a new machine with the code. The next read by code gives the new machine. The test covers both triggers. Then add the hook in the pattern of `ReadDraftHook` and `src/memory/fixtures/race.rs`. Expose it to the tests of `recipe-web` through the feature `memory` (`design.md` D4). Check: `cargo test -p recipe-app --features memory memory`.

## 4. Rename of a machine

- [x] 4.1 (recipe-app) Write failing unit tests in `src/plant/resolve.rs` for the function of `design.md` D3. With a sent id, the id of the live machine gives the machine. Another id gives `E-PLT-059`, and no live machine gives `NotFound`. Without a sent id, it gives the live machine. Then add the function. It takes `Option<MachineId>` until task 9.1, so `live_machine_id` calls it with `None` and the function has callers. Check: `cargo test -p recipe-app resolve`.
- [x] 4.2 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/rename_machine/tests.rs`: the id of another machine gives `E-PLT-059`. The name does not change, and the audit log gets no entry. An unknown code still gives `E-WEB-005`.
  - `recipe-web` `src/pages/machines/commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`. The name does not change.
  - Then add `machine: MachineId` to `RenameMachineInput`, and call the function of task 4.1 with the sent id in place of `live_machine_id`.
  - Add `machine_id: Option<String>` with `#[serde(default)]` to `NameFields`. Parse it with the function of task 3.1 after the form body, and pass it into the input. Add its row to `registry.rs`.
  - Update every caller of the input: `recipe-app/src/memory/fixtures/scenarios.rs` and the `recipe-db` tests (`tests/storage/atomic/plant.rs`, `tests/storage/race/order.rs`, `tests/storage/rollback_query.rs`).
  - Add `machine_id` with the id of the seeded machine to every `recipe-web` test body of `POST /machines/{code}/rename`. Find them with `grep -rlnE 'machines/[^/"]*/rename' crates/recipe-web/src`. The unit and recipe rename routes keep their bodies.
  - Check: `cargo test --workspace --all-features --locked`.
- [x] 4.3 (recipe-web) Write failing template tests. Three rename forms each hold the hidden field `machine_id` with the id of the machine. These are the form of `GET /machines/{code}`, the saved form of an HTMX rename, and the refused form of an empty name. Then give `RenameForm` the id. Render it in the block `rename_form` of `templates/machine.html`. `page.rs` passes the id of the shown machine, `renamed` passes `RenameMachineOutput.machine`, and the refused form passes the sent id. Check: `cargo test -p recipe-web machine`.

## 5. Data block number

- [x] 5.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/set_machine_data_block/tests.rs`: the id of another machine gives `E-PLT-059`, also with a number above the range of the platform. The number, the copy in the connection record, and the audit log do not change.
  - The same file: the hook of task 3.2 replaces the machine after the first read. The command locks the machine of that read and refuses it as archived. The new machine does not change.
  - `recipe-web` `src/pages/machines/data_block_commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`.
  - Then add `machine: MachineId` to `SetMachineDataBlockInput`. Replace the `machine_by_code` read of `checked_number` with the function of task 4.1 (`design.md` D3).
  - Add `machine_id` to `DataBlockFields`, parse it with the function of task 3.1, and pass it into the input. Add its row to `registry.rs`. Update the callers in `scenarios.rs` and in the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/data-block`. Find them with `grep -rlnE '/data-block"' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [x] 5.2 (recipe-web) Write failing template tests. Three data block forms each hold the hidden field `machine_id`. These are the form of the page, the saved form, and the refused form of the number `abc`. Then give `DataBlockForm` the id and render it in the block `data_block_form`. The saved form takes `SetMachineDataBlockOutput.machine`, and the refused form takes the sent id. Check: `cargo test -p recipe-web data_block`.

## 6. STRING encoding

- [x] 6.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/set_machine_string_encoding/tests.rs`: the id of another machine gives `E-PLT-059`, also with `Utf8` on an S7 platform. The encoding does not change, and the audit log gets no entry.
  - The same file: the hook of task 3.2 replaces the machine after the first read. The command locks the machine of that read and refuses it as archived.
  - `recipe-web` `src/pages/machines/machine_string_encoding_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`.
  - Then add `machine: MachineId` to `SetMachineStringEncodingInput`. Replace the `machine_by_code` read of `checked_machine` with the function of task 4.1 (`design.md` D3).
  - Add `machine_id` to `StringEncodingFields`, parse it with the function of task 3.1, and pass it into the input. Add its row to `registry.rs`.
  - Update the callers in `scenarios.rs` and in `recipe-db` (`tests/storage/race/encoding_change.rs` and the other users).
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/string-encoding`. Find them with `grep -rlnE '/string-encoding"' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [x] 6.2 (recipe-web) Write failing template tests. Three STRING encoding forms each hold the hidden field `machine_id`. These are the form of the page, the saved form, and the refused form of the encoding `Ascii`. Then give `StringEncodingForm` the id and render it in the block `string_encoding_form`. The empty out-of-band form of ADR-0202 (p) needs no field. Check: `cargo test -p recipe-web string_encoding`.

## 7. Archive of a machine

- [x] 7.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/archive_machine/tests.rs`: the id of another machine gives `E-PLT-059`. The machine stays live, and the audit log gets no entry.
  - `recipe-web` `src/pages/machines/commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`. The machine stays live.
  - `recipe-web`: a role without `MachineManage` and without `machine_id` gets `403 E-WEB-002`, not `422` (ADR-0239 (c)).
  - Then add `machine: MachineId` to `ArchiveMachineInput` and call the function of task 4.1 with the sent id in place of `live_machine_id`.
  - Add one struct with `csrf_token` and `machine_id` to `src/pages/form_fields.rs` (`design.md` D1). The machine archive route reads it in place of `TokenFields`. Add its rows to `registry.rs`.
  - The route calls `authorize` with `Operation::ArchiveMachine` before it reads the body, as `data_block_commands.rs` does.
  - Update the callers in `scenarios.rs`, `archive_machine/link_tests.rs`, and the `recipe-db` tests (`tests/storage/atomic/archive_machine_link.rs` and the other users).
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/archive`. Find them with `grep -rlnE 'machines/[^/"]*/archive' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [x] 7.2 (recipe-web) Write a failing template test. The archive form of the machine page holds the hidden field `machine_id` with the id of the machine. Then add the macro `danger_machine` to `templates/components/danger.html` (`design.md` D2). Call it in `templates/machine.html` in place of `danger`. The macro `danger` and `templates/test/danger.html` do not change. Check: `cargo test -p recipe-web machine`.

## 8. Units

- [x] 8.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/add_unit/tests.rs`: the id of another machine gives `E-PLT-059`, also with a segment that exists. No unit is added, and the audit log gets no entry.
  - `recipe-web` `src/pages/units/add_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`.
  - Then add `machine: MachineId` to `AddUnitInput` and call the function of task 4.1 with the sent id in place of `live_machine_id`.
  - Add `machine_id` to `AddFields`, parse it with the function of task 3.1, and pass it into the input. Add its row to `registry.rs`. Update the callers in `scenarios.rs` and in the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/units`. Find them with `grep -rlnE 'machines/[^/"]*/units"' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [x] 8.2 (recipe-web) Write failing template tests. The add form of a unit holds the hidden field `machine_id` with the id of the machine. This applies to the form page, the form fragment, the refused form, and the out-of-band form of `unit-added.html`. Then render the field in `templates/unit-form.html`. The view takes the id from `UnitForm.machine`, and the refused form takes the sent id. Check: `cargo test -p recipe-web units`.
- [x] 8.3 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/rename_unit/tests.rs`: the id of another machine gives `E-PLT-059` for the unit `U1`. The name does not change, and the audit log gets no entry.
  - `recipe-web` `src/pages/units/commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id` of the rename route.
  - Then add `machine: MachineId` to `RenameUnitInput` and call the function of task 4.1 with the sent id in place of `live_machine_id`.
  - Add `machine_id` to `NameFields` of `src/pages/units/commands.rs`, parse it with the function of task 3.1, and pass it into the input. Add its row to `registry.rs`.
  - Update the callers in `scenarios.rs` and in the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/units/{path}/rename`. Find them with `grep -rlnE 'units/[^"]*/rename' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [x] 8.4 (recipe-web) Write failing template tests. Three unit rename forms each hold the hidden field `machine_id`. These are the form of the unit page, the saved form of an HTMX rename, and the refused form of an empty name. Then give `RenameForm` of `src/pages/units/commands.rs` the id and render it in `templates/unit.html`.
  - The form of the page takes `view.machine` of `GetUnit`, the read that the page already makes. It never takes the id from a second read by code such as `unit_form`.
  - The saved form takes the id that the POST checked. The refused form takes the sent id.
  - A test lets the hook of task 3.2 replace the machine after the read of `GetUnit`. The rename form of the page still holds the id of the old machine.
  - Check: `cargo test -p recipe-web units`.
- [x] 8.5 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/archive_unit/tests.rs`: the id of another machine gives `E-PLT-059`. The unit and its sub-units stay live, and the audit log gets no entry.
  - `recipe-web` `src/pages/units/commands_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id` of the archive route.
  - `recipe-web`: a role without `UnitManage` and without `machine_id` gets `403 E-WEB-002`, not `422` (ADR-0239 (c)).
  - Then add `machine: MachineId` to `ArchiveUnitInput` and call the function of task 4.1 with the sent id in place of `live_machine_id`.
  - The unit archive route calls `authorize` with `Operation::ArchiveUnit` first. Then it reads the struct of task 7.1 in place of `TokenFields`.
  - Update the callers in `scenarios.rs` and in the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of `POST /machines/{code}/units/{path}/archive`. Find them with `grep -rlnE 'units/[^"]*/archive' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [x] 8.6 (recipe-web) Write a failing template test. The archive form of the unit page holds the hidden field `machine_id` with the id of `view.machine` of `GetUnit` (task 8.4). Extend the hook test of task 8.4: the archive form also holds the id of the old machine. Then call the macro `danger_machine` of task 7.2 in `templates/unit.html` in place of `danger`. Check: `cargo test -p recipe-web units`.

## 9. UDT types

- [x] 9.1 (recipe-app, recipe-db, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/define_udt/tests.rs`: the id of another machine gives `E-PLT-059` for a new type and for a revision. No type changes, and the audit log gets no entry.
  - `recipe-web` `src/pages/types/form_rows_tests.rs`: the reader of pairs accepts the key `machine_id` once and refuses a second one (ADR-0039). It keeps the text of `add` and does not parse it.
  - `recipe-web` `src/pages/types/define_tests.rs`: a bad `add` without `machine_id` gets `422 E-WEB-008` for `machine_id`. Task 12.3 adds the case of an old id.
  - `recipe-web` `src/pages/types/define_tests.rs`: a missing `machine_id` and `machine_id=abc` each get `422 E-WEB-008` for the field `machine_id`, also with `add=1`.
  - Then add `machine: MachineId` to `DefineUdtInput` and call the function of task 4.1 with the sent id in place of `live_machine_id`.
  - No caller passes `None` now. Change the parameter of the function of task 4.1 to `MachineId`, and remove `live_machine_id` of `plant/resolve.rs` if no caller is left.
  - Let `src/pages/types/form_rows.rs` read `machine_id` and keep `add` as text in `SentForm`. `run` of `src/pages/types/define.rs` parses `machine_id` with the function of task 3.1 first. Then it parses `add` with `flag` (`design.md` D1). Task 12.3 adds the compare in the web layer.
  - Add the key as a constant next to `TOKEN_KEY` of `form_rows.rs`. The reader has no `Deserialize` struct, so `registry.rs` gets no row (`design.md` D1).
  - Let the HTTP corpus of `plant_xss_tests.rs` send `machine_id` in both modes of the reader of pairs.
  - Update the callers in `scenarios.rs`, `define_udt/name_tests.rs`, `define_udt/tests/*.rs`, and the `recipe-db` tests.
  - Add `machine_id` to every `recipe-web` test body of the two UDT routes. Find them with `grep -rlnE '/types(/[^/"]*/revisions)?"' crates/recipe-web/src`.
  - Check: `cargo test --workspace --all-features --locked`.
- [x] 9.2 (recipe-web) Write failing template tests. The UDT form holds the hidden field `machine_id` with the id of the machine. This applies to the new form, the revision form, the answer of `add=1`, and the refused form. Then render the field in `templates/udt-form.html`. The view takes the id from `UdtForm.machine`, and a sent form takes the sent id. Check: `cargo test -p recipe-web types`.

## 10. Form of a new recipe

- [x] 10.1 (recipe-domain, recipe-app, recipe-web, recipe-server) Write failing tests in `src/error_codes/tests.rs` and `src/plant/error/tests.rs` of `recipe-domain`. `PlantError::MachineNotFound` has no field and keeps `E-PLT-019` and status 404 (`design.md` D8).
  - First change the cases of `E-PLT-019` in `recipe-web` `src/error/recipe_answer_tests.rs` to the new texts in `pl` and `en`, without `M99`. Show that they fail.
  - Then change the row of `E-PLT-019` in `reliability.md` §1.2 to the row below. In the paragraph about `E-PLT-019` there, change `machine_code` to `machine_id`.
  - Change the variant, its row in `src/error_codes.rs`, and the sample in `crates/recipe-server/tests/error_registry/plant.rs`.
  - Change the arm in `data_fields` of `recipe-web/src/error/plant.rs` and the text `error-E-PLT-019` in `i18n/pl.ftl` and `i18n/en.ftl`.
  - `live_machine_of_field` of `CreateRecipe` returns the variant without a field. Update its tests.
  - Check: `cargo test --workspace --all-features --locked`.
  Row: `| E-PLT-019 | PlantError::MachineNotFound | 404 | The selected machine does not exist. Reload the page and select a machine again. |` (put each of the first two cells in backticks).
- [x] 10.2 (recipe-app, recipe-web) Write the failing tests first. This task changes the command, the form, and the template together, so the existing form tests stay green (`design.md` D7).
  - The task is larger than the size rule of `openspec/config.yaml`. It stays one task, so the POST and the select never disagree. Task 10.3 takes its `recipe-db` part.
  - `recipe-app` `src/recipe/create_recipe/tests.rs`: change `the_journal_holds_the_machine_share_lock_only` first. The journal holds one `Begin(ReadCommitted)` and the `FOR SHARE` lock of the sent id, and no `Begin(ReadOnly)`.
  - `recipe-app` `src/recipe/create_recipe/tests.rs`: an id of no machine gives `E-PLT-019`. The id of an archived machine gives `E-PLT-010` with the code of that machine.
  - The same test covers a new live machine with the code of the archived machine. No recipe and no audit entry appear.
  - `recipe-web` `src/pages/recipes/post_error_tests.rs`: a body with `machine_code` gets `422 E-WEB-008` with one line and no out-of-band form (ADR-0138).
  - The same file: an empty `machine_id` and `machine_id=abc` each get a line `E-WEB-008` under the select with the reason of `FieldReason::Machine`.
  - The same file: `E-PLT-019` and `E-PLT-010` each give a line under the select and the out-of-band form, with status 404 and 409. Each line keeps its own code, and the summary links to `#machine_id`.
  - `recipe-web` `src/error/lists_tests.rs`: `has_input("machine_id")` and `has_input("machine_code")` are false. A line of the shared parser of task 3.1 still has no link.
  - `recipe-web` `src/pages/recipes/form_tests.rs`: each option has the id of a live machine as its value and shows the code and the name. The refused form selects the sent id.
  - Then replace `machine_code` of `CreateRecipeInput` with `machine: MachineId`. Remove `live_machine_of_field`. Lock the machine of the id as `design.md` D7 says.
  - Replace `machine_code` of `CreateFields` with `machine_id` and keep `deny_unknown_fields`. Let `create_input` map `MachineNotFound` and `MachineArchived` to `machine_id`.
  - Add `FieldReason::Machine` with its rows in `src/error/reason.rs` and the keys `reason-machine` in both bundles.
  - Build the `E-WEB-008` line of the select with `FieldError::bad_input`, the label key `field-machine-code`, and the input `machine_id`.
  - The lines of `E-PLT-019` and `E-PLT-010` stay `FieldError::plant` with the target `machine_id`. They keep their code and get no label (ADR-0239 (n)).
  - Remove `machine_code` from `INPUT_FIELDS` of `src/error/view.rs` and from `D6_INPUT_IDS` (ADR-0239 (n)).
  - Change `NewRecipeForm` and `templates/recipe-new.html`: the select `machine_id` and the option values from `MachineSummary.id`. Update the row of `CreateFields` in `registry.rs`.
  - Update the callers: `scenarios.rs`, `crates/recipe-web/src/test_support/recipes/approval.rs`, and `crates/recipe-web/src/test_support/recipes/platform_range_world.rs`.
  - Replace `machine_code` with `machine_id` in every `recipe-web` test body of `POST /recipes`. Find them with `grep -rln 'machine_code' crates/recipe-web/src`. The adapter and export files keep their `machine_code`.
  - Check: `cargo test -p recipe-app --all-features --locked` and `cargo test -p recipe-web --all-features --locked`. The tests of `recipe-db` compile again after task 10.3. Run 10.3 right after this task.
- [x] 10.3 (recipe-db) [mechanical] Update the callers of `CreateRecipeInput` in the `recipe-db` tests. Replace `machine_code` with `machine: MachineId` of the seeded machine.
  - The files are `tests/storage/atomic/recipe.rs`, `race/encoding_change.rs`, `rollback_query.rs`, `scenario/scene.rs`, and `stored_rules.rs`. Find others with `grep -rln 'machine_code' crates/recipe-db/tests`.
  - The red step is the failed build of the `recipe-db` tests after task 10.2.
  - Check: `cargo test --workspace --all-features --locked`.

## 11. Storage tests

- [x] 11.1 (recipe-db) Write a test in `tests/storage/atomic/plant.rs`. It archives `M1` and creates a new `M1` on the same platform. Then it runs `RenameMachine`, `SetMachineDataBlock`, `SetMachineStringEncoding`, and `ArchiveMachine` with the id of the old `M1`. Each run gives `E-PLT-059`. The row of the new `M1`, its connection record, and the audit chain do not change. Prove the red step: the test fails when the function of task 4.1 skips the compare. Check: `cargo test -p recipe-db --test storage plant`.
- [x] 11.2 (recipe-db) Write a second test in the same file. The new `M1` has the units `U1` and `U1.2` and the type `ST_Zone`. Then it runs `AddUnit`, `RenameUnit`, `ArchiveUnit`, and both modes of `DefineUdt` with the id of the old `M1`. Each run gives `E-PLT-059`. No unit, no type, and no audit entry changes. Prove the red step: the test fails when the function of task 4.1 skips the compare. Check: `cargo test -p recipe-db --test storage plant`.
- [x] 11.3 (recipe-db) Write a test in `tests/storage/atomic/recipe.rs`. It archives `M1` and creates a new `M1`. `CreateRecipe` with the id of the old `M1` gives `E-PLT-010`. The new `M1` gets no recipe, and the audit chain does not change. `CreateRecipe` with the id of the new `M1` creates the recipe on it. Prove the red step: the test fails when `CreateRecipe` finds the machine by the code of the locked row. Check: `cargo test -p recipe-db --test storage recipe`.

## 12. Re-render and reads after a reuse of the code

- [x] 12.1 (recipe-web) Write failing route tests in a new file `src/pages/machines/machine_form_reuse_tests.rs`, in the pattern of `connection_reuse_tests.rs`.
  - Send a valid old form and an old form with a field fault of the web layer. The faults are an empty name, the number `abc`, and the encoding `Ascii`.
  - Send each form with and without `HX-Request`. Each answer is `409 E-PLT-059` and holds no form of the new machine, no value of it, and no out-of-band form.
  - The HTMX answer has `HX-Retarget: #error-panel`, and the other answer is the error page.
  - Then the data block route compares the output of `max_of_platform` with the sent id.
  - The rename route and the STRING encoding route read no machine on a field fault today. Add a `GetMachine` read with `MachineRef::Code` after the `machine_id` parse, on a field fault only, and compare its id (`design.md` D4).
  - Check: `cargo test -p recipe-web machine_form_reuse`.
- [ ] 12.2 (recipe-app, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/queries/units_tests.rs`: `GetUnitForm` with another `machine` gives `E-PLT-059` before every other read.
  - `recipe-web` new file `src/pages/units/unit_form_reuse_tests.rs`: an old add form with the segment `x` gets `409 E-PLT-059` and no unit form. An old rename form with an empty name gets the same answer.
  - The same file: the hook of task 3.2 replaces the machine between the first read and the read of `refuse`. The answer is `409 E-PLT-059` and no unit form.
  - Then add `machine: Option<MachineId>` to `UnitFormInput` (`design.md` D4). The add route and the rename route compare the output of their first `unit_form` with the parsed id. `refuse` passes the checked id.
  - Check: `cargo test -p recipe-web unit_form_reuse` and `cargo test -p recipe-app unit_form`.
- [ ] 12.3 (recipe-app, recipe-web) Write the failing tests first.
  - `recipe-app` `src/plant/queries/udt_form_tests.rs`: `GetUdtForm` with another `machine` gives `E-PLT-059` before it reads the revision of `from`.
  - `recipe-web` new file `src/pages/types/udt_form_reuse_tests.rs`: an old form with `add=1` gets `409 E-PLT-059` and no UDT form. An old form with a bad member type gets the same answer. Both apply to a new type and a revision.
  - The same file: an old revision form of a type that only the old machine has gets `409 E-PLT-059`, not `404 E-WEB-005`.
  - The same file: the hook of task 3.2 replaces the machine before the read of `refuse` or `add_row`. The answer is `409 E-PLT-059` and no UDT form.
  - The same file: a bad `add` with the id of an old machine gets `409 E-PLT-059` on both routes. The route compares the id before it parses `add`.
  - Then add `machine: Option<MachineId>` to `UdtFormInput`. The revision route runs its first `GetUdtForm` without `from`. Both routes compare its output with the parsed id, and `refuse` and `add_row` pass the checked id.
  - Check: `cargo test -p recipe-web udt_form_reuse` and `cargo test -p recipe-app udt_form`.
- [ ] 12.4 (recipe-web) Write two failing tests in `src/pages/units/unit_form_reuse_tests.rs` (`design.md` D4).
  - The hook of task 3.2 with the trigger "after the commit" replaces the machine after `AddUnit` commits and before `GetUnitTree`. The answer is the notice of a saved change of ADR-0163 with no unit form and no tree of the new machine. The route runs no `GetUnitForm`.
  - The hook replaces the machine between `GetUnitTree` and `GetUnitForm`. The answer is the same notice with no unit form.
  - Each test fails when its own compare is removed.
  - Then let `tree_answer` compare the machine of `GetUnitTree` first, and pass the checked id to `GetUnitForm`.
  - Check: `cargo test -p recipe-web unit_form_reuse`.
- [ ] 12.5 (recipe-web) Write failing route tests in a new file `src/pages/form_request_reuse_tests.rs`.
  - `GET .../units/new`, `GET .../types/new`, and `GET .../connection/edit` each send the `machine_id` of an archived machine whose code a new live machine has. Each gets `409 E-PLT-059` and no form, with and without HTMX.
  - The same requests with `machine_id=abc` get `422 E-WEB-008`. Its line has no link.
  - The same requests with `HX-Request: true` and without `machine_id` get `422 E-WEB-008` with one line for `machine_id` with the reason reload. The answer holds no form.
  - The same requests without `HX-Request` and without `machine_id` get the form of the live machine.
  - Archived code without a successor: an HTMX request without `machine_id` gets `422 E-WEB-008`, and a request with the old id gets `404 E-WEB-005`. This applies to the three routes.
  - An unavailable event store: the Operator with `HX-Request: true` and without `machine_id` gets `503 E-DB-005`, not `422`. The route writes one log line for it.
  - `src/routes/plant_access_tests.rs`: the Operator with `HX-Request: true` and without `machine_id` gets `403 E-WEB-002` and one `forbidden` event on the three routes. The same applies to `machine_id=abc`.
  - The same file: the ProcessEngineer with the same requests gets `422 E-WEB-008`. Both orders thus have a test.
  - The same file: add `?machine_id=abc` of the three routes and `connection/edit?extra=1` to `FORM_PAGE_QUERIES` and `FORM_PAGE_QUERY_ANSWERS` (ADR-0046 (a)).
  - Then add `machine_id: Option<String>` to `NewQuery` of `units/form.rs`, `FormQuery` of `types/form.rs`, and the query of `connection/edit`. Add their rows to `registry.rs`.
  - The route runs its form query first. A malformed value, or a missing value with `HX-Request: true`, runs the query without an id, `from`, and `parent_path`.
  - In that case only two results of the query give `WebError::BadQuery` for `machine_id`: a success and `404 E-WEB-005` (`design.md` D1).
  - A refusal of the permission keeps `403`. A storage fault, a failed write of the `forbidden` event (`E-DB-005`), and `TaskFailed` keep their own answer and their one log line.
  - A missing value without `HX-Request` keeps `from` and `parent_path`. A test sends `GET .../types/new?from=ST_Zone` so. It gets the members of the revision and the action `.../types/ST_Zone/revisions`.
  - The query struct of `connection/edit` has `deny_unknown_fields`. `?extra=1` gets `422 E-WEB-008` after the permission check, as on `units/new`.
  - Pass a value to `GetUnitForm` and `GetUdtForm`, and compare the output of `GetPlcConnectionForm` (ADR-0239 (l)).
  - Update the existing tests that send these requests with `HX-Request: true` and expect a form. Add `machine_id` of the seeded machine to each.
  - Find them with `grep -rnE 'units/new|types/new|connection/edit' crates/recipe-web/src`. Among them are `units/form_tests.rs`, `types/form_tests.rs`, `plant_sweep_tests.rs`, `plant_xss_tests.rs`, and `machines/tree_page_tests.rs`.
  - Some HTMX tests of `units/form_tests.rs` check a bad parent and the depth on the live machines `M7` and `M31`. Each sends the id of its own machine, so it still reaches its own error.
  - The cases of the unknown machines `M99` and `M12` send a well-formed id and keep `404 E-WEB-005`.
  - The test of `lang-next` in `units/form_tests.rs` decodes the value of `next`. The value holds both `parent_path` and `machine_id`. Askama writes `&` as `&#38;` in the raw HTML.
  - `xss_the_query_pages_are_every_get_page_of_the_table_without_a_query_extractor` of `pages/xss_tests.rs` loses `/machines/{code}/connection/edit` from its list.
  - Check: `cargo test -p recipe-web form_request_reuse`, `cargo test -p recipe-web plant_access`, and `cargo test -p recipe-web --all-features --locked`.
- [ ] 12.6 (recipe-web) Write failing template tests first (`design.md` D2).
  - Each link to a form request carries `machine_id` of its page: `add_href` of `machines/page.rs` and `machines/tree.rs`, and `connection_href` of `page.rs`.
  - The same applies to `new_href` of `types/list.rs` and `new_revision_href` of `types/tree.rs`.
  - The tests render `machine.html`, `unit-tree.html`, `unit-tree-page.html`, the out-of-band tree of `unit-added.html`, `types.html`, and `type.html`.
  - Each `href` to `units/new`, `types/new`, or `connection/edit` in these pages holds `machine_id`. This includes the link "Add a sub-unit" of each tree node.
  - A test selects the old link "Add a main unit" after a reuse of the code and gets `409 E-PLT-059`.
  - Update each test that asserts a full `href` of these links: `machines/tree_tests.rs`, `machines/machine_tests.rs`, `types/list_tests.rs`, `types/tree_tests.rs`, and `components_tests/plant.rs`.
  - Then add the query value to each link.
  - Check: `cargo test -p recipe-web tree`, `cargo test -p recipe-web types`, and `grep -rnE 'units/new|types/new|connection/edit' crates/recipe-web/templates` (no `hx-get` to these routes).

## 13. Clients outside the workspace

- [ ] 13.1 (e2e) First show the red step: `cd e2e && npm test -- --grep udt` fails, because the seed requests get `422`.
  - Write a helper in `e2e/tests/support/` that reads `machine_id` from the page of a machine.
  - Add `machine_id` to each direct request to the routes of ADR-0239: `support/seed.ts`, `support/pages.ts`, `udt-form.spec.ts`, and the archive of `machine-link.spec.ts`. Find them with `grep -rnE "post[A-Za-z]*\([^)]*machines/" e2e/tests`.
  - Replace `machine_code` with `machine_id` in each `POST /recipes` of `support/seed.ts`, `support/pages.ts`, `version-pages.spec.ts`, and `machine-link.spec.ts`.
  - In `e2e/compose/end-to-end.spec.ts`, select the option of the machine code in `#machine_id` by its text.
  - In `e2e/tests/connection.spec.ts`, lines 80 and 110 wait for `**/machines/${code}/connection/edit`. The link now holds a query. Wait for a URL with that path and check that its query holds `machine_id`.
  - Check: `cd e2e && npx playwright test --list` and `npx playwright test -c playwright.compose.config.ts --list` load every spec. Task 15.1 runs both suites.
- [ ] 13.2 (deploy/ci) Write failing tests in `deploy/ci/test_load_seed.py`.
  - The body of `POST /machines/M9000001/types` holds the `machine_id` of its form page.
  - Each `POST /recipes` holds the id of the option of `/recipes/new` whose text starts with its exact code. The test uses two codes with two different ids.
  - Then let `load_client.py` `form` keep `machine_id` of the selected form, as it keeps the CSRF token. Add a reader of the options of a select to `http_probe.py`.
  - `create_draft` of `load_seed.py` sends the id of the option of its code in place of `machine_code`.
  - Check: `python3 -I -B deploy/ci/test_load_seed.py` and `bash deploy/ci/check.sh`.

## 14. Release notes

- [ ] 14.1 (CHANGELOG.md) [mechanical] Add four entries under `## [Unreleased]`. Do not change the section `[0.10.1]`.
  - Under `### Security`: a form under `/machines/{code}` whose `machine_id` names another machine gets `409 E-PLT-059` (`ADR-0239`). Name the rename, archive, data block, and STRING encoding forms, the unit forms, and the UDT form. The form of a new recipe names its machine by the id.
  - Under `### Changed`: these forms without `machine_id` get `422 E-WEB-008`, and the person reloads the page (`ADR-0239` (c)).
  - Under `### Changed`: an HTMX request for the form of a unit, a type, or a connection without `machine_id` gets `422 E-WEB-008`. The person reloads the page (`ADR-0239` (l)).
  - In the same entry: `GET /machines/{code}/connection/edit` with an unknown query key gets `422 E-WEB-008`. Before, it showed the form.
  - Under `### Changed`: `POST /recipes` takes `machine_id` in place of `machine_code`. A body with `machine_code` gets `422 E-WEB-008` (`ADR-0239` (i), (j)).
  - Check: ste-lint reports 0 hard violations on `CHANGELOG.md`.

## 15. Gates

- [ ] 15.1 (workspace) Run every CI gate and show the output of each command.
  - Every command of the section "Local checks" of `CONTRIBUTING.md`. These include `cargo fmt --all --check`, `cargo clippy`, `cargo test --workspace --all-features --locked`, both modes of `deploy/ci/rust-tests.sh`, `cargo doc` with `RUSTDOCFLAGS="-D warnings"`, `cargo deny --locked check`, and `deploy/ci/allocator_rule.py`.
  - The coverage gate of `ci.yml`: `tools/coverage-gate.py` on the report of `cargo llvm-cov`, 80 % lines per crate.
  - The ste-lint command of `CLAUDE.md` on the scope of ADR-0023 and ADR-0135.
  - `openspec validate --all --strict` and `bash deploy/ci/check.sh`.
  - The browser suite: `cd e2e && npm ci && E2E_PASSWORD=<12 to 128 characters> npm test`.
  - The Compose browser suite of `deploy/ci/smoke.sh` with `playwright.compose.config.ts`, as the Compose job of `ci.yml` runs it.
