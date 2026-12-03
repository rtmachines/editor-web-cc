## ADDED Requirements

### Requirement: Machine id of the connection form
The connection form SHALL hold the hidden field `machine_id` with the id of the machine that the server rendered. Before a refused save renders the form again, the server SHALL compare that id with the live machine. Another id SHALL give `409 E-PLT-057` and no connection form, in `#error-panel` or on the error page. A missing or malformed `machine_id` SHALL get `422 E-WEB-008` for the field `machine_id` (R38, R39, A32, A47).

#### Scenario: Hidden field of the form
- **GIVEN** the live machine `M8` and a ProcessEngineer with an open session
- **WHEN** the ProcessEngineer opens the connection form of `M8`
- **THEN** the form holds the hidden field `machine_id` with the id of `M8`

#### Scenario: Form after a successful save
- **GIVEN** the connection form of `M8`
- **WHEN** the ProcessEngineer saves a valid record
- **THEN** the out-of-band form holds the hidden field `machine_id` with the id of `M8`

#### Scenario: Refused form after a reuse of the code
- **GIVEN** a connection form of the old machine `M1` that the server rendered before an archive of `M1` and a new machine with the code `M1`
- **WHEN** the ProcessEngineer sends that form with the port `0`
- **THEN** the server returns `409` with the error fragment of `E-PLT-057` in `#error-panel`
- **AND** the answer holds no connection form and no field of the new `M1`

#### Scenario: Refused full-page form after a reuse of the code
- **GIVEN** a connection form of the old machine `M1` after an archive of `M1` and a new machine with the code `M1`
- **WHEN** a browser without HTMX sends that form, once valid and once with the port `0`
- **THEN** each answer is the error page with status `409` and the code `E-PLT-057`
- **AND** the page holds no connection form and no field of the new `M1`

#### Scenario: Refused form of the live machine
- **GIVEN** the connection form of `M8` with `row_version` 4
- **WHEN** the ProcessEngineer sends the form with the `machine_id` of `M8` and the port `0`
- **THEN** the refused form holds the hidden field `machine_id` with the id of `M8` and `row_version` 4

#### Scenario: Malformed machine id
- **GIVEN** the connection form of `M8`
- **WHEN** a client sends the form with `machine_id` set to `abc`
- **THEN** the server returns `422 E-WEB-008` for the field `machine_id`
- **AND** the record does not change

#### Scenario: Missing machine id
- **GIVEN** the connection form of `M8`
- **WHEN** a client sends the form without the field `machine_id`
- **THEN** the server returns `422 E-WEB-008` for the field `machine_id`
- **AND** the record does not change

### Requirement: Password hint of the connection form
When the record holds a stored password, the connection form SHALL show a hint in the language of the user. The hint SHALL say that an empty password field keeps the password only on the same mode, host, port, and address (R39, A47).

#### Scenario: Hint of a stored password
- **GIVEN** the record of `M8` with the mode `OpcUa`, a login, and a stored password
- **WHEN** a ProcessEngineer opens the connection form of `M8` in English
- **THEN** the form shows the text "Leave the field empty to keep it on the same mode, host, port, and address."
