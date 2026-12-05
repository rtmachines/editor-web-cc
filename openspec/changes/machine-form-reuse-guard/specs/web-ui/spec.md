## ADDED Requirements

### Requirement: Machine id of the forms of the machine page
The rename form, the archive form, the data block form, and the STRING encoding form of the machine page SHALL hold the hidden field `machine_id`. Its value SHALL be the id of the machine that the server rendered. A missing or malformed `machine_id` SHALL get `422 E-WEB-008` for the field `machine_id` (R38, R39, A32).

#### Scenario: Hidden field of the forms of an S7 machine
- **GIVEN** the live S7 machine `M8` and a ProcessEngineer with an open session
- **WHEN** the ProcessEngineer opens the page of `M8`
- **THEN** the rename form, the archive form, and the data block form each hold the hidden field `machine_id` with the id of `M8`

#### Scenario: Hidden field of the forms of an IEC machine
- **GIVEN** the live `CodesysIec` machine `M9` without a recipe version and a ProcessEngineer with an open session
- **WHEN** the ProcessEngineer opens the page of `M9`
- **THEN** the rename form and the STRING encoding form each hold the hidden field `machine_id` with the id of `M9`

#### Scenario: Form after a successful change
- **GIVEN** the page of `M8`
- **WHEN** the ProcessEngineer renames `M8` with HTMX
- **THEN** the out-of-band rename form holds the hidden field `machine_id` with the id of `M8`

#### Scenario: Malformed machine id
- **GIVEN** the rename form of `M8`
- **WHEN** a client sends the form with `machine_id` set to `abc`
- **THEN** the server returns `422 E-WEB-008` for the field `machine_id`
- **AND** the name of `M8` does not change

#### Scenario: Missing machine id
- **GIVEN** the archive form of `M8`
- **WHEN** a client sends the form without the field `machine_id`
- **THEN** the server returns `422 E-WEB-008` for the field `machine_id`
- **AND** `M8` stays live

#### Scenario: Line of a missing hidden machine id
- **GIVEN** the rename form of the machine `M8`
- **WHEN** the ProcessEngineer sends the form without `machine_id`
- **THEN** the server returns `422 E-WEB-008` with one line for the field `machine_id`
- **AND** the line has no link, because the page has no input `machine_id`

### Requirement: Machine id of the unit forms and the UDT form
The unit forms and the UDT form SHALL hold the hidden field `machine_id`. The unit forms are the add form, the rename form, and the archive form. Its value SHALL be the id of the machine that the server rendered. A missing or malformed `machine_id` SHALL get `422 E-WEB-008` for the field `machine_id` (R38, R39, A32).

#### Scenario: Hidden field of the unit page
- **GIVEN** the unit `U1.2` of the live machine `M8` and a ProcessEngineer with an open session
- **WHEN** the ProcessEngineer opens the page of `U1.2`
- **THEN** the rename form and the archive form each hold the hidden field `machine_id` with the id of `M8`

#### Scenario: Hidden field of the add form of a unit
- **GIVEN** the live machine `M8`
- **WHEN** the ProcessEngineer opens the add form of a unit under `U1`
- **THEN** the form holds the hidden field `machine_id` with the id of `M8`

#### Scenario: Hidden field of the UDT form
- **GIVEN** the live machine `M8`
- **WHEN** the ProcessEngineer opens the form of a new UDT and sends it with `add=1`
- **THEN** the form of the page and the form of the answer each hold the hidden field `machine_id` with the id of `M8`

#### Scenario: UDT form without machine id
- **GIVEN** the UDT form of `M8`
- **WHEN** a client sends the form with a new type name and one valid member, without the field `machine_id`
- **THEN** the server returns `422 E-WEB-008` for the field `machine_id`
- **AND** the type catalog of `M8` does not change

#### Scenario: Forms of the unit page after a reuse of the code
- **GIVEN** the unit `U1` of the live machine `M8`
- **AND** a second user archives `M8` and creates a new `M8` right after the read of `GetUnit`
- **WHEN** the server renders `GET /machines/M8/units/U1`
- **THEN** the rename form and the archive form hold the `machine_id` of the machine that `GetUnit` read

### Requirement: Refused form after a reuse of the code
A refused request of a route of ADR-0239 (a) can render its form again. Before that render, the server SHALL compare the sent `machine_id` with the live machine. The connection form keeps `E-PLT-057` (ADR-0235). Another id SHALL give `409 E-PLT-059` and no form, in `#error-panel` or on the error page. The answer of `add=1` of a UDT form SHALL follow the same rule (R38, R39, A32).

#### Scenario: Refused form after a reuse of the code
- **GIVEN** a rename form of the old machine `M1` that the server rendered before an archive of `M1` and a new machine with the code `M1`
- **WHEN** the ProcessEngineer sends that form with an empty name
- **THEN** the server returns `409` with the error fragment of `E-PLT-059` in `#error-panel`
- **AND** the answer holds no rename form and no value of the new `M1`

#### Scenario: Refused full-page form after a reuse of the code
- **GIVEN** a STRING encoding form of the old `CodesysIec` machine `M1` after an archive of `M1` and a new machine with the code `M1`
- **WHEN** a browser without HTMX sends that form, once valid and once with the encoding `Ascii`
- **THEN** each answer is the error page with status `409` and the code `E-PLT-059`
- **AND** the page holds no STRING encoding form of the new `M1`

#### Scenario: Refused unit form after a reuse of the code
- **GIVEN** an add form of a unit of the old machine `M1` after an archive of `M1` and a new machine with the code `M1`
- **WHEN** the ProcessEngineer sends that form with the segment `x`
- **THEN** the server returns `409` with the error fragment of `E-PLT-059`
- **AND** the answer holds no unit form of the new `M1`

#### Scenario: More rows of an old UDT form after a reuse of the code
- **GIVEN** a UDT form of the old machine `M1` after an archive of `M1` and a new machine with the code `M1`
- **WHEN** the ProcessEngineer sends that form with `add=1`
- **THEN** the server returns `409` with the error fragment of `E-PLT-059`
- **AND** the answer holds no UDT form and no type of the new `M1`

#### Scenario: Refused form of the live machine
- **GIVEN** the data block form of the S7 machine `M8`
- **WHEN** the ProcessEngineer sends the form with the `machine_id` of `M8` and the number `abc`
- **THEN** the refused form holds the line `E-WEB-008` under the number input and the hidden field `machine_id` with the id of `M8`

### Requirement: Form request and read after a reuse of the code
A request for the form of a unit, of a type, or of a connection SHALL carry `machine_id` of its page. An HTMX request without it SHALL get `422 E-WEB-008` and no form. The server SHALL compare it, and the id of every read that it renders, with the checked id. A mismatch before a commit SHALL give `409 E-PLT-059` and no form. A mismatch after a commit SHALL give the notice of a saved change and no form (R38, R39, A32).

#### Scenario: Old link to the add form of a unit
- **GIVEN** the page of the old machine `M1` in a tab, and a second user archived `M1` and created a new `M1`
- **WHEN** the ProcessEngineer selects the link "Add a main unit" of the old page
- **THEN** the server answers `GET /machines/M1/units/new` with the old `machine_id` with `409 E-PLT-059`
- **AND** `#unit-form` gets no form of the new `M1`

#### Scenario: Form request without a machine id
- **GIVEN** the live machine `M8` with the struct `ST_Zone@2`
- **WHEN** the ProcessEngineer opens `GET /machines/M8/types/new?from=ST_Zone` without `machine_id` and without `HX-Request`
- **THEN** the server returns the form of `M8` with the hidden field `machine_id` of `M8` and the members of `ST_Zone@2`
- **AND** the form sends `POST /machines/M8/types/ST_Zone/revisions`

#### Scenario: Fragment request for a form without a machine id
- **GIVEN** the page of the live machine `M8` that the server rendered before this change
- **WHEN** the ProcessEngineer selects its link "Add a main unit", and HTMX sends `GET /machines/M8/units/new` without `machine_id`
- **THEN** the server returns `422 E-WEB-008` with one line for the field `machine_id` that asks for a reload of the page
- **AND** the line has no link, and `#unit-form` gets no form

#### Scenario: Fragment request of an Operator without a machine id
- **GIVEN** the Operator `mhoffman` with an open session and the live machine `M8`
- **WHEN** HTMX sends `GET /machines/M8/units/new` for `mhoffman` without `machine_id`, or with `machine_id=abc`
- **THEN** the server returns `403 E-WEB-002` and writes one `forbidden` event that names `AddUnit`
- **AND** the answer holds no form

#### Scenario: Fragment request for an archived code without a machine id
- **GIVEN** the machine `M8` archived, and no live machine with the code `M8`
- **WHEN** HTMX sends `GET /machines/M8/units/new` for the ProcessEngineer without `machine_id`
- **THEN** the server returns `422 E-WEB-008` with the line that asks for a reload, not `404 E-WEB-005`
- **AND** the same request with the id of the archived `M8` gets `404 E-WEB-005`

#### Scenario: Unknown query key of the connection form
- **GIVEN** the live machine `M8`
- **WHEN** the ProcessEngineer sends `GET /machines/M8/connection/edit?extra=1`
- **THEN** the server returns `422 E-WEB-008` and no form

#### Scenario: Reuse of the code between two reads of a refusal
- **GIVEN** an add form of a unit of `M8` with the `machine_id` of `M8` and the segment `x`
- **AND** a second user archives `M8` and creates a new `M8` after the first read of the route
- **WHEN** the route reads the form again for the refusal
- **THEN** the server returns `409 E-PLT-059` and no unit form

#### Scenario: Revision form of a type of the old machine only
- **GIVEN** a revision form of the type `ST_Old` of the old machine `M1`, and a new `M1` without `ST_Old`
- **WHEN** the ProcessEngineer sends the form with the `machine_id` of the old `M1`
- **THEN** the server returns `409 E-PLT-059` and not `404 E-WEB-005`

#### Scenario: Use-case refusal of a valid old form
- **GIVEN** a valid rename form of the old machine `M1` after an archive of `M1` and a new `M1`
- **WHEN** the ProcessEngineer sends the form with HTMX
- **THEN** the server returns `409` with the error fragment of `E-PLT-059` in `#error-panel`
- **AND** the answer holds no line under an input and no out-of-band form

#### Scenario: Reuse of the code after a committed unit
- **GIVEN** an add form of a unit of `M8` with the `machine_id` of `M8`
- **AND** a second user archives `M8` and creates a new `M8` after `AddUnit` commits
- **WHEN** the route reads the tree and the next form
- **THEN** the answer is the notice of a saved change of ADR-0163
- **AND** the answer holds no unit form and no tree of the new `M8`

## MODIFIED Requirements

### Requirement: Unit tree with the disclosure pattern
The unit tree SHALL be nested lists inside `.tree` with no `role="tree"` and no `role="treeitem"`. Each node with children SHALL be a `button` with `aria-expanded` and `aria-controls`, next to a link to the unit page. Each link to the unit form SHALL hold `machine_id` of the page (ADR-0239 (l)). The server SHALL render the whole tree, and the nodes of depth 1 and 2 SHALL be expanded. The targets of a row SHALL keep a gap of 8 CSS px. Two rows SHALL keep a gap of 16 CSS px (R06, R07, R39, A30, A44).

#### Scenario: Tree of five levels and 64 units
- **GIVEN** the Operator `mhoffman` with an open session and the machine `M7` with 64 live units down to `U1.2.4.5.6`
- **WHEN** `mhoffman` sends an HTMX request for `GET /machines/M7/units`
- **THEN** the fragment holds 64 links to a unit page
- **AND** the groups of the nodes of depth 3 and 4 have the attribute `hidden`
- **AND** each `aria-controls` names a group with the prefix `tree-group-` and a UUID

#### Scenario: Links to add a sub-unit
- **GIVEN** the ProcessEngineer `anowak` with an open session and the machine `M7` with the unit `U1.2.4.5.6`
- **WHEN** `anowak` sends `GET /machines/M7`
- **THEN** the node `U1.2.4.5` holds a link to `/machines/M7/units/new?parent_path=U1.2.4.5` with the query value `machine_id` of `M7`
- **AND** the node `U1.2.4.5.6` holds no such link

#### Scenario: Tree of an Operator
- **GIVEN** the Operator `mhoffman` with an open session and the machine `M7`
- **WHEN** `mhoffman` sends `GET /machines/M7`
- **THEN** the tree holds no link to `/machines/M7/units/new`

#### Scenario: Gap in a row of the tree
- **GIVEN** the style sheet `/static/components.css`
- **WHEN** the style test reads the rule of a tree row
- **THEN** the rule sets `display` to `flex` and `gap` to `var(--target-gap)`

### Requirement: Addition of a unit
The link "Add a sub-unit" SHALL send `machine_id` of the page. It SHALL load the unit form into `#unit-form` with an `h2` that names the parent and `autofocus` on its first input. A valid HTMX `POST /machines/{code}/units` SHALL answer `200` with the whole tree, the ancestors of the new unit expanded, and `autofocus` on its link. A reuse of the code after the commit SHALL give the notice of ADR-0239 (m) instead. The answer SHALL put a success message into `#toast` and SHALL empty `#error-panel` (R06, R07, R39, A30).

#### Scenario: Unit form in the machine page
- **GIVEN** the ProcessEngineer `anowak` with an open session and the machine `M7` with the unit `U1.2`
- **WHEN** `anowak` sends an HTMX request for `GET /machines/M7/units/new?parent_path=U1.2` with `machine_id` of `M7` and `HX-Target: unit-form`
- **THEN** the answer is the form with an `h2` that holds `U1.2`
- **AND** the first input of the form has the attribute `autofocus`

#### Scenario: New unit on level 5
- **GIVEN** the ProcessEngineer `anowak` with an open session and the machine `M7` with the unit `U1.2.4.5`
- **WHEN** `anowak` sends an HTMX `POST /machines/M7/units` with `machine_id` of `M7`, the parent `U1.2.4.5`, the segment `6`, and a name
- **THEN** the server returns `200` with the tree
- **AND** the link of `U1.2.4.5.6` has the attribute `autofocus` and its ancestors are expanded

#### Scenario: Sixth level
- **GIVEN** the ProcessEngineer `anowak` with an open session and the machine `M7` with the unit `U1.2.4.5.6`
- **WHEN** `anowak` sends an HTMX `POST /machines/M7/units` with `machine_id` of `M7`, the parent `U1.2.4.5.6`, and the segment `7`
- **THEN** the server returns `422 E-PLT-002` with `HX-Retarget: #error-panel`
- **AND** the system creates no unit

#### Scenario: All numbers in use
- **GIVEN** the ProcessEngineer `anowak` with an open session and the machine `M7` with 64 units under `U1`
- **WHEN** `anowak` sends `GET /machines/M7/units/new?parent_path=U1`
- **THEN** the form shows the sentence of `unit-no-free-segment` and no create button

#### Scenario: Proposed segment saves in the browser
- **GIVEN** the ProcessEngineer `anowak` on the machine page of `M7` with the units `U1` and `U1.1`
- **WHEN** `anowak` follows "Add a sub-unit" of `U1`, types a name, and sends the form with the proposed segment
- **THEN** the tree shows the new unit `U1.2`
- **AND** `#error-panel` is empty

### Requirement: Places of the unit form
The machine page and the full page of `GET /machines/{code}/units` SHALL both hold `#unit-tree` and an empty `#unit-form`. So the link "Add a sub-unit" works on both pages (R06, R39).

#### Scenario: Add link on the full tree page
- **GIVEN** the ProcessEngineer `anowak` with an open session and the machine `M7`
- **WHEN** `anowak` sends `GET /machines/M7/units` without `HX-Request`
- **THEN** the page holds `#unit-tree` with the tree and an empty `#unit-form`
- **AND** the node `U1.2` holds a link to `/machines/M7/units/new?parent_path=U1.2` with the query value `machine_id` of `M7`

### Requirement: UDT form with member rows
`GET /machines/{code}/types/new` SHALL accept only the fields `from` and `machine_id` (ADR-0239 (l)). The form SHALL hold the name of the struct and one `fieldset` of member rows. Each row SHALL hold a name input and a type input with a `datalist` of the types of the machine. The button "Add a member" SHALL send the form with `POST` and `add=1`. The server SHALL then create no type and SHALL show the sent rows and one more empty row (R13, R39).

#### Scenario: Add a member row
- **GIVEN** the ProcessEngineer `anowak` with an open session and the machine `M7`
- **WHEN** `anowak` sends `POST /machines/M7/types` with `machine_id` of `M7`, the name `ST_Zone`, the row `temp_max` with `REAL`, and `add=1`
- **THEN** the server returns `200` with the name `ST_Zone`, the row `temp_max` with `REAL`, and one empty row
- **AND** the first input of the empty row has the id `members-1-name` and the attribute `autofocus`
- **AND** the machine `M7` holds no struct `ST_Zone`

#### Scenario: Form of a new revision
- **GIVEN** the ProcessEngineer `anowak` with an open session and the struct `ST_Zone@2` of the machine `M7`
- **WHEN** `anowak` sends `GET /machines/M7/types/new?from=ST_Zone`
- **THEN** the form holds the members of `ST_Zone@2`
- **AND** the form sends `POST /machines/M7/types/ST_Zone/revisions`

#### Scenario: CSRF token in the query
- **GIVEN** the ProcessEngineer `anowak` with an open session and the machine `M7`
- **WHEN** `anowak` sends `GET /machines/M7/types/new?csrf_token=abc`
- **THEN** the server returns `422 E-WEB-008`


### Requirement: Recipe form and creation
`GET /recipes/new` SHALL show a form with a select of the live machines, the reference number, the name, and the change note. The value of each option SHALL be the id of its machine. `POST /recipes` SHALL send it in `machine_id`, run `CreateRecipe`, and answer `303` to `/recipes/{ref}/versions/1` (R16, R25, R29, A32).

#### Scenario: New recipe
- **GIVEN** the ProcessEngineer `anowak` with an open session and the live machine `M7`
- **WHEN** `anowak` sends `POST /recipes` with the `machine_id` of `M7`, `reference_number=r-500`, a name, and a change note
- **THEN** the server returns `303` to `/recipes/R-500/versions/1`

#### Scenario: Option values of the machine select
- **GIVEN** the live machines `M7` and `M8`
- **WHEN** `anowak` opens `GET /recipes/new`
- **THEN** the option of `M7` has the id of `M7` as its value and shows the code and the name of `M7`
- **AND** the option of `M8` has the id of `M8` as its value

#### Scenario: Unknown machine
- **GIVEN** the ProcessEngineer `anowak` with an open session
- **WHEN** `anowak` sends an HTMX `POST /recipes` with a `machine_id` that names no machine
- **THEN** the server returns `404 E-PLT-019` with a line under the machine select and the out-of-band form
- **AND** the summary in `#error-panel` links to `#machine_id`

#### Scenario: Archived machine of an old recipe form
- **GIVEN** a form of a new recipe with the option of `M1`, and a second user archived `M1` and created a new `M1`
- **WHEN** `anowak` sends the form with the machine id of the old `M1`
- **THEN** the server returns `409 E-PLT-010` for the code `M1` with a line under the machine select
- **AND** the server creates no recipe

#### Scenario: Old form with a machine code
- **GIVEN** a form of a new recipe of a release before ADR-0239
- **WHEN** `anowak` sends `POST /recipes` with `machine_code=M7` and no `machine_id`
- **THEN** the server returns `422 E-WEB-008` with one line in `#error-panel` and no out-of-band form
- **AND** the server creates no recipe

#### Scenario: Malformed machine id
- **GIVEN** the ProcessEngineer `anowak` with an open session
- **WHEN** `anowak` sends `POST /recipes` with `machine_id=abc`, a valid reference number, and a name
- **THEN** the server returns `422 E-WEB-008` with a line under the machine select
- **AND** the line has the label of the select, and the summary links to `#machine_id`
- **AND** the server creates no recipe

### Requirement: Refused form page and toast
A request without HTMX with field errors of a form and a session SHALL get a full page in the layout of the session. The page SHALL hold the navigation, the CSRF token in `hx-headers`, and the login. It SHALL hold the summary with a link to each input, one `h1`, and the form with the sent texts and the error lines. Every other error and a request without a session SHALL get the full error page. Every HTMX error answer SHALL end with an empty `#toast` out of band (R36, R39, A44).

#### Scenario: Refused form without HTMX
- **GIVEN** the ProcessEngineer `anowak` with an open session
- **WHEN** `anowak` sends `POST /recipes` without `HX-Request`, with an empty machine id, and with the name `Kept name`
- **THEN** the server returns `422` with the navigation, the login, and `hx-headers` with the CSRF token
- **AND** `#error-panel` holds a line that links to `#machine_id`
- **AND** the page holds one `h1` and the recipe form with the name `Kept name` and the error lines
- **AND** the application writes nothing

#### Scenario: Other error without HTMX
- **GIVEN** the Operator `mhoffman` with an open session
- **WHEN** `mhoffman` sends a form route without `HX-Request` and gets `403 E-WEB-002`
- **THEN** the answer is the full error page with no form

#### Scenario: Error answer after a success toast
- **GIVEN** the ProcessEngineer `anowak` with a success message in `#toast` of the version page
- **WHEN** `anowak` sends an HTMX save that gets `422`, `409`, or `404`
- **THEN** the answer ends with an empty `#toast` element with `hx-swap-oob="innerHTML"`
- **AND** `#toast` keeps `role="status"` and `aria-live="polite"`
