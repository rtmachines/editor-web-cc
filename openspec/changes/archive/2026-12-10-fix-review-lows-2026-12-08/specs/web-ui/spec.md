## ADDED Requirements

### Requirement: Operation name of a refused list of deleted recipes
When `ListDeletedRecipes` refuses a request with `403 E-WEB-002`, the error fragment SHALL name the operation with the text `operation-list-deleted-recipes` in the language of the user. The security event `forbidden` SHALL keep the stored operation name (R28, R36).

#### Scenario: Operator asks for the deleted recipes
- **GIVEN** the Operator `mhoffman` with an open session and an English user interface
- **WHEN** `mhoffman` sends an HTMX request for `GET /recipes?show_deleted=1`
- **THEN** the server returns `403 E-WEB-002`
- **AND** the error fragment names the operation "List deleted recipes" and not "List recipes"

#### Scenario: Polish text of the operation
- **GIVEN** the Operator `mhoffman` with an open session and a Polish user interface
- **WHEN** `mhoffman` sends an HTMX request for `GET /recipes?show_deleted=1`
- **THEN** the error fragment names the operation "Lista usuniętych receptur"

### Requirement: Target of the rebind toast
After a committed rebind, the toast `rebind-done` SHALL name the target as `<type>@<revision>`. It SHALL never show the id of a type row. When no source names the target, the answer SHALL be the saved notice, and the event log SHALL hold one `WARN` line with `E-WEB-010` (R36, R39, ADR-0245).

#### Scenario: Rebind form made stale by a newer revision
- **GIVEN** the ProcessEngineer `anowak` with the rebind form of the draft version 3 of `R-100` from `ST_Motor@3` to `ST_Motor@4`
- **AND** another ProcessEngineer defines `ST_Motor@5` after the render of that form
- **WHEN** `anowak` sends the rebind form with valid member values, the unchanged `row_version`, and an HTMX request
- **THEN** the parameters of the form use `ST_Motor@4`
- **AND** the content of `#toast` names `ST_Motor@4` and holds no UUID

#### Scenario: No source names the target
- **GIVEN** the ProcessEngineer `anowak` with the draft version 3 of `R-100`, whose rebind needs more new member values than one page shows
- **WHEN** `anowak` sends a valid rebind from `ST_Zone@2` to the newest revision `ST_Zone@3` with an HTMX request
- **THEN** the server returns `200` with the notice "The change is saved. Reload the page." in `#toast`
- **AND** the response sets `HX-Trigger` with the new `rowVersion`
- **AND** the event log holds one `WARN` line with the code `E-WEB-010` and the `request_id`

### Requirement: Notice after a committed definition save with a failed render
After a committed `UpdateParameterDefinition`, a failed read or render of the answer SHALL give the saved notice. That notice is the answer of the requirement "Notice after a committed change with a failed read". The answer SHALL set `HX-Trigger` with the new `rowVersion` (R31, R35, R39, ADR-0245).

#### Scenario: Render fault after the definition save
- **GIVEN** the ProcessEngineer `anowak` with an open session and the parameter `SPEED` of the draft version 3 of `R-100` with `row_version` 7
- **AND** a fault of the render of the clean form after the commit
- **WHEN** `anowak` saves the definition of `SPEED` with an HTMX request and `row_version` 7
- **THEN** the server returns `200` with the notice "The change is saved. Reload the page." in `#toast`
- **AND** the response sets the header `HX-Trigger` to `{"rowVersion": 8}`
- **AND** the event log holds one `WARN` line with the code `E-WEB-010` and the `request_id`
