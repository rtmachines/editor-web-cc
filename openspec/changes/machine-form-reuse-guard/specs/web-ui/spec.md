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

### Requirement: Refused form after a reuse of the code
A refused request can render a form under `/machines/{code}` again. Before that render, the server SHALL compare the sent `machine_id` with the live machine. Another id SHALL give `409 E-PLT-059` and no form, in `#error-panel` or on the error page. The answer of `add=1` of a UDT form SHALL follow the same rule (R38, R39, A32).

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
- **GIVEN** the live machine `M8`
- **WHEN** the ProcessEngineer opens `GET /machines/M8/types/new` without `machine_id` and without `HX-Request`
- **THEN** the server returns the form of `M8` with the hidden field `machine_id` of `M8`

#### Scenario: Fragment request for a form without a machine id
- **GIVEN** the page of the live machine `M8` that the server rendered before this change
- **WHEN** the ProcessEngineer selects its link "Add a main unit", and HTMX sends `GET /machines/M8/units/new` without `machine_id`
- **THEN** the server returns `422 E-WEB-008` with one line for the field `machine_id` that asks for a reload of the page
- **AND** `#unit-form` gets no form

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
