## ADDED Requirements

### Requirement: PLC symbol of a parameter in the export
The system SHALL write `parameters[].plc_symbol` in the documents v1 and v2 only when the parameter has a symbol. The field SHALL never be null. The hashed body v1 and the scope hashed body v2 SHALL hold the field only when it is present (R03, R31, A2, A56).

#### Scenario: Parameter with a symbol
- **GIVEN** the approved version 4 of the recipe `R-300` with the parameter `SPEED` and the symbol `MAIN.Recipe.Speed`
- **WHEN** an Operator runs `ExportVersion` through `GET /export/v1/recipes/R-300/approved`
- **THEN** the parameter `SPEED` holds `plc_symbol` with the value `MAIN.Recipe.Speed`
- **AND** a consumer that builds the hashed body with `plc_symbol` gets `content_sha256`

#### Scenario: Parameter without a symbol
- **GIVEN** the approved version 3 of the recipe `R-100` with the parameter `SPEED` without a symbol
- **WHEN** an Operator runs `ExportVersion` through `GET /export/v1/recipes/R-100/approved`
- **THEN** the parameter `SPEED` holds no field `plc_symbol`

#### Scenario: Unit document with a symbol
- **GIVEN** the approved version 4 of the recipe `R-300` with `SPEED` in the unit `U1` and the symbol `MAIN.Recipe.Speed`
- **WHEN** the client gets the v2 document of the unit `U1`
- **THEN** the parameter `SPEED` holds `plc_symbol` with the value `MAIN.Recipe.Speed`
- **AND** a consumer that builds the scope hashed body with `plc_symbol` gets `scope_sha256`

### Requirement: Stored hash of a version without a symbol
A version without a PLC symbol SHALL keep the bytes of its hashed body and its `content_sha256` from before this field. No stored hash SHALL change (R31, A2, A56).

#### Scenario: Version approved before the symbol
- **GIVEN** the approved version 3 of the recipe `R-100`, which a release without the field `plc_symbol` approved
- **WHEN** an Operator runs `ExportVersion` on version 3 after the upgrade
- **THEN** the export succeeds with the stored `content_sha256`
- **AND** the document equals the golden file of version 3

#### Scenario: Old consumer and a document with a symbol
- **GIVEN** the v1 document of the version 4 of `R-300` with the symbol `MAIN.Recipe.Speed`
- **WHEN** a consumer checks the document against the v1 schema file of the release before this field
- **THEN** the check fails

## MODIFIED Requirements

### Requirement: Schema file of the export document
The system SHALL keep a JSON Schema 2020-12 file of the export document v1 as the source of truth of the document. Every export document SHALL pass a check against the file. Each object whose field names the file lists SHALL reject a field that the file does not name. The file SHALL name the optional field `parameters[].plc_symbol` with the grammar of the symbol (R03, A2, A56).

#### Scenario: Document of an approved version
- **GIVEN** the approved version 3 of the recipe `R-100`
- **WHEN** an Operator runs `ExportVersion` through `GET /export/v1/recipes/R-100/approved`
- **THEN** the document passes a check against the schema file that includes the formats

#### Scenario: Extra field
- **GIVEN** the document of the version 3 of the recipe `R-100` with an extra field `signature` at the top level
- **WHEN** a consumer checks the document against the schema file
- **THEN** the check fails

#### Scenario: Null symbol
- **GIVEN** the document of the version 3 of the recipe `R-100` with `plc_symbol` null in a parameter
- **WHEN** a consumer checks the document against the schema file
- **THEN** the check fails

### Requirement: Schema file of the export document v2
The system SHALL keep a JSON Schema 2020-12 file of the export document v2. Every v2 document SHALL pass a check against the file, and the file SHALL reject a field that it does not name. The file SHALL name the optional field `parameters[].plc_symbol` with the grammar of the symbol (R03, A2, A56).

#### Scenario: Unit document
- **GIVEN** the v2 document of the unit `U1.2` of the version 3 of the recipe `R-100`
- **WHEN** a consumer checks the document against the v2 schema file
- **THEN** the check passes

#### Scenario: Unit document against the v1 file
- **GIVEN** the v2 document of the unit `U1.2` of the version 3 of the recipe `R-100`
- **WHEN** a consumer checks the document against the v1 schema file
- **THEN** the check fails

#### Scenario: Unit document with a symbol
- **GIVEN** the v2 document of the unit `U1` of the version 4 of the recipe `R-300` with the symbol `MAIN.Recipe.Speed`
- **WHEN** a consumer checks the document against the v2 schema file
- **THEN** the check passes
