# HTTP API

Status: Accepted (design stage, revised 2026-10-12 after review)
Source of requirements: `general-draft.txt`
Related: `domain-model.md`, `data-model.md`, `reliability.md`, ADR-0001, ADR-0008, ADR-0013, ADR-0014, ADR-0015, ADR-0016, ADR-0018, ADR-0019, ADR-0021, ADR-0022, ADR-0109, ADR-0154, ADR-0227

## 1. Scope

This document defines the HTTP surface of `recipe-web`. It is a hypermedia API (ADR-0001).

- A full page request returns `text/html`.
- An HTMX request (`HX-Request: true`) returns an HTML fragment.
- The export endpoints and the adapter endpoints return `application/json`. No other public endpoint returns JSON.
- The seven export endpoints use two schemes. Two use the session cookie. Five use HTTP Basic (section 2.7).
- The three adapter endpoints use HTTP Basic of an `ExportClient` account (section 2.11, ADR-0227).
- The health endpoints live on a separate internal listener (section 2.10). They are not part of the public surface.

URL policy:

- HTML routes have no version prefix. Example: `/recipes/R-100/versions/3`.
- The JSON export lives under `/export/v1/` and `/export/v2/`. A breaking change of the export document creates the next prefix (ADR-0019).
- The unit scope document breaks v1, so it lives under `/export/v2/` (section 6.4, ADR-0109 (aa)).
- The JSON contract of the adapter link lives under `/adapter/v1/` (section 10, ADR-0227).

Path values are the human identifiers from `domain-model.md`. The table gives the value object for each path value and the error for a bad value. The rule is in `reliability.md` 4.2. A path value that is a domain value object with its own error code returns that code with 422. A path value that names a resource returns `404 E-WEB-005` when the resource does not exist, also when the text cannot name one. The exemption to this rule follows the table.

| Path value | Value object | Bad value |
|---|---|---|
| `{code}` | `MachineCode` | `404 E-WEB-005` |
| `{uuid}` | `MachineId` (UUID) | `404 E-WEB-005` |
| `{path}` | `UnitPath` | `422 E-PLT-017` for a malformed text or segment. `422 E-PLT-002` for more than 5 segments. A valid path of a unit that does not exist: `404 E-WEB-005` |
| `{name}` | `TypeName` | `404 E-WEB-005` |
| `{ref}` | `ReferenceNumber` | `404 E-WEB-005` |
| `{n}`, `{m}` | version number | `404 E-WEB-005` |
| `{key}` | `ParameterKey` (UUID) | `404 E-WEB-005` for a malformed key (not a UUID), a key of a version that does not exist, or a key that a query does not find. `404 E-RCP-051` for a well-formed key that the existing draft does not hold |
| `{lang}` | `LangCode` | `422 E-RCP-027` for a malformed code. `404 E-WEB-005` for a code of a version that does not exist. `404 E-RCP-050` for a well-formed code that the existing draft does not hold. `422 E-WEB-008` for a code outside `i18n.translation_langs` on the route that writes a translation (ADR-0043) |
| `{login}` | `Login` | `404 E-WEB-005` |
| `{id}` | audit entry id | `404 E-WEB-005` |
| `{request_id}` | `LoadRequestId` (UUID) | On a route under `/adapter/v1/`: `404 E-LNK-004` for a malformed value or a load request that does not exist. On a UI route: `404 E-WEB-005` (ADR-0227) |

No path value holds an S7 address.

Exemption from the `E-WEB-005` rule. `E-WEB-005 NotFound` is for an unknown `{ref}`, `{n}`, `{code}`, or `{login}`, a malformed `{key}` (not a UUID), and a `{key}` or `{lang}` of a version that does not exist. `E-RCP-051 ParameterNotFound` and `E-RCP-050 TranslationNotFound` are for a well-formed `{key}` or `{lang}` that is absent from an existing draft. The draft commands of section 2.6 return them. The two DELETE rows of section 2.6 cite both codes with this rule.

Exemption of the adapter routes. A route under `/adapter/v1/` gives `404 E-LNK-004` in place of `404 E-WEB-005` for a bad `{request_id}`. It sends that code in the JSON error body of section 10. The UI routes with `{request_id}` of section 2.2 keep `404 E-WEB-005` (ADR-0227).

Query values. A query value of a `GET` route can name a resource that the route needs. It then follows the rule of the path value with the same value object, for example `parent_path`, `from`, and `rev` of section 2 (ADR-0037). A query value that only selects a message, such as `archived`, is a request field. A malformed value gives the code of its value object, or `422 E-WEB-008` when the value object has no code. The audit filter `actor` of section 2.9 is an exception (ADR-0051 (d)).

Request fields. `E-WEB-005` is for URL values only. A request field that names a machine that does not exist returns `404 E-PLT-019 MachineNotFound`, for example `machine_id` of `CreateRecipe` (ADR-0239 (k)). A request field that names a unit that does not exist returns `404 E-PLT-020 UnitNotFound`, for example `unit_path` of `AddParameter`. A missing parent in `AddUnit` returns `422 E-PLT-003 ParentNotFound`.

Mutating requests use `POST`. No route uses `PUT` or `DELETE`, because a form sends only `GET` and `POST` (ADR-0040). Every mutating request carries the CSRF token (section 7). The adapter routes of section 2.11 are the exception. They need no CSRF token and no `Origin` header (section 7.3, ADR-0227). Every mutating request on a `Draft` carries `row_version` (section 4).

Line ends. A browser sends each line end of a `textarea` as CRLF. `recipe-web` converts each CRLF of the fields `description_en`, `description`, and `change_note` to LF before the parse (ADR-0112). A lone CR stays, and the parse refuses it.

The use case names in the tables are the commands from `domain-model.md` section 5 and ADR-0016, and the queries of `domain-model.md` 5.5. A query is also a use case. It checks its permission first, in the same way as a command (R28). `ReportMachineState` of section 2.11 is an adapter report, not a command. It also checks its permission first (ADR-0227).

Every `GET` row of the tables of section 2 names its query use case, except the export rows. Four of them run the command `ExportVersion`. One runs the query `ListExportableRecipes`, and two run the command `ExportPlcConnection`. The row `GET /recipes/{ref}/compare` names no use case, because it only redirects to the diff route, which runs `DiffVersions` (ADR-0108 (e)). A form or preview query has the permission of the command that it prepares.

## 2. Endpoints

Columns: Method, Path, Use case, Permission, Request, Success, Errors. The error column lists the HTTP status and the error code from `reliability.md` section 1.2. Every endpoint can also return these codes:

- `401 E-WEB-004` (no session), `403 E-WEB-002` (no permission), `403 E-WEB-007` (CSRF). The five transfer routes of section 2.7 and the three adapter routes of section 2.11 return `401 E-WEB-012` or `401 E-IDN-003` in place of `E-WEB-004`.
- `413 E-WEB-003` (request too large), `422 E-WEB-008` (malformed field). The adapter routes return `422 E-LNK-009` in place of `E-WEB-008` (ADR-0227).
- `503 E-WEB-006` (read-only mode), `503 E-WEB-009` (timeout), `500 E-WEB-010` (internal error), `500 E-WEB-011` (a failed task or a failed read of random bytes, `reliability.md` 1.1 lists the causes).
- The storage codes `503 E-DB-001`, `503 E-DB-002`, `409 E-DB-003`, `503 E-DB-004`, `503 E-DB-005`, `409 E-DB-006`, `409 E-DB-007`, `500 E-DB-008`.
- The code of a bad path value (section 1).

The tables do not repeat these codes. In read-only mode every command route returns `E-WEB-006`, except `POST /login`, `POST /logout`, the seven export routes of section 2.7, and two adapter routes (section 5.1). These are `POST /adapter/v1/reports` and `POST /adapter/v1/load-requests/{request_id}/result` (ADR-0227). In that mode a page shows no control of a blocked command. A form route shows a notice in place of the form (`design-system.md` section 10.1, ADR-0113).

### 2.1 Auth and language

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| GET | `/login` | `GetLoginForm` | none | - | `200` login page. Sets the pre-session CSRF cookie (section 7.3) | - |
| POST | `/login` | `Login` | none | `login`, `password`, `csrf_pre` | `303` to `/recipes`. `303` to `/me/password` when `must_change_password` is set. Sets the session cookie | `401 E-IDN-003`, `429 E-IDN-005`, `303 E-IDN-007` (the redirect to `/me/password`), `E-IDN-004` (only in the event log and `security_event`. The client gets `401 E-IDN-003`) |
| POST | `/logout` | `Logout` | authenticated | CSRF token | `303` to `/login`. Deletes the session row and clears the cookie | - |
| POST | `/lang` | - (sets the cookie `recipe_lang`, section 8) | none | `lang` in `pl` or `en`, `csrf_pre` or CSRF token, `next` | `303` to `next` when `next` is a same-origin relative path. Otherwise `303` to `/recipes`. Sets the cookie `recipe_lang`. Works without a session and in read-only mode | - |

The response body and the response time of `POST /login` are the same for an unknown login, an inactive user, and a wrong password (section 7.4, A42).

Static files. `GET /static/*` serves the files of section 9, the style sheets `static/app.css` and `static/components.css` (ADR-0037), and the 8 font files of `design-system.md` section 5 under `/static/fonts/`. The route needs no session and has no use case. It is outside the `must_change_password` gate of section 7.4. The response sets `Cache-Control: public, max-age` with the value of `static.cache_max_age` (`reliability.md` 7.11).

### 2.2 Machines and units

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| GET | `/machines` | `ListMachines` | `RecipeView` | `q`, `page`, `show_archived`, optional `archived` | `200` list of live machines, `page.machines` rows per page. `show_archived=1` adds the archived machines, each with a link to `/machines/by-id/{uuid}` | - |
| GET | `/machines/new` | `GetMachineForm` | `MachineManage` | - | `200` form | - |
| POST | `/machines` | `CreateMachine` | `MachineManage` | `code`, `name`, `plc_platform`, `db_number`, `string_encoding`, `main_unit_name` | `303` to `/machines/{code}` | `409 E-PLT-001`, `422 E-PLT-024`, `422 E-PLT-050`, `422 E-PLT-051`, `422 E-PLT-053` |
| GET | `/machines/{code}` | `GetMachine` | `RecipeView` | optional `archived` | `200` page of the live machine with this code, with the unit tree. A `GET` with `HX-Request` and `HX-Target: machine-link-panel` renews the status part every `ui.link_poll_interval` (`reliability.md` 7.11, ADR-0227) | `404 E-WEB-005` |
| GET | `/machines/by-id/{uuid}` | `GetMachine` | `RecipeView` | - | `200` machine page of a live or an archived machine, with the unit tree. Read-only for an archived machine. On a live machine, a `GET` with `HX-Request` and `HX-Target: machine-link-panel` renews the status part every `ui.link_poll_interval` (`reliability.md` 7.11, ADR-0227) | `404 E-WEB-005` |
| POST | `/machines/{code}/rename` | `RenameMachine` | `MachineManage` | `machine_id`, `name` | `200` fragment. A request without `HX-Request` gets `303` to `/machines/{code}` | `404 E-WEB-005`, `409 E-PLT-010`, `409 E-PLT-059` |
| POST | `/machines/{code}/data-block` | `SetMachineDataBlock` | `MachineManage` | `machine_id`, `db_number` | `200` fragment. A request without `HX-Request` gets `303` to `/machines/{code}` | `404 E-WEB-005`, `409 E-PLT-010`, `422 E-PLT-024`, `422 E-PLT-050`, `422 E-PLT-051`, `409 E-PLT-059` |
| POST | `/machines/{code}/string-encoding` | `SetMachineStringEncoding` | `MachineManage` | `machine_id`, `string_encoding` | `200` fragment. A request without `HX-Request` gets `303` to `/machines/{code}` | `404 E-WEB-005`, `409 E-PLT-010`, `409 E-PLT-054`, `422 E-PLT-053`, `409 E-PLT-059` |
| GET | `/machines/{code}/connection/edit` | `GetPlcConnectionForm` | `MachineManage` | `machine_id`, optional without `HX-Request` (ADR-0239 (l)) | `200` form with the connection fields of the platform of the machine and the hidden fields `row_version` and `machine_id` | `404 E-WEB-005`, `409 E-PLT-059`, `422 E-WEB-008` |
| POST | `/machines/{code}/connection` | `SetPlcConnection` | `MachineManage` | `row_version`, `machine_id`, `host`, `rack`, `slot`, `port`, `address`, `comm_mode`, `login`, `password` | `200` fragment with `HX-Trigger: {"rowVersion": <new>}`. A request without `HX-Request` gets `303` to `/machines/{code}` | `404 E-WEB-005`, `409 E-PLT-010`, `422 E-PLT-022`, `422 E-PLT-023`, `422 E-PLT-025`, `422 E-PLT-026`, `422 E-PLT-028`, `422 E-PLT-055`, `409 E-PLT-057`, `422 E-PLT-058`, `409 E-WEB-013` |
| POST | `/machines/{code}/archive` | `ArchiveMachine` | `MachineManage` | `machine_id`, CSRF token | `303` to `/machines?archived={code}` (ADR-0037) | `404 E-WEB-005`, `409 E-PLT-011`, `409 E-LNK-003` (ADR-0227), `409 E-PLT-059` |
| POST | `/machines/{code}/load-requests/{request_id}/cancel` | `CancelRecipeLoad` | `RecipeLoadRequest` | CSRF token | `200` fresh action part `#machine-link-actions`. A request without `HX-Request` gets `303` to `/machines/{code}` (ADR-0227) | `404 E-WEB-005`, `409 E-LNK-005`, `409 E-LNK-006` |
| POST | `/machines/{code}/load-requests/{request_id}/release` | `ReleaseRecipeLoad` | `RecipeLoadRequest` | CSRF token | `200` fresh action part `#machine-link-actions`. A request without `HX-Request` gets `303` to `/machines/{code}` (ADR-0227) | `404 E-WEB-005`, `409 E-LNK-017` |
| GET | `/machines/{code}/units` | `GetUnitTree` | `RecipeView` | - | `200` fragment of the whole unit tree. A request without `HX-Request` gets the page of the tree (ADR-0037) | `404 E-WEB-005` |
| GET | `/machines/{code}/units/new` | `GetUnitForm` | `UnitManage` | optional `parent_path`, `machine_id`, optional without `HX-Request` (ADR-0239 (l)) | `200` form | `404 E-WEB-005`, `409 E-PLT-059`, `422 E-WEB-008` |
| POST | `/machines/{code}/units` | `AddUnit` | `UnitManage` | `machine_id`, `parent_path` (empty for a main unit), `segment`, `name` | `200` tree fragment with the new unit as the focus unit. A request without `HX-Request` gets `303` to `/machines/{code}` (ADR-0037) | `404 E-WEB-005`, `422 E-PLT-002`, `422 E-PLT-003`, `409 E-PLT-004`, `409 E-PLT-009`, `409 E-PLT-010`, `422 E-PLT-017`, `409 E-PLT-059` |
| GET | `/machines/{code}/units/{path}` | `GetUnit` | `RecipeView` | - | `200` unit detail | `404 E-WEB-005` |
| POST | `/machines/{code}/units/{path}/rename` | `RenameUnit` | `UnitManage` | `machine_id`, `name` | `200` fragment. A request without `HX-Request` gets `303` to `/machines/{code}/units/{path}` | `404 E-WEB-005`, `409 E-PLT-009`, `409 E-PLT-059` |
| POST | `/machines/{code}/units/{path}/archive` | `ArchiveUnit` | `UnitManage` | `machine_id`, CSRF token | `303` to `/machines/{code}?archived={path}`. The unit and its descendants are archived (ADR-0037) | `404 E-WEB-005`, `409 E-PLT-009`, `409 E-PLT-012`, `409 E-PLT-014`, `409 E-PLT-008`, `409 E-PLT-059` |

`q` of `ListMachines` is a `Text`. It matches a part of the code or of the name, with no difference between upper and lower case. The rows come in the order of the code number. `page` starts at 1 (ADR-0037).

A malformed `parent_path` of `GetUnitForm` gives the code of `UnitPath` (section 1). A valid `parent_path` of a unit that is not live gives `404 E-WEB-005`. A live parent of depth 5 gives `422 E-PLT-002`, because its child would have six levels.

`archived` holds the code or the unit path of the last archive. The page shows a success message only when the query finds that machine or unit archived (ADR-0037).

Data block number (ADR-0156). `recipe-web` turns an empty `db_number` text into no value. The rule of the number is in `domain-model.md` 2.1. The machine page shows the number of an S7 machine and its edit form. The connection form has no `db_number` field.

Machine identity of a form under `/machines/{code}` (ADR-0239). ADR-0239 holds the rules. This summary names the routes and the answers:

- The forms of the rename, the archive, the data block, and the STRING encoding of a machine hold the hidden field `machine_id`. The forms of `AddUnit`, `RenameUnit`, `ArchiveUnit`, and both `DefineUdt` routes hold it too.
- The connection form follows ADR-0235 and `E-PLT-057`. The forms of a load request need no field, because the request id names the machine.
- When the live machine of the code has another id than the sent `machine_id`, the request gets `409 E-PLT-059` and no form. This also holds for the id of an archived machine.
- A missing or malformed `machine_id` gets `422 E-WEB-008` for the field `machine_id`.
- The form requests `GET .../units/new`, `GET .../types/new`, and `GET .../connection/edit` accept `machine_id` as a query value with the same compare (ADR-0239 (l)).
- An HTMX request for one of these forms without `machine_id` gets `422 E-WEB-008` with one line that asks for a reload, and no form. A request without `HX-Request` and without the value gets the form of the live machine.
- The form query of these routes checks the permission before the route reads `machine_id` (ADR-0046 (a)). The line of a hidden or query `machine_id` has no link (ADR-0239 (n)). `connection/edit` refuses an unknown query key with `422 E-WEB-008`, as the two other routes do.
- After a committed save, a read for another machine gives the notice of a saved change and no form (ADR-0239 (m), ADR-0163).

PLC connection record (ADR-0154). The machine page shows the record without the password. It shows the text "password stored" or "no password" in place of the password. The rules of the edit form follow:

- The form shows only the fields of the platform. An S7 platform shows the fields of both modes, because the page has no script for a dynamic form (section 9). The answer lists each field that the selected mode does not use. The password input has `type="password"`, `autocomplete="new-password"`, and never a `value`. The form has `hx-sync="closest form:drop"`.
- The request holds every field of both platform shapes. `recipe-web` turns an empty field text into no value. Thus a field of the other shape with a value gives `422 E-PLT-022`.
- The field `comm_mode` holds a mode of the platform (ADR-0230 (b)). On an S7 platform it accepts `S7Comm`, `OpcUa`, or an empty text. An empty text means `S7Comm` (ADR-0230 (c)). A form of a release before ADR-0235 has no `machine_id` and gets `422 E-WEB-008` (ADR-0235 (c)). A field that the platform has and the selected mode does not use gives `422 E-PLT-028` (ADR-0230 (e)).
- An address of the mode `RestApi` outside the grammar of ADR-0230 (i) gives `422 E-PLT-055`. If the mode of the sent form is `RestApi` and the server refuses the form, the answer clears the field `address`. This covers `E-PLT-055`, a parse failure of the address (`422 E-WEB-008`), and every other `422 E-WEB-008` of the form. The address can hold userinfo, so the answer never shows it again. This is an exception to ADR-0041 (e). The other fields keep their sent values, and each error line stands under its own field (ADR-0230 (k)).
- An empty `password` field keeps the stored password. `domain-model.md` 2.1 gives the rule of the connection target and the refusal `422 E-PLT-058` on `password` (ADR-0235 (f), (g)). A mode without credentials deletes the stored password.
- `row_version` is the version of the record. A machine without a record has `row_version` 0. A mismatch gives `409 E-WEB-013`. The command also compares the `row_version` of its unlocked read under the lock (ADR-0235 (h)).
- `machine_id` is the id of the machine that the server rendered. The id of another live machine gives `409 E-PLT-057`, also before a refusal renders the form again. Neither the fragment nor the error page of `E-PLT-057` holds a connection form. A missing or malformed `machine_id` gets `422 E-WEB-008` for the field `machine_id` (ADR-0235 (a) to (e)).

`/machines/{code}` and every route under it resolve to the live machine with that code. An archived machine keeps its history at `/machines/by-id/{uuid}`, because a new machine can use its code (A32, ADR-0021).

`ArchiveMachine` is blocked while a recipe of the machine has a live `Draft` (`E-PLT-011`). The recipes stay readable. `ArchiveUnit` is blocked while the live `Draft` of a recipe references the unit or a descendant (`E-PLT-012`). It is also blocked while the `Approved` version of a recipe references them (`E-PLT-014`), and when the unit is the last live main unit (`E-PLT-008`). A unit that is already archived gives `E-PLT-009` (ADR-0029).

`ArchiveMachine` is also blocked while a load request of the machine has the effective state `claimed` or `unknown` (`E-LNK-003`). It ends a `pending` request of the machine as `cancelled`, or as `expired` after its claim deadline (ADR-0227).

Link panel (ADR-0227). The page of a live machine holds the status part `#machine-link-panel` and the action part `#machine-link-actions`. The page of an archived machine holds no link panel. The rules of the panel follow:

- The action part holds the cancel form for an effective `pending` request and the release form for an effective `unknown` request. A person without `RecipeLoadRequest` sees neither form.
- The release form tells the person to check the machine before the release.
- `{request_id}` of the cancel and the release route names a load request of the machine of `{code}`. A request of another machine gives `404 E-WEB-005`.
- A cancel of a `cancelled` request gives `200` and writes nothing. A release of a request with `released_at` gives `200` and writes nothing, also after a late result.
- A passive request is a `GET` of `/machines/{code}` or `/machines/by-id/{uuid}` with `HX-Request: true` and `HX-Target: machine-link-panel`. It runs the query `GetMachineLink` with `RecipeView` and gives only the status part. Section 7.2 gives its rules.

### 2.3 Types

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| GET | `/machines/{code}/types` | `ListTypes` | `RecipeView` | - | `200` list of UDTs, one row per revision. Inside one name the latest revision comes first | `404 E-WEB-005` |
| GET | `/machines/{code}/types/new` | `GetUdtForm` | `UdtManage` | optional `from` (ADR-0037), `machine_id`, optional without `HX-Request` (ADR-0239 (l)) | `200` form. With `from`, the form of a new revision of `from` with the members of its latest revision | `404 E-WEB-005`, `409 E-PLT-059`, `422 E-WEB-008` |
| POST | `/machines/{code}/types` | `DefineUdt` | `UdtManage` | `machine_id`, `name`, `members[i].name`, `members[i].type` (a `TypeExpr`), optional `add` (ADR-0037) | `303` to the new type. With `add=1`, the query `GetUdtForm` runs in place of `DefineUdt`. Then `200` with the form, the sent rows, and one more empty row | `422 E-PLT-005`, `422 E-PLT-006`, `422 E-PLT-013`, `409 E-PLT-015`, `422 E-PLT-016`, `422 E-PLT-018`, `422 E-PLT-021`, `409 E-PLT-059` |
| GET | `/machines/{code}/types/{name}` | `GetTypeTree` | `RecipeView` | optional `rev` | `200` type tree of the latest revision, or of `rev`. A machine on `S7_300`, `S7_1200`, or `S7_1500` also gets the S7 layout (ADR-0108 (h)) | `404 E-WEB-005` |
| POST | `/machines/{code}/types/{name}/revisions` | `DefineUdt` | `UdtManage` | same as `POST /types`. The server sets `supersedes` | `303` to the new revision | same as `POST /types`, and `409 E-PLT-052` (ADR-0159) |
| GET | `/machines/{code}/types/{name}/usage` | `GetTypeUsage` | `RecipeView` | optional `rev`, `page` | `200` list of recipes and parameters that use the revision, directly or through another type. `page.type_usage` rows per page | `404 E-WEB-005` |

A malformed `from` gives `404 E-WEB-005`, as a malformed `{name}` does. A `rev` that is not a revision number, or a revision that does not exist, gives `404 E-WEB-005`. The usage list shows the versions `Draft`, `Approved`, and `Retired` of the recipes that are not deleted (ADR-0037).

The struct name `new` gives `422 E-WEB-008`, because the route `/types/new` would hide the page of the struct (ADR-0037).

A UDT is immutable. A second `POST` creates a new revision (ADR-0006). The usage query is the "where used" view that the rebind workflow needs (ADR-0018).

The type page of a machine on `S7_300`, `S7_1200`, or `S7_1500` shows the table S7 layout after the type tree (ADR-0108 (h)). The table has one row per struct member in the order of the tree. An array is one row. Each row has the path, the type, and the offset as `<byte>.<bit>`. A sentence before the table says that the offsets apply to a data block with standard access. A sentence after the table gives the size in bytes.

A machine on `CodesysIec` or `TwinCat3` gets no S7 layout. The placement rules are in ADR-0017 and ADR-0108 (g).

The fields `members[i].type` of `DefineUdt` and `type` of section 2.6 carry a `TypeExpr` (`domain-model.md` 2.1). Examples: `INT`, `STRING(20)`, `ST_Zone@3`, `ARRAY[1..8] OF REAL`, `ARRAY[0..1,1..2] OF ST_Zone@3`. The internal operation `EnsureDerivedType` resolves the expression and creates a missing `STRING(n)`, `WSTRING(n)`, or array type (`domain-model.md` 5.1). A bad expression returns `422 E-PLT-013`. The exception is a member of `DefineUdt` whose type is not on the platform, which returns `422 E-PLT-006`. A type above a size limit returns `422 E-PLT-018` (`domain-model.md` 2.1).

### 2.4 Recipes

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| GET | `/recipes` | `ListRecipes` | `RecipeView` | `q`, `machine`, `status`, `page`, `show_deleted` | `200` list, `page.recipes` rows per page. Deleted recipes are hidden. `show_deleted=1` runs `ListDeletedRecipes` with `RecipeRestore` and adds the deleted recipes (ADR-0043) | - |
| GET | `/recipes/new` | `GetRecipeForm` | `RecipeCreate` | - | `200` form | - |
| POST | `/recipes` | `CreateRecipe` | `RecipeCreate` | `machine_id`, `reference_number`, `name`, `change_note` | `303` to `/recipes/{ref}/versions/1` | `409 E-RCP-001`, `409 E-PLT-010`, `404 E-PLT-019` |
| GET | `/recipes/{ref}` | `GetRecipe` | `RecipeView` | `page` | `200` recipe page with version list, `page.versions` rows per page | `404 E-WEB-005`, `409 E-RCP-012` |
| POST | `/recipes/{ref}/rename` | `RenameRecipe` | `RecipeEdit` | `name` | `200` fragment | `404 E-WEB-005`, `409 E-RCP-012` |
| POST | `/recipes/{ref}/delete` | `DeleteRecipe` | `RecipeDelete` (conditional, section 3) | CSRF token | `303` to `/recipes` | `404 E-WEB-005`, `409 E-RCP-010`, `409 E-RCP-026`, `409 E-RCP-012` |
| POST | `/recipes/{ref}/restore` | `RestoreRecipe` | `RecipeRestore` | CSRF token | `303` to `/recipes/{ref}` | `404 E-WEB-005`, `409 E-RCP-025`, `409 E-PLT-010` |

`DeleteRecipe` discards the live `Draft` in the same transaction.

Machine of a new recipe (ADR-0239 (i) to (k)). Each option of the machine select of `GET /recipes/new` has the id of a live machine as its value.

- `POST /recipes` sends that id in `machine_id`. A body with `machine_code` gets `422 E-WEB-008` with one line (ADR-0138).
- An empty or malformed `machine_id` gets `422 E-WEB-008` under the select. No machine with the id gives `404 E-PLT-019`.
- An archived machine gives `409 E-PLT-010` with the code of that machine, also when a new machine uses the code.

`q` is a `Text`. It matches a part of the reference number or of the name, with no difference between upper and lower case. `machine` follows the rule of the path value `{code}` (section 1). `status` is `draft`, `approved`, or `retired` and keeps a recipe with a version in that state. The rows come in the byte order of the reference number (ADR-0043).

A deleted recipe. An Administrator reads its recipe page and its version pages with the state "Deleted" and no form.

Every other `GET` route with `{ref}` of sections 2.4 to 2.6 answers `409 E-RCP-012` to every other role. A form route, such as `.../versions/new` or `.../parameters/new`, answers `409 E-RCP-012` to every role with the permission of its command (ADR-0043, ADR-0046). The approval preview is a form route. The diff route of section 2.5 and the history route of section 2.9 follow the rule of the other `GET` routes. An Administrator reads them, and every other role gets `409 E-RCP-012` (ADR-0050, ADR-0051).

The recipe page holds the delete form in a danger disclosure for a role with `RecipeDelete`. The list with `show_deleted=1` holds a restore form in each deleted row. The pages of a deleted recipe keep no form that writes (ADR-0049, ADR-0108 (d)). The version page keeps the compare form, because it sends a `GET` request.

### 2.5 Versions

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| GET | `/recipes/{ref}/versions` | `ListVersions` | `RecipeView` | `page` | `200` version list fragment, `page.versions` rows per page | `404 E-WEB-005`, `409 E-RCP-012` |
| GET | `/recipes/{ref}/versions/new` | `GetVersionForm` | `VersionCreate` | - | `200` form with `based_on` and `change_note` | `404 E-WEB-005`, `409 E-RCP-012` |
| POST | `/recipes/{ref}/versions` | `CreateVersion` | `VersionCreate` | `based_on` (version number, optional), `change_note` | `303` to the new `Draft`. The draft page lists only the outdated parameters, which need a rebind. A base version can reference an archived unit, an archived machine, or a type that is not on the platform. Then the server returns `422 E-RCP-020` with the items and creates no draft | `404 E-WEB-005`, `409 E-RCP-011`, `409 E-RCP-012`, `409 E-PLT-010`, `422 E-RCP-020`, `422 E-RCP-021`, `422 E-WEB-008` (`based_on`) |
| GET | `/recipes/{ref}/versions/{n}` | `GetVersion` | `RecipeView` | `page` and `unit` for the parameter table (ADR-0043 (j)) | `200` version page. Editable forms only for a `Draft` and a user with `ParameterEdit`. The header of an `Approved` or a `Retired` version shows `content_sha256`. The page shows the compare form when the recipe has two or more versions (ADR-0108 (c), (d)) | `404 E-WEB-005`, `409 E-RCP-012`, `503 E-WEB-009` the check of an `Approved` version passes `timeout.export`, `500 E-WEB-011` the task of that check fails (ADR-0122) |
| GET | `/recipes/{ref}/versions/{n}/approve` | `GetApprovalPreview` | `VersionApprove` | `kind`, `page`, `rv` (ADR-0050) | `200` approve page. Shows the diff against the current `Approved` version. Limit changes are highlighted. Lists the outdated parameters and offers the flag `allow_outdated`. Shows the blockers of the approval (ADR-0049) | `404 E-WEB-005`, `409 E-RCP-007`, `409 E-RCP-012` |
| POST | `/recipes/{ref}/versions/{n}/approve` | `ApproveVersion` | `VersionApprove` | `row_version`, `allow_outdated` (default `false`), CSRF token | `200` version page. Shows the retired version number when one exists. An already approved version with `row_version == expected + 1` returns the same page without a change | `404 E-WEB-005`, `409 E-RCP-007`, `409 E-RCP-012`, `409 E-RCP-015`, `409 E-WEB-001`, `422 E-RCP-008`, `422 E-RCP-016`, `422 E-RCP-020`, `422 E-RCP-022`, `422 E-RCP-023`, `422 E-RCP-024`, `422 E-RCP-056`, `422 E-RCP-057`, `422 E-RCP-058`, `500 E-EXP-004` |
| POST | `/recipes/{ref}/versions/{n}/retire` | `RetireVersion` | `VersionRetire` | `row_version`, CSRF token | `200` version page | `404 E-WEB-005`, `409 E-RCP-009`, `409 E-RCP-012`, `409 E-WEB-001` |
| POST | `/recipes/{ref}/versions/{n}/discard` | `DiscardDraft` | `VersionDiscard` | `row_version`, CSRF token | `303` to `/recipes/{ref}` | `404 E-WEB-005`, `409 E-RCP-007`, `409 E-RCP-012`, `409 E-WEB-001` |
| POST | `/recipes/{ref}/versions/{n}/load` | `RequestRecipeLoad` | `RecipeLoadRequest` | `load_request_id` (UUID), CSRF token | `200` fragment `#version-load` with the state of the request and a fresh load form. A request without `HX-Request` gets `303` to the machine page of the recipe (ADR-0227) | `404 E-WEB-005`, `409 E-PLT-010`, `409 E-LNK-001`, `409 E-LNK-002`, `409 E-LNK-003`, `409 E-LNK-014`, `409 E-LNK-015`, `409 E-LNK-018`, `503 E-WEB-009` the `loadable` check gets no permit or passes `timeout.export`, `500 E-WEB-011` the pre-check task fails (ADR-0227 (ao)) |
| POST | `/recipes/{ref}/versions/{n}/rebind` | `RebindTypeRevision` | `ParameterEdit` | `row_version`, `from_type_id`, `to_type_id`, one field `new_member_values[<key>]<leaf path>` per new member leaf (ADR-0039) | `200` parameter table fragment | `404 E-WEB-005`, `409 E-RCP-002`, `409 E-RCP-012`, `409 E-WEB-001`, `422 E-RCP-005`, `422 E-RCP-021`, `422 E-RCP-022`, `422 E-RCP-028`, `422 E-RCP-029`, `422 E-RCP-052`, `422 E-RCP-055`, `422 E-RCP-056`, `422 E-RCP-057`, `422 E-RCP-058`, `422 E-PLT-018` |
| GET | `/recipes/{ref}/versions/{n}/diff/{m}` | `DiffVersions` | `RecipeView` | `kind`, `page` (ADR-0050) | `200` parameter diff between versions `n` and `m` | `404 E-WEB-005`, `409 E-RCP-012` |
| GET | `/recipes/{ref}/compare` | - (redirect only) | authenticated | `n`, `m` (version numbers, ADR-0108 (e)) | `303` to `/recipes/{ref}/versions/{max(n,m)}/diff/{min(n,m)}` | `404 E-WEB-005` (malformed `{ref}`), `422 E-WEB-008` |

A version with `based_on` empty starts with no parameters. The approve `POST` is idempotent (section 4). It returns `422 E-RCP-024` for an outdated parameter unless `allow_outdated` is `true`. The audit entry `VersionApproved` records the flag (A29, ADR-0018).

`RebindTypeRevision` moves every parameter of the draft whose type uses `from_type_id` to `to_type_id` (`domain-model.md` 5.2). A failed rebind returns one `E-RCP-028` or `E-RCP-029` line per failing parameter and changes nothing.

The request holds one field per new member leaf. The field name is `new_member_values[<key>]` followed by the leaf path, where `<key>` is the `ParameterKey`. The field holds the text of the leaf (ADR-0039). A duration or instant leaf is an IEC literal. A new member leaf without a field gives `E-RCP-028`.

Only a user with `ParameterEdit` on a live `Draft` gets the rebind forms, with at most `form.rebind_leaves` new member fields on one page (ADR-0044).

`based_on` of `CreateVersion` is a request field. A number that names no version of the recipe gives `422 E-WEB-008` with the field `based_on` (ADR-0043).

The approve page is the review step of the approval (ADR-0049). It runs the checks of the approval without a write and shows each blocker. With a blocker, it shows no approve form. The retire and the discard forms stand in danger disclosures on the version page. An HTMX success of the approval and of the retirement sets `HX-Push-Url` to the path of the version page.

The diff compares the definition, the value per leaf, the limit rows, and the translations of each parameter, matched by `key`. In `.../diff/{m}`, `m` is the old side. The page groups the changes by kind. `kind` names one section, and `page` counts the pages of that section, with `page.diff` parameters per page (ADR-0050). The preview carries the `row_version` of its first page in `rv`.

The compare form of the version page has the lists `n` and `m`, which hold each version number of the recipe. It sends `GET /recipes/{ref}/compare` and no CSRF token (ADR-0037, ADR-0108 (d)). The compare route runs no use case, reads no data, and writes nothing. A missing key, an unknown key, or a value that is not a version number gives `422 E-WEB-008`. The diff route then checks the permission and the versions.

The header of an `Approved` or a `Retired` version shows the field `content_sha256` of section 6. A `Draft` shows no content hash (ADR-0108 (c)).

The version page of an `Approved` version shows a notice when a value, a limit, or an S7 address breaks a current rule (ADR-0119 (l)). The notice gives the code of each broken rule. The export link names the notice in `aria-describedby`, and the page reads the values of every parameter to run the check (ADR-0119 (m)). The check takes a permit of `export.permits` and runs inside `timeout.export` (ADR-0122).

Load request (ADR-0227). The rules of the load form and of its route follow:

- The version page holds the load form only for an `Approved` version of a live machine, when the version is loadable. A person without `RecipeLoadRequest` sees no load form.
- For a machine with the string encoding `Utf8`, the version page shows a notice in place of the load form. Such a machine gets no load.
- `load_request_id` is a UUID that the server makes at each render of the form. The command stores it as the id of the new load request.
- A known `load_request_id` with the same machine, recipe, and version gives the stored request with its state and writes nothing. A known id with other values gives `409 E-LNK-018`.
- For a new id, the command runs the `loadable` check of the version page before its transaction. That check takes a permit of `export.permits` and runs inside `timeout.export`.
- `domain-model.md` 5 gives the order of the rules.

### 2.6 Parameters

All routes in this group are under `/recipes/{ref}/versions/{n}`. A mutating route works only when version `n` is a live `Draft` (I3). Otherwise the server returns `409 E-RCP-002`.

Every mutating route in this group can also return `409 E-WEB-001`. Every route of this group returns `409 E-RCP-012` when the recipe is deleted. The exception is a `GET` route that shows data, for a user with `RecipeRestore` (ADR-0043). Every mutating route with `{key}` can also return `404 E-RCP-051` when the draft does not hold the key (section 1). The tables do not repeat these codes, except in the two removal rows.

The routes of `SetParameterValue`, `ReplaceLimits`, `RemoveParameter`, `UpsertTranslation`, and `RemoveTranslation` run the query `GetParameterForm` first. That query gives `500 E-DB-008` when the resolution of the stored parameter type fails, or when the stored type has no type text. A missing row on the array chain of the root, the root row or an element row, leaves the type without a type text. The query gives `500 E-DB-008` for two kept type rows with one identifier too. A member type that the platform does not hold keeps `422 E-PLT-013`. For the route of `UpdateParameterDefinition`, the query returns the form when the stored type does not resolve, so the user can replace the type (ADR-0195).

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| GET | `.../parameters` | `ListParameters` | `RecipeView` | `unit` (path filter), `page` | `200` parameter table fragment, grouped by unit, 100 rows per page. A parameter whose type does not resolve has no value text. The table of an approved version keeps the `500 E-DB-008` of `GetVersion` (ADR-0195) | `404 E-WEB-005`, `503 E-WEB-009` the read check passes `timeout.validation`, `500 E-WEB-011` the task of the read check fails (ADR-0122) |
| GET | `.../parameters/new` | `GetParameterForm` | `ParameterEdit` | `unit` | `200` empty parameter form. The server generates `key` at `AddParameter` (A40) | `404 E-WEB-005`, `409 E-RCP-002` (ADR-0043 (k)) |
| POST | `.../parameters` | `AddParameter` | `ParameterEdit` | `row_version`, `unit_path`, `tag`, `name_en`, `description_en`, `type` (a `TypeExpr`), `s7_address`, optional `plc_symbol`, `ordinal`, the value fields (one per leaf, required), `limits[i].leaf_path`, `limits[i].min`, `limits[i].max`, `limits[i].max_length` (`limits[]` can be empty). Optional: `fields` and `limit_mode` (ADR-0039) | `200` parameter row fragment with the new `key`. With `fields=1` or `limit_mode`, the query `GetParameterForm` runs in place of `AddParameter`. Then `200` with the form and the leaf rows of the sent type | `409 E-RCP-014`, `409 E-RCP-059`, `422 E-RCP-003`, `422 E-RCP-004`, `422 E-RCP-005`, `422 E-RCP-006`, `422 E-RCP-017`, `422 E-RCP-018`, `422 E-RCP-019`, `422 E-RCP-021`, `422 E-RCP-022`, `422 E-RCP-023`, `422 E-RCP-053`, `422 E-RCP-054`, `422 E-RCP-055`, `422 E-RCP-056`, `422 E-RCP-057`, `422 E-RCP-058`, `409 E-PLT-009`, `422 E-PLT-013`, `422 E-PLT-018`, `404 E-PLT-020` |
| GET | `.../parameters/{key}` | `GetParameter` | `RecipeView` | - | `200` parameter detail or edit form. For a parameter whose type does not resolve, the page shows the definition without the value grid. A reader who gets the edit form of a live draft gets the definition form (ADR-0195) | `404 E-WEB-005` |
| POST | `.../parameters/{key}/definition` | `UpdateParameterDefinition` | `ParameterEdit` | `row_version`, `unit_path`, `tag`, `name_en`, `description_en`, `type` (a `TypeExpr`), `s7_address`, optional `plc_symbol`, `ordinal`. When `type` names a different type than the current one: also the value fields and `limits[i].leaf_path`, `limits[i].min`, `limits[i].max`, `limits[i].max_length`, all required. Otherwise the value fields and the limit fields come as a pair. A request with both replaces both. A request with neither keeps both. A request with one part alone gives `422 E-WEB-008`. `recipe-web` checks this rule before the use case (ADR-0213 (i)). Optional `fields` and `limit_mode` (ADR-0039) | `200` parameter summary fragment and the clean form out of band (ADR-0041 (h), ADR-0126 (h)). The HTMX answer also replaces the English base text `#translations-base` out of band and no translation row (ADR-0111 (i)). With `fields=1` or `limit_mode`, the query `GetParameterForm` runs in place of the command. Then `200` with the form | same as `AddParameter`. Missing value fields after a type change are `422 E-RCP-005` |
| POST | `.../parameters/{key}/value` | `SetParameterValue` | `ParameterEdit` | `row_version`, the value fields (one per leaf) | `200` value fragment | `422 E-RCP-004`, `422 E-RCP-005`, `422 E-RCP-021`, `422 E-RCP-022`, `422 E-RCP-055` |
| GET | `.../parameters/{key}/limits` | `GetLimits` | `RecipeView` | - | `200` limits table fragment, one row per leaf path. `[*]` is one row for all elements of an array | `404 E-WEB-005` |
| POST | `.../parameters/{key}/limits` | `ReplaceLimits` | `ParameterEdit` | `row_version`, `limits[i].leaf_path`, `limits[i].min`, `limits[i].max`, `limits[i].max_length` | `200` limits fragment | `422 E-RCP-004`, `422 E-RCP-006`, `422 E-RCP-017`, `422 E-RCP-018`, `422 E-RCP-019`, `422 E-RCP-021`, `422 E-RCP-022`, `422 E-RCP-055` |
| GET | `.../parameters/{key}/translations` | `GetTranslations` | `RecipeView` | - | `200` translation table fragment | `404 E-WEB-005` |
| POST | `.../parameters/{key}/translations/{lang}` | `UpsertTranslation` | `ParameterEdit` | `row_version`, `name`, `description` | `200` translation fragment | `422 E-RCP-027` |
| POST | `.../parameters/{key}/translations/{lang}/delete` | `RemoveTranslation` | `ParameterEdit` | `row_version`, CSRF token | `200` row fragment of `{lang}` without a stored translation (ADR-0111) | `422 E-RCP-027`, `404 E-WEB-005` (malformed `{key}` or missing version), `404 E-RCP-051` (`{key}` not in the draft), `404 E-RCP-050` (`{lang}` not in the draft) |
| POST | `.../parameters/{key}/delete` | `RemoveParameter` | `ParameterEdit` | `row_version`, CSRF token | `200` parameter table fragment | `404 E-WEB-005` (malformed `{key}` or missing version), `404 E-RCP-051` (`{key}` not in the draft) |

Rules:

- A command touches only its own rows. `SetParameterValue` reads the stored limits and writes no `parameter_limit` or `parameter_translation` row. `ReplaceLimits` replaces all limit rows of one parameter and nothing else. `UpsertTranslation` writes one language.
- The field `plc_symbol` is the PLC symbol of the parameter, a `PlcSymbol` (ADR-0231 (a), (b)). An empty field text means no symbol. On `UpdateParameterDefinition`, an empty text deletes the symbol. A bad text gives `422 E-WEB-008` for the field. Two symbols of one version that differ only in case give `409 E-RCP-059` (ADR-0231 (d), I29). The symbol is optional on every platform and does not replace `s7_address` (ADR-0231 (g), (h)). No route of this group reads the mode of the connection record.
- The form identifies a parameter by `key`. A `tag` can change through `UpdateParameterDefinition`. The parameter page shows the current `tag`.
- The form sends one value field per leaf. The field name is `value` followed by the leaf path, for example `value[3]` or `value.zone.hold` (ADR-0039). The server builds the `ParameterValue` from all value fields. A missing leaf (a partial value) is `422 E-RCP-005`. A request with value fields has the larger body limit of section 7.6.
- A key outside the fields of the route, a malformed leaf path, a `[*]` segment, or a duplicate key in the form body is `422 E-WEB-008`. A bound text of a limit row above `form.limit_text_max` bytes is also `422 E-WEB-008`. The HTML of the editor sends such a body only when a user types a bound text above `form.limit_text_max` bytes into a limit input. The server treats each such body as a changed request (ADR-0138 (b) to (d), ADR-0225). The answer to a changed body, also a malformed hidden field, has one line, no other bad field, and no out-of-band form. A well-formed leaf path of a value field that the type does not hold is `422 E-RCP-005`. Only a body without such a fault gets a list of ADR-0041 (a) or (b), and reaches the command after `recipe-web` finds no bad field.
- With `fields=1` or `limit_mode`, the route keeps the operation of its command. In read-only mode it answers `503 E-WEB-006` (ADR-0039).
- A `duration` or `instant` leaf in a value field, `limits[i].min`, `limits[i].max`, and `new_member_values` is an IEC literal, for example `T#1s` (`domain-model.md` 2.1). The server stores the count of the base unit.
- `AddParameter` always carries the value fields, and `limits[]` can be empty. `UpdateParameterDefinition` carries the value fields and `limits[]` when the type changes. Then both replace the old value and the old limits. Without a type change, a request with both also replaces them. A request without them keeps the value and the limits unchanged. A request with one part alone gives `422 E-WEB-008` (ADR-0213 (i)). `SetParameterValue` and `ReplaceLimits` change one of them without a type change.
- The parameter table is paginated. A `Draft` with more than 100 parameters shows one unit per page by default.
- The parameter table of the version page has the column Value after the column Type (ADR-0108 (a), (b), ADR-0121). A parameter of a primitive type shows the text of its leaf. The cell holds at most `table.value_chars` characters (`reliability.md` section 7.11). A longer text ends with `…`. An array or a struct shows a fixed word. The table read loads the values of one page only, through the port method `parameter_values`. A stored part that breaks a current rule gets a field line, and the answer stays `200` (ADR-0118 (c)). A stored part that fails the earlier rule set gives `500 E-DB-008` (ADR-0118 (d)). The row fragment of `AddParameter` shows the canonical text of the new value.
- A save toast of a command after which the draft stays a live draft names the new `row_version`. The number equals `rowVersion` in `HX-Trigger` (section 4, ADR-0108 (f)).

### 2.7 Export

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| GET | `/export/v1/recipes/{ref}/approved` | `ExportVersion` | `VersionExport` | - | `200 application/json`. The `Approved` version. `loadable` follows section 6.1 | `404 E-WEB-005` no such recipe, `404 E-EXP-001` no approved version (a deleted recipe has none, I14), `500 E-EXP-002` content hash mismatch, `500 E-EXP-004` serializer error |
| GET | `/export/v1/recipes/{ref}/versions/{n}` | `ExportVersion` | `VersionExportHistory` | - | `200 application/json`. An `Approved` or `Retired` version. `loadable` follows section 6.1 | `404 E-WEB-005` no such recipe or version, `409 E-EXP-003` version is a `Draft` or discarded, `409 E-RCP-012` recipe deleted, `500 E-EXP-002`, `500 E-EXP-004` |
| GET | `/export/v1/machines/{code}/recipes` | `ListExportableRecipes` | `VersionExport` | - | `200 application/json`. The machine and its recipes with an `Approved` version (below) | `404 E-WEB-005` no such machine, `503 E-WEB-009` the read passes `timeout.export` |
| GET | `/export/v1/machines/{code}/recipes/{ref}/approved` | `ExportVersion` | `VersionExport` | - | `200 application/json`. The v1 document of the `Approved` version (section 6.1). `loadable` follows section 6.1 | `404 E-WEB-005` no such machine, no such recipe, or a recipe of another machine, `404 E-EXP-001`, `500 E-EXP-002`, `500 E-EXP-004` |
| GET | `/export/v2/machines/{code}/recipes/{ref}/approved/units/{path}` | `ExportVersion` with a unit scope | `VersionExport` | - | `200 application/json`. The v2 document of one unit and its descendant units (section 6.4). `loadable` follows section 6.1 | `404 E-WEB-005` as the row above, or no such unit, `404 E-EXP-001`, `404 E-EXP-005` no parameter in the scope, `422 E-PLT-017`, `422 E-PLT-002`, `500 E-EXP-002`, `500 E-EXP-004` |
| GET | `/export/v1/machines/{code}/connection?recipe={ref}` | `ExportPlcConnection` | `VersionExport` | `recipe` (query value, a `ReferenceNumber`) | `200 application/json`. The connection document v1 with the password (section 6.5) | `404 E-WEB-005` no such machine, or a missing, malformed, or unknown `recipe`, `404 E-PLT-027` no connection record, `404 E-PLT-029` recipe of another machine, `409 E-PLT-010` archived machine, `409 E-PLT-056`, `500 E-WEB-014` unreadable password, `503 E-WEB-009` the read passes `timeout.export` |
| GET | `/export/v2/machines/{code}/connection?recipe={ref}` | `ExportPlcConnection` | `VersionExport` | `recipe` (query value, a `ReferenceNumber`) | `200 application/json`. The connection document v2 with the password, for every record (section 6.5, ADR-0232 (f)) | `404 E-WEB-005` no such machine, or a missing, malformed, or unknown `recipe`, `404 E-PLT-027` no connection record, `404 E-PLT-029` a recipe of another machine, `409 E-PLT-010` archived machine, `500 E-WEB-014` unreadable password, `503 E-WEB-009` the read passes `timeout.export` |

Two schemes. The first two routes use the session cookie (ADR-0014) and never read `Authorization`. The last five routes use HTTP Basic of an `ExportClient` account and never read the session cookie. A request with both credentials uses the scheme of its route (ADR-0109 (l)). Section 7.7 defines the Basic check. The last five routes also return the codes of section 7.7.

A `Draft` is never exportable. Each successful export writes one audit entry (A8). The list route writes none. Both connection routes write the entry `PlcConnectionExported`. Section 6 defines the documents. The second route exists for rollback and audit use. Operators do not have `VersionExportHistory` (section 3).

Machine and unit values of the transfer routes with `{code}`:

- `{code}` names the live machine with that code. When no live machine has the code, it names the archived machine with that code that the system archived last. Recipes of an archived machine stay exportable (ADR-0109 (j)).
- A reused code hides the older archived machine from these routes. The session routes still export its recipes.
- `{path}` follows the rule of `UnitPath` in section 1. A path that names no unit of the machine gives `404 E-WEB-005`. On a live machine, an archived unit counts as no unit. On an archived machine, every unit counts (ADR-0109 (ja)).

List body. The object `machine` holds `code`, `plc_platform`, and `archived`. The array `recipes[]` holds one row for each recipe of the machine with an `Approved` version. A row holds `reference_number`, `name`, `version_number`, `approved_at`, and `content_sha256`. The rows follow the byte order of the reference number. The list has no pages, because A19 limits the count of recipes.

The query runs inside `timeout.export`. This limit is the time bound of the list (ADR-0109 (g)).

Connection routes (ADR-0154 (j) to (jc), ADR-0232):

- The query value `recipe` is required. It follows the rule of `{ref}` in section 1. A missing value also gives `404 E-WEB-005`.
- The recipe must belong to the machine that `{code}` names. A recipe of another machine gives `404 E-PLT-029`. An archived machine gives `409 E-PLT-010`.
- Thus a reused code (A32) never gives the connection of a new controller for a recipe of the old machine.
- The route commits `PlcConnectionExported` before it builds the answer. A failed audit insert or a timeout gives an error answer without the password. `data-model.md` 6 gives the flow.
- The answer sets `Cache-Control: no-store`. In read-only mode the route stays available (A24).
- The v1 route checks in this order. First the archive state (`E-PLT-010`). Then the machine of the recipe (`E-PLT-029`), the record (`E-PLT-027`), the mode of the record (`E-PLT-056`), and `CredentialCipher::open` of the password (`E-WEB-014`). The route then commits the audit entry. A record in a new mode is an S7 record in `OpcUa` or a record in `RestApi`. The v1 route refuses it with `409 E-PLT-056` before it opens the ciphertext. A refused read writes no audit entry. The answer names the mode of the record and holds no other field of the record (no host, port, address, db_number, login, or password). See ADR-0232 (b), (d), (e).
- The route `/export/v2/machines/{code}/connection` serves every record. The route has the navigation guard, the Basic check, the permission, the audit entry, and the errors of the v1 route. It never gives `E-PLT-056` (ADR-0232 (g)). The entry `PlcConnectionExported` holds the schema version `"2"` (ADR-0232 (l)). Section 6.5 gives the document.
- The route `/export/v2/machines/{code}/connection` stays available in read-only mode (A24, ADR-0232 (m)).
- The document has no change marker. The transfer client reads the document directly before each load and keeps no copy.

Second pick of the three `/approved` routes (ADR-0164):

- An approval can retire the picked version before the export locks it. Then the export picks the approved version once more and locks the new pick.
- The second lock checks the state again. A state other than `Approved` there gives `404 E-EXP-001`.
- A second pick that finds no approved version also gives `404 E-EXP-001`. No third pick runs.
- Thus two concurrent approvals in one export still give a transient `404 E-EXP-001`. The client rule of the polling rule below stays in force.
- The second pick does not run the Basic check of section 7.7 again. The route by number has no second pick.
- `data-model.md` 6 gives the flow of the second pick.

Polling rule. The client reads the list and compares `content_sha256` with its last value. It runs an export only after a change (ADR-0109 (ag)). An approval can occur between the list and the export. The client therefore trusts `version.number` and `content_sha256` of the document, not the values of the list row (ADR-0109 (ah)).

The export routes accept only `GET`. A `HEAD` request gets the answer of a method that the route table does not list. The use case does not run, and the audit log gets no entry (ADR-0054). The version page links to the export of its version (ADR-0052). A navigation guard refuses a cross-site or same-site request and an HTMX request before the use case (section 7.3, ADR-0055).

### 2.8 Users

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| GET | `/users` | `ListUsers` | `UserManage` | `q`, `page` | `200` list | - |
| GET | `/users/new` | `GetUserForm` | `UserManage` | - | `200` form | - |
| POST | `/users` | `CreateUser` | `UserManage` | `login`, `role` | `200` page of the new user with a one-time password, shown once. `must_change_password` is set, except for the role `ExportClient`, which keeps the flag false (ADR-0109 (d)) | `409 E-IDN-001` |
| GET | `/users/{login}` | `GetUser` | `UserManage` | - | `200` user page with lock state | `404 E-WEB-005` |
| POST | `/users/{login}/role` | `SetUserRole` | `UserManage` | `role` | `200` fragment. All sessions of the user are deleted | `404 E-WEB-005`, `409 E-IDN-002`, `409 E-IDN-011` a change to or from `ExportClient` (ADR-0109 (f)) |
| POST | `/users/{login}/deactivate` | `DeactivateUser` | `UserManage` | CSRF token | `200` fragment. All sessions of the user are deleted | `404 E-WEB-005`, `409 E-IDN-002`, `409 E-IDN-010` (ADR-0035) |
| POST | `/users/{login}/activate` | `ActivateUser` | `UserManage` | CSRF token | `200` fragment | `404 E-WEB-005`, `409 E-IDN-009` |
| POST | `/users/{login}/reset-password` | `ResetPassword` | `UserManage` | CSRF token | `200` fragment with a one-time password, shown once. `must_change_password` is set, except for an `ExportClient` account, which keeps the flag false. All sessions of the user are deleted (ADR-0109 (e)) | `404 E-WEB-005` |
| POST | `/users/{login}/unlock` | `UnlockLogin` | `LoginUnlock` | CSRF token | `200` fragment. The login delay counters of the user are cleared | `404 E-WEB-005` |
| GET | `/me` | `GetOwnProfile` | authenticated | - | `200` own profile | - |
| GET | `/me/password` | `GetOwnPasswordForm` | authenticated | - | `200` password form. The only page a session with `must_change_password` can open | - |
| POST | `/me/password` | `ChangeOwnPassword` | authenticated | `current_password`, `password` | `200` fragment with the header `HX-Refresh: true`. Every session of the user is deleted, and a new session replaces the current one. `must_change_password` is cleared. The browser loads the page again and gets the new CSRF token (section 7.3). A request without `HX-Request` gets `303` to `/recipes` with the new session cookie (ADR-0035). Known limit: ADR-0216 | `422 E-IDN-006`, `422 E-IDN-008`, `429 E-IDN-005` (ADR-0035) |

The administrator never chooses a password for another user. `CreateUser` and `ResetPassword` generate the password (ADR-0014). The generated password of an `ExportClient` account is the credential of a transfer client, so the account has no forced change. Deactivate is a soft delete (ADR-0021). A deactivated user keeps the audit history and cannot log in.

### 2.9 Audit and security events

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| GET | `/audit` | `ListAuditEntries` | `AuditView` or `AuditViewRecipes` | `aggregate`, `entity_type`, `entity_id`, `actor`, `action`, `from`, `to`, `before` (cursor) | `200` audit list, newest first. A user with only `AuditViewRecipes` sees entries with `aggregate_type = 'recipe'`: the entity types `recipe`, `recipe_version`, and `parameter`. A limit or translation change is a `parameter` entry (`data-model.md` 10) | `422 E-WEB-008` |
| GET | `/audit/{id}` | `GetAuditEntry` | same as above | - | `200` one entry with `before` and `after` as formatted JSON | `404 E-WEB-005` |
| GET | `/recipes/{ref}/history` | `GetRecipeHistory` | `RecipeView` | `before` (cursor) | `200` audit entries with `aggregate_id` of the recipe, without `before` and `after` bodies | `404 E-WEB-005`, `409 E-RCP-012`, `422 E-WEB-008` |
| GET | `/security-events` | `ListSecurityEvents` | `AuditView` | `kind`, `login`, `client_ip`, `from`, `to`, `before` | `200` list of security events | `422 E-WEB-008` |

The `/recipes/{ref}/history` route is the recipe timeline. Every role can open it (R24). It does not show user data or machine changes. The audit list uses cursor pagination on the entry id (`data-model.md` section 3.15).

Rules of the three lists (ADR-0051):

- Each list shows the newest row first, at most `page.audit`, `page.history`, or `page.security_events` rows. `before` is the id of a row, a positive integer.
- `aggregate` is the id of an aggregate (a UUID). `entity_id` is a UUID and needs `entity_type`. `entity_type`, `action`, and `kind` take a value of the fixed lists of `data-model.md` sections 3.8 and 10.
- `actor` is a `Login`. A malformed `actor` gives `422 E-WEB-008`. A well-formed `actor` that names no user gives the empty list. This is an exception to the rule of a query value of section 1, because a `404` would show which logins exist (A42).
- `login` is a `TypedLogin`. A malformed `login` gives `422 E-WEB-008`. `client_ip` is an IP address. `from` and `to` are dates `YYYY-MM-DD` in UTC, and both days are inside the range.
- A malformed value, `entity_id` without `entity_type`, or `to` before `from` gives `422 E-WEB-008`. An empty field means no filter.
- A user with only `AuditViewRecipes` gets an empty list for a filter value outside the recipe scope. `GET /audit/{id}` of an entry outside that scope gives `404 E-WEB-005`.
- `login` matches the user of the login and the `login_hmac` of the login under the current key of the key ring (`KeyRing::sign`). An event under an older key does not match. No page shows `login_hmac`.

### 2.10 Health

The health endpoints are not on the public listener. `recipe-server` opens a second listener on `http.internal_port` (9000) on the internal Docker network. It serves `GET /healthz` and `GET /readyz`. Both return `text/plain` with the body `ok` and the status `200`, or the body `not ready` and the status `503` (ADR-0059 (g)). The proxy answers `404` for `/healthz*` and `/readyz*` on the public site. `reliability.md` section 7.2 defines the checks.

`reliability.md` section 7.2 gives the health router, its layers, and the subcommand `healthcheck` (ADR-0059 (a), (k) to (m)).

### 2.11 Adapter link

| Method | Path | Use case | Permission | Request | Success | Errors |
|---|---|---|---|---|---|---|
| POST | `/adapter/v1/reports` | `ReportMachineState` | `MachineLinkReport` | JSON status report (section 10) | `200 application/json` with one result per entry. The entry results `E-PLT-019`, `E-PLT-010`, `E-LNK-012`, and `E-LNK-016` stay inside this answer | `422 E-LNK-009`, `422 E-LNK-010` |
| POST | `/adapter/v1/load-requests/{request_id}/claim` | `ClaimLoadRequest` | `MachineLinkReport` | the empty JSON object `{}` | `200 application/json` with the claimed request and its `result_deadline` | `404 E-LNK-004`, `409 E-LNK-005`, `409 E-LNK-006`, `409 E-LNK-014`, `409 E-PLT-010`, `422 E-LNK-009`, `503 E-WEB-006` in read-only mode, before the Basic check |
| POST | `/adapter/v1/load-requests/{request_id}/result` | `ReportLoadResult` | `MachineLinkReport` | JSON result body (section 10) | `200 application/json` with the stored outcome | `404 E-LNK-004`, `409 E-LNK-007`, `409 E-LNK-008`, `409 E-LNK-013`, `422 E-LNK-009` |

An external adapter calls these routes. The editor never opens a connection to an adapter or to a PLC (A55, ADR-0227). The rules of the three routes follow:

- The routes use HTTP Basic of an `ExportClient` account and never read the session cookie. Section 7.7 defines the Basic check. The routes also return the codes of section 7.7.
- Each answer is `application/json`, also an error answer. Only the backstop panic layer keeps its `text/plain` `500` (ADR-0057). Section 10 gives the JSON contract, the error body, and the order of the layers.
- The routes need no CSRF token and no `Origin` header (section 7.3). The navigation guard of ADR-0055 refuses a cross-site request and an HTMX request with `403 E-WEB-007`.
- A repeated claim of the same account gives `200` with the stored claim and writes nothing. A repeated result with the same body gives `200` with the stored outcome and writes nothing.
- In read-only mode, the status report and the result apply. The claim gets `503 E-WEB-006` before the Basic check, so a load does not start.
- A status report writes no audit entry. A claim and a first result each write one audit entry (`domain-model.md` 5).

## 3. Permission matrix

### 3.1 Permission enum

The enum lives in `recipe-domain`. `Role::permissions()` is a pure function in `recipe-domain`. The check runs in `recipe-app` as the first statement of every use case, for commands and for queries (ADR-0013, R28).

```rust
pub enum Permission {
    RecipeView, RecipeCreate, RecipeEdit, RecipeDelete, RecipeRestore,
    VersionCreate, VersionApprove, VersionRetire, VersionDiscard,
    VersionExport, VersionExportHistory,
    RecipeLoadRequest, MachineLinkReport,
    ParameterEdit,
    MachineManage, UnitManage, UdtManage,
    UserManage, LoginUnlock,
    AuditView, AuditViewRecipes,
}
```

### 3.2 Rules

- The HTTP layer only authenticates. It does not decide what a role can do.
- A form or preview route is a query use case with the permission of the command that it prepares (`domain-model.md` 5.5). The matrix row of that command names the query.
- The input of a form query names the command that it serves, the purpose. The query checks the permission of that command, and a `forbidden` event names that command. A write route of a form runs its form query before it reads its fields (ADR-0046). The five action routes of ADR-0049 have no form query and read their body first (ADR-0049 (l)).
- A role maps to a fixed set of permissions. There are no per-user overrides (ADR-0013).
- `ExportClient` is the role of a technical account. It holds `VersionExport` and `MachineLinkReport` (ADR-0109 (a), (b), ADR-0227). The three roles of R22 stay the roles of persons (A45). The five transfer routes and the three adapter routes accept only an `ExportClient` account, and `Login` refuses it.
- One `ExportClient` account per adapter serves both the transfer routes and the adapter routes. Administrator also holds `MachineLinkReport`, because Administrator holds every permission (R26). The Basic check refuses a person account, so only an `ExportClient` account reaches the adapter routes over HTTP (ADR-0227).
- `ReportMachineState`, `ClaimLoadRequest`, and `ReportLoadResult` check `MachineLinkReport` first. `RequestRecipeLoad`, `CancelRecipeLoad`, and `ReleaseRecipeLoad` check `RecipeLoadRequest` first. `GetMachineLink` is a query with `RecipeView` (ADR-0227).
- Administrator, ProcessEngineer, and Operator hold `RecipeLoadRequest`. `ExportClient` does not hold it. A load changes no recipe data, so the Operator still cannot change recipes (R24, ADR-0227).
- A generated integration test checks every (operation, role) pair of the matrix below, for commands and for queries (`reliability.md` section 6).
- Last administrator rule: `SetUserRole` and `DeactivateUser` return `Err(LastAdministrator)` when the target is the last active user with role `Administrator`. The use case takes the class-4 guard lock, then counts active administrators in a `READ COMMITTED` transaction with no retry (`data-model.md` section 6, ADR-0096). There is no database trigger for this rule.
- Separation of duties: `ApproveVersion` returns `Err(ApproverEditedDraft)` when the approver is `created_by` of the draft or has a row in `draft_editor` for it. The configuration value `approval.separation_of_duties` is `true` by default (A34). The server stores it in `app_setting`. A change of the value writes the audit entry `SettingChanged` at the next start (`reliability.md` 7.12).
- `EnsureDerivedType` is an internal operation of the Plant Model, not a use case. It has no permission and no matrix row. The calling use case (`AddParameter`, `UpdateParameterDefinition`, `DefineUdt`, `RebindTypeRevision`) checks its own permission first.
- The six supervised jobs (`cleanup`, `disk_check`, `audit_chain_check`, `heartbeat`, `clock_check`, `alerts`) and the startup settings comparison `CompareSettings` are internal operations too. They have no permission and no matrix row (ADR-0060 (t)).
- A `Forbidden` result writes one `security_event` row in its own transaction through the port `SecurityEventSink` (A33). The use case has no business transaction at that point. When that row cannot be written, the use case returns the storage error instead of `E-WEB-002` (ADR-0029).

### 3.3 Matrix

Legend: ✓ allowed, ✗ denied, (c) allowed with the condition in the last column.

| Operation | Permission | Administrator | ProcessEngineer | Operator | ExportClient | Condition |
|---|---|---|---|---|---|---|
| View recipes, versions, parameters, machines, units, UDTs, type usage. Queries `ListMachines`, `GetMachine`, `GetUnitTree`, `GetUnit`, `ListTypes`, `GetTypeTree`, `GetTypeUsage`, `ListRecipes`, `GetRecipe`, `ListVersions`, `GetVersion`, `DiffVersions`, `ListParameters`, `GetParameter`, `GetLimits`, `GetTranslations`, `GetMachineLink` | `RecipeView` | ✓ | ✓ | ✓ | ✗ | - |
| View recipe history (`/recipes/{ref}/history`). Query `GetRecipeHistory` | `RecipeView` | ✓ | ✓ | ✓ | ✗ | - |
| Export the `Approved` version (`ExportVersion`) | `VersionExport` | ✓ | ✓ | ✓ | ✓ | A4. ADR-0109 (b). Over HTTP, only an `ExportClient` account reaches the five transfer routes (section 7.7) |
| List the recipes of a machine with an `Approved` version (`ListExportableRecipes`) | `VersionExport` | ✓ | ✓ | ✓ | ✓ | R18, A4. ADR-0109 (g) |
| Read the PLC connection record with the password for a recipe of the machine (`ExportPlcConnection`) | `VersionExport` | ✓ | ✓ | ✓ | ✓ | A45, A47. ADR-0154 (j). Over HTTP, only an `ExportClient` account reaches the route (section 7.7) |
| Send the status report of an adapter (`ReportMachineState`) | `MachineLinkReport` | ✓ | ✗ | ✗ | ✓ | A55. ADR-0227. Over HTTP, only an `ExportClient` account reaches the route (section 7.7) |
| Request the load of an `Approved` version into the PLC of its machine (`RequestRecipeLoad`) | `RecipeLoadRequest` | ✓ | ✓ | ✓ | ✗ | A55. ADR-0227 |
| Cancel a load request before its claim deadline (`CancelRecipeLoad`) | `RecipeLoadRequest` | ✓ | ✓ | ✓ | ✗ | A55. ADR-0227 |
| Release a load request with an unknown result (`ReleaseRecipeLoad`) | `RecipeLoadRequest` | ✓ | ✓ | ✓ | ✗ | A55. ADR-0227 |
| Claim a load request for an adapter (`ClaimLoadRequest`) | `MachineLinkReport` | ✓ | ✗ | ✗ | ✓ | A55. ADR-0227. Over HTTP, only an `ExportClient` account reaches the route (section 7.7) |
| Send the result of a load request for an adapter (`ReportLoadResult`) | `MachineLinkReport` | ✓ | ✗ | ✗ | ✓ | A55. ADR-0227. Over HTTP, only an `ExportClient` account reaches the route (section 7.7) |
| Export a `Retired` version by number (`ExportVersion`) | `VersionExportHistory` | ✓ | ✓ | ✗ | ✗ | ADR-0019 |
| Create recipe (`CreateRecipe`). Form query `GetRecipeForm` with the purpose `CreateRecipe` | `RecipeCreate` | ✓ | ✓ | ✗ | ✗ | R25 |
| Rename recipe (`RenameRecipe`). Form query `GetRecipeForm` with the purpose `RenameRecipe` | `RecipeEdit` | ✓ | ✓ | ✗ | ✗ | R25, ADR-0046 |
| Delete recipe, soft (`DeleteRecipe`) | `RecipeDelete` | (c) | (c) | ✗ | ✗ | ProcessEngineer: only when the recipe has no `Approved` and no `Retired` version (`E-RCP-026`). Administrator: only when the recipe has no `Approved` version (`E-RCP-010`, I14). R23, A13 |
| Restore recipe (`RestoreRecipe`). List deleted recipes (`ListRecipes` with `show_deleted`) | `RecipeRestore` | ✓ | ✗ | ✗ | ✗ | ADR-0021 |
| Create version, a new `Draft` (`CreateVersion`). Form query `GetVersionForm` with the purpose `CreateVersion` | `VersionCreate` | ✓ | ✓ | ✗ | ✗ | R25, A7 |
| Add, edit, delete parameters, limits, translations of a `Draft`. Rebind a type revision (`AddParameter`, `UpdateParameterDefinition`, `SetParameterValue`, `ReplaceLimits`, `UpsertTranslation`, `RemoveTranslation`, `RemoveParameter`, `RebindTypeRevision`). Form query `GetParameterForm` with the purpose of each command of this row | `ParameterEdit` | ✓ | ✓ | ✗ | ✗ | R09, R25 |
| Approve version (`ApproveVersion`). Preview query `GetApprovalPreview` | `VersionApprove` | (c) | (c) | ✗ | ✗ | A5, A34. Not the creator or an editor of the draft (`E-RCP-015`). The approval retires the previous `Approved` version (R27) |
| Retire version without replacement (`RetireVersion`) | `VersionRetire` | ✓ | ✗ | ✗ | ✗ | A28 |
| Discard `Draft` (`DiscardDraft`) | `VersionDiscard` | ✓ | ✓ | ✗ | ✗ | - |
| Create, rename, archive machine (`CreateMachine`, `RenameMachine`, `ArchiveMachine`). Form query `GetMachineForm` with the purpose `CreateMachine` or `RenameMachine` | `MachineManage` | ✓ | ✓ | ✗ | ✗ | A9 |
| Set the data block number of a machine (`SetMachineDataBlock`) | `MachineManage` | ✓ | ✓ | ✗ | ✗ | A9, A48. ADR-0156 (e) |
| Set the STRING encoding of a machine (`SetMachineStringEncoding`) | `MachineManage` | ✓ | ✓ | ✗ | ✗ | A9. ADR-0202 (d) |
| Edit the PLC connection record of a machine (`SetPlcConnection`). Form query `GetPlcConnectionForm` | `MachineManage` | ✓ | ✓ | ✗ | ✗ | A9, A47. ADR-0154 (i) |
| Add, rename, archive unit (`AddUnit`, `RenameUnit`, `ArchiveUnit`). Form query `GetUnitForm` with the purpose `AddUnit` or `RenameUnit` | `UnitManage` | ✓ | ✓ | ✗ | ✗ | A9 |
| Define UDT revision (`DefineUdt`). Form query `GetUdtForm` with the purpose `DefineUdt` | `UdtManage` | ✓ | ✓ | ✗ | ✗ | A9 |
| Create user, set role, activate, deactivate, reset password (`CreateUser`, `SetUserRole`, `ActivateUser`, `DeactivateUser`, `ResetPassword`). Form query `GetUserForm`. Queries `ListUsers`, `GetUser` | `UserManage` | ✓ | ✗ | ✗ | ✗ | A9. Last administrator rule |
| Unlock a login (`UnlockLogin`) | `LoginUnlock` | ✓ | ✗ | ✗ | ✗ | ADR-0014 |
| Log in (`Login`). Form query `GetLoginForm` | none | ✓ | ✓ | ✓ | ✗ | No session needed. `ExportClient` gets `E-IDN-003` after the password check (ADR-0109 (c)) |
| Log out (`Logout`) | authenticated | ✓ | ✓ | ✓ | ✗ | `ExportClient` has no session |
| Change own password (`ChangeOwnPassword`). Form query `GetOwnPasswordForm`. Own profile query `GetOwnProfile` | authenticated | ✓ | ✓ | ✓ | ✗ | `ExportClient` has no session |
| View full audit log and security events. Queries `ListAuditEntries`, `GetAuditEntry`, `ListSecurityEvents` | `AuditView` | ✓ | ✗ | ✗ | ✗ | A20 |
| View audit entries of recipes, versions, parameters. Queries `ListAuditEntries`, `GetAuditEntry` | `AuditViewRecipes` | ✓ | ✓ | ✗ | ✗ | A20 |

Role to permission mapping:

| Role | Permissions |
|---|---|
| Administrator | every permission |
| ProcessEngineer | `RecipeView`, `VersionExport`, `VersionExportHistory`, `RecipeCreate`, `RecipeEdit`, `RecipeDelete` (c), `VersionCreate`, `ParameterEdit`, `VersionApprove` (c), `VersionDiscard`, `MachineManage`, `UnitManage`, `UdtManage`, `AuditViewRecipes`, `RecipeLoadRequest` |
| Operator | `RecipeView`, `VersionExport`, `RecipeLoadRequest` |
| ExportClient | `VersionExport`, `MachineLinkReport` |

## 4. Concurrency protocol

The protocol implements ADR-0008 and ADR-0015 for every `Draft`.

1. `GET /recipes/{ref}/versions/{n}` renders the current `row_version` of the version into a hidden field `row_version` of every form that mutates the version.
2. Every mutating request on that version sends `row_version`.
3. The use case locks the recipe row and then the version row with `FOR UPDATE` and compares `row_version` with the sent value. A mismatch rolls back and returns `Err(ConcurrentEdit { reference, number, expected, actual })`. The application never sets `row_version`. The database trigger function `bump_row_version` increments it on every update of the version row (`data-model.md` section 4.4).
4. On success the response carries the new value in the header `HX-Trigger: {"rowVersion": <new>}`. The static script `row-version.js` updates every hidden `row_version` field on the page. The one exception is a discard success: it answers `303` without `HX-Trigger` (ADR-0049 (f)). The notice answer of section 5.4 sets `HX-Trigger` only when the command output holds the new `row_version` (ADR-0163 (f)). `DraftOutput` holds it. The outputs of `ApproveVersion`, `RetireVersion`, `AddUnit`, `SetUserRole`, `DeactivateUser`, `ActivateUser`, and `UnlockLogin` do not hold it (ADR-0163 (g)).
5. On conflict the server returns `409 E-WEB-001` with the fragment `conflict.html`. The fragment shows: the current server `row_version`, the login of the last editor, the time of the last change, and one link "Reload version". The link goes to the version page with `hx-boost="true"` (ADR-0043). The unsaved input stays in the form until the reload. The time is `updated_at` of the version, and the last editor is the actor of the audit entry of that time (ADR-0043).
6. The `409` response sets `HX-Retarget: #error-panel` and `HX-Reswap: innerHTML show:#error-panel:top` (ADR-0036). The original target of the request does not change. HTMX swaps the `409` fragment because of the `responseHandling` value of section 9.
7. Every approve and save form has `hx-sync="closest form:drop"`. A second click while a request is in flight is dropped in the browser. The retire, discard, delete, and restore forms have the same attribute (ADR-0049). The create form `user-new-form` has it too (ADR-0172 (d)).
8. Idempotent approve: the version is already `Approved`, and the sent `row_version` equals the approved `row_version` minus one. Then `ApproveVersion` returns `Ok(ApprovalOutcome::AlreadyApproved)` and writes no audit entry. The server renders the version page with `200`.

A parameter edit changes the `row_version` of the version, not only of the parameter row. Two users who edit two different parameters of the same `Draft` get a conflict on the second save. This is intended. A `Draft` is one unit of work for approval.

Read requests do not use `row_version`. An `Approved` version is immutable, but `RetireVersion` still sends `row_version` and can return `409 E-WEB-001`.

## 5. Error responses

### 5.1 Status mapping

`reliability.md` section 1.2 is the only list of error codes. This table gives the status family and the fragment for each family. It does not repeat the codes.

| Family | HTTP status | Fragment |
|---|---|---|
| Malformed field, missing field, wrong content type (`E-WEB-008`) | `422` | `field-errors.html`: one line per field. A changed form body gives one line (ADR-0041, ADR-0138) |
| Value or shape error from the domain (`E-PLT-*`, `E-RCP-*` with status 422 in `reliability.md` section 1.2) | `422` | `field-errors.html`, with `leaf_path` for value errors. The approve summary (`E-RCP-020`) lists every failing parameter |
| State conflict: wrong status, duplicate, last administrator, has approved version, deleted recipe, approver edited the draft, version not exportable (`E-PLT-*`, `E-RCP-*`, `E-IDN-*`, `E-EXP-003`, `E-LNK-*` with 409) | `409` | `error.html` with the rule that blocks the operation |
| Connection record changed by another user (`E-WEB-013`) | `409` | `error.html` in `#error-panel`. It shows the code, one sentence, and the `request_id`. It does not use `conflict.html` |
| Database rule without a domain code (`StorageError` of `recipe-app`: `E-DB-003`, `E-DB-006`, `E-DB-007`) | `409` | `error.html`. The event log gets an `ERROR` line |
| Concurrent edit (`E-WEB-001`) | `409` | `conflict.html` (section 4) |
| Database trigger (`E-PLT-030..038`, `E-RCP-030..037`, `E-LNK-030..037`) | `409` for a state rule, `422` for a shape rule, as `reliability.md` section 1.2 gives | `error.html`. The event log gets an `ERROR` line, because the domain check should have fired first |
| No permission (`E-WEB-002`) | `403` | `error.html` with the operation name |
| CSRF token missing or wrong (`E-WEB-007`) | `403` | `error.html` |
| No session, expired session (`E-WEB-004`) | `401` | `HX-Redirect: /login` for HTMX, `303` to `/login` otherwise. Only two answers have `HX-Redirect`: this one and the answer of `E-IDN-007` to a passive request (section 5.3, ADR-0228) |
| Basic credentials missing or malformed (`E-WEB-012`) | `401` | JSON body of section 5.3 with the header `WWW-Authenticate` (section 7.7). Only the five transfer routes and the three adapter routes return it. An adapter route sends the JSON error body of section 10 |
| Wrong credentials (`E-IDN-003`) | `401` | `field-errors.html` on the login form. No redirect. On a transfer route: the JSON body of section 5.3 with the header `WWW-Authenticate`. On an adapter route: the JSON error body of section 10 with that header |
| Wrong current password (`E-IDN-008`) | `422` | `field-errors.html` on the password form |
| Missing resource in the URL (`E-WEB-005`, `E-EXP-001`, `E-EXP-005`, `E-RCP-050`, `E-RCP-051`, `E-PLT-027`, `E-PLT-029`) or in a request field (`E-PLT-019`, `E-PLT-020`). A UI route gives `E-WEB-005` for a load request that the machine page cannot find. An adapter route gives `E-LNK-004` | `404` | `error.html`. Under `/adapter/v1/`: the JSON error body of section 10 |
| Request too large (`E-WEB-003`) | `413` | `error.html` |
| Login throttled (`E-IDN-005`) | `429` | `error.html` with `Retry-After` |
| Read-only mode (`E-WEB-006`). Every command except `Login`, `Logout`, `ExportVersion`, `ExportPlcConnection`, and `ReportLoadResult` gets it. Queries, the seven export routes, `POST /login`, `POST /logout`, and `POST /lang` stay available (`reliability.md` 7.8). The adapter routes `POST /adapter/v1/reports` and `POST /adapter/v1/load-requests/{request_id}/result` also stay available (ADR-0227). The adapter report `ReportMachineState` applies with its lease and writes no audit entry. `ReportLoadResult` applies and writes its audit entry. The query `GetMachineLink` applies. `RequestRecipeLoad`, `CancelRecipeLoad`, `ReleaseRecipeLoad`, and `ArchiveMachine` get the code and write nothing. The gate layer refuses `ClaimLoadRequest` before the Basic check. The claim thus runs no hash and writes nothing, so a load does not start | `503` | `error.html` with the banner text. Under `/adapter/v1/`: the JSON error body of section 10 |
| Timeout, deadlock, pool exhausted, database unavailable (`E-WEB-009`, and the `StorageError` codes `E-DB-001`, `E-DB-002`, `E-DB-004`, `E-DB-005`) | `503` | `error.html` with `Retry-After` set to `http.retry_after` (`reliability.md` 7.11) |
| Export failure: content hash mismatch or serializer error (`E-EXP-002`, `E-EXP-004`) | `500` | JSON error body on the export routes. `ApproveVersion` returns `E-EXP-004` with `error.html` |
| Unexpected, caught panic, failed task or failed read of random bytes (`reliability.md` 1.1), unexpected database error, unreadable stored PLC password (`E-WEB-010`, `E-WEB-011`, `E-WEB-014`, `E-AUD-001`, `E-DB-008`) | `500` | `error.html` with `request_id` and code only. Never the error chain, never SQL, never a path |

On a path under `/export/`, every family with a status of 400 or more gets the JSON body of section 5.3. That body replaces the fragment. On the two session routes, `E-WEB-004` and `E-IDN-007` keep their redirects (ADR-0053). A transfer route never answers `303` (ADR-0109 (r)).

On a path under `/adapter/v1/`, every family with a status of 400 or more gets the JSON error body of section 10. That body replaces the fragment (ADR-0227).

A caught panic gives `500 E-WEB-010` with the answer of sections 5.2 and 5.3 (ADR-0057 (a), (b)). That answer is the page, the HTMX fragment, or the JSON body on `/export/` and `/adapter/v1/`. A passive request of section 7.2 gets `204` instead (section 5.3, `reliability.md` 2.4 rule 3). The answer of the backstop is the one exception to sections 5.1 to 5.3 (ADR-0057 (c) to (e)):

- The backstop is the second `CatchPanicLayer` directly inside the layer `request_id`. It catches a panic of `TraceLayer`, the header layers, and `render_errors`.
- Its answer is a plain `500` with `Content-Type: text/plain`. The body holds the code `E-WEB-010` and the English text of its row in `reliability.md` section 1.2 without the reference.
- The layer `request_id` adds `X-Request-Id`. The answer has no `HX-*` header and no JSON body, also on `/export/` and `/adapter/v1/`. A passive request also gets this plain `500` from the backstop (ADR-0227).

### 5.2 Error fragment content

Every error fragment shows:

- the error code `E-<CTX>-<nnn>`,
- one sentence in the UI language that tells the user what to do,
- the `request_id`.

The same code appears in the structured log of the request. A user can report the code and the `request_id`. The operator finds the log line with them (R36). Two answers are exceptions. The first is the answer of the backstop of section 5.1. The second is `E-WEB-015`. The server renders its template in each full page and the browser script copies it. The browser got no answer, so the fragment has no reference and no `request_id`. The server may have run the request. The operator can look for a log line by the time and the user (ADR-0158 (e), (i)).

### 5.3 Content negotiation

- An HTMX request gets the fragment. The response sets `HX-Retarget: #error-panel` and `HX-Reswap: innerHTML show:#error-panel:top` (ADR-0036) for every status `>= 400`, except `E-WEB-004`, which sets `HX-Redirect`. HTMX swaps a 4xx or 5xx fragment only because of the `responseHandling` value of section 9.
- The same HTMX error response also sets `HX-Push-Url: false`. A refused form with `hx-push-url="true"` then keeps the URL of its page (ADR-0037 (z)).
- A request without `HX-Request` gets a full error page with the same content and the page layout.
- The export endpoints return `application/json` errors: `{"code": "E-EXP-001", "message": "...", "request_id": "..."}`. `message` is the sentence of the code in the UI language, without the reference. The answer has no `HX-*` header, also for an HTMX request. On the two session routes, a request without a valid session gets `303` to `/login`, and a session with `must_change_password` gets `303` to `/me/password` (ADR-0053). On a transfer route, `message` uses the UI language of the request, and the default is `pl` (ADR-0109 (r)).
- The adapter routes under `/adapter/v1/` return the JSON error body of section 10. The answer has no `HX-*` header, also for a request with `HX-Request: true` (ADR-0227). These routes read no cookie, so `message` uses `pl` (section 8).
- A passive request of section 7.2 is an exception to the first rule. When it fails in the error layer, it gets `204`, so the status part keeps its content and its render time (ADR-0227).
- A panic that the inner panic layer catches also gives `204` to a passive request (`reliability.md` 2.4 rule 3). `E-WEB-004` keeps `HX-Redirect: /login` for a passive request.
- `E-IDN-007` gives `204` with `HX-Redirect: /me/password` to a passive request. The vendored HTMX 2 reads that header before the status, so the browser loads the password form (ADR-0228).
- That answer has no body, no `Location` header, and no other `HX-*` header. It has no `Set-Cookie` header, because the session stays valid (ADR-0228).
- The answer of the backstop of section 5.1 is the one exception to these rules (ADR-0057 (e)).

### 5.4 Success answer after a failed read

Some handlers run a command and then read the new state for the answer. ADR-0163 (a) and (b) name these handlers. The read runs in a new transaction after the commit.

When that read fails, the command stored the change. The handler then gives a success answer and no error answer (ADR-0163). The same answer follows a render fault of `save` or a missing target name of `rebind` after the commit (ADR-0245). The answer has these parts:

- An HTMX request gets `200` with a fixed notice in `#toast`. The `en` text is "The change is saved. Reload the page." (ADR-0163 (c), (j)).
- The answer sets `HX-Retarget: #toast`, `HX-Reswap: innerHTML`, and `HX-Push-Url: false` (ADR-0163 (d)).
- The answer also holds an empty `#error-panel` with `hx-swap-oob="innerHTML"`. A stale error line then goes away (ADR-0163 (e)).
- Section 4 step 4 gives the rule of `HX-Trigger` for this answer.
- The answer swaps no form out of band. After a failed read, no saved form exists. After a fault of ADR-0245, the answer also has no form, even when the read gave the saved form. This case is the only exception to ADR-0041 (h) (ADR-0163 (k), ADR-0245).
- A request without `HX-Request` gets `303` to the page of the changed object. The `GET` of that page reads the state again (ADR-0163 (h)).
- `reliability.md` section 1.1 gives the log line of a fault after the commit. Its message names no step, because the shared function gets only the error (ADR-0245 (d)).

## 6. Export document (v1 and v2) and connection document

The system has two machine-readable outputs: the export document (ADR-0019) and the connection document of section 6.5 (ADR-0154 (k)). The export document is the interface to the transfer client. The client pulls the document with HTTP Basic (section 2.7, ADR-0109). The transfer client is out of scope.

The JSON Schema file `crates/recipe-export/schema/export-v1.schema.json` is the source of truth. Golden-file tests compare the serializer output with the schema and with stored examples. This section describes the schema. When the two differ, the schema file wins.

The module `export` of `recipe-domain` builds the hashed body and computes the hash. `recipe-export` writes the HTTP response (ADR-0019). Sections 6.1 to 6.3 describe v1. Section 6.4 describes v2. Section 6.5 describes the connection document.

### 6.1 Fields

| Field | Type | In hash | Rule |
|---|---|---|---|
| `schema_version` | string | no | `"1"`. A breaking change creates `"2"` and `/export/v2/`. Section 6.4 describes `"2"`. The optional field `parameters[].plc_symbol` is no breaking change (ADR-0231 (u), (v)) |
| `exported_at` | string, RFC 3339 UTC | no | Time of this export |
| `exported_by` | string | no | `Login` of the user |
| `loadable` | boolean | no | `true` only when `version.status` is `Approved` at export time and no value, limit, or address breaks a rule (ADR-0119 (c)). A v1 document of a `Utf8` machine always has `false` (ADR-0202 (l)) |
| `content_sha256` | string, 64 hex chars | no | SHA-256 of the hashed body (below). Computed and stored at approval |
| `machine.code` | string | yes | `MachineCode` |
| `machine.name` | string | no | Name at export time |
| `machine.plc_platform` | string | yes | one of `CodesysIec`, `TwinCat3`, `S7_1200`, `S7_1500`, `S7_300` |
| `recipe.reference_number` | string | yes | `ReferenceNumber` |
| `recipe.name` | string | no | Name at export time |
| `version.number` | integer | yes | |
| `version.status` | string | no | `Approved` or `Retired` |
| `version.approved_at` | string, RFC 3339 UTC | no | |
| `version.approved_by` | string | no | `Login` |
| `types[]` | array | yes | One entry per `PlcType` that a parameter uses directly, through a struct member, or as an array element, except primitives without a length. Ordered by `id` (section 6.3) |
| `types[].id` | string, UUID | yes | `PlcTypeId` of the revision |
| `types[].name` | string or null | yes | Struct name. `STRING` or `WSTRING` for a length-bearing primitive. Null for an array |
| `types[].revision` | integer | yes | Revision of a UDT. `1` for other types |
| `types[].kind` | string | yes | `Primitive`, `Array`, or `Struct` |
| `types[].string_length` | integer or null | yes | Present in every entry. An integer for `STRING` and `WSTRING`, null for every other type |
| `types[].element_type_id` | string | yes | Only for `Array`. A type reference |
| `types[].dimensions[]` | `{lower, upper}`, integers | yes | Only for `Array`. One to 3 entries (A38) |
| `types[].members[]` | `{name, type_id}` | yes | Only for `Struct`. Ordered by member `ordinal`. `type_id` is a type reference |
| `parameters[]` | array | yes | Ordered by `unit_path` and `tag` (section 6.3). `parameter.ordinal` is not exported and not hashed. `plc_symbol` is not a sort key |
| `parameters[].unit_path` | string | yes | `UnitPath` |
| `parameters[].tag` | string | yes | `ParameterTag` |
| `parameters[].key` | string, UUID | yes | `ParameterKey`, stable across versions (A40) |
| `parameters[].name_en` | string | no | Informational. A name is not in the hash |
| `parameters[].type_id` | string | yes | A type reference |
| `parameters[].s7_address` | string or null | yes | The stored value when present. Always present on `S7_300`. Null on `CodesysIec` and `TwinCat3` (A31) |
| `parameters[].plc_symbol` | string | yes | Optional. The `PlcSymbol` of the parameter (ADR-0231). Present only when the parameter has a symbol. It is never null. It has 1 to 255 printable ASCII characters. The first and the last character are not a space. The schema pattern is `^[!-~](?:[ -~]{0,253}[!-~])?$` and the schema sets `maxLength` 255. It comes directly after `parameters[].s7_address` |
| `parameters[].limits[]` | `{leaf_path, min, max, max_length}` | yes | `min`, `max`, and `max_length` are JSON strings with the canonical decimal text, or null. A limit of a duration or instant leaf is a count of the base unit (table below). `leaf_path` `[*]` applies to every element of an array. Ordered by `leaf_path` (section 6.3) |
| `parameters[].value` | JSON | yes | The `ParameterValue` tree. Every numeric, duration, and instant leaf is a JSON string with the canonical decimal text (`reliability.md` 4.4). A duration or instant leaf holds a count of the base unit of its type (table below). A `BOOL` is a JSON boolean. A string or char leaf is a JSON string. On a `Latin1` machine, the transfer client writes each `STRING` or `CHAR` character as one byte whose value is the scalar value of the character (ISO 8859-1, ADR-0181). On a `Utf8` machine, it writes each `STRING` character as its UTF-8 bytes (ADR-0202). It writes each `WSTRING` or `WCHAR` character as its UTF-16 code units. A `WSTRING(n)` length counts these code units (ADR-0137 (i), ADR-0209 (d)). Examples: in a `STRING`, `é` is the byte `16#E9` on a `Latin1` machine and the bytes `16#C3` `16#A9` on a `Utf8` machine. In a `WSTRING`, `€` is the code unit `16#20AC`. Each array dimension is one JSON level. The first dimension is the outer level (ADR-0209 (e)) |

A type reference (`type_id`, `element_type_id`) is the primitive name for a primitive without a length, for example `INT`. For every other type it is a `types[].id`.

Base units of time values. A consumer gets the unit from the type name of the leaf. The document carries no unit field. `domain-model.md` 2.1 is the definition (Assumption A43).

| Type | Value in the document |
|---|---|
| `TIME`, `S5TIME` | Milliseconds |
| `LTIME` | Nanoseconds |
| `DATE` | Days since 1970-01-01 |
| `LDATE`, `LDT`, `DTL` | Nanoseconds since 1970-01-01 |
| `TIME_OF_DAY` | Milliseconds since midnight |
| `LTOD` | Nanoseconds since midnight |
| `DATE_AND_TIME` | Seconds since 1970-01-01 |

Presence rule. A field with the rule "Only for `Array`" or "Only for `Struct`" is absent from every other `types[]` entry. It is never null. The field `parameters[].plc_symbol` is absent from a parameter without a symbol. It is never null. Every other field of the table is always present. It is null where the table allows null and the value does not apply. The example of section 6.2 follows this rule.

Descriptions and translations are not exported. The transfer system does not need them.

Hashed body: a JSON object with the fields marked "yes" and nothing else. A parameter without a symbol has no `plc_symbol` in the hashed body. A version without a symbol therefore gives the same bytes, the same hashed body, and the same `content_sha256` as before ADR-0231.

```json
{
  "machine": { "code": "M12", "plc_platform": "S7_300" },
  "recipe": { "reference_number": "R-100" },
  "version": { "number": 3 },
  "types": [ "... as in the document ..." ],
  "parameters": [ "... as in the document, without name_en ..." ]
}
```

`content_sha256` is the lower-case hex SHA-256 of the RFC 8785 (JCS) canonical form of the hashed body. Identifiers and values are in the hash.

Names are informational and are not in the hash: `machine.name`, `recipe.name`, and `parameters[].name_en`. Status, approval data, and export data are not in the hash either. A rename of the recipe or of the machine does not change the hash. The retirement of the version does not change it either. Every number in the hashed body is an integer below 2^53 or a JSON string, so the canonical form is exact (ADR-0019).

### 6.2 Example

The hash value in the example is a placeholder.

```json
{
  "schema_version": "1",
  "exported_at": "2026-10-12T09:30:00Z",
  "exported_by": "jkowalski",
  "loadable": true,
  "content_sha256": "3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855e",
  "machine": { "code": "M12", "name": "Filler 2", "plc_platform": "S7_300" },
  "recipe": { "reference_number": "R-100", "name": "Bottle 0.5 l" },
  "version": {
    "number": 3, "status": "Approved",
    "approved_at": "2026-10-11T14:02:10Z", "approved_by": "anowak"
  },
  "types": [
    {
      "id": "5d2c7b1e-3f4a-4b6c-8d9e-1a2b3c4d5e6f",
      "name": "STRING", "revision": 1, "kind": "Primitive", "string_length": 16
    },
    {
      "id": "7c1e9d0a-2b3f-4c4d-9e8f-0a1b2c3d4e5f",
      "name": "ZoneTemp", "revision": 2, "kind": "Struct", "string_length": null,
      "members": [
        { "name": "setpoint", "type_id": "REAL" },
        { "name": "label", "type_id": "5d2c7b1e-3f4a-4b6c-8d9e-1a2b3c4d5e6f" }
      ]
    }
  ],
  "parameters": [
    {
      "unit_path": "U1", "tag": "SPEED",
      "key": "1f3a6b2c-8d9e-4f00-a1b2-c3d4e5f60718",
      "name_en": "Line speed", "type_id": "INT", "s7_address": "DB1.DBW0",
      "limits": [ { "leaf_path": "", "min": "10", "max": "250", "max_length": null } ],
      "value": "120"
    },
    {
      "unit_path": "U1.2", "tag": "ZONE1",
      "key": "9a8b7c6d-5e4f-4321-b0a9-8f7e6d5c4b3a",
      "name_en": "Zone 1", "type_id": "7c1e9d0a-2b3f-4c4d-9e8f-0a1b2c3d4e5f",
      "s7_address": "DB1.DBB2",
      "limits": [
        { "leaf_path": ".label", "min": null, "max": null, "max_length": "16" },
        { "leaf_path": ".setpoint", "min": "20", "max": "95", "max_length": null }
      ],
      "value": { "setpoint": "72.5", "label": "Z1" }
    }
  ]
}
```

`ZONE1` starts at byte 2 and occupies 22 bytes: `REAL` (4) and `STRING(16)` (18). It does not overlap `SPEED` at bytes 0 and 1.

### 6.3 Rules

- The hashed body of one `(reference_number, version.number)` never changes. Only fields outside it can differ between two exports: `exported_at`, `exported_by`, `loadable`, `version.status`, `machine.name`, and `recipe.name`.
- `ApproveVersion` stores the SHA-256 of the hashed body. `ExportVersion` rebuilds the hashed body for an `Approved` and for a `Retired` version and compares its hash with the stored value. A difference gives `500 E-EXP-002`.
- The response sets `Content-Disposition: attachment; filename="recipe_{ref}_v{n}.json"` for an `Approved` version and `filename="RETIRED_recipe_{ref}_v{n}.json"` for a `Retired` version.
- The response sets `Cache-Control: no-store`.
- Each export writes one `AuditEntry` with action `VersionExported` (A8). The entry holds the version id, the schema version, and `content_sha256`.
- Field order in the document is fixed. The serializer does not emit extra fields. In each `parameters[]` entry, `plc_symbol` comes directly after `s7_address` and only when the parameter has a symbol.
- A consumer builds the hashed body with `parameters[].plc_symbol` when the document holds it (ADR-0231 (q)). A consumer that does not know the field fails closed. Its schema refuses the extra field, and its hashed body differs from `content_sha256` (ADR-0231 (t)).
- Array order. The serializer writes each array in this order. A consumer that builds the hashed body again uses the same order:
  - `types[]`: by `id`, compared as text byte by byte.
  - `parameters[]`: by `unit_path`, then `tag`. `unit_path` is compared segment by segment as integers, the first segment without its `U` prefix. A path comes before a longer path with the same first segments. `tag` is compared byte by byte. `parameter.ordinal` sorts the UI only. It is not in the document.
  - `parameters[].limits[]`: by `leaf_path`, compared byte by byte. In the example of 6.2, `.label` comes before `.setpoint`.
  - `types[].members[]`: by the member `ordinal` of `plc_type_member`, which the document gives as the array order.
- Before the transfer system loads a v1 document into a PLC, it MUST check `loadable`. It MUST also build the hashed body from the document with the array order above, compute its SHA-256, and compare the result with `content_sha256`. Every sort key of the hashed arrays is in the document: `id`, `unit_path`, `tag`, `leaf_path`, and the order of `members[]`.
- The schema does not check a range, and it does not check a leaf below a type reference with a UUID. A consumer checks them in a type-aware pass after the schema check (ADR-0208 (e)). The pass uses the ranges of `domain-model.md` 2.1 for the platform of the machine.

### 6.4 Unit scope document (v2)

The v2 document holds the parameters of one unit and of its descendant units. A subset of the parameters fails the v1 check of section 6.3, and the v1 schema file refuses an extra top-level field. The unit document therefore is a new version (ADR-0109 (z), (aa)).

The schema file is `crates/recipe-export/schema/export-v2.schema.json`. As for v1, the file wins when it differs from this section. The v1 routes, the v1 document, and the v1 schema file do not change.

The v2 document holds every field of section 6.1 and three more fields. These fields differ from v1:

| Field | Type | In scope hash | Rule |
|---|---|---|---|
| `schema_version` | string | no | `"2"` |
| `machine.string_encoding` | string | yes | Optional. Present only for a `Utf8` machine, with the value `Utf8`. Absent for a `Latin1` machine (ADR-0202 (j)). The schema permits the field only when `machine.plc_platform` is `CodesysIec` or `TwinCat3` (ADR-0202 (j3)). The system reads it from the machine at each export and does not store it |
| `scope` | object | yes | `{"unit_path": <path>}`. The path is the `{path}` of the route |
| `scope_sha256` | string, 64 hex chars | no | Hash of the scope hashed body (below). The system computes it at each export and does not store it |
| `content_sha256` | string, 64 hex chars | no | The stored hash of the whole version. It does not describe the parameters of this document |
| `parameters[]` | array | yes | Each parameter of the version whose `unit_path` equals `{path}` or starts with `{path}` and a `.`. The comparison uses whole segments, so `U1` does not match `U12`. The array order of section 6.3 applies |
| `types[]` | array | yes | The types that these parameters use, by the rule of section 6.1. The array order of section 6.3 applies |

Every other field has the type and the rule of section 6.1.

The v2 schema file gives `parameters[].s7_address` a pattern. The pattern accepts the data block numbers 1 to 65535, the byte offsets 0 to 65535, and the bit numbers 0 to 7. It accepts the four forms `DB<n>.DBX<o>.<b>`, `DB<n>.DBB<o>`, `DB<n>.DBW<o>`, and `DB<n>.DBD<o>` only (ADR-0189). The v1 schema file does not change.

The v2 schema file also holds these rules (ADR-0208). The v1 schema file does not hold them:

- A type reference sits at `parameters[].type_id`, `types[].members[].type_id`, or `types[].element_type_id`. A primitive name there follows the column of `machine.plc_platform` in `data-model.md` 7. `STRING` and `WSTRING` have a length, so they use a UUID reference. A bare name `STRING` or `WSTRING` fails the schema.
- `types[].string_length` follows the `StringLength` table of `domain-model.md` 2.1.
- `types[].members[]` has at most 1024 entries.
- A parameter whose `type_id` is a primitive name has the JSON kind of its `LeafClass`. A `BOOL` value is a boolean. A `CHAR` or `WCHAR` value is a string with one character. Every other value is a string with the canonical decimal text.

The v2 document holds the optional field `parameters[].plc_symbol` of section 6.1, with the same rule and the same schema pattern. It is in the scope hashed body when the parameter has a symbol (ADR-0231 (q), (s)). A scope without a symbol gives the same scope hashed body as before ADR-0231.

The v2 document uses the field order of section 6.1 with three insertions. `scope_sha256` comes directly after `content_sha256`. `machine.string_encoding` comes directly after `machine.plc_platform`, only for a `Utf8` machine. `scope` comes directly after `version`. The top-level order therefore is `schema_version`, `exported_at`, `exported_by`, `loadable`, `content_sha256`, `scope_sha256`, `machine`, `recipe`, `version`, `scope`, `types`, `parameters`.

Scope hashed body: a JSON object with `machine.code`, `machine.plc_platform`, `machine.string_encoding` (only for a `Utf8` machine), `recipe.reference_number`, `version.number`, `scope`, `types[]`, and `parameters[]` without `name_en`. A parameter keeps `plc_symbol` when it has one.

```json
{
  "machine": { "code": "M12", "plc_platform": "S7_300" },
  "recipe": { "reference_number": "R-100" },
  "version": { "number": 3 },
  "scope": { "unit_path": "U1.2" },
  "types": [ "... only the types of the scope parameters ..." ],
  "parameters": [ "... only the parameters of the scope, without name_en ..." ]
}
```

`scope_sha256` is the lower-case hex SHA-256 of the RFC 8785 (JCS) canonical form of the scope hashed body (ADR-0109 (u), (v)). The rules of section 6.1 about names, status, and export data apply. Two units of one version give the same `content_sha256` and two different values of `scope_sha256`.

Server rules:

- The system checks the whole version first. It rebuilds the hashed body of section 6.3 and compares its hash with the stored `content_sha256`. A difference gives `500 E-EXP-002`, and the system writes no audit entry (ADR-0109 (w)).
- Then the system filters the parameters, builds `types[]` of the filtered parameters, and computes `scope_sha256`.
- A unit without a parameter in the scope gives `404 E-EXP-005`. The client never gets an empty load (ADR-0109 (x)).
- The response sets `Content-Disposition: attachment; filename="recipe_{ref}_v{n}_{path}.json"` and `Cache-Control: no-store` (ADR-0109 (y)).
- Each export writes one `VersionExported` entry (A8). It holds the schema version `"2"`, `content_sha256`, `scope_unit_path`, and `scope_sha256` (ADR-0109 (ab)).

Consumer rule of v2. Before the transfer client loads a v2 document into a PLC, it MUST check `loadable`. It MUST also build the scope hashed body from the document with the array order of section 6.3. It MUST compute the SHA-256 of the canonical form and compare the result with `scope_sha256`. The client cannot rebuild `content_sha256` from a v2 document. It uses `content_sha256` only to find a change in any part of the version.

### 6.5 Connection document

There are two versions of the connection document. The route `/export/v1/machines/{code}/connection` gives the document v1. The route `/export/v2/machines/{code}/connection` gives the document v2 (ADR-0232). The table below and the example describe v1. Section 6.5.1 describes v2.

The connection document gives the PLC connection record of one machine to the transfer client (ADR-0154 (j)). The route and its errors are in section 2.7. The document is the only answer that holds the PLC password (ADR-0154 (h)).

The connection record is not part of the export documents v1 and v2. It is not part of `content_sha256` or `scope_sha256`. A change of the record therefore changes no hash and no `s7_address` of an export document (ADR-0154 (d), (k)).

| Field | Type | Rule |
|---|---|---|
| `schema_version` | string | `"1"` |
| `machine.code` | string | `MachineCode` |
| `machine.plc_platform` | string | one of `CodesysIec`, `TwinCat3`, `S7_1200`, `S7_1500`, `S7_300` |
| `recipe.reference_number` | string | The `ReferenceNumber` of the query value `recipe` |
| `row_version` | integer | The `row_version` of the record |
| `connection.host` | string | `PlcHost` |
| `connection.rack` | integer | Only on `S7_300`, `S7_1200`, and `S7_1500`. `Rack` |
| `connection.slot` | integer | Only on `S7_300`, `S7_1200`, and `S7_1500`. `Slot` |
| `connection.db_number` | integer | Only on `S7_300`, `S7_1200`, and `S7_1500`. `DataBlockNumber`. The value is `machine.db_number`, not a field of the record (ADR-0156 (g)). The default data block for a parameter without `s7_address` |
| `connection.port` | integer | Only on `CodesysIec` and `TwinCat3`. `TcpPort` |
| `connection.address` | string | Only on `CodesysIec` and `TwinCat3`. `PlcAddress`. An AMS Net ID with the mode `Ads` |
| `connection.comm_mode` | string | Only on `CodesysIec` and `TwinCat3`. `CommMode` |
| `connection.login` | string | Only when the record has credentials. `PlcLogin` |
| `connection.password` | string | Only when the record has credentials. The plain text of `PlcPassword` |

`domain-model.md` 2.1 defines each value object and the fields of each platform. A field that the table limits to a platform or to credentials is absent from every other document. It is never null. Every other field is always present.

A record with the mode `S7Comm` keeps its v1 document byte for byte. So does a record with `Ads`, `OpcUa`, `CodesysV3`, or `ModbusTcp` on an IEC platform (ADR-0232 (a)). The v1 route refuses a record in a new mode with `409 E-PLT-056`. A new mode is `OpcUa` on an S7 platform or `RestApi`. The answer comes after the read of the record and before the open of the password. It names the mode of the record and holds no other field of the record (no host, port, address, db_number, login, or password). It writes no audit entry (ADR-0232 (b), (e)).

The top-level field order is `schema_version`, `machine`, `recipe`, `row_version`, `connection`. Each number is a JSON integer. The audit entry `PlcConnectionExported` holds the values of `data-model.md` 10 and never the password.

Example of a `TwinCat3` record with the mode `Ads`:

```json
{
  "schema_version": "1",
  "machine": { "code": "M8", "plc_platform": "TwinCat3" },
  "recipe": { "reference_number": "R-300" },
  "row_version": 4,
  "connection": {
    "host": "192.168.1.10", "port": 48898, "address": "192.168.1.10.1.1",
    "comm_mode": "Ads", "login": "adapter", "password": "S3cret-PLC"
  }
}
```

#### 6.5.1 Connection document v2

The document v2 has `schema_version` `"2"` and serves every record (ADR-0232 (f)). The number `"2"` counts the versions of the connection document only. It is not the version of the export document of section 6.4 (ADR-0232 (n)). The document v2 is not part of any hash (ADR-0232 (o)).

| Field | Type | Rule |
|---|---|---|
| `schema_version` | string | `"2"` |
| `machine.code` | string | `MachineCode` |
| `machine.plc_platform` | string | one of `CodesysIec`, `TwinCat3`, `S7_1200`, `S7_1500`, `S7_300` |
| `recipe.reference_number` | string | The `ReferenceNumber` of the query value `recipe` |
| `row_version` | integer | The `row_version` of the record |
| `connection.host` | string | `PlcHost` |
| `connection.comm_mode` | string | Always present on every platform. `CommMode`. An S7 record with the mode `S7Comm` has the value `"S7Comm"` |
| `connection.rack` | integer | Only on an S7 platform with the mode `S7Comm`. `Rack` |
| `connection.slot` | integer | Only on an S7 platform with the mode `S7Comm`. `Slot` |
| `connection.db_number` | integer | Only on `S7_300`, `S7_1200`, and `S7_1500`, in every mode. `DataBlockNumber`. The value is `machine.db_number`, not a field of the record (ADR-0156 (g)). The default data block for a parameter without `s7_address` |
| `connection.port` | integer | With every mode except `S7Comm`. `TcpPort` |
| `connection.address` | string | With every mode except `S7Comm`. `PlcAddress`. An AMS Net ID with the mode `Ads`. The endpoint text with `OpcUa` on an S7 platform. A base URL with `RestApi` |
| `connection.login` | string | Only when the record has credentials. `PlcLogin` |
| `connection.password` | string | Only when the record has credentials. The plain text of `PlcPassword` |

A field that the table limits is absent from every other document. It is never null. Every other field is always present. The top-level field order of v1 applies. The audit entry `PlcConnectionExported` holds the schema version `"2"` and never the password (ADR-0232 (l)).

Example of an `S7_1500` record with the mode `OpcUa`:

```json
{
  "schema_version": "2",
  "machine": { "code": "M9", "plc_platform": "S7_1500" },
  "recipe": { "reference_number": "R-310" },
  "row_version": 2,
  "connection": {
    "host": "192.168.1.20", "comm_mode": "OpcUa", "db_number": 10,
    "port": 4840, "address": "opc.tcp://192.168.1.20:4840",
    "login": "adapter", "password": "S3cret-PLC"
  }
}
```

## 7. Session and CSRF

Sessions follow ADR-0014. The session store is the `session` table in PostgreSQL, owned by this application. No session library is used. `recipe-web` sets the session cookie from the result of the `Login` and `ChangeOwnPassword` use cases.

### 7.1 Cookie

| Attribute | Value |
|---|---|
| Name | `__Host-recipe_session`. With `session.secure=false`, the name is `recipe_session` |
| `HttpOnly` | yes |
| `Secure` | yes. With `session.secure=false`, no. The server refuses to start when `session.secure` is `false`, except in a build with the `dev` feature |
| `SameSite` | `Strict` |
| `Path` | `/` |
| `Domain` | not set, as the `__Host-` prefix requires. `recipe_session` also has no `Domain` |
| Content | a random 128-bit token only. The database stores `SHA-256(token)` as `session.id`. No user data in the cookie |

The setting `session.secure` sets `Secure` on each cookie of the server (ADR-0171). Only a build with the `dev` feature accepts `false` (ADR-0062 (b)).

- With `false`, no cookie has `Secure`. Section 7.3 gives the pre-session cookie, and section 8 gives the language cookie.
- With `false`, the session cookie and the pre-session cookie lose the prefix `__Host-`, because a browser refuses that prefix without `Secure`.
- Each cookie keeps its other attributes. One process uses one set of cookie names.

The server sends `Strict-Transport-Security` with `max-age` set to `http.hsts_max_age` and `includeSubDomains` on every response (`reliability.md` 7.11). The value of `session.secure` does not change this header. A browser ignores it on plain HTTP (ADR-0171 (e)).

The server reads `X-Forwarded-For` and `X-Forwarded-Proto` only from the trusted-proxy CIDR list in the configuration. A request from another address uses the socket address as `client_ip`. The server maps every address to its canonical form first, so `::ffff:a.b.c.d` and `a.b.c.d` are one address. The right-most entry of `X-Forwarded-For` that is not a trusted proxy is the client. An entry that is not an address gives `422 E-WEB-008`. A request from a trusted proxy without `X-Forwarded-For` gives `500 E-WEB-010` (ADR-0035).

The answer of the backstop of section 5.1 gets HSTS only from the defaults of Caddy (section 9, ADR-0057 (j)).

The default of the trusted-proxy list `http.trusted_proxies` is `172.28.0.2/32`, the address of `proxy` (ADR-0065 (j)). A request from another container of the Compose network therefore uses its socket address as `client_ip`. When a plant device stands in front of Caddy, its CIDR goes into the `trusted_proxies` of Caddy and into `http.trusted_proxies`. The runbook advises one `/32` for each device (ADR-0065 (m)).

### 7.2 Timeouts

| Setting | Default | Rule |
|---|---|---|
| Idle timeout | 30 min | The session ends when there is no request for this time. A passive request does not count (below) |
| Absolute timeout | 12 h | The session ends this long after login, with or without activity |

The values are in `reliability.md` section 7.11 (A21). The idle and absolute limits are a security control (essential exception of WCAG 2.2.1 Timing Adjustable), so the UI shows no expiry warning or extension. A session that ends returns `401 E-WEB-004`. The supervised job `cleanup` deletes expired session rows every `session.cleanup_interval`.

A session row holds `user_id` and the `session_epoch` of the user at login. On every request the server reads `role`, `is_active`, `must_change_password`, and `session_epoch` from `app_user`. The session is invalid when the user is inactive or when the epoch differs. `SetUserRole`, `DeactivateUser`, `ResetPassword` delete the sessions of the user. `ChangeOwnPassword` deletes every session of the user and creates a new session for the current request. All deletions run in the transaction of the command.

Passive request (ADR-0227). The status part `#machine-link-panel` of the machine page sends it as a poll (section 9).

- A passive request is a `GET` of `/machines/{code}` or `/machines/by-id/{uuid}` with both headers `HX-Request: true` and `HX-Target: machine-link-panel`.
- Any other method or route with these headers is a normal request.
- The session layer checks a passive request with the passive statement of the port `SessionStore` (`data-model.md` 3.6).
- That statement checks the expiry, the epoch, and the account like the statement of a normal request. It moves neither `last_seen_at` nor `expires_at`.
- A poll therefore does not keep a session alive. A session that gets only passive requests ends after the idle timeout, and its next request gets `401 E-WEB-004`.
- A passive request runs `GetMachineLink` for the live machine whose id equals the query key `machine_id`. The answer holds only the status part.
- Section 9 gives the terminal status part. Section 5.3 gives the answer of a failed passive request.

### 7.3 CSRF

- `SameSite=Strict` is the first line of defense.
- Every mutating request from an authenticated session carries a token bound to the session. Forms send it in the hidden field `csrf_token`. HTMX requests send it in the header `X-CSRF-Token`. The `hx-headers` attribute on `<body>` sets the header. `Login` creates the token. `ChangeOwnPassword` creates a new session with a new token and returns `HX-Refresh: true`, so the browser loads the page again with the new token in `hx-headers`.
- `POST /login` and `POST /lang` without a session use a pre-session token: a signed double-submit cookie `__Host-recipe_csrf` and the field `csrf_pre`. `GET /login` sets the cookie. The key of the Docker secret `csrf_signing_key` signs it (`security.csrf_signing_key_file`, `reliability.md` 7.11).
- The pre-session cookie holds a 128-bit nonce and its HMAC-SHA256 under the first key. It has `HttpOnly`, `Secure`, `SameSite=Strict`, `Path=/`, and no `Max-Age`. With `session.secure=false`, the cookie is `recipe_csrf` without `Secure` (section 7.1, ADR-0171). The field `csrf_pre` holds the nonce. `POST /login` always accepts this token, also with a session (ADR-0035). `POST /lang` accepts the CSRF token of the session or a valid `csrf_pre`, with or without a session (ADR-0131).
- A mutating request is a request with any method except `GET`, `HEAD`, and `OPTIONS` (ADR-0035).
- Every mutating request must carry an `Origin` header that matches the site, or `Sec-Fetch-Site: same-origin`. An `Origin` matches the site when it equals `https://` followed by the `Host` header (ADR-0035). With `session.secure=false` in a `dev` build, an `Origin` also matches when it equals `http://` followed by the `Host` header (ADR-0220). A request without either is rejected.
- A mutating request without a valid token or without a valid origin gets `403 E-WEB-007` and writes a `security_event` of kind `csrf_rejected` through the port `SecurityEventSink`. These events aggregate per client address and minute (`data-model.md` 3.8). When the event cannot be written, the request gets the storage error (ADR-0035).
- The routes of the class `Access::Adapter` are the one exception to the token rule and the `Origin` rule above (ADR-0227). The class holds the three adapter routes of section 2.11.
- The CSRF layer and the `Origin` check read the route class, not the path text. The adapter routes read no cookie and need no CSRF token and no `Origin` header.
- The Basic check of section 7.7 authenticates each adapter request. The navigation guard below also runs on each adapter route, before the Basic check (section 10).
- A test lists every route and proves that each person route still needs the token. It also sends `POST /adapter/v1/../users/mhoffman/deactivate` and its encoded forms. None of them reaches a handler without the token.
- The export endpoints are `GET` and need no token.
- A guard runs before the use case on every export route. On the two session routes, it runs after the session layer and the gates. On the five transfer routes, it runs before the Basic check, so a rejected cross-site request runs no hash (ADR-0109 (p)). A request with a `Sec-Fetch-Site` header other than `same-origin` or `none` gets `403 E-WEB-007`. A request with `HX-Request: true` gets the same answer. The answer is the JSON body of section 5.3, and the guard writes one `csrf_rejected` event. On an adapter route, the answer is the JSON error body of section 10 (ADR-0227). The event kind aggregates per client address and minute. A request without `Sec-Fetch-Site` passes (ADR-0055).
- Session fixation: `Login` always creates a new session row and a new token. When the login request carries a session cookie, `Login` deletes that session row.

### 7.4 Login protection

The values of this section are in `reliability.md` section 7.11.

- Login delay: after 3 failed attempts for one `(login, client_ip)` pair in 15 minutes, an attempt within `2^(n-3)` seconds after the last failure gets `429 E-IDN-005` with `Retry-After`. The cap is 60 seconds. There is no permanent lockout (Assumption A22, ADR-0014).
- Per-IP budget: after 100 failed attempts from one `client_ip` in 15 minutes, every login from that address gets `429 E-IDN-005` with `Retry-After`. Parallel attempts with other logins can add at most `argon2.permits − 1` rows above the budget (ADR-0035).
- T1 records a throttled attempt as a failure, so the attempt starts a new delay. `Retry-After` of the login delay is the full delay of that attempt, counted from the attempt. `Retry-After` of the per-IP budget is the time until the oldest failure of the address leaves the window. Both values are whole seconds, rounded up, and at least 1 (ADR-0035).
- `ChangeOwnPassword` runs the same throttle for the own login and the client address. A wrong current password counts as a failed attempt (ADR-0035).
- Order: the use case takes an Argon2 permit and then runs T1 under the advisory lock of the login. T1 counts the failures in `login_attempt`, inserts the attempt row with `succeeded = false`, and commits.
- A throttled attempt releases the permit and gets 429. Otherwise the password check runs and the permit is released. T2 marks the attempt as a success and creates the session, or it writes a `security_event`.
- A failed login therefore always counts, also in read-only mode (`data-model.md` 6). After the per-IP budget is reached, T1 writes no attempt row, and the 429 comes from the count alone.
- `UnlockLogin` clears the counters of one login. It writes a `security_event` of kind `unlock`.
- A failed login gets one response for an unknown login, an inactive user, and a wrong password. The body, the status, and the response time are the same. The server hashes a dummy password when the user is not found or is inactive. The event log and the `security_event` row record the real reason.
- Every Argon2id call runs under a global semaphore with 4 permits and an acquire timeout of 2 seconds. A timeout returns `503 E-WEB-009` with `Retry-After`.
- Hash: Argon2id, `m = 19 MiB`, `t = 2`, `p = 1`. The hash is never logged.
- Password policy: 12 to 128 characters, no composition rule, and not present in the local breached-password list shipped with the image. Assumption A23.
- One-time password: `CreateUser` and `ResetPassword` generate a random password that meets the policy. The page shows it once. The command sets `must_change_password`, except for an `ExportClient` account (section 7.7). No request field carries a password for another user.
- `must_change_password`: a session of a user with the flag can open only `GET /me/password`, `POST /me/password`, `POST /logout`, and `POST /lang`. Every other route returns `303` to `/me/password`. A passive request of section 7.2 gets the answer of section 5.3 instead (ADR-0228). `GET /static/*` is outside this gate, because it needs no session (section 2.1). `GET /login` and `POST /login` are also outside this gate, because they do not authenticate the session cookie (requirement `NoSession`), so the gate sees no session. `POST /login` reads the cookie only to delete that session row (section 7.3). A user with the flag can log in again, for example as a different user (ADR-0134).

### 7.5 Account state

A deactivated user gets the same `401 E-IDN-003` response as a wrong password (A42). The code `E-IDN-004` appears only in the event log and in `security_event`.

### 7.6 Body limits

| Route group | Limit |
|---|---|
| HTML forms | 256 KiB |
| The four routes that carry a parameter value: `POST .../parameters` (`AddParameter`, the value fields), `POST .../parameters/{key}/definition` (`UpdateParameterDefinition`, the value fields), `POST .../parameters/{key}/value` (`SetParameterValue`), and `POST .../rebind` (`RebindTypeRevision`, the fields `new_member_values`) | 16 MiB |
| `POST .../translations/{lang}` | 64 KiB |
| The three adapter routes under `/adapter/v1/` (section 2.11) | 64 KiB, the setting `http.body_limit.adapter` |

The values are in `reliability.md` section 7.11. A request above the limit gets `413 E-WEB-003`. Each route has its own limit, also the buffer of the CSRF check (ADR-0039).

The form limit does not apply to an adapter route (ADR-0227). The body limit layer refuses an announced body above `http.body_limit.adapter`. The JSON extractor of the handler refuses a chunked body above that limit. Both give `413 E-WEB-003` with the JSON error body of section 10.

A `POST` on the four value routes first takes one of `http.value_body_permits` permits. A request that waits longer than `http.body_read_timeout` gets `503 E-WEB-009` and writes nothing (ADR-0211).

### 7.7 HTTP Basic of a technical account

The five transfer routes of section 2.7 use HTTP Basic (ADR-0109, ADR-0154 (j)). The three adapter routes of section 2.11 use the same Basic check (ADR-0227). The session cookie, the CSRF token, and the session store play no part. A `GET` request needs no token. An adapter route is a `POST` route and needs no token either (section 7.3).

Parser of the header. The parser runs before any hash. It never logs the header. It gives `401 E-WEB-012` for each of these cases:

- More than one `Authorization` header, or a header longer than `export.basic_header_max`. The parser checks the length before it decodes.
- A scheme other than `Basic`. The parser ignores the case of the scheme.
- Text that is not standard Base64 with padding, or decoded bytes that are not UTF-8.
- Decoded text without `:`. The parser splits the text at the first `:`, so the password can hold `:`.
- A login outside `TypedLogin` (1 to 64 characters), a password outside 1 to 128 characters, or a control character in either part.

The Basic check is a use case of the identity module, not a command. It runs these steps:

1. It takes the Basic permit of its route, then the Argon2 permit. Both use the acquire timeout of section 7.4. The list after these steps gives the Basic permits.
2. It runs T1 of `Login` (section 7.4). A throttled check gives `429 E-IDN-005` with `Retry-After`. A permit timeout gives `503 E-WEB-009` with `Retry-After`.
3. It hashes the password in `spawn_blocking`. An unknown login, an inactive account, or a login outside `Login` gets the dummy hash (A42).
4. It refuses an account of a person after the hash check.
5. T2 locks the `app_user` row `FOR NO KEY UPDATE`. It checks again that the account is active, has the role `ExportClient`, and has the same password hash.
6. When T2 finds no change, it sets `succeeded = true`. T2 writes no audit entry and creates no session.

Basic permits (ADR-0109 (n), ADR-0227):

- A Basic check of a transfer route takes one of `export.basic_permits` permits (1).
- A Basic check of an adapter route takes one of `adapter.basic_permits` permits (1).
- `argon2.permits` stays 4, so the UI logins keep 2 of the 4 Argon2 permits.
- One status report holds the entries of many machines (section 10). One adapter thus runs one hash per `machine_link.report_interval`, not one hash per machine.

An unknown login, an inactive account, an account of a person, a changed state, and a wrong password give the same answer: `401 E-IDN-003`. The status, the body, and the hash work are the same (A42, ADR-0109 (m)). Each failure writes a `security_event` through `SecurityEventSink`. Its `detail` holds the reason and the scheme `basic`. T1 and T2 are an exception to the rule of one transaction per command, as T1 and T2 of `Login` are (ADR-0035 (b)).

The result is a `BasicPrincipal` with the `CurrentUser` of the account. It holds no session id, no session reference, no epoch, and no CSRF token (ADR-0109 (mb)). The audit entry of the export therefore has no session reference. The audit entries of a claim and of a result also have none.

Answers:

- Every `401` of a transfer route has the header `WWW-Authenticate: RecipeExport realm="export"`. A browser does not know the scheme, so it shows no password dialog and keeps no credentials. The client sends `Authorization: Basic` on its first request (ADR-0109 (o)).
- Every `401` of an adapter route has the header `WWW-Authenticate: RecipeAdapter realm="adapter"`. The reasons of the scheme `RecipeExport` apply to the scheme `RecipeAdapter` too (ADR-0227).
- `Login` refuses an `ExportClient` account after the password check with `401 E-IDN-003`. The `security_event` row has the reason `technical_account` (ADR-0109 (c)).
- In read-only mode, the five routes stay available. This includes the v2 connection route (ADR-0232 (m)). The Basic check keeps its `login_attempt` rows (ADR-0109 (ac)).
- In read-only mode, the Basic check of a status report and of a result still runs. The gate layer refuses the claim before the Basic check (section 5.1, ADR-0227).
- Caddy handles TLS. The HTTP site of Caddy answers each path under `/export/` and under `/adapter/` with `403` and no redirect (ADR-0109 (ad), (ae), ADR-0227).

## 8. Internationalization

- The plain cookie `recipe_lang` stores the UI language. The session does not store it. The default is `pl` (R10). `en` is the second supported language (A17).
- Cookie `recipe_lang`: value `pl` or `en`, `Max-Age` from `i18n.lang_cookie_max_age` (`reliability.md` 7.11), `Secure`, `SameSite=Strict`, `Path=/`. With `session.secure=false`, the cookie keeps its name and has no `Secure` (section 7.1, ADR-0171). It holds no secret, so it needs no `HttpOnly`. The server checks the value on every request. Any other value counts as missing, and the UI uses `pl`.
- A route under `/adapter/v1/` reads no cookie, also not `recipe_lang` (ADR-0227). The `message` of its JSON error body therefore always uses the default language `pl` (R10, section 10).
- The server ignores `Accept-Language`. A plant workstation often has an English operating system and a Polish operator.
- `POST /lang` sets the cookie and returns `303` to the `next` field when it is a same-origin relative path. The path starts with `/`, and its second character is neither `/` nor `\`. The path holds no `\` and no control or white-space character (ADR-0035). Otherwise it returns `303` to `/recipes`. The server never redirects to the `Referer` header. `POST /lang` works before login and in read-only mode, because it writes no database row. The language change is not audited.
- Parameter names and descriptions show the translation for the UI language when one exists. Otherwise the English base text appears with a marker `(en)`. The rule applies to a parameter name or description without a label. The rule also covers the added and the old-only parameters of the diff and the preview (ADR-0152). A labeled field of the English base text shows the English base text in each UI language (ADR-0126 (f)). With the UI language `en`, the English base text appears without the marker (ADR-0126). In a page of another language, the English base text has `lang="en"`, and the marker stands outside it.
- Error messages, status words, and permission names come from `fluent` bundles. Error codes do not change with the language.

## 9. Security headers and HTMX hardening

Every response carries:

| Header | Value |
|---|---|
| `Content-Security-Policy` | `default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'` |
| `X-Content-Type-Options` | `nosniff` |
| `Referrer-Policy` | `same-origin` |
| `Cache-Control` | `no-store` on every authenticated page and fragment. `public, max-age` with the value of `static.cache_max_age` (`reliability.md` 7.11) on `GET /static/*` (section 2.1) |
| `Strict-Transport-Security` | `max-age` from `http.hsts_max_age` (`reliability.md` 7.11), `includeSubDomains` |
| `X-Request-Id` | the `request_id` of the request |

The application serves its fonts from `/static/fonts/`, so `default-src 'self'` covers them and the CSP has no `font-src`.

The health router of section 2.10 has the layer `request_id` and the security headers of this section (ADR-0059 (l)).

The answer of the backstop of section 5.1 is the one exception. It gets only `X-Request-Id` from `app`, and Caddy adds its defaults (ADR-0057 (j)).

Caddy sets HSTS, CSP, `nosniff`, and `Referrer-Policy` only as defaults. A default applies only when the answer has no value. The answers of `app` therefore keep their own values, and the answers of Caddy get the same headers. Caddy deletes the header `Server` (ADR-0065 (f), (g)).

HTMX configuration, set in a `<meta name="htmx-config">` tag: `allowEval: false`, `allowScriptTags: false`, `selfRequestsOnly: true`, `historyCacheSize: 0`, `methodsThatUseUrlParams: ["get"]`, `includeIndicatorStyles: false`, `timeout: 45000`, `responseHandling: [{"code":"204","swap":false},{"code":"[23]..","swap":true},{"code":"[45]..","swap":true,"error":true},{"code":"...","swap":false}]`. By default HTMX 2 does not swap a 4xx or 5xx response, and `HX-Retarget` does not change that. The value of `responseHandling` swaps it, so `conflict.html`, `field-errors.html`, and `error.html` reach the page (sections 4 and 5.3).

The value of `timeout` is the setting `htmx.request_timeout` in milliseconds (`reliability.md` 7.11). It is above `http.request_timeout`, so the server answer `503 E-WEB-009` arrives first (ADR-0158 (j)).

The value of `methodsThatUseUrlParams` keeps the parameters of every method other than `GET` in the body. No route uses `DELETE` (ADR-0040).

By default HTMX inserts an inline `<style>` element for its request indicator, and `style-src 'self'` blocks it. `includeIndicatorStyles: false` stops this. The rules for `.htmx-indicator` are in the static style sheet `static/app.css`.

The `<body>` tag has `hx-history="false"`. No page snapshot is stored in `localStorage` on a shared workstation.

Permitted client-side scripts. No other script exists in the application:

| File | Purpose | Limit |
|---|---|---|
| `static/htmx.min.js` | HTMX 2, vendored and pinned (ADR-0001) | unchanged upstream file |
| `static/row-version.js` | Updates hidden `row_version` fields from `HX-Trigger` (section 4) | 20 lines |
| `static/tree.js` | Expand and collapse of the unit tree, the type tree, and the groups of the leaf grid (ADR-0039), keyboard focus | 50 lines |
| `static/request-state.js` | Locks a form while its request runs, and shows the message of a lost answer (ADR-0158). Keeps the status part of the link panel through a failed poll (ADR-0227) | 45 lines |

Rules for `static/request-state.js` (ADR-0158):

- On `htmx:beforeRequest`, the script locks the form that holds the requesting element (`elt.closest("form")`). It sets `aria-busy="true"` on that form. It sets `readonly` on the text inputs and the `textarea` elements of that form (ADR-0158 (b)).
- The script counts the open requests of a form. It unlocks the form on `htmx:afterRequest` and on `htmx:onLoadError` of the last open request only (ADR-0158 (d)).
- While a form is busy, the script refuses a change of a `select`, a check box, and a radio button of that form. It lets through Tab, each key with Ctrl, Alt, or Meta, and the keys F1 to F12. So the shortcuts of the browser work (ADR-0158 (c)).
- On the next `htmx:beforeRequest` of an element without `data-passive`, the script deletes the message of a lost answer from `#error-panel` (ADR-0158 (h), ADR-0227).
- On `htmx:sendError` or `htmx:timeout`, the script copies `#transport-error` into `#error-panel` and empties `#toast`. This message uses the fragment of `design-system.md` section 10.6 (ADR-0158 (e), (f)).
- Section 10.7 of `design-system.md` gives the rule of the toast.
- In `htmx:beforeRequest`, the script checks `data-passive` first. A poll therefore neither shows nor deletes the message `E-WEB-015` (ADR-0227).
- The script reads `event.detail.elt`, not `event.detail.target`. HTMX applies `HX-Retarget` to the target before `htmx:beforeSwap`, so a check of the target would fail.
- `event.detail.elt` is the target as HTMX found it before `HX-Retarget`. It equals the requesting element only because the status part has `hx-target="this"`.
- A change of that `hx-target` attribute needs `event.detail.requestConfig.elt` (ADR-0227).
- In `htmx:beforeSwap`, the script drops the swap of an answer with a status of 400 or higher when `event.detail.elt` has `data-passive`.
- This rule covers the `502` of the proxy and the answer of the backstop of section 5.1 (ADR-0227).

Passive element of the link panel (ADR-0227):

- The status part `#machine-link-panel` of the machine page polls the server. Section 7.2 defines the passive request of the poll.
- The status part has the literal attributes `hx-get=""`, `hx-trigger="every 5s"`, `hx-target="this"`, `hx-swap="outerHTML"`, `hx-include="find input"`, and `data-passive`.
- The vendored HTMX 2 sends an empty `hx-get` to `location.href`.
- The status part holds the hidden input `machine_id` with the id of the machine. The poll thus sends `machine_id` as a query key.
- No `hx-*` attribute of the status part holds user data. The poll comes from no form and no link, so it is the one exception to ADR-0037 (f).
- A template test requires that `every 5s` equals `ui.link_poll_interval` (`reliability.md` 7.11).
- The action part `#machine-link-actions` holds the cancel form and the release form. It is outside the polled element, so each form and its focus stay after a poll.
- A passive request for an archived or missing machine gets `200` with a terminal status part. A missing, malformed, or other `machine_id` gets the same answer.
- The terminal status part says "The machine changed. Reload the page". It has no `hx-get` and no `hx-trigger`, so its swap ends the poll.
- Section 5.3 gives the answer `204` of a failed passive request. The value `{"code":"204","swap":false}` of `responseHandling` keeps the content of the status part.

Rules for templates:

- User data never appears inside an `hx-*` attribute, a `<script>` tag, or an inline event handler.
- The askama `|safe` filter is not used on user data. A review rejects any `|safe` on a value that is not a literal.
- The HTTP test suite runs an XSS payload corpus through every text field and checks the rendered pages.

## 10. Adapter link

This section gives the contract of the three adapter routes of section 2.11 (A55, ADR-0227). An external adapter calls these routes over HTTPS. The editor never opens a connection to an adapter or to a PLC.

Sections 10.1 to 10.8 give the contract: the layers, the error answer, the bodies, the answers, and the timing. Section 10.9 gives the duties of the adapter. `domain-model.md` 5 gives the rule order of each use case. `data-model.md` 6 gives the locks and the writes.

### 10.1 Layers of an adapter request

The adapter routes use the layer stack of `routes.rs` with no new order (ADR-0227). A request under `/adapter/v1/` passes these layers in this order:

1. The body limit layer gives `413 E-WEB-003` to an announced body above `http.body_limit.adapter` (section 7.6).
2. The access layer reads the route class `Access::Adapter(Operation)`. The session layer reads no cookie on a route of this class.
3. The CSRF layer and the `Origin` check skip each route of the class `Access::Adapter` (section 7.3). They do not compare the path text.
4. The gate layer applies the read-only gate of A24. In read-only mode, it refuses the claim with `503 E-WEB-006` before any hash (section 5.1).
5. The navigation guard of ADR-0055 refuses a `Sec-Fetch-Site` other than `same-origin` or `none`, and `HX-Request: true`. It gives `403 E-WEB-007` and writes a `csrf_rejected` event (section 7.3).
6. The Basic check of section 7.7 takes one of `adapter.basic_permits` permits, then the Argon2 permit. It gives `401`, `429 E-IDN-005`, or `503 E-WEB-009` when it gets no permit.
7. The handler reads the body with the JSON extractor. A chunked body above `http.body_limit.adapter` gives `413 E-WEB-003` here. The use case checks the permission `MachineLinkReport` first (section 3.2).

Rules of the route class:

- Every layer above gives the JSON error body of section 10.2, also the request timeout and the read-only gate.
- Only the backstop panic layer keeps its plain `500` with `text/plain` (section 5.1, ADR-0057).
- The request timeout of ADR-0058 applies. Its answer is `503 E-WEB-009` with the JSON error body.
- A repeated claim and a repeated result are idempotent, so a lost answer is safe (section 2.11).
- An answer sets no `HX-*` header (section 5.3).
- Section 7.3 gives the test that keeps the CSRF token on each person route.

### 10.2 Error answer

Each answer with a status of 400 or more has the JSON error body of this section (ADR-0227). Two answers are exceptions. The answer of the backstop panic layer keeps its `text/plain` body. The plain `404` of an unknown path or of an unlisted method keeps its `text/plain` body too (ADR-0227 (bz)). The body has the three fields `code`, `message`, and `request_id` of section 5.3. Only `E-LNK-009` adds the field `path`:

```json
{ "code": "E-LNK-009", "message": "Treść żądania jest nieprawidłowa.", "request_id": "0193a4c2-9a10-7e5d-b142-6e7f8a9b0c1d", "path": "$" }
```

```json
{ "code": "E-LNK-009", "message": "Treść żądania jest nieprawidłowa.", "request_id": "0193a4c2-9a11-7f6e-8253-7f8a9b0c1d2e", "path": "$.machines[0].state" }
```

Rules of `path`:

- `path` names the place of the fault in the request body. `$` names the whole body.
- A media type that section 10.3 does not permit, or a JSON syntax error, gives the path `$`.
- A missing field or a value outside its grammar gives the path of that field, for example `$.machines[0].state`.
- An unknown field gives the path of its parent object.
- An error path names only paths of the schema, never a name that the client sent.

Language. An adapter route reads no cookie, so `message` always uses the default language `pl` (section 8).

Headers of an error answer:

| Status | Header |
|---|---|
| `401` (`E-WEB-012`, `E-IDN-003`) | `WWW-Authenticate: RecipeAdapter realm="adapter"` (section 7.7) |
| `429 E-IDN-005` | `Retry-After` with the delay of the login throttle (section 7.4) |
| `503` | `Retry-After` with `http.retry_after` (`reliability.md` 7.11) |

Path value. `{request_id}` is a `LoadRequestId`. A malformed value gives `404 E-LNK-004`. A well-formed value that names no load request gives the same answer (section 1).

### 10.3 Request bodies

- The media type is `application/json`, with no parameter or with `charset=utf-8`. Another media type gives `422 E-LNK-009`.
- The request structs use `deny_unknown_fields` (`reliability.md` 4.2). Section 10.2 gives the path of each fault.
- Each `content_sha256` of a request body is 64 lower-case hexadecimal digits, the text form of the hash of section 6.1.
- A `content_sha256` with another length or another character gives `422 E-LNK-009`.
- An integer field has no fraction and no exponent. The server refuses `1042.0` and `1.042e3` with `422 E-LNK-009` and the path of the field, although JSON Schema counts both as integers.
- The JSON Schema files are `crates/recipe-web/schema/adapter-v1-*.schema.json`. Golden tests pin each request body and each answer.

### 10.4 Status report

`POST /adapter/v1/reports` runs `ReportMachineState`. One status report holds the entries of many machines, so one adapter runs one hash per report (section 7.7). The body has this shape:

```json
{
  "run_id": "0193a1f0-5b2c-7d4e-8a61-3c9d2e1f4b70",
  "seq": 1042,
  "machines": [
    {
      "code": "M12",
      "state": "ready_for_changeover",
      "loaded": { "reference_number": "R-100", "version": 3, "content_sha256": "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf" },
      "claim": null
    }
  ]
}
```

Fields of a status report:

- `run_id` is a UUID. The adapter makes a new one at each start.
- `seq` is an integer from 0 to `i64::MAX`. It rises by one per sent report (section 10.8).
- `machines` is the entry list. It holds 1 to `machine_link.report_max_machines` entries, each machine code once.
- An empty list, a longer list, or a repeated code gives `422 E-LNK-010`.
- `code` names the machine of the entry.
- `state` is one of `ready_for_changeover`, `running`, `stopped`, and `fault`.
- `loaded` names the recipe in the PLC with `reference_number`, `version`, and `content_sha256`. It is `null` when the adapter does not know the loaded recipe.
- `reference_number` parses into `ReferenceNumber`. `version` is an integer from 1 to `i32::MAX`. A bad value gives `422 E-LNK-009`.
- `claim` is the `LoadRequestId` that the adapter executes on this machine, or `null`. It renews the lease of the claim (section 10.8).

The answer is `200` with one result per entry. An entry can get one of these entry results:

| Entry result | Cause |
|---|---|
| `E-PLT-019` | No machine has the code |
| `E-PLT-010` | No live machine has the code, and an archived machine has it (ADR-0227 (cj)) |
| `E-LNK-012` | The report has the stored `run_id` and the stored account, and its `seq` is not higher than the stored `seq` |
| `E-LNK-016` | Another `run_id` or another account sent the entry while the stored row is fresh (`data-model.md` 3.19) |

An entry with an entry result changes nothing. The other entries of the report apply.

The result of an applied entry holds the three fields `pending`, `claimed`, and `claim_lost`:

- `pending` is the load request of the machine in the effective state `pending`, or `null`.
- `claimed` is the load request of the machine in the stored state `claimed` by this account, or `null`. This includes the effective state `unknown`.
- A restarted adapter thus finds its open claim with its first applied report.
- `claim_lost` holds the id of `claim` when that id names no request of this machine in the stored state `claimed` by this account. Otherwise it is `null`.
- `claim_lost` thus covers a released request, a request that no longer exists after a restore, and a request of another account. The lease does not change.

An entry of a known live machine also holds `claim_lost` when its entry result is `E-LNK-012` or `E-LNK-016`. The server reads it and writes nothing. An old run thus learns that it lost its claim while the row of a new run is fresh. An entry with `E-PLT-019` or `E-PLT-010` holds no `claim_lost`, because the machine is unknown or archived.

The answer of a status report has this shape (ADR-0227 (cj)):

```json
{
  "machines": [
    {
      "machine_code": "M12",
      "entry_result": null,
      "pending": null,
      "claimed": {
        "request_id": "0193a4c2-7d1e-7b3a-9f20-4c5d6e7f8a9b",
        "machine_code": "M12",
        "reference_number": "R-100",
        "version": 3,
        "content_sha256": "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf",
        "document": "/export/v1/machines/M12/recipes/R-100/approved"
      },
      "claim_lost": null
    },
    {
      "machine_code": "M13",
      "entry_result": "E-LNK-016",
      "claim_lost": "0193a4c2-7d1e-7b3a-9f20-4c5d6e7f8a9c"
    },
    {
      "machine_code": "M99",
      "entry_result": "E-PLT-019"
    }
  ]
}
```

Fields of the answer:

- `machines` holds one result per entry of the report, in the order of the entries of the report.
- `machine_code` is the `code` of the entry.
- `entry_result` is `null` for an applied entry. Otherwise it is the code of the entry result.
- An applied entry also holds `pending`, `claimed`, and `claim_lost`. Section 10.5 gives the fields of `pending` and `claimed`.
- An entry with `E-LNK-012` or `E-LNK-016` also holds `claim_lost`. An entry with `E-PLT-019` or `E-PLT-010` holds no other field.
- A field that an entry does not hold is absent, not `null`.

### 10.5 Load request in an answer

The fields `pending` and `claimed` of section 10.4 and the answer of the claim route hold the same load request fields:

| Field | Value |
|---|---|
| `request_id` | The `LoadRequestId` of the request |
| `machine_code` | The code of the machine of the request |
| `reference_number` | The reference of the recipe |
| `version` | The number of the requested version |
| `content_sha256` | The content hash of the requested version (section 6.1) |
| `document` | The path of the v1 document, `/export/v1/machines/{code}/recipes/{ref}/approved` (section 2.7, ADR-0109 (h)) |

The route of `document` accepts HTTP Basic, so one `ExportClient` account serves both routes (section 3.2). A load request covers the whole approved version, so `document` always names the v1 document, never a v2 unit document (ADR-0227). No answer holds a parameter value or a secret.

### 10.6 Claim

`POST /adapter/v1/load-requests/{request_id}/claim` runs `ClaimLoadRequest`. The body is the empty object `{}`.

- The answer is `200` with the load request of section 10.5 and its `result_deadline`.
- `result_deadline` is RFC 3339 UTC text with whole seconds and the suffix `Z`, the form of `exported_at` of section 6.1 (ADR-0227 (cj)).
- The text drops the fraction of a second. Every other instant of an adapter answer uses the same form.
- The claim does not run the `loadable` check of the version (ADR-0227).
- A repeated claim of the same account gives `200` with the stored claim and writes nothing (section 2.11).
- In read-only mode, the gate layer refuses the claim before the Basic check (section 10.1). A load therefore does not start in read-only mode.

The answer of a claim has this shape:

```json
{
  "request_id": "0193a4c2-7d1e-7b3a-9f20-4c5d6e7f8a9b",
  "machine_code": "M12",
  "reference_number": "R-100",
  "version": 3,
  "content_sha256": "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf",
  "document": "/export/v1/machines/M12/recipes/R-100/approved",
  "result_deadline": "2026-11-28T10:15:00Z"
}
```

### 10.7 Result

`POST /adapter/v1/load-requests/{request_id}/result` runs `ReportLoadResult`. The body of a success has this shape:

```json
{ "outcome": "succeeded", "content_sha256": "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf" }
```

The body of a failure has this shape:

```json
{ "outcome": "failed", "reason": "interlock_refused", "written": "none", "vendor_code": 1793 }
```

Fields of a result:

- `outcome` is `succeeded` or `failed`.
- `content_sha256` is required with `succeeded` and refused with `failed`. Section 10.3 gives its grammar.
- `reason` and `written` are required with `failed` and refused with `succeeded`.
- `reason` is one of `machine_not_ready`, `interlock_refused`, `plc_unreachable`, `write_failed`, `verify_failed`, `document_changed`, `adapter_restarted`, and `other`.
- `written` is `none`, `partial`, `all`, or `unknown`. It states how much of the version the adapter wrote before the failure.
- `unknown` states that the adapter does not know that extent, for example after a crash during a write.
- `vendor_code` is optional. It is an integer from 0 to 4294967295, the error code of the PLC or of its protocol library.
- The body holds no free text. The panel shows the word of the reason from the bundle and the vendor code as a number.

Stored outcome:

- The answer is `200` with the stored outcome: `succeeded`, or `failed` with its `reason` and `written`.
- The stored outcome holds `outcome`. With `failed`, it also holds `reason` and `written`. It holds no `content_sha256` and no `vendor_code` (ADR-0227 (cj)).
- A `succeeded` result with another `content_sha256` than the request gets the stored outcome `failed`, with the reason `hash_mismatch` and `written` `all`.
- Only the editor sets `hash_mismatch`. The request schema refuses it as a `reason`.
- The request keeps the parsed received body next to the stored outcome (`data-model.md` 3.20).
- A repeated result compares its parsed body with the received body, not with the stored outcome.
- An equal body gives `200` with the stored outcome and writes nothing. Another body gives `409 E-LNK-007`.
- A result also applies after `result_deadline` and after a release (`domain-model.md` 5).
- `document_changed` with `written` `none` covers three causes (ADR-0227 (aw), (cj)):
  - a change of the approved version after the claim
  - a document with `loadable = false`
  - a hashed body whose rebuilt SHA-256 does not match `content_sha256` of the claim

The answer of a success has this shape:

```json
{ "outcome": "succeeded" }
```

The answer of a failure has this shape. Its `reason` can also be `hash_mismatch`:

```json
{ "outcome": "failed", "reason": "hash_mismatch", "written": "all" }
```

### 10.8 Timing

The values of the keys of this section are in `reliability.md` 7.11.

Status reports:

- The adapter sends a status report every `machine_link.report_interval`. The editor does not enforce this interval.
- Each sent report takes the next `seq`. A report that the adapter sends again after a lost answer also takes the next `seq`.
- A stored link state is stale at the age `machine_link.stale_after`. The effective link state of a stale row is `no_link` (`data-model.md` 3.19).
- A report of another `run_id` or another account replaces only a stale row. While the row is fresh, its entry gets `E-LNK-016`.

Restart of the adapter:

- A restarted adapter has a new `run_id`. Its entries get `E-LNK-016` until the row of its old run is stale.
- The adapter therefore waits up to `machine_link.stale_after` plus one `machine_link.report_interval` until its first report applies.
- Only an applied entry holds `claimed`. The restarted adapter thus sees its open claim only after this wait.

Deadlines of a load request (`data-model.md` 3.20):

- `claim_deadline` is `machine_link.claim_timeout` after the request. A claim of a `pending` request at or after `claim_deadline` gives `409 E-LNK-005`.
- A claim sets `result_deadline` to `machine_link.result_timeout` after the claim.
- Each status report of the claimant that names the claim in `claim` moves `result_deadline` to at least `machine_link.result_timeout` after the report.
- This lease never moves `result_deadline` back. It also applies after the old `result_deadline`.
- After `result_deadline`, the effective state of the request is `unknown`. The request still blocks the machine until a result or a release.
- A deadline has passed when `now()` of the transaction is equal to or later than the deadline.
- `now()` is the start time of the transaction (`data-model.md` 1.1), so a decision can lag the wall clock by its lock waits. `db.lock_timeout` bounds each lock wait.

### 10.9 Duties of the adapter

This section gives the duties of a conforming adapter (ADR-0227). The editor never opens a connection to a PLC, so it cannot enforce these duties. The adapter and the PLC interlock make the final decision on each load.

Configuration and connection:

- The configuration of the adapter binds each machine code to one PLC. The adapter sends the state of a PLC only under its bound code (section 10.4).
- `docs/ops/adapter-account.md` gives the steps for a reused machine code.
- The adapter checks the HTTPS scheme and the certificate of the server before it sends the credentials.
- The adapter reads the connection document of section 6.5 only before a load (ADR-0154 (jc)).
- An adapter that serves a record in a new mode reads the document v2 of section 6.5.1. An adapter of release 0.9.0 reads the document v1 and stops on `409 E-PLT-056` (ADR-0232).

Claim:

- The adapter executes at most one load request per machine at a time.
- While the adapter executes a claim, it names the claim in the field `claim` of each status report (sections 10.4 and 10.8).
- The adapter loads the whole v1 document of section 10.5. It never writes a part of a version.
- A parameter in the v1 document can have no `plc_symbol`. With a mode that addresses a variable by name (`OpcUa` or `Ads`), the adapter decides what it does with that parameter. The editor does not refuse the load (ADR-0231 (p)). The adapter writes each leaf below the symbol and derives the member names and the array indexes (A53).

Before a write, the adapter does these steps in this order:

1. It applies the rules of section 6.3 to the v1 document. It checks `loadable`, builds the hashed body again, and compares the SHA-256.
2. It compares `version.number` and `content_sha256` of the document with the load request (ADR-0109 (ah)).
3. It starts the write only when the PLC interlock permits the load.

Results of these steps:

- A fault of step 1 or step 2 stops the load. The adapter sends `failed` with the reason `document_changed` and `written` `none` (section 10.7).
- A refusal of the interlock before the write stops the load. The adapter sends `failed` with the reason `interlock_refused` and `written` `none`.

During and after a write:

- On `claim_lost` of section 10.4, the adapter stops every write of that request at once. It sends no `succeeded` for that request.
- Before the adapter sends `succeeded`, it reads back every leaf of the v1 document from the PLC and compares each leaf with the document.
- After a lost answer of the result route, the adapter never writes that request to the PLC again. It sends the same result body again (section 10.7).

After a restart:

- The restarted adapter finds its open claim in the field `claimed` after the wait of section 10.8.
- For that claim, the adapter sends `failed` with the reason `adapter_restarted` and `written` `unknown`, unless it first read back the PLC.
- The adapter can find a request in `claimed` whose claim answer it never got (section 10.6). It then sends `failed` with the reason `machine_not_ready` and `written` `none`.
- The adapter does not start the load of such a request.

Conformance cases. The golden tests of `recipe-web` pin each case as a fixture. A conforming adapter never sends `succeeded` in these cases:

| Case | Input | Result of a conforming adapter |
|---|---|---|
| Skipped leaf | A v1 document with `loadable = true` and a `content_sha256` that equals the SHA-256 of its hashed body. The read-back finds one leaf that the adapter did not write | `{"outcome": "failed", "reason": "verify_failed", "written": "partial"}` |
| Changed body | A v1 document with a changed hashed body and the old value of the field `content_sha256` | `{"outcome": "failed", "reason": "document_changed", "written": "none"}`, with no write |
| Not loadable | A v1 document with `loadable = false` and a `content_sha256` that equals the SHA-256 of its hashed body | `{"outcome": "failed", "reason": "document_changed", "written": "none"}`, with no write |
| Symbol in the hashed body | A v1 document with a `plc_symbol` in `parameters[]` and a `content_sha256` that equals the SHA-256 of its hashed body. The interlock refuses | `{"outcome": "failed", "reason": "interlock_refused", "written": "none"}`, with no write |
