## ADDED Requirements

### Requirement: PLC symbol in the audit state of a parameter
The full row of `ParameterAdded` and `ParameterRemoved` SHALL hold the key `plc_symbol`. The diff of `ParameterDefinitionUpdated` SHALL hold the key `plc_symbol` when the symbol changes. A missing symbol SHALL be null (R20, A56).

#### Scenario: Parameter added with a symbol
- **GIVEN** the draft of the recipe `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` with the symbol `MAIN.Speed`
- **THEN** the `after_state` of the entry `ParameterAdded` holds `plc_symbol` with the value `MAIN.Speed`

#### Scenario: Parameter added without a symbol
- **GIVEN** the draft of the recipe `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` without a symbol
- **THEN** the `after_state` of the entry `ParameterAdded` holds `plc_symbol` with the value null
- **AND** the in-memory adapter writes the same `after_state`

#### Scenario: Symbol deleted in a definition update
- **GIVEN** the parameter `SPEED` with the symbol `MAIN.Speed` in the draft of the recipe `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with an empty symbol field
- **THEN** the `before_state` of the entry `ParameterDefinitionUpdated` holds `plc_symbol` with the value `MAIN.Speed`
- **AND** the `after_state` holds `plc_symbol` with the value null

#### Scenario: Definition update without a symbol change
- **GIVEN** the parameter `SPEED` with the symbol `MAIN.Speed` in the draft of the recipe `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with a new `name_en` and the same symbol
- **THEN** the `before_state` and the `after_state` of the entry hold no key `plc_symbol`

### Requirement: Mode in the audit state of a connection record
The full row of `PlcConnectionSet` SHALL hold `comm_mode` as the database stores it. An S7 record in the mode `S7Comm` SHALL hold `comm_mode` null (R20, A47).

#### Scenario: S7 record changed to OPC UA
- **GIVEN** the record of `M5` with the platform `S7_1500` in the mode `S7Comm`
- **WHEN** a ProcessEngineer saves the record of `M5` with the mode `OpcUa`
- **THEN** the `before_state` of the entry `PlcConnectionSet` holds `comm_mode` null and the rack
- **AND** the `after_state` holds `comm_mode` with the value `OpcUa`, the port, and no password
