## ADDED Requirements

### Requirement: PLC symbol of a parameter
A parameter SHALL have at most one PLC symbol. A symbol SHALL be a text of 1 to 255 printable ASCII characters that does not start or end with a space. The symbol SHALL be optional on every platform and SHALL NOT depend on the mode of the connection record (R14, R38, A53, A56).

#### Scenario: Parameter with an OPC UA symbol
- **GIVEN** the draft version 3 of `R-100` on the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `SPEED` and the symbol `ns=4;s=MAIN.Recipe.Speed`
- **THEN** the system stores `SPEED` with the symbol `ns=4;s=MAIN.Recipe.Speed`

#### Scenario: Parameter without a symbol
- **GIVEN** the draft version 3 of `R-100` on the machine `M8`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `SPEED` and an empty symbol field
- **THEN** the system stores `SPEED` without a symbol

#### Scenario: Symbol with a character outside ASCII
- **GIVEN** the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` with the symbol `MAIN.Prędkość`
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `plc_symbol`
- **AND** the system creates no parameter

#### Scenario: Symbol too long
- **WHEN** a ProcessEngineer sends a symbol of 256 characters
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `plc_symbol`

#### Scenario: Symbol next to an S7 address
- **GIVEN** the draft version 2 of `R-200` on the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `AddParameter` with the address `DB1.DBW0` and the symbol `"Recipe".Speed`
- **THEN** the system stores the parameter with the address and the symbol

#### Scenario: Symbol without an address on S7_300 in OPC UA
- **GIVEN** the machine `M3` with the platform `S7_300`, a connection record in the mode `OpcUa`, and the draft version 1 of `R-500`
- **WHEN** a ProcessEngineer runs `AddParameter` with the symbol `"Recipe".Speed` and without an address
- **THEN** the system rejects the command with `E-RCP-003`
- **AND** the system creates no parameter

#### Scenario: Symbol with a connection record in Modbus TCP
- **GIVEN** the machine `M9` with a connection record in the mode `ModbusTcp` and the draft version 1 of `R-400`
- **WHEN** a ProcessEngineer runs `AddParameter` with the symbol `Application.GVL.Speed`
- **THEN** the system stores the parameter with the symbol

#### Scenario: Database refuses a bad symbol
- **GIVEN** the parameter `SPEED` in the draft version 3 of `R-100`
- **WHEN** an `UPDATE` statement as `recipe_app` sets `plc_symbol` of `SPEED` to an empty text
- **THEN** the database rejects the statement with a check violation

### Requirement: Unique PLC symbol in a version
Two parameters of one version SHALL NOT have the same PLC symbol when the case of the letters does not count. A second symbol SHALL give `409 E-RCP-059` and SHALL write nothing (R38, A56, I29).

#### Scenario: Duplicate symbol in another case
- **GIVEN** the draft version 3 of `R-100` with the parameter `SPEED` and the symbol `MAIN.Speed`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `SPEED2` and the symbol `main.speed`
- **THEN** the system rejects the command with `409 E-RCP-059`
- **AND** the system creates no parameter

#### Scenario: Duplicate symbol in a definition update
- **GIVEN** the draft version 3 of `R-100` with `SPEED` with the symbol `MAIN.Speed` and `HOLD` without a symbol
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `HOLD` with the symbol `MAIN.Speed`
- **THEN** the system rejects the command with `409 E-RCP-059`
- **AND** `HOLD` keeps no symbol

#### Scenario: Same symbol in two versions
- **GIVEN** the approved version 2 of `R-100` with `SPEED` and the symbol `MAIN.Speed`
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` based on version 2
- **THEN** the draft version 3 holds `SPEED` with the symbol `MAIN.Speed`

#### Scenario: Database refuses a duplicate symbol
- **GIVEN** the draft version 3 of `R-100` with `SPEED` and the symbol `MAIN.Speed`
- **WHEN** an `INSERT` statement as `recipe_app` adds a parameter to version 3 with the symbol `MAIN.SPEED`
- **THEN** the database rejects the statement with a unique violation

### Requirement: Change of the PLC symbol in a draft
`UpdateParameterDefinition` SHALL set, change, or delete the PLC symbol of a parameter of a draft. An empty symbol field SHALL delete the symbol. A version that is not a draft SHALL keep its symbols (R09, R25, A56, I3).

#### Scenario: Symbol deleted in a draft
- **GIVEN** the draft version 3 of `R-100` with `SPEED` and the symbol `MAIN.Speed`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with an empty symbol field
- **THEN** `SPEED` has no symbol

#### Scenario: Symbol of an approved version
- **GIVEN** the approved version 2 of `R-100` with `SPEED` and the symbol `MAIN.Speed`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` of version 2 with the symbol `MAIN.Speed2`
- **THEN** the system rejects the command with `E-RCP-002`
- **AND** `SPEED` of version 2 keeps the symbol `MAIN.Speed`

#### Scenario: Rebind keeps the symbol
- **GIVEN** the draft version 3 of `R-100` with `ZONE` of the UDT `Zone` revision 1 and the symbol `MAIN.Zone`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` on version 3 to revision 2 of `Zone`
- **THEN** `ZONE` keeps the symbol `MAIN.Zone`

## MODIFIED Requirements

### Requirement: Version copy keeps parameter keys
The system SHALL create a new draft as a copy of its base version and SHALL keep the parameter key of every parameter (A40).

#### Scenario: Copy an approved version
- **GIVEN** the approved version 2 of `R-100` with the parameter `SPEED`
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` based on version 2
- **THEN** the system creates draft version 3 with the same parameter key of `SPEED`
- **AND** the audit log holds the action `VersionCreated`

#### Scenario: Copy keeps the PLC symbol
- **GIVEN** the approved version 2 of `R-100` with the parameter `SPEED` and the symbol `MAIN.Speed`
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` based on version 2
- **THEN** `SPEED` of the draft version 3 holds the symbol `MAIN.Speed`

### Requirement: Diff of two versions
`DiffVersions` SHALL match the parameters of two versions of one recipe by `key`. A key only in the new version SHALL give an added parameter. A key only in the old version SHALL give a parameter of the old version only. A key in both versions SHALL give a changed parameter when its definition, a leaf value, a limit row, or a translation differs. The result SHALL hold no parameter without a difference (R27, R39, A40, ADR-0050).

#### Scenario: Parameter added in the new version
- **GIVEN** the version 1 of `R-100` without `HOLD` and the version 2 with `HOLD`
- **WHEN** a ProcessEngineer runs `DiffVersions` with the new version 2 and the old version 1
- **THEN** the result holds `HOLD` in the section of the added parameters

#### Scenario: Parameter without a change
- **GIVEN** the versions 1 and 2 of `R-100` with the same `SPEED` in both
- **WHEN** a ProcessEngineer runs `DiffVersions` on the versions 2 and 1
- **THEN** the result holds no row of `SPEED`
- **AND** the summary counts `SPEED` among the parameters without a change

#### Scenario: Changed PLC symbol
- **GIVEN** the version 1 of `R-100` with `SPEED` and the symbol `MAIN.Speed`, and the version 2 with `SPEED` and the symbol `MAIN.Speed2`
- **WHEN** a ProcessEngineer runs `DiffVersions` on the versions 2 and 1
- **THEN** the result holds `SPEED` as a changed parameter with the old symbol and the new symbol
