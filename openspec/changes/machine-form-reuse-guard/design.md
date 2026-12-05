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
- Reads by code also feed the render. The fragment request `GET .../units/new` loads into `#unit-form` of an old page (`templates/machine.html:44`, `components/tree.html:7`).
- `refuse` of `AddUnit` and `refuse` and `add_row` of the UDT routes read the form again (`units/add.rs:172`, `types/define.rs:339`, `:370`).
- The success answer of `AddUnit` reads the tree and the next form after the commit (`units/add.rs:234-256`).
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
- Re-reads (owner, 2026-12-05). Every form request and fragment request that renders a form with `machine_id` carries `machine_id` of the page. The server compares it before the render, and a mismatch gives `409 E-PLT-059` with no form (ADR-0239 (l)).
- Each re-render uses the checked id and compares the id of every fresh read with it (ADR-0239 (d)).
- After a committed save, a mismatch gives the notice of a saved change of ADR-0163 with no form (ADR-0239 (m)).
- Each case gets a test that changes the owner of the code between the reads.
- Q8 (owner, 2026-12-05): only the form requests `units/new`, `types/new`, and `connection/edit` carry and compare `machine_id`. A full page gets no id (ADR-0239 (l)).
- Q9 (owner, 2026-12-05): an HTMX request for one of these forms without `machine_id` gets `422 E-WEB-008` with one line that asks for a reload, and no form.
  - This also closes the gap for a page that the server rendered before the upgrade. A request without `HX-Request`, for example a typed URL, gets the form of the live machine (ADR-0239 (l)).
- Re-review (owner, 2026-12-05). The three form requests run their form query first, so a user without the permission gets `403 E-WEB-002` and the `forbidden` event (ADR-0046 (a)).
- ADR-0239 amends ADR-0037 (h), and the web-ui delta modifies the base requirements that Q9 changes.
- The visible select of the recipe form keeps its link and its label. A hidden field or a query value gives a line with no link (ADR-0239 (n)).
- Task 10.2 stays one task because of the review finding on the select and the POST. Its `recipe-db` callers move to the `[mechanical]` task 10.3.
- The owner approved the exception: the tests of `recipe-db` compile again only after task 10.3, and the full gate runs after task 10.3.
- The owner approved `deny_unknown_fields` on the query of `GET /machines/{code}/connection/edit`. An unknown key gets `422` after the permission check, as on the other two form requests.
- Unit page (owner, 2026-12-05). The forms of the unit page take the machine id from `view.machine` of `GetUnit`, the read that the page already makes. They never take it from a second read by code (`unit_form`).
- The answer to a save uses the id that the POST checked. A test changes the owner of the code between the reads (ADR-0239 (a)).
- Q4: the released section `[0.10.1]` of `CHANGELOG.md` does not change. The fix goes only under `[Unreleased]`. No route of this change keeps the gap, so no new known-gap line.

## Decisions

### D1: Field `machine_id` in the web layer (ADR-0239 (a), (c), (l))

- Each field struct of the nine routes gets `machine_id: Option<String>` with `#[serde(default)]`. A required field would fail `axum::Form`, as D1 of `fix-review-2026-12-02` says.
- The archive of a machine and the archive of a unit share `TokenFields` with other routes today. They get one new struct with `machine_id` and the CSRF token.
- The two archive routes call `authorize` with their operation before they read the body, as the data block route does (ADR-0239 (c), ADR-0046 (a)). Thus `403 E-WEB-002` wins over `422`.
- The reader of pairs of the UDT form (`types/form_rows.rs`) accepts the key `machine_id` once (ADR-0039). It keeps `add` as text, so the route parses and compares the id before it parses the flag. The compare comes with D4 (task 12.3).
- The parser of `ConnectionRequest::machine` moves into one free function in `crates/recipe-web/src/pages/form_fields.rs`. Each route calls it after the form body and before the value fields.
- The query structs of `GET .../units/new`, `GET .../types/new`, and `GET .../connection/edit` get `machine_id: Option<String>` (ADR-0239 (l)).
- A route of a form request runs its form query first. A malformed value, or a missing value with `HX-Request: true`, runs the query without an id, `from`, and `parent_path` (ADR-0046 (a)). Then a success of the query and its `404 E-WEB-005` give the `422`.
- A refusal of the permission keeps `403`. A storage fault, `E-DB-005` of the `forbidden` event, and `TaskFailed` keep their own answer and their one log line (`reliability.md` §1.1).
- A missing value without `HX-Request` keeps `from` and `parent_path`. The query struct of `connection/edit` has `deny_unknown_fields`, as the two other query structs.
- After the query, a malformed value, or a missing value with `HX-Request: true`, gives `WebError::BadQuery` for `machine_id` with the reason reload. The answer of ADR-0036 holds one line with no link and no form.
- A valid value goes into `UnitFormInput` or `UdtFormInput`. The connection route compares it with the output of `GetPlcConnectionForm`.
- The guard test of `pages/xss_coverage_tests/` needs a row for each deserialized field. Each task that adds a `machine_id` field to a `Deserialize` struct adds its row to `registry.rs`.
- The shared parser gets one `Parsed` cover. Task 3.1 moves `PLC_MACHINE_ID` to it.
- The UDT reader of pairs has no `Deserialize` struct, and the scan of `key_lists.rs` reads only `pages/parameters/fields.rs`. So its key `machine_id` gets no registry row. The HTTP corpus covers both modes of the reader.
- The shared parser returns `WebError::BadRequest` for `machine_id`. `INPUT_FIELDS` of `error/view.rs` holds no `machine_id`, so the line has no link (ADR-0239 (n)).

### D2: Hidden field and links in the templates (ADR-0239 (a), (l))

- `machine.html` renders `machine_id` in the blocks `rename_form`, `data_block_form`, and `string_encoding_form`.
- A new macro `danger_machine` in `components/danger.html` adds `machine_id` to the archive form. `machine.html` and `unit.html` use it. The macro `danger` stays for its other users.
- `unit-form.html`, the rename form of `unit.html`, and `udt-form.html` render `machine_id`.
- A form of a page takes the id of the read that renders the page. The unit page uses `view.machine` of `GetUnit`. A saved form takes the id that the POST checked. A refused form holds the sent `machine_id`.
- The links to the form requests carry `machine_id` of their page as a query value. These are `add_href` of `page.rs` and `tree.rs`, `connection_href` of `page.rs`, `new_href` of `types/list.rs`, and `new_revision_href` of `types/tree.rs`.
- The HTMX links are the add link of `machine.html` and the link "Add a sub-unit" of the macro `unit_row_end` in `components/tree.html`. Both take `add_href`.
- The tree of `machine.html`, of `unit-tree.html`, and of the out-of-band answer of `AddUnit` builds its links in `tree.rs`. The links of `types.html` and `type.html` and the connection link of `machine.html` are plain links.

### D3: Compare in the use cases (ADR-0239 (b))

- Each of the eight inputs gets the field `machine: MachineId`. `DefineUdt` serves both UDT routes.
- `plant/resolve.rs` gets one function that reads the live machine by code in a `ReadOnly` transaction and compares its id with the sent id. It returns the machine. No live machine gives `NotFound`. Another id gives `PlantError::MachineFormMismatch { code }`.
- The commands that call `live_machine_id` call the new function in its place.
- `checked_number` and `checked_machine` replace their own `machine_by_code` read with the new function. The platform check and the lock use the machine of that one read. Thus no command reads the machine by code twice, and a mismatch wins over every field fault.
- `SetPlcConnection` keeps its own compare and `E-PLT-057`. The load-request commands keep `live_machine_id` of `machine_link/person.rs`.
- The transaction, the lock by id, and the audit entries do not change.

### D4: Re-render and reads in the web layer (ADR-0239 (d), (e), (l), (m))

- `domain_line` of `pages/draft_reply.rs` returns `None` for `PlantError::MachineFormMismatch`. Thus a use-case `E-PLT-059` gets the answer of `E-PLT-010` and no form.
- `UnitFormInput` and `UdtFormInput` get the field `machine: Option<MachineId>`. With a value, the query compares it right after its machine read and before every other read. Another id gives `MachineFormMismatch`.
- A route keeps the output of its first form query, which checks the permission. It compares that machine with the parsed `machine_id`. Each later form query of the route passes the checked id.
- Thus `refuse` and `add_row` of the UDT routes and `refuse` of `AddUnit` render no form of another machine.
- The revision route of a UDT runs its first `GetUdtForm` without `from`. A type of the old machine only thus gives `409`, not `404 E-WEB-005`.
- A read without a form query compares the id of its output with the checked id. These are `GetMachine` in `max_of_platform` and `GetPlcConnectionForm`.
- The rename route and the STRING encoding route read no machine on a field fault today. On a field fault, each runs `GetMachine` with `MachineRef::Code` after the `machine_id` parse. It compares the id before it renders the refused form.
- A form request with `machine_id` passes it to its form query, or compares the output of `GetPlcConnectionForm`.
- `tree_answer` of `AddUnit` compares the machine of `GetUnitTree` first. A mismatch gives `saved_notice` of ADR-0163 and runs no `GetUnitForm`.
- Then it passes the checked id to `GetUnitForm`. A mismatch there also gives `saved_notice` and no form. Two tests change the owner at each of the two points.
- The archive routes render no refused form.
- A test changes the owner of the code between two reads. A hook of the memory store archives the machine and creates a new one with the code (task 3.2).
- The hook runs after a chosen read by code or after the commit of a chosen unit of work. The commit trigger serves the first test of `tree_answer`, because `AddUnit` reads by code only before its transaction.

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
- An empty or malformed `machine_id` gives a line `E-WEB-008` under the select. The new reason `FieldReason::Machine` asks the person to choose a machine from the list.
- The route builds the `E-WEB-008` line of the select with `FieldError::bad_input`, the label key `field-machine-code`, and the input `machine_id`. Thus the line links to the select and uses its label (ADR-0239 (n)).
- The lines of `E-PLT-019` and `E-PLT-010` stay `FieldError::plant` with the target `machine_id`. They keep their code, link to the select, and have no label.
- `INPUT_FIELDS` and `D6_INPUT_IDS` lose `machine_code`, because no input has that name now. They get no `machine_id`.
- `MachineNotFound` and `MachineArchived` give a line under the select and the out-of-band form, as every refusal of the form (ADR-0041).
- `CreateRecipeInput` replaces `machine_code` with `machine: MachineId`. `live_machine_of_field` goes away.
- `CreateRecipe` locks the machine by the id `FOR SHARE`. No row gives `MachineNotFound`. An archived row gives `MachineArchived` with the code of that row.
- The journal of `CreateRecipe` holds one `Begin(ReadCommitted)` and the lock of the sent id. The `ReadOnly` transaction before it goes away.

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
