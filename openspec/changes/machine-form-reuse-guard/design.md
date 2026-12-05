# Design: machine-form-reuse-guard

## Context

`CHANGELOG.md` 0.10.1 "Known gaps" says that three forms of the machine page identify the machine by its code only. A scan found six more routes under `/machines/{code}` and the form of a new recipe with the same gap. ADR-0239 records the decision for all ten routes. ADR-0235 gives the pattern of the connection form.

- The route rows are in `api.md` §2.2 and §2.3. The command rows are in `domain-model.md` §5.1 and `data-model.md` §6.
- The answer of a refusal follows `api.md` §5 and ADR-0041.
- The plan merges as its own docs pull request before the implementation, and that pull request must keep CI green. The registry tests read each row of `reliability.md` §1.2. Thus the row of `E-PLT-059` comes in task 2.1, together with its variant.

### Verdict of each route

The gap is real for each route below. It does not need equal `row_version` values, because no form sends one and the table `machine` has none (`migrations/0001_schema.sql:14-29`). Each command finds the machine by its code without a lock and then locks it by id.

| Route | What the form sends | Where the command finds the machine |
|---|---|---|
| `POST /machines/{code}/rename` | `name` (`crates/recipe-web/src/pages/machines/commands.rs:33-41`, `templates/machine.html:46-48`) | `crates/recipe-app/src/plant/rename_machine.rs:66` |
| `POST /machines/{code}/data-block` | `db_number` (`data_block_commands.rs:39-48`) | `set_machine_data_block.rs:110-130` |
| `POST /machines/{code}/string-encoding` | `string_encoding` (`string_encoding_commands.rs:39-48`) | `set_machine_string_encoding.rs:114-128` |
| `POST /machines/{code}/archive` | the CSRF token only (`commands.rs:176-197`, `templates/components/danger.html:4`) | `archive_machine.rs:123` |
| `POST /machines/{code}/units` | `parent_path`, `segment`, `name` (`units/add.rs:46-52`) | `add_unit.rs:79` |
| `POST /machines/{code}/units/{path}/rename` | `name` (`units/commands.rs:35-40`) | `rename_unit.rs:68` |
| `POST /machines/{code}/units/{path}/archive` | the CSRF token only (`units/commands.rs:183-203`) | `archive_unit.rs:144` |
| `POST /machines/{code}/types` and `.../types/{name}/revisions` | `name`, the member rows, `add` (`types/form_rows.rs:5`, `types/define.rs:384-460`) | `define_udt.rs:102` |
| `POST /recipes` | `machine_code` from a select of codes (`crates/recipe-web/src/pages/recipes/form.rs:38`, `templates/recipe-new.html:11`) | `crates/recipe-app/src/recipe/create_recipe.rs:56-68` |

- `CreateMachine` adds the unit `U1` to each machine, so a unit path gives no protection.
- No gap: the load-request routes. The request id is a random UUID, and the lock binds it to the machine id (`crates/recipe-app/src/machine_link/cancel.rs:95-100`, `release.rs:100`, `fresh_id.rs:19-21`).

## Goals / Non-Goals

**Goals:**

- The forms of the nine routes under `/machines/{code}` change only the machine that the server rendered.
- The form of a new recipe creates the recipe only on the machine that the person selected.
- Every form under `/machines/{code}` uses one identity rule.

**Non-Goals:**

- A `row_version` for the table `machine` (ADR-0239 (f)).
- A change of `POST /adapter/v1/reports`.
- A change of the connection form or of `E-PLT-057`.

## Owner decisions 2026-12-05

- Q1: no `row_version`. Only the field `machine_id`. The last write of ADR-0156 (e) stays. No migration (D6).
- Q2: the new code `409 E-PLT-059` (Option E1). `E-PLT-057` stays for the connection form only (D5).
- Q3: the archive of a machine, the three unit routes, the two UDT routes, and `POST /recipes` are in scope. The load-request routes stay out.
- `POST /recipes` does not fit the hidden field. The owner selected Option A: the option value is the machine id, sent as `machine_id` (D7).
- `POST /adapter/v1/reports` stays out of this change. ADR-0227 Risks stay as they are.
- The two archive routes call `authorize` before they read the body, as the data block route does (D1).
- Q7: `PlantError::MachineNotFound` loses its field `code`. `404 E-PLT-019` keeps its code and its status and gets the text of D8 (ADR-0239 (k)).
- Q4: the released section `[0.10.1]` of `CHANGELOG.md` does not change. The fix goes only under `[Unreleased]`. No route of this change keeps the gap, so no new known-gap line.

## Decisions

### D1: Field `machine_id` in the web layer (ADR-0239 (a), (c))

- Each field struct of the nine routes gets `machine_id: Option<String>` with `#[serde(default)]`. A required field would fail `axum::Form`, as D1 of `fix-review-2026-12-02` says.
- The archive of a machine and the archive of a unit share `TokenFields` with other routes today. They get one new struct with `machine_id` and the CSRF token.
- The two archive routes call `authorize` with their operation before they read the body, as the data block route does (ADR-0239 (c), ADR-0046 (a)). Thus `403 E-WEB-002` wins over `422`.
- The reader of pairs of the UDT form (`types/form_rows.rs`) accepts the key `machine_id` once (ADR-0039).
- The parser of `ConnectionRequest::machine` moves into one free function in `crates/recipe-web/src/pages/form_fields.rs`. Each route calls it after the form body and before the value fields.

### D2: Hidden field in the templates (ADR-0239 (a))

- `machine.html` renders `machine_id` in the blocks `rename_form`, `data_block_form`, and `string_encoding_form`.
- A new macro `danger_machine` in `components/danger.html` adds `machine_id` to the archive form. `machine.html` and `unit.html` use it. The macro `danger` stays for its other users.
- `unit-form.html`, the rename form of `unit.html`, and `udt-form.html` render `machine_id`.
- Each view gets the id from the machine that it shows. `UnitForm.machine` and `UdtForm.machine` already hold it. A success answer takes the id from the use-case output or from the form query.

### D3: Compare in the use cases (ADR-0239 (b))

- Each of the eight inputs gets the field `machine: MachineId`. `DefineUdt` serves both UDT routes.
- `plant/resolve.rs` gets one function that reads the live machine by code in a `ReadOnly` transaction and compares its id with the sent id. No live machine gives `NotFound`. Another id gives `PlantError::MachineFormMismatch { code }`.
- The commands that call `live_machine_id` call the new function in its place. `checked_number` and `checked_machine` call it before `check_data_block` and `check_string_encoding`. Thus a mismatch wins over every field fault.
- `SetPlcConnection` keeps its own compare and `E-PLT-057`. The load-request commands keep `live_machine_id` of `machine_link/person.rs`.
- The transaction, the lock by id, and the audit entries do not change.

### D4: Refused form in the web layer (ADR-0239 (d), (e))

- The route can find a field fault before the use case runs. Then it compares the id of the live machine with the sent id before the form renders.
- The add and rename routes of units and both UDT routes already run their form query (`GetUnitForm`, `GetUdtForm`) first. Its output holds the machine, so the compare needs no new read.
- These routes compare right after the parse of `machine_id`. Thus the compare also covers the answer of `add=1`.
- The data block route already reads the machine in `max_of_platform`. The rename route and the encoding route read it through `GetMachine` on their refusal path only. `RecipeView` covers that read for each role with `MachineManage` (`api.md` §3.3).
- A mismatch returns `PlantError::MachineFormMismatch { code }` and no form. The answer uses the path of `E-PLT-010`.
- The archive routes render no refused form. A refusal of a use case needs no second compare.

### D5: Error code (ADR-0239 (e), Option E1)

- New row of `reliability.md` §1.2 in task 2.1: `E-PLT-059`, `PlantError::MachineFormMismatch { code }`, 409, "This form is for a different machine. Reload the page of machine {code} and enter the change again."
- Polish text: "Ten formularz dotyczy innej maszyny. Załaduj ponownie stronę maszyny { $code } i wprowadź zmianę jeszcze raz."
- `E-PLT-059` is the next free number of the block `E-PLT-050..069` of `PlantError`.

### D6: No row_version (ADR-0239 (f))

- ADR-0235 (h) compares the `row_version` of the connection record. The table `machine` has no such column.
- The id never changes, and the lock uses the id. Thus the compare before the transaction is enough for a reuse of the code.

### D7: Form of a new recipe (ADR-0239 (i), (j))

- `NewRecipeForm` takes the value of each option from `MachineSummary.id`. The text of an option stays the code and the name.
- `CreateFields` replaces `machine_code` with `machine_id` and keeps `deny_unknown_fields`. Thus a body with `machine_code` gets one `E-WEB-008` line (ADR-0138).
- An empty or malformed `machine_id` gives a line `E-WEB-008` under the select. The reason asks the person to select a machine.
- `CreateRecipeInput` replaces `machine_code` with `machine: MachineId`. `live_machine_of_field` goes away.
- `CreateRecipe` locks the machine by the id `FOR SHARE`. No row gives `MachineNotFound`. An archived row gives `MachineArchived` with the code of that row.

### D8: Text of E-PLT-019 (ADR-0239 (k))

- `PlantError::MachineNotFound` loses the field `code`, because an unknown id has no code. The code `E-PLT-019` and its status 404 stay.
- New English text: "The selected machine does not exist. Reload the page and select a machine again."
- New Polish text: "Wybrana maszyna nie istnieje. Załaduj ponownie stronę i wybierz maszynę jeszcze raz."
- The entry result `E-PLT-019` of a status report (`api.md` §10) holds no text. Thus it does not change.

## Risks / Trade-offs

- [A form of a release before this change in an open tab has no `machine_id`] → It gets `422 E-WEB-008` for the field `machine_id`. The person reloads the page.
- [One more read of the machine] → The rename route and the encoding route read it only on a field fault.
- [A client of `POST /recipes` sends `machine_code`] → It gets `422 E-WEB-008`. Tasks 13.1 and 13.2 change the browser suite and the load seed of CI.
- [Two persons change one machine at the same time] → The last write wins, as before. The audit log holds both entries (ADR-0156).

## Migration Plan

No migration. The change ships with the next release. No upgrade or rollback step changes.

## Open questions for the owner

None. The owner answered both questions on 2026-12-05.
