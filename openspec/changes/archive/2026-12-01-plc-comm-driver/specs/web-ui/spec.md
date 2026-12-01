## ADDED Requirements

### Requirement: Mode field of the connection form
The connection form SHALL show a mode list with the modes of the platform and the fields of each mode of the platform. The machine page SHALL show the mode of the record. The form needs no script (R15, R39, A47).

#### Scenario: Form of an S7-1500 machine
- **GIVEN** the ProcessEngineer `anowak` with an open session and the live machine `M5` with the platform `S7_1500`
- **WHEN** `anowak` opens the connection form of `M5`
- **THEN** the mode list holds `S7Comm` and `OpcUa`
- **AND** the form holds the fields host, rack, slot, port, address, login, and password

#### Scenario: Form of an S7-300 machine
- **GIVEN** the live machine `M3` with the platform `S7_300`
- **WHEN** `anowak` opens the connection form of `M3`
- **THEN** the mode list holds `S7Comm` and `OpcUa`, as on `S7_1500`

#### Scenario: Form of a TwinCAT 3 machine
- **GIVEN** the live machine `M8` with the platform `TwinCat3`
- **WHEN** `anowak` opens the connection form of `M8`
- **THEN** the mode list holds `Ads`, `OpcUa`, `ModbusTcp`, and `RestApi`

#### Scenario: Field of another mode in the form
- **GIVEN** the connection form of `M5` with the mode `S7Comm`, the host, the rack, the slot, and the port `4840`
- **WHEN** `anowak` sends the form through HTMX
- **THEN** the answer shows a line with `E-PLT-028` under the field `port`

#### Scenario: Mode on the machine page
- **GIVEN** the Operator `mhoffman` with an open session and the record of `M5` in the mode `OpcUa`
- **WHEN** `mhoffman` opens the page of `M5`
- **THEN** the page shows the mode `OpcUa` in the text of the UI language

### Requirement: PLC symbol field of the parameter forms
The form of a new parameter and the edit form of a parameter SHALL show the optional field `plc_symbol` on every platform. The parameter summary and the parameter table of a version SHALL show the symbol of each parameter that has one (R09, R25, A56).

#### Scenario: Symbol field on a TwinCAT machine
- **GIVEN** the ProcessEngineer `anowak` with an open session and a draft of a recipe of a live machine with the platform `TwinCat3`
- **WHEN** `anowak` opens the form of a new parameter
- **THEN** the form holds the optional field `plc_symbol`

#### Scenario: Symbol field on an S7-300 machine
- **GIVEN** a draft of a recipe of the machine `M3` with the platform `S7_300`
- **WHEN** `anowak` opens the form of a new parameter
- **THEN** the form holds the required field `s7_address` and the optional field `plc_symbol`

#### Scenario: Duplicate symbol in the edit form
- **GIVEN** the edit form of `HOLD` in the draft version 3 of `R-100`, in which `SPEED` has the symbol `MAIN.Speed`
- **WHEN** `anowak` sends the form with the symbol `MAIN.Speed`
- **THEN** the server returns `409 E-RCP-059` in `#error-panel`
- **AND** the form shows the line under the field `plc_symbol`

#### Scenario: Symbol in the parameter table of an approved version
- **GIVEN** the approved version 2 of `R-100` with `SPEED` and the symbol `MAIN.Speed`
- **WHEN** the Operator `mhoffman` opens the page of version 2
- **THEN** the row of `SPEED` shows the symbol `MAIN.Speed`

### Requirement: PLC symbol on the diff page and the approval preview
The diff page and the approval preview SHALL show a changed PLC symbol of a parameter with its old text and its new text. A deleted symbol SHALL show a word for no value, not an empty cell (R27, A56, ADR-0050).

#### Scenario: Changed symbol on the approval preview
- **GIVEN** the approved version 1 of `R-100` with `SPEED` and the symbol `MAIN.Speed`, and its draft version 2 with the symbol `MAIN.Speed2`
- **WHEN** the Administrator `admin` opens the approval preview of version 2
- **THEN** the row of `SPEED` shows the old symbol `MAIN.Speed` and the new symbol `MAIN.Speed2`

#### Scenario: Deleted symbol on the diff page
- **GIVEN** the version 1 of `R-100` with `SPEED` and the symbol `MAIN.Speed`, and the version 2 with `SPEED` without a symbol
- **WHEN** a ProcessEngineer opens the diff page of the versions 2 and 1
- **THEN** the row of `SPEED` shows the old symbol and the word for no value
