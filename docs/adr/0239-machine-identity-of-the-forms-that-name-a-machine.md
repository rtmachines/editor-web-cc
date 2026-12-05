# ADR-0239: Machine identity of the forms that name a machine

Status: Accepted. Amends ADR-0235 (Consequences, Negative: the rename form, the data block form, and the STRING encoding form also send `machine_id`). Amends ADR-0168 (a), (d), and (e) (`CreateRecipe` reads no machine by code before its transaction). Amends ADR-0037 (h) (`GET /machines/{code}/types/new` also accepts `machine_id`).
Date: 2026-12-05
Deciders: project owner

## Context

ADR-0235 closed the reuse gap of the connection form. Other forms under `/machines/{code}` stayed open. These facts shape the decision:

- `/machines/{code}` and every route under it resolve to the live machine with that code. After an archive, a new machine can use the code (A32, `api.md` §2).
- These routes change a machine and identify it by the code in the path only:
  - `POST /machines/{code}/rename`, `/archive`, `/data-block`, and `/string-encoding`.
  - `POST /machines/{code}/units`, `/units/{path}/rename`, and `/units/{path}/archive`.
  - `POST /machines/{code}/types` and `/types/{name}/revisions`.
- Their forms hold the CSRF token and their value fields. No form holds the id of the machine.
- Each command resolves the code to the live machine without a lock. Then it locks that machine by its id.
- A form that the server rendered before an archive and a reuse of the code therefore changes the new machine. An old archive form archives the new machine.
- `CreateMachine` adds the unit `U1` to each machine. Thus a unit path gives no protection.
- The table `machine` has no `row_version` (ADR-0156 Context). Rename, data block, and STRING encoding compare none, and the last write wins (ADR-0156 (e)).
- The load-request forms need no change. The request id is a random UUID, and the lock binds it to the machine id (ADR-0227).
- The form of a new recipe (`POST /recipes`) names the machine by the field `machine_code`. Its select offers the code of each live machine.
  - `CreateRecipe` resolves the code to the live machine without a lock. An old page of the form thus creates a recipe on a new machine with the same code.
  - The person selects the machine after the render, so a hidden field cannot name the selected machine.

## Decision drivers

- A form never changes a machine other than the machine that the server rendered (R29, A32).
- The domain checks all external input, and the UI shows a clear refusal (R38, R39).
- One identity rule for every form under `/machines/{code}`.
- No migration, no new column, and no new route.

## Considered options

### Machine identity of the form

- Option 1: the hidden field `machine_id`, as ADR-0235 (a). Pros: the same pattern as the connection form and the link panel. Cons: one more field in each form.
- Option 2: a new column `machine.row_version` and its compare. Pros: it also detects two edits of one machine. Cons: a migration, a trigger, new grants, and a change of ADR-0156 (e). A shared start value 1 does not prove the identity.
- Option 3: routes by id, for example `/machines/by-id/{uuid}/rename`. Pros: the URL names the machine. Cons: nine new routes and new links.

### Refused form before the use case

- Option R1: compare the sent id with the live machine before the form renders again, as ADR-0235 (d). Pros: one rule for all forms. No refused form shows a value of another machine. Cons: one more read on a refusal of some routes.
- Option R2: render the refused form again with the sent id and no compare. Pros: no read. Cons: a refused form can show values of the new machine, for example the range hint of the data block form. The person corrects the field and only then gets the refusal.

### Machine of a new recipe

- Option N1: the value of each option of the select is the machine id. The field `machine_id` replaces `machine_code`. Pros: the select names one machine for its whole life. Cons: a client that sends `machine_code` needs a change.
- Option N2: keep the code and record a known gap. Pros: no change of the request. Cons: an old page can create a recipe on a new machine.

### Error code of a mismatch

- Option E1: a new code `409 E-PLT-059`, `PlantError::MachineFormMismatch { code }`, for every route of this decision. Pros: the text fits each form. `E-PLT-057` keeps its one meaning. Cons: one new code with two bundle texts.
- Option E2: the code `409 E-PLT-057`. Cons: its row and its variant `ConnectionMachineMismatch` say "connection form". A rename would show a false text.
- Option E3: one new code for each form. Cons: many codes for one rule.

## Decision

The project uses **Option 1**, **Option R1**, **Option E1**, and **Option N1**. The owner selected them on 2026-12-05. The owner also decided items (d), (l), (m), and (n) on 2026-12-05.

- (a) Form identity. The form of each route of the list in Context holds the hidden field `machine_id`. Its value is the id of the machine that the server rendered.
  - The page or fragment of the form, the saved form of a success answer, and the refused form hold it.
  - The archive forms of a machine and of a unit hold it too.
  - A page takes the id from the read that renders it. The unit page takes the machine of `GetUnit` and makes no second read by code.
  - A success answer takes the id that the request checked.
- (b) Order of the checks. Each command checks the permission first (ADR-0013). Then it resolves the code to the live machine and compares the id with `machine_id`.
  - No live machine with the code gives `404 E-WEB-005`, as before.
  - A live machine with another id gives `409 E-PLT-059`, `PlantError::MachineFormMismatch { code }`. Nothing changes, and the audit log gets no entry.
  - The field checks and the transaction come after the compare. The transaction locks the machine by its id, as before (ADR-0015).
  - The compare uses the read that gives the id of the lock. No command reads the machine by its code twice.
- (c) Bad field. `recipe-web` reads `machine_id` as an optional text, so a missing field reaches the parser.
  - A missing or malformed `machine_id` gets `422 E-WEB-008` for the field `machine_id` with the reason reload, as ADR-0235 (c).
  - The route parses `machine_id` after the form body and before the value fields. A form of a release before this decision gets this answer.
  - The reader of pairs of the UDT form accepts the key `machine_id` (ADR-0039).
  - The two archive routes have no form query. They call `authorize` before they read the body, as the data block route does (ADR-0046 (a)).
  - Thus a role without the right gets `403 E-WEB-002` and never `422` for a missing `machine_id`.
- (d) Refused form and re-render. A route renders a form only from a read whose machine id equals the checked `machine_id`. A mismatch gives `409 E-PLT-059` and no form.
  - The route compares the id of each fresh read that it renders. A refused form holds the sent `machine_id`.
  - The answer of `add=1` of a UDT form renders a sent form again, so the same rule applies to it.
  - The revision route of a UDT checks the permission with `GetUdtForm` without `from`. It compares the id before it reads the revision. Thus a type of the old machine only gives `409`, not `404`.
  - A use-case `E-PLT-059` never becomes a line of a form. It gets the answer of item (e).
- (e) Answer of `E-PLT-059`. An HTMX request gets the fragment `error.html` in `#error-panel`, as for `E-PLT-010` (`api.md` §5). A request without `HX-Request` gets the error page with status 409.
- (f) No `row_version`. The commands of this decision compare no `row_version` of the machine. Rename, data block, and STRING encoding keep the last write of ADR-0156 (e). ADR-0235 (h) has no counterpart here.
  - The id never changes, and the lock uses the id. An archive between the compare and the lock gives the answer of the lock, as before.
- (g) The connection form keeps ADR-0235 and `E-PLT-057`. Only the request of its form page follows item (l).
- (h) No migration, no new column, no new route, and no new audit action.
- (i) New recipe. Each option of the machine select of `GET /recipes/new` has the id of a live machine as its value. `POST /recipes` sends it in the field `machine_id`.
  - `CreateRecipe` checks the permission first. Then it locks the machine of `machine_id` `FOR SHARE` and requires it live under that lock (ADR-0015).
  - It reads the machine by code no more. The read without a lock before the transaction ends.
- (j) Old recipe form. The request struct of `POST /recipes` keeps `deny_unknown_fields`. A body with `machine_code` gets `422 E-WEB-008` with one line and no out-of-band form (ADR-0138).
  - An empty or malformed `machine_id` gets `422 E-WEB-008` with a line under the select.
- (k) Unknown or archived machine of a new recipe.
  - No machine with the id gives `404 E-PLT-019`. The variant `PlantError::MachineNotFound` loses its field `code`, and its text asks for a new selection. The code keeps its meaning (`api.md` §1).
  - An archived machine gives `409 E-PLT-010` with the code of that machine. This also holds when a new machine uses the code.
  - Each of the two errors gives a line under the select and the out-of-band form, as every refusal of a form (ADR-0041).
- (l) Form request. Some links and fragment requests on the page of a machine open a form of this decision or of ADR-0235. Each sends `machine_id` of the page as a query value.
  - The routes are `GET /machines/{code}/units/new`, `GET /machines/{code}/types/new`, and `GET /machines/{code}/connection/edit`.
  - The route runs its form query first, because the form query checks the permission (ADR-0046 (a)). A user without the permission gets `403 E-WEB-002` and one `forbidden` event.
  - A malformed value, or a missing value with `HX-Request: true`, runs the form query without an id, `from`, and `parent_path`. Only then does the route give its answer `422`.
  - In that case a success of the query and its `404 E-WEB-005` give the `422`. Thus a code without a live machine also asks for a reload.
  - A refusal of the permission keeps `403`. A storage fault, a failed write of the `forbidden` event, and a failed task keep their own answer and their log line.
  - An unknown query key of `connection/edit` gets `422 E-WEB-008` after the permission check, as on the two other routes.
  - The route compares the value with its read before the render. A mismatch gives `409 E-PLT-059` and no form. A malformed value gets `422 E-WEB-008`.
  - An HTMX request (`HX-Request: true`) without `machine_id` gets `422 E-WEB-008` and no form. Its one line for the field `machine_id` asks for a reload of the page.
  - Thus a page that the server rendered before this decision loads no form of a new machine.
  - A request without `HX-Request` and without `machine_id`, for example a typed URL, gets the form of the live machine, as before.
  - Only these three form requests carry and compare `machine_id`. A full page, for example `/machines/{code}` or the page of a unit, shows the machine that it reads and gets no id.
- (m) Read after a commit. A route that reads again after its command committed compares each read with the checked id.
  - A mismatch gives the notice of a saved change of ADR-0163 and no form. The success answer of `AddUnit` is such a route.
- (n) Line of a bad `machine_id`. The hidden field and the query value have no visible input. Their line names the field `machine_id` and has no link.
  - Only the visible select of the recipe form links its lines to `#machine_id`. Its line `E-WEB-008` uses the label of the select.
  - Its lines of `E-PLT-019` and `E-PLT-010` keep their code and link to the select (item (k)).

## Consequences

### Positive

- An old form of an archived machine never changes, archives, or extends a new machine with the same code.
- An old page of the recipe form never creates a recipe on a new machine with the same code.
- Every form under `/machines/{code}` uses one identity rule.

### Negative

- One new error code with texts in the bundles `pl` and `en`.
- A form of a release before this decision in an open tab gets `422 E-WEB-008` after the upgrade. The person reloads the page.
- A fragment request for a form from a page of a release before this decision gets `422 E-WEB-008`. The person reloads the page.
- Some refusals before the use case read the live machine once more.
- A client of `POST /recipes` that sends `machine_code` needs a change. The browser suite and the load seed of CI are such clients.
- The text of `E-PLT-019` names no machine code.

### Risks and mitigations

- Risk: two persons change the name or the number of one machine at the same time. Mitigation: the last write wins, as before. The audit log holds both entries (ADR-0156).

## Related

- ADR-0013 (permissions), ADR-0015 (lock order), ADR-0037 (plant pages), ADR-0163 (notice of a saved change), ADR-0168 (data-model text)
- ADR-0039 (reader of pairs), ADR-0041 (error lists), ADR-0046 (permission of a form route), ADR-0138 (changed form body)
- ADR-0156 (data block number), ADR-0202 (STRING encoding), ADR-0227 (link panel), ADR-0235 (connection form)
- `overview.md` §7: R29, R38, R39. §9: A32
- Change `openspec/changes/machine-form-reuse-guard`
