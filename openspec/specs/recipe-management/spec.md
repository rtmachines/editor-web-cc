# recipe-management Specification

## Purpose
The recipe management capability describes the recipes of one machine, their versions, the editable draft, and the parameters with their process limits. It also describes approval, retirement, and the rebinding of struct revisions.

## Requirements

### Requirement: Recipe belongs to one machine
The system SHALL bind each recipe to exactly one machine. A recipe SHALL keep its machine for its whole life (R02, A10, A25).

#### Scenario: Create a recipe on a live machine
- **GIVEN** the live machine `M12` with the unit `U1`
- **WHEN** a ProcessEngineer runs `CreateRecipe` with the machine id of `M12` and the reference number `R-100`
- **THEN** the system creates the recipe `R-100` on `M12`
- **AND** the system creates version 1 as an empty draft
- **AND** the audit log holds the actions `RecipeCreated` and `VersionCreated`

### Requirement: Reference number
The system SHALL parse a reference number that matches `[A-Z0-9][A-Z0-9_-]{0,49}` after it folds the text to upper case. The system SHALL keep each reference number unique and SHALL NOT reuse a reference number (R16, R38, A27, I11).

#### Scenario: Duplicate reference number in lower case
- **GIVEN** the recipe `R-100`
- **WHEN** a ProcessEngineer runs `CreateRecipe` with the reference number `r-100`
- **THEN** the system rejects the command with `E-RCP-001`
- **AND** the system creates no recipe

### Requirement: Reference number frozen while a version is not a draft
The database SHALL reject a change of the reference number while a version of the recipe that is not a draft exists (R16, A27, I23).

#### Scenario: Change of the reference number of an approved recipe
- **GIVEN** the recipe `R-100` with an approved version
- **WHEN** an `UPDATE` statement as the table owner `recipe_migrator` changes the reference number of `R-100` to `R-101`
- **THEN** the database rejects the statement with `E-RCP-034`

### Requirement: Commands on a deleted recipe
Every recipe management command except `CreateRecipe` and `RestoreRecipe` SHALL reject a deleted recipe with `E-RCP-012` (A14, I19).

#### Scenario: Rename a deleted recipe
- **GIVEN** the deleted recipe `R-100`
- **WHEN** a ProcessEngineer runs `RenameRecipe` on `R-100`
- **THEN** the system rejects the command with `E-RCP-012`
- **AND** the name of `R-100` does not change

#### Scenario: Add a parameter to a deleted recipe
- **GIVEN** the deleted recipe `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on `R-100`
- **THEN** the system rejects the command with `E-RCP-012`

### Requirement: Soft delete of a recipe
The system SHALL soft delete a recipe and discard its live draft in the same transaction. The system SHALL reject `DeleteRecipe` for a recipe with an approved version. A ProcessEngineer SHALL NOT delete a recipe with a retired version (R23, A13, A14, I14).

#### Scenario: Delete a recipe with a live draft
- **GIVEN** the recipe `R-100` with the draft version 3 and no approved version
- **WHEN** a ProcessEngineer runs `DeleteRecipe` on `R-100`
- **THEN** the system sets the deletion time of `R-100` and of draft version 3
- **AND** the audit log holds the actions `DraftDiscarded` and `RecipeDeleted`

#### Scenario: Delete a recipe with an approved version
- **GIVEN** the recipe `R-100` with the approved version 2
- **WHEN** a ProcessEngineer runs `DeleteRecipe` on `R-100`
- **THEN** the system rejects the command with `E-RCP-010`
- **AND** `R-100` stays live

#### Scenario: ProcessEngineer deletes a recipe with a retired version
- **GIVEN** the recipe `R-100` with the retired version 1 and no approved version
- **WHEN** a ProcessEngineer runs `DeleteRecipe` on `R-100`
- **THEN** the system rejects the command with `E-RCP-026`

#### Scenario: Administrator deletes a recipe with a retired version
- **GIVEN** the recipe `R-100` with the retired version 1 and no approved version
- **WHEN** an Administrator runs `DeleteRecipe` on `R-100`
- **THEN** the system sets the deletion time of `R-100`

### Requirement: Restore of a deleted recipe
The system SHALL restore a recipe only when the recipe has a deletion time and its machine is live (A14).

#### Scenario: Restore a live recipe
- **GIVEN** the live recipe `R-100`
- **WHEN** an Administrator runs `RestoreRecipe` on `R-100`
- **THEN** the system rejects the command with `E-RCP-025`

#### Scenario: Restore on an archived machine
- **GIVEN** the deleted recipe `R-100` on the archived machine `M3`
- **WHEN** an Administrator runs `RestoreRecipe` on `R-100`
- **THEN** the system rejects the command with `E-PLT-010`
- **AND** `R-100` stays deleted

### Requirement: Version status and number
The system SHALL give each version one status of `Draft`, `Approved`, or `Retired`. The system SHALL number the versions of a recipe from 1 and SHALL NOT reuse a number (R17).

#### Scenario: Number after a discarded draft
- **GIVEN** the recipe `R-100` with the versions 1 to 3, where a ProcessEngineer discarded draft version 3
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100`
- **THEN** the system creates version 4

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

### Requirement: Snapshot check
`CreateVersion` SHALL check the snapshot of its base version, and `ApproveVersion` SHALL check the snapshot of the draft. Both SHALL run the check before the transaction. A failed check SHALL return `E-RCP-020` with one item for each problem, and the command SHALL write nothing (R29, I19).

#### Scenario: Base version with an archived unit
- **GIVEN** the retired version 1 of `R-100` with a parameter on the archived unit `U1.2`
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` based on version 1
- **THEN** the system rejects the command with `E-RCP-020` and lists the items
- **AND** the system creates no draft

#### Scenario: Type no longer on the platform
- **GIVEN** the approved version 2 of `R-100` with the parameter `SPEED`
- **AND** after a catalog data migration, the type of `SPEED` is no longer on the platform of the machine
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` based on version 2
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list holds the item `E-RCP-013` for `SPEED`
- **AND** the system creates no draft

### Requirement: Second check of CreateVersion under the locks
Under the locks, `CreateVersion` SHALL check the units and the machine again. It SHALL return `E-RCP-020` for an archived unit and `E-PLT-010` for an archived machine (R29, I19).

#### Scenario: Machine archived after the snapshot check
- **GIVEN** the approved version 2 of `R-100` on the machine `M12`
- **AND** a `CreateVersion` on `R-100` whose snapshot check passed
- **WHEN** an `ArchiveMachine` on `M12` commits before `CreateVersion` locks the machine row
- **THEN** the system rejects `CreateVersion` with `E-PLT-010`
- **AND** the system creates no draft

### Requirement: Time limit of the snapshot check
A snapshot check that takes longer than 10 seconds SHALL return `E-WEB-009` (R30, I19).

#### Scenario: Snapshot check above the time limit
- **GIVEN** the draft version 3 of `R-100` whose snapshot check takes longer than 10 seconds
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-WEB-009`
- **AND** version 3 stays a draft

### Requirement: One live draft per recipe
The system SHALL allow at most one draft per recipe. The system SHALL reject a second draft with `E-RCP-011` (A7).

#### Scenario: Second draft
- **GIVEN** the recipe `R-100` with the draft version 3
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100`
- **THEN** the system rejects the command with `E-RCP-011`
- **AND** the system creates no version

### Requirement: Allowed version transitions
The database SHALL allow only the status changes from Draft to Approved and from Approved to Retired. It SHALL also allow a deletion time on a draft. It SHALL reject every other status change. The system SHALL reject a command that needs another transition. `ApproveVersion` and `DiscardDraft` SHALL return `E-RCP-007`, `RetireVersion` SHALL return `E-RCP-009`, and a draft command SHALL return `E-RCP-002` (R17, A12, A28, I3, I4).

#### Scenario: Retired version becomes approved
- **GIVEN** the retired version 1 of `R-100`
- **WHEN** an `UPDATE` statement changes the status of version 1 to `approved`
- **THEN** the database rejects the statement with `E-RCP-033`

#### Scenario: Approve a retired version
- **GIVEN** the retired version 1 of `R-100`
- **WHEN** an Administrator runs `ApproveVersion` on version 1
- **THEN** the system rejects the command with `E-RCP-007`
- **AND** version 1 stays retired

#### Scenario: Approve a discarded draft
- **GIVEN** the draft version 3 of `R-100`, which a ProcessEngineer discarded
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-007`

#### Scenario: Retire a retired version
- **GIVEN** the retired version 1 of `R-100`
- **WHEN** an Administrator runs `RetireVersion` on version 1
- **THEN** the system rejects the command with `E-RCP-009`

#### Scenario: Discard a retired version
- **GIVEN** the retired version 1 of `R-100`
- **WHEN** a ProcessEngineer runs `DiscardDraft` on version 1
- **THEN** the system rejects the command with `E-RCP-007`

#### Scenario: Change a parameter of a discarded draft
- **GIVEN** the draft version 3 of `R-100` with the parameter `SPEED`, which a ProcessEngineer discarded
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SPEED` in version 3
- **THEN** the system rejects the command with `E-RCP-002`

### Requirement: Frozen columns of a version
The database SHALL NOT change `id`, `recipe_id`, `plc_platform`, `number`, `based_on_version_id`, `created_by`, or `created_at` of a version. After approval, it SHALL NOT change `approved_by`, `approved_at`, `change_note`, or `content_sha256`. It SHALL NOT change a discarded draft or a retired version (R19, I4).

#### Scenario: Change of the hash of an approved version
- **GIVEN** the approved version 2 of `R-100`
- **WHEN** an `UPDATE` statement as `recipe_app` changes `content_sha256` of version 2
- **THEN** the database rejects the statement with `E-RCP-033`

### Requirement: At most one approved version
The system SHALL keep at most one approved version per recipe. `ApproveVersion` SHALL retire the previous approved version in the same transaction (R18, R27, R29, I1, I2).

#### Scenario: Approve a new version
- **GIVEN** the approved version 2 of `R-100` and the draft version 3
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3 with its current row version
- **THEN** the system sets the status of version 2 to `Retired`
- **AND** the system sets the status of version 3 to `Approved`
- **AND** the audit log holds the actions `VersionRetired` and `VersionApproved`

### Requirement: Retire an approved version
The system SHALL retire an approved version without a replacement. The system SHALL reject `RetireVersion` with `E-RCP-009` for a version that is not approved (A28).

#### Scenario: Retire an approved version
- **GIVEN** the approved version 2 of `R-100`
- **WHEN** an Administrator runs `RetireVersion` on version 2 with its current row version
- **THEN** the system sets the status of version 2 to `Retired`
- **AND** the recipe `R-100` has no approved version

#### Scenario: Retire a draft
- **GIVEN** the draft version 3 of `R-100`
- **WHEN** an Administrator runs `RetireVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-009`

### Requirement: Discard a draft
The system SHALL discard a live draft by setting its deletion time. The system SHALL reject `DiscardDraft` with `E-RCP-007` for a version that is not a draft (A28).

#### Scenario: Discard a live draft
- **GIVEN** the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `DiscardDraft` on version 3
- **THEN** the system sets the deletion time of version 3
- **AND** the audit log holds the action `DraftDiscarded`

#### Scenario: Discard an approved version
- **GIVEN** the approved version 2 of `R-100`
- **WHEN** a ProcessEngineer runs `DiscardDraft` on version 2
- **THEN** the system rejects the command with `E-RCP-007`

### Requirement: Parameter changes only in a live draft
The system SHALL change a parameter, a limit, or a translation only in a live draft. The system SHALL reject such a command on another version with `E-RCP-002` (R19, I3).

#### Scenario: Add a parameter to an approved version
- **GIVEN** the approved version 2 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 2 with the tag `SPEED`
- **THEN** the system rejects the command with `E-RCP-002`
- **AND** the system creates no parameter

#### Scenario: Change a parameter of an approved version
- **GIVEN** the approved version 2 of `R-100` with the parameter `SPEED`
- **WHEN** an `UPDATE` statement changes the value of `SPEED` in version 2
- **THEN** the database rejects the statement with `E-RCP-031`

#### Scenario: Move a parameter to another version
- **GIVEN** the parameter `SPEED` in the draft version 3 of `R-100`
- **WHEN** an `UPDATE` statement as the table owner `recipe_migrator` sets the version of `SPEED` to version 2
- **THEN** the database rejects the statement with `E-RCP-030`

### Requirement: Row version check of version commands
Every draft command, `ApproveVersion`, `RetireVersion`, and `DiscardDraft` SHALL compare the expected `row_version` after the version lock. The system SHALL reject a mismatch with `E-WEB-001` before it writes (R29, I12).

#### Scenario: Stale row version
- **GIVEN** the draft version 3 of `R-100` with the row version 5 and the parameter `SPEED`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SPEED` with the expected row version 4
- **THEN** the system rejects the command with `E-WEB-001`
- **AND** the value of `SPEED` does not change

#### Scenario: Stale row version on retirement
- **GIVEN** the approved version 2 of `R-100` with the row version 6
- **WHEN** an Administrator runs `RetireVersion` on version 2 with the expected row version 5
- **THEN** the system rejects the command with `E-WEB-001`
- **AND** version 2 stays approved

### Requirement: Fixed lock order
A plant model command or a recipe management command SHALL take only the locks that it needs. It SHALL take them in the order `machine`, `recipe`, `recipe_version`, `unit`, and then the child rows. A statement that locks several rows of one table SHALL lock them in the order of `id` (R29, I19).

#### Scenario: Archive of a unit during a parameter add
- **GIVEN** the draft version 3 of `R-100` on the machine `M12` with the live unit `U1.2`
- **AND** a running `ArchiveUnit` on `U1.2` that holds the lock of the machine row of `M12`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the unit path `U1.2`
- **THEN** `AddParameter` waits for the machine row before it locks the recipe row
- **AND** after the archive commits, the system rejects `AddParameter` with `E-PLT-009`

### Requirement: Server generates the parameter key
The system SHALL generate the parameter key on the server when it adds a parameter. The key SHALL be unique inside its version (R08, A40).

#### Scenario: Add a parameter
- **GIVEN** the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `SPEED`
- **THEN** the system creates the parameter `SPEED` with a new key
- **AND** no other parameter of version 3 has that key

### Requirement: Parameter tag and English texts
The system SHALL keep each parameter tag unique inside one version. A tag SHALL match `^[A-Z][A-Z0-9_]{0,63}$`. A parameter SHALL have a `name_en` of 1 to 200 characters and a `description_en` of 1 to 4 000 characters (R08, R38, A36).

#### Scenario: Duplicate tag
- **GIVEN** the draft version 3 of `R-100` with the parameter `SPEED`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `SPEED`
- **THEN** the system rejects the command with `E-RCP-014`
- **AND** the system creates no parameter

### Requirement: Unit of a parameter
The system SHALL attach a parameter only to a live unit of the machine of its recipe (R02, I15).

#### Scenario: Archived unit
- **GIVEN** the archived unit `U1.2` of `M12` and the draft version 3 of `R-100` on `M12`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the unit path `U1.2`
- **THEN** the system rejects the command with `E-PLT-009`

#### Scenario: Unit path not found
- **GIVEN** the draft version 3 of `R-100` on `M12` and no unit `U1.9` on `M12`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the unit path `U1.9`
- **THEN** the system rejects the command with `E-PLT-020`

#### Scenario: Unit of another machine
- **GIVEN** the parameter `SPEED` in the draft version 3 of `R-100` on `M12`
- **WHEN** an `UPDATE` statement sets the unit of `SPEED` to a unit of `M3`
- **THEN** the database rejects the statement with `E-RCP-032`

### Requirement: S7 address per platform
The system SHALL require an S7 address on `S7_300`. An address SHALL be optional on `S7_1200` and `S7_1500`. The system SHALL reject an address on `CodesysIec` and `TwinCat3` (R14, A31, I5).

#### Scenario: Missing address on S7_300
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` without an address
- **THEN** the system rejects the command with `E-RCP-003`

#### Scenario: Address on TwinCat3
- **GIVEN** the machine `M12` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M12` with the address `DB1.DBW4`
- **THEN** the system rejects the command with `E-RCP-053`

### Requirement: S7 overlap and alignment
The system SHALL reject a parameter whose S7 address overlaps another parameter of the same version. The system SHALL reject an address of an element wider than one byte that does not start on an even byte. A command that writes parameters SHALL report only an overlap that holds a parameter that it writes. `ApproveVersion` SHALL report each overlap of the draft (R14, A31, I20, ADR-0149).

#### Scenario: Overlapping address
- **GIVEN** the parameter `SPEED` at `DB1.DBW4` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `TEMP` and the address `DB1.DBW4`
- **THEN** the system rejects the command with `E-RCP-022`

#### Scenario: Odd start byte
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the tag `SPEED`, the type `INT`, and the address `DB1.DBW3`
- **THEN** the system rejects the command with `E-RCP-023`

#### Scenario: Edit of a parameter outside a stored overlap
- **GIVEN** the draft version 3 of `R-100` on `S7_1500` with the parameters `BYTES` of type `ST_Bytes@1` at `DB1.DBB0` and `MODE` of type `BYTE` at `DB1.DBB4`, stored before ADR-0147
- **AND** the parameter `SPEED` of type `INT` at `DB1.DBW8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SPEED` with the value 100
- **THEN** the system stores the value 100

#### Scenario: Edit of a parameter of a stored overlap
- **GIVEN** the draft version 3 of `R-100` on `S7_1500` with the parameters `BYTES` of type `ST_Bytes@1` at `DB1.DBB0` and `MODE` of type `BYTE` at `DB1.DBB4`, stored before ADR-0147
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `MODE` with the value 3
- **THEN** the system rejects the command with `E-RCP-022`

#### Scenario: Move of one parameter of a stored overlap
- **GIVEN** the draft version 3 of `R-100` on `S7_1500` with the parameters `BYTES` of type `ST_Bytes@1` at `DB1.DBB0` and `MODE` of type `BYTE` at `DB1.DBB4`, stored before ADR-0147
- **AND** the parameters `GRID` of type `ARRAY[1..3,1..3] OF BOOL` at `DB2.DBB0` and `X` of type `BYTE` at `DB2.DBB2`, stored before ADR-0147
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `MODE` with the address `DB1.DBB6`
- **THEN** the system stores the address `DB1.DBB6` of `MODE`

#### Scenario: Approval of a draft with a stored overlap
- **GIVEN** the draft version 3 of `R-100` on `S7_1500` with the parameters `BYTES` of type `ST_Bytes@1` at `DB1.DBB0` and `MODE` of type `BYTE` at `DB1.DBB4`, stored before ADR-0147
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-022`

### Requirement: Value matches type and limits
The system SHALL accept a parameter value only when its shape matches its type tree. The system SHALL accept it only when the value lies inside the process limits (A11, I7).

#### Scenario: Value outside the process limit
- **GIVEN** the machine `M12` with the platform `TwinCat3` and the parameter `SPEED` of type `INT` with the process limit `min` 0 and `max` 100
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SPEED` with the value 150
- **THEN** the system rejects the command with `E-RCP-004`

#### Scenario: Value with the wrong shape
- **GIVEN** the parameter `SPEED` of type `INT`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SPEED` with a JSON string
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Canonical decimal text of a value
The system SHALL read the JSON number of a numeric leaf or of a numeric limit as its exact decimal value. The system SHALL store each numeric, duration, or instant leaf as canonical decimal text with no exponent and no trailing zeros. The value `-0` SHALL become `0`. A zero SHALL give `0` with each exponent. Trailing zeros of the digits SHALL not count (R09, R38, I7).

#### Scenario: Number with an exponent
- **GIVEN** the parameter `RATE` of type `REAL` with the process limit `min` 0 and `max` 500 in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `1.5e2`
- **THEN** the system stores the value `150`

#### Scenario: Exponent below minus 28 with trailing zeros
- **GIVEN** the parameter `RATE` of type `REAL` without a process limit in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `150e-29`
- **THEN** the system stores the value `0.0000000000000000000000000015`

#### Scenario: Exponent minus 30 with two trailing zeros
- **GIVEN** the parameter `RATE` of type `REAL` without a process limit in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `100e-30`
- **THEN** the system stores the value `0.0000000000000000000000000001`

#### Scenario: Fraction of 29 zeros
- **GIVEN** the parameter `SPEED` of type `INT` without a process limit in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SPEED` with the JSON number `1.` followed by 29 zeros
- **THEN** the system stores the value `1`

#### Scenario: Zero with an exponent above the range of a 64-bit integer
- **GIVEN** the parameter `RATE` of type `REAL` without a process limit in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `0e99999999999999999999`
- **THEN** the system stores the value `0`

#### Scenario: Limit bound with an exponent below minus 28
- **GIVEN** the parameter `RATE` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `RATE` with the `min` value `150e-29`
- **THEN** the system stores the limit `min` `0.0000000000000000000000000015`

### Requirement: Digit limits of a number
The system SHALL refuse a number with more than 28 significant digits or more than 28 fraction digits. The code SHALL be `E-RCP-005` for a value and `E-RCP-006` for a limit. A number outside the range of `Decimal`, such as `1e29`, SHALL also give these codes (R09, R38, I7).

#### Scenario: Number with 29 fraction digits
- **GIVEN** the parameter `RATE` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `1e-29`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Number outside the range of Decimal
- **GIVEN** the parameter `RATE` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `1e29`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Limit bound with 29 fraction digits
- **GIVEN** the parameter `RATE` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `RATE` with the `min` value `1e-29`
- **THEN** the system rejects the command with `E-RCP-006`

### Requirement: Time value as a count
The system SHALL store a `Duration` or `Instant` value as the integer count of the base unit of its type (A43, I7).

#### Scenario: Store a TIME value
- **GIVEN** a parameter of type `TIME` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on that parameter with the value `T#1d2h3m4s5ms`
- **THEN** the system stores the value `93784005`

### Requirement: Process limit on a matching leaf
The system SHALL attach a process limit only to a leaf of a matching class. A numeric, duration, or instant leaf SHALL take `min` and `max`. A string leaf SHALL take only `max_length`. A bool or char leaf SHALL take no limit. A limit SHALL stay inside the range of the data type (R09, A36).

#### Scenario: Limit on a BOOL leaf
- **GIVEN** the parameter `SPEED` with a BOOL leaf in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `SPEED` with a `min` value
- **THEN** the system rejects the command with `E-RCP-019`

#### Scenario: Leaf path not found
- **GIVEN** the parameter `SPEED` of a struct type in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `SPEED` with the leaf path `.setpoint`, which the type does not have
- **THEN** the system rejects the command with `E-RCP-017`

#### Scenario: Limit outside the type range
- **GIVEN** the parameter `SPEED` of type `INT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `SPEED` with `max` 40000
- **THEN** the system rejects the command with `E-RCP-006`

#### Scenario: Minimum above maximum
- **GIVEN** the parameter `SPEED` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `SPEED` with `min` 10 and `max` 5
- **THEN** the system rejects the command with `E-RCP-018`

### Requirement: Value change keeps limits and translations
`SetParameterValue` SHALL change only the value of a parameter. It SHALL keep the limits and the translations of the parameter (R09, I7).

#### Scenario: New value
- **GIVEN** the parameter `SPEED` with the value 120, the process limit `min` 0 and `max` 200, and the translation `pl`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SPEED` with the value 150
- **THEN** the value of `SPEED` is 150
- **AND** the process limit and the translation `pl` of `SPEED` do not change
- **AND** the audit log holds the action `ParameterValueSet`

### Requirement: Type change needs a new value
When `UpdateParameterDefinition` changes the type of a parameter, the request SHALL carry a new value and new limits (R08, R09, R19, R38, I7, ADR-0213).

#### Scenario: Type change without a value
- **GIVEN** the parameter `SPEED` of type `INT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with the type `DINT` and no value
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Same type keeps value and limits
Without a type change, the value and the limits SHALL stay, unless the request carries a new value and new limits. Then the system SHALL replace them and check them in the same way as after a type change (R08, R09, R19, R38, I7, ADR-0213).

#### Scenario: Same type without a value
- **GIVEN** the parameter `SPEED` of type `INT` with the value `120` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with the type `INT`, a new name, and no value
- **THEN** the value and the limits of `SPEED` stay unchanged

#### Scenario: Same type with a new value
- **GIVEN** the parameter `SPEED` of type `INT` with the value `120` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with the type `INT`, the value `130`, and the limit `min 10, max 250`
- **THEN** the value of `SPEED` is `130`
- **AND** the audit entry `ParameterDefinitionUpdated` holds the old and the new value

#### Scenario: Same type with a value outside the new limit
- **GIVEN** the parameter `SPEED` of type `INT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with the type `INT`, the value `300`, and the limit `min 10, max 250`
- **THEN** the system rejects the command with `E-RCP-004`
- **AND** the parameter `SPEED` does not change

### Requirement: Value and limits come as a pair
Without a type change, the value fields and the limit fields SHALL come only as a pair. A type with no leaf that accepts a limit has no limit fields. A request that carries only one part of the pair SHALL get `422 E-WEB-008`, and the parameter SHALL NOT change (R08, R09, R19, R38, I7, ADR-0213).

#### Scenario: Same type with a new value and no limit fields
- **GIVEN** the parameter `SPEED` of type `INT` with the value `120` and the limit `min 10, max 250` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with the type `INT`, the value `130`, and no field `limits[i]`
- **THEN** the system rejects the request with `422 E-WEB-008`
- **AND** the value `120` and the limit `min 10, max 250` of `SPEED` stay unchanged

#### Scenario: Same type with limit fields and no value
- **GIVEN** the parameter `SPEED` of type `INT` with the value `120` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with the type `INT`, the limit `min 10, max 250`, and no value field
- **THEN** the system rejects the request with `422 E-WEB-008`
- **AND** the parameter `SPEED` does not change

#### Scenario: Same type without limits on a BOOL parameter
- **GIVEN** the parameter `ENABLE` of type `BOOL` with the value `false` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `ENABLE` with the type `BOOL` and the value `true`
- **THEN** the value of `ENABLE` is `true`

### Requirement: Approval requires process limits
The system SHALL reject `ApproveVersion` while a numeric, string, duration, or instant leaf has no process limit. The system SHALL run this check before the transaction and again after the locks (R09, A36, I17).

#### Scenario: Leaf without a limit
- **GIVEN** the draft version 3 of `R-100` with the parameter `SPEED` that has no process limit
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-016`
- **AND** version 3 stays a draft

### Requirement: Replacement of limits keeps the value
The system SHALL keep the value and the translations of a parameter when it replaces its limits. The system SHALL reject a replacement that puts the current value outside the new limit with `E-RCP-004` (R09, I7).

#### Scenario: Limit below the current value
- **GIVEN** the parameter `SPEED` with the value 120 and the process limit `min` 0 and `max` 200
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `SPEED` with `max` 100
- **THEN** the system rejects the command with `E-RCP-004`
- **AND** the process limit of `SPEED` stays `max` 200

### Requirement: One translation per language
The system SHALL keep at most one translation per language of a parameter. The system SHALL accept only a language code that matches `^[a-z]{2,3}(-[A-Z]{2})?$` and is not `en` (R10, A17).

#### Scenario: Replace a translation
- **GIVEN** the parameter `SPEED` with the translation `pl`
- **WHEN** a ProcessEngineer runs `UpsertTranslation` on `SPEED` with the language `pl` and a new name
- **THEN** the system keeps one translation of `SPEED` for `pl` with the new name

#### Scenario: Language code en
- **GIVEN** the parameter `SPEED` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `UpsertTranslation` on `SPEED` with the language `en`
- **THEN** the system rejects the command with `E-RCP-027`

#### Scenario: Delete a missing translation
- **GIVEN** the parameter `SPEED` with no translation for `de-AT`
- **WHEN** a ProcessEngineer runs `RemoveTranslation` on `SPEED` with the language `de-AT`
- **THEN** the system rejects the command with `E-RCP-050`

### Requirement: Delete a parameter with its children
The system SHALL delete a parameter together with its limits and translations (R08).

#### Scenario: Delete a parameter
- **GIVEN** the parameter `SPEED` with a process limit and a translation in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `RemoveParameter` on `SPEED`
- **THEN** the system deletes `SPEED`, its limit, and its translation

#### Scenario: Delete a missing parameter
- **GIVEN** the draft version 3 of `R-100` with no parameter `SPEED`
- **WHEN** a ProcessEngineer runs `RemoveParameter` on `SPEED`
- **THEN** the system rejects the command with `E-RCP-051`

### Requirement: Size budgets of a version
The system SHALL reject a command that exceeds a size budget of a version with `E-RCP-021`. The budgets of a version SHALL be 262 144 leaves, 32 768 limit rows, and 4 000 parameters (R30, A26, I18).

#### Scenario: Add a parameter above 4 000
- **GIVEN** the draft version 3 of `R-100` with 4 000 parameters
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3
- **THEN** the system rejects the command with `E-RCP-021`
- **AND** the system creates no parameter

#### Scenario: Database backstop for parameters
- **GIVEN** the draft version 3 of `R-100` with 4 000 parameters
- **WHEN** an `INSERT` statement adds a 4 001st parameter to version 3
- **THEN** the database rejects the statement with `E-RCP-035`

#### Scenario: Database backstop for limit rows
- **GIVEN** the draft version 3 of `R-100` with 32 768 limit rows
- **WHEN** an `INSERT` statement adds one more limit row to version 3
- **THEN** the database rejects the statement with `E-RCP-036`

### Requirement: Approval needs parameters
The system SHALL reject approval of a draft without parameters with `E-RCP-008` (R27).

#### Scenario: Empty draft
- **GIVEN** the draft version 3 of `R-100` with no parameter
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-008`
- **AND** version 3 stays a draft

### Requirement: Separation of duties at approval
The system SHALL record each user who runs a draft command in `draft_editor`. The system SHALL reject approval by a user who created the draft or who is in `draft_editor`, while `approval.separation_of_duties` is on (R27, A5, A34, I16).

#### Scenario: Creator approves the draft
- **GIVEN** the draft version 3 of `R-100` created by a ProcessEngineer
- **WHEN** the same ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-015`

#### Scenario: Editor approves the draft
- **GIVEN** the draft version 3 of `R-100` and an Administrator who ran `SetParameterValue` on it
- **WHEN** the same Administrator runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-015`

#### Scenario: Separation of duties off
- **GIVEN** the setting `approval.separation_of_duties` with the value `false`
- **AND** the valid draft version 3 of `R-100` created by a ProcessEngineer
- **WHEN** the same ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system sets the status of version 3 to `Approved`

### Requirement: Repeated approval
The system SHALL return `AlreadyApproved` when the version is already approved and its row version equals the expected row version plus one. The system SHALL write no audit entry for that result (R27, I1).

#### Scenario: Repeated approval
- **GIVEN** the approved version 3 of `R-100` with the row version 7
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3 with the expected row version 6
- **THEN** the system returns `AlreadyApproved`
- **AND** the audit log gets no new entry

### Requirement: Outdated struct revision at approval
The system SHALL reject `ApproveVersion` with `E-RCP-024` for a draft with an outdated parameter, unless the request sets `allow_outdated`. The system SHALL run this check before the transaction and again after the locks (R19, A29).

#### Scenario: Approval without the flag
- **GIVEN** the draft version 3 of `R-100` with the parameter `SPEED` of type `ST_Zone@2` and the newer revision `ST_Zone@3`
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3 without `allow_outdated`
- **THEN** the system rejects the command with `E-RCP-024`
- **AND** version 3 stays a draft

#### Scenario: Approval with the flag
- **GIVEN** the draft version 3 of `R-100` with the parameter `SPEED` of type `ST_Zone@2`
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3 with `allow_outdated` set
- **THEN** the system sets the status of version 3 to `Approved`

### Requirement: Content hash at approval
The system SHALL set `content_sha256` of a version once, when it approves the version. The system SHALL reject the approval with `E-EXP-004` when it cannot build the hashed body (R27, A2).

#### Scenario: Approve a valid draft
- **GIVEN** the valid draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system sets the status of version 3 to `Approved`
- **AND** the system sets `content_sha256` of version 3

#### Scenario: Hashed body cannot be built
- **GIVEN** the valid draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3 and the serializer fails
- **THEN** the system rejects the command with `E-EXP-004`
- **AND** version 3 stays a draft

### Requirement: Rebind target is a newer revision
The system SHALL reject `RebindTypeRevision` with `E-RCP-052` when `to_type_id` is not a newer revision of the struct of `from_type_id` on the same machine. It SHALL also return `E-RCP-052` when no parameter of the draft uses `from_type_id` (R19, A29).

#### Scenario: Rebind to an older revision
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revisions 2 and 3, and a draft that uses `ST_Zone@3`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Zone@3` to `ST_Zone@2`
- **THEN** the system rejects the command with `E-RCP-052`

### Requirement: Rebind needs values and changes nothing on failure
The system SHALL return one list entry for each parameter that fails a rebind. The entry SHALL hold `E-RCP-028` for a new member without a value or `E-RCP-029` for a limit that the new revision drops. The system SHALL change no parameter when any entry exists. A stored defect of a value, of a limit, or of the I7 check SHALL give `500 E-DB-008` and no list, also when parameters have entries. An address fault comes after a plan without entries (ADR-0195) (A29).

#### Scenario: New member without a value
- **GIVEN** the draft version 3 of `R-100` with the parameters `SPEED` and `TEMP` of type `ST_Zone@2`, and the revision 3 adds the member `temp_max`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Zone@2` to `ST_Zone@3` without a value for `temp_max`
- **THEN** the system rejects the command with `E-RCP-028`
- **AND** the list holds one entry for each of `SPEED` and `TEMP`
- **AND** the type of `SPEED` stays `ST_Zone@2`

#### Scenario: Missing value next to a stored defect
- **GIVEN** the draft version 3 of `R-100` with the parameters `SPEED` and `TEMP` of type `ST_Zone@2`, and the revision 3 adds the member `temp_max`
- **AND** the stored value of `TEMP` is above its stored limit
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Zone@2` to `ST_Zone@3` without a value for `temp_max`
- **THEN** the system returns `500 E-DB-008`
- **AND** the answer holds no list of entries
- **AND** the type of `SPEED` stays `ST_Zone@2`

### Requirement: IEC literal of a time value
The system SHALL accept a `Duration` or `Instant` value only as an IEC literal of `domain-model.md` section 2.1. The prefix SHALL name the type of the leaf. The count SHALL be inside the range of the type on the platform of the machine. The system SHALL show each value as its canonical literal (R11, R12, R38, A43).

#### Scenario: Parts in the wrong order
- **GIVEN** the parameter `CYCLE` of type `TIME` in the draft version 3 of `R-100` on the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `CYCLE` with the value `T#2h1d`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Prefix of another type
- **GIVEN** the parameter `CYCLE` of type `TIME` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `CYCLE` with the value `LT#5s`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Negative TIME on a platform with an unsigned range
- **GIVEN** the parameter `CYCLE` of type `TIME` in the draft version 3 of `R-100` on the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `CYCLE` with the value `T#-1s`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Canonical literal of a stored value
- **GIVEN** the parameter `CYCLE` of type `TIME` in the draft version 3 of `R-100` on the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `CYCLE` with the value `T#90m`
- **THEN** the system stores the value `5400000`
- **AND** the version page shows the value `T#1h30m`

### Requirement: Leaf path of a parameter type
A leaf path SHALL name one scalar leaf of the type tree of a parameter, with the grammar of `domain-model.md` section 2.1. A leaf path with `[*]` SHALL name every element of one array level. An index segment SHALL hold one index for each dimension of its array (R09, A38).

#### Scenario: Limit on every element of an array
- **GIVEN** the parameter `ZONE_1` of the struct `ST_Zone` with the member `ramps` of type `ARRAY[1..3] OF INT`
- **AND** the process limit `min` 0 and `max` 100 on the leaf path `.ramps[*]`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `ZONE_1` with the value `[10, 150, 30]` for `ramps`
- **THEN** the system rejects the command with `E-RCP-004`

#### Scenario: Index outside the array bounds
- **GIVEN** the parameter `ZONE_1` of the struct `ST_Zone` with the member `ramps` of type `ARRAY[1..3] OF INT`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `ZONE_1` with the leaf path `.ramps[4]`
- **THEN** the system rejects the command with `E-RCP-017`

#### Scenario: Index count different from the dimension count
- **GIVEN** the parameter `GRID` of type `ARRAY[0..1,1..2] OF INT`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `GRID` with the leaf path `[1]`
- **THEN** the system rejects the command with `E-RCP-017`

### Requirement: S7 layout size of a struct and an array
The system SHALL compute the S7 layout size of a struct or an array with the `S7Layout` rules of `domain-model.md` section 2.1. Up to 8 consecutive `BOOL` members SHALL share one byte. A member wider than 1 byte SHALL start on an even byte. A `SINT` or `USINT` member of a struct SHALL start on an even byte. In a `BOOL` array with two dimensions, each line SHALL start at the next byte. A struct and an array SHALL end on an even byte (R14, A31, I20).

#### Scenario: Three BOOL members occupy two bytes
- **GIVEN** the machine `M3` with the platform `S7_300` and the struct `ST_Flags` with three `BOOL` members
- **AND** the parameter `FLAGS` of type `ST_Flags@1` at the address `DB1.DBB0` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `MODE`, the type `BYTE`, and the address `DB1.DBB1`
- **THEN** the system rejects the command with `E-RCP-022`

#### Scenario: Parameter after the end of a struct
- **GIVEN** the parameter `FLAGS` of type `ST_Flags@1` at the address `DB1.DBB0` in the draft version 3 of `R-100` on `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `TEMP`, the type `INT`, and the address `DB1.DBW2`
- **THEN** the system adds the parameter `TEMP`

#### Scenario: Padding before a member wider than one byte
- **GIVEN** the struct `ST_Mix` of `M3` with the members `flag` of type `BOOL`, `speed` of type `INT`, and `mode` of type `BYTE`
- **AND** the parameter `MIX` of type `ST_Mix@1` at the address `DB1.DBB0` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `EXTRA`, the type `BYTE`, and the address `DB1.DBB4`
- **THEN** the system rejects the command with `E-RCP-022`

#### Scenario: SINT and USINT members start on an even byte
- **GIVEN** the machine `M5` with the platform `S7_1500` and the struct `ST_Bytes` of `M5`
- **AND** `ST_Bytes` has the members `a` of type `BYTE`, `b` of type `CHAR`, `c` of type `SINT`, and `d` of type `USINT`
- **AND** the parameter `BYTES` of type `ST_Bytes@1` at the address `DB1.DBB0` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `MODE`, the type `BYTE`, and the address `DB1.DBB4`
- **THEN** the system rejects the command with `E-RCP-022`

#### Scenario: Parameter after a struct with SINT and USINT members
- **GIVEN** the parameter `BYTES` of type `ST_Bytes@1` at the address `DB1.DBB0` in the draft version 3 of `R-100` on `S7_1500`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `TEMP`, the type `INT`, and the address `DB1.DBW6`
- **THEN** the system adds the parameter `TEMP`

#### Scenario: Lines of a BOOL array with two dimensions
- **GIVEN** the parameter `GRID` of type `ARRAY[1..3,1..3] OF BOOL` at the address `DB1.DBB0` in the draft version 3 of `R-100` on `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `MODE`, the type `BYTE`, and the address `DB1.DBB2`
- **THEN** the system rejects the command with `E-RCP-022`

#### Scenario: Parameter after a BOOL array with two dimensions
- **GIVEN** the parameter `GRID` of type `ARRAY[1..3,1..3] OF BOOL` at the address `DB1.DBB0` in the draft version 3 of `R-100` on `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `MODE`, the type `BYTE`, and the address `DB1.DBB4`
- **THEN** the system adds the parameter `MODE`

### Requirement: S7 address grammar
The system SHALL accept an S7 address only with the grammar of `domain-model.md` section 2.1. The data block number SHALL be 1 to 65535. The offset SHALL be 0 to 65535. The bit SHALL be 0 to 7, and only the width `X` SHALL have a bit (R14, R38, A31).

#### Scenario: Data block zero
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the type `INT` and the address `DB0.DBW0`
- **THEN** the system rejects the command with `E-WEB-008`

#### Scenario: Bit outside 0 to 7
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the type `BOOL` and the address `DB1.DBX0.8`
- **THEN** the system rejects the command with `E-WEB-008`

#### Scenario: Bit with a byte width
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the type `INT` and the address `DB1.DBW0.1`
- **THEN** the system rejects the command with `E-WEB-008`

### Requirement: S7 address width matches the type
The width letter of an S7 address SHALL match the type of the parameter, with the width table of `domain-model.md` section 2.1 (R14, A31).

#### Scenario: Double word address of an INT
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the type `INT` and the address `DB1.DBD0`
- **THEN** the system rejects the command with `E-RCP-054`

#### Scenario: Byte address of a BOOL
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the type `BOOL` and the address `DB1.DBB0`
- **THEN** the system rejects the command with `E-RCP-054`

#### Scenario: Double word address of a REAL
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the tag `RATE`, the type `REAL`, and the address `DB1.DBD4`
- **THEN** the system adds the parameter `RATE`

### Requirement: JSON form of a leaf value
The system SHALL accept a leaf value only in the JSON form of its leaf class. A `CHAR` or `WCHAR` leaf SHALL accept one Unicode scalar from `U+0001` to the end of its type range, except LF (`U+000A`) and CR (`U+000D`). A `BOOL` leaf SHALL accept only `true` and `false` (R11, R12, R31, R38, ADR-0202, ADR-0210).

#### Scenario: Number for a BOOL leaf
- **GIVEN** the parameter `ENABLE` of type `BOOL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `ENABLE` with the JSON number `1`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Two characters for a CHAR leaf
- **GIVEN** the parameter `SEP` of type `CHAR` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SEP` with the JSON string `"ab"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: U+0000 for a CHAR leaf
- **GIVEN** the parameter `SEP` of type `CHAR` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SEP` with the JSON string `"\u0000"`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the value of `SEP` and the row version of the draft do not change

#### Scenario: U+0000 for a WCHAR leaf
- **GIVEN** the parameter `MARK` of type `WCHAR` in a draft version of a recipe on a machine with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `MARK` with the JSON string `"\u0000"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: U+0000 in the value of a new type
- **GIVEN** the parameter `SPEED` of type `INT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with the type `CHAR` and a value text that holds `U+0000`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the type of `SPEED` stays `INT`

#### Scenario: Lowest character of a CHAR leaf
- **GIVEN** the parameter `SEP` of type `CHAR` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SEP` with the JSON string `"\u0001"`
- **THEN** the system stores the value `"\u0001"`

#### Scenario: CR for a WCHAR leaf
- **GIVEN** the parameter `MARK` of type `WCHAR` in a draft version of a recipe on a machine with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `MARK` with the JSON string `"\r"`
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Length of a text value
On a `Latin1` machine, a `STRING` leaf SHALL accept only Latin-1 characters, and their number SHALL fit the type length. A `WSTRING` value SHALL fit the type length in UTF-16 units (R11, R12, R31, R38, ADR-0202, ADR-0210).

#### Scenario: Character outside Latin-1 in a STRING leaf
- **GIVEN** the parameter `LABEL` of type `STRING(10)` in the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"Łódź"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: STRING value longer than its type
- **GIVEN** the parameter `LABEL` of type `STRING(4)` in the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"ABCDE"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: WSTRING length in UTF-16 units
- **GIVEN** the parameter `NOTE` of type `WSTRING(2)` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `NOTE` with the JSON string `"a😀"`, which has 3 UTF-16 units
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: STRING length in characters and not in UTF-8 bytes
- **GIVEN** the parameter `LABEL` of type `STRING(4)` in the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"éééé"`, which has 8 UTF-8 bytes
- **THEN** the system stores the value `"éééé"`

#### Scenario: STRING length in UTF-8 bytes on a Utf8 machine
- **GIVEN** the parameter `LABEL` of type `STRING(4)` in the draft version 3 of `R-100` on the machine `M9` with the platform `CodesysIec` and the encoding `Utf8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"ééé"`, which has 6 UTF-8 bytes
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Control characters in a text value
A `STRING` or `WSTRING` value SHALL hold no `U+0000`, no LF, and no CR. The rule on LF and CR SHALL apply only to a value that a command receives. A stored value SHALL stay readable, approvable, and loadable (R11, R12, R31, R38, ADR-0202, ADR-0210).

#### Scenario: U+0000 inside a STRING value
- **GIVEN** the parameter `LABEL` of type `STRING(10)` in the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"AB\u0000"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: U+0000 inside a WSTRING value
- **GIVEN** the parameter `NOTE` of type `WSTRING(10)` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `NOTE` with the JSON string `"A\u0000"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: U+0000 in the form text of a new parameter
- **GIVEN** the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `HOST`, the type `STRING(10)`, and a value text that holds `U+0000`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the draft holds no parameter `HOST`

#### Scenario: U+0000 in a new member of a rebind
- **GIVEN** the parameter `ZONE_1` of type `ST_Zone@2` and the revision `ST_Zone@3` with the new member `label` of type `STRING(10)`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` with a text that holds `U+0000` for `ZONE_1` and `.label`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the type of `ZONE_1` stays `ST_Zone@2`

#### Scenario: LF inside a STRING value
- **GIVEN** the parameter `LABEL` of type `STRING(10)` in the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"A\nB"`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the value of `LABEL` and the row version of the draft do not change

#### Scenario: LF in the form text of a new parameter
- **GIVEN** the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `HOST`, the type `STRING(10)`, and the value text `A` LF `B`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the draft holds no parameter `HOST`

#### Scenario: CR in a new member of a rebind
- **GIVEN** the parameter `ZONE_1` of type `ST_Zone@2` and the revision `ST_Zone@3` with the new member `label` of type `STRING(10)`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` with a text that holds CR for `ZONE_1` and `.label`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the type of `ZONE_1` stays `ST_Zone@2`

#### Scenario: Stored value with LF stays loadable
- **GIVEN** the `Approved` version 2 of `R-100` with the stored value `"A\nB"` of `LABEL` from before ADR-0210
- **WHEN** an ExportClient runs `ExportVersion` on version 2
- **THEN** the system exports version 2
- **AND** the export holds the value `"A\nB"` of `LABEL`

#### Scenario: Stored value with LF in a draft
- **GIVEN** the draft version 3 of `R-100` with the stored value `"A\nB"` of `LABEL` from before ADR-0210, and every other approval rule kept
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system approves version 3

### Requirement: Value inside the type range
The system SHALL check each leaf against the range of its data type before it checks the process limit. A value that the data type cannot hold SHALL give `E-RCP-005`. A number with a fraction is outside the range of an integer type (R11, R12, R38, I7).

#### Scenario: INT value above the type range
- **GIVEN** the parameter `SPEED` of type `INT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SPEED` with the value `40000`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Negative value of an unsigned type
- **GIVEN** the parameter `COUNT` of type `USINT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `COUNT` with the value `-1`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Fraction for an integer type
- **GIVEN** the parameter `SPEED` of type `INT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `SPEED` with the value `1.5`
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Change note of a version
Each version SHALL have a change note from the user, also version 1. A change note SHALL have 1 to 4 000 characters and no control character except a line end. A line end SHALL be LF or CRLF. A change note of spaces only SHALL count as empty. The system SHALL reject any other change note with `E-WEB-008` (R17, R38).

#### Scenario: Change note of spaces only
- **GIVEN** the approved version 2 of `R-100` and no draft
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` with a change note of three spaces
- **THEN** the system rejects the command with `E-WEB-008`

#### Scenario: Empty change note
- **GIVEN** the approved version 2 of `R-100` and no draft
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` with an empty change note
- **THEN** the system rejects the command with `E-WEB-008`
- **AND** the system creates no version

#### Scenario: Change note with two lines from a browser form
- **GIVEN** the approved version 2 of `R-100` and no draft
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` with a change note of two lines separated by CRLF
- **THEN** the system creates draft version 3 with that change note

### Requirement: Base of a new version
`CreateVersion` SHALL accept any version of the recipe as its base, also a discarded draft. Without a base, the new draft SHALL have no parameters (R17, A28).

#### Scenario: Discarded draft as the base
- **GIVEN** the recipe `R-100` with the approved version 2 and the discarded draft version 3 with the parameter `TEMP`
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` based on version 3
- **THEN** the system creates draft version 4 with the parameter `TEMP`

#### Scenario: No base
- **GIVEN** the recipe `R-100` with the approved version 2 and no draft
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` without a base
- **THEN** the system creates draft version 3 without parameters

### Requirement: Recipe name
A recipe SHALL have a name of 1 to 200 characters with no control character. A name of spaces only SHALL count as empty. The system SHALL reject any other name with `E-WEB-008` (R16, R38).

#### Scenario: Name of 201 characters
- **GIVEN** the recipe `R-100` with the name `Line A`
- **WHEN** a ProcessEngineer runs `RenameRecipe` on `R-100` with a name of 201 characters
- **THEN** the system rejects the command with `E-WEB-008`
- **AND** the name of `R-100` stays `Line A`

### Requirement: Sort order of a parameter
Each parameter SHALL have a sort order from 0 to 100 000. Two parameters of one unit SHALL be able to share a sort order. The system SHALL reject a sort order outside the range with `E-WEB-008` (R38, R39).

#### Scenario: Sort order above the range
- **GIVEN** the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the sort order 100 001
- **THEN** the system rejects the command with `E-WEB-008`
- **AND** the system creates no parameter

#### Scenario: Two parameters with one sort order
- **GIVEN** the parameter `SPEED` with the sort order 5 on the unit `U1` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `TEMP`, the unit `U1`, and the sort order 5
- **THEN** the system adds the parameter `TEMP`

### Requirement: One limit for each leaf path
A parameter SHALL have at most one process limit for each leaf path. The system SHALL reject a limit list with two rows for one leaf path with `E-WEB-008`. The system SHALL also reject a `[*]` row and an index row for the same array level with `E-WEB-008` (R09, A36).

#### Scenario: Two rows for one leaf path
- **GIVEN** the parameter `ZONE_1` of the struct `ST_Zone` with the member `setpoint` of type `INT`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `ZONE_1` with two rows for the leaf path `.setpoint`
- **THEN** the system rejects the command with `E-WEB-008`
- **AND** the limits of `ZONE_1` do not change

#### Scenario: All elements and one element of one array level
- **GIVEN** the parameter `ZONE_1` of the struct `ST_Zone` with the member `ramps` of type `ARRAY[1..3] OF INT`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `ZONE_1` with rows for the leaf paths `.ramps[*]` and `.ramps[2]`
- **THEN** the system rejects the command with `E-WEB-008`

### Requirement: Outdated parameter
A parameter SHALL be outdated when a type in its resolved type tree has a newer revision. The tree SHALL hold the parameter type, every member type, and every element type at any depth. A successful `CreateVersion` SHALL list the outdated parameters of the new draft (R19, A29).

#### Scenario: Array of an old struct revision
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revisions 2 and 3
- **AND** the parameter `ZONES` of type `ARRAY[1..4] OF ST_Zone@2` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3 without `allow_outdated`
- **THEN** the system rejects the command with `E-RCP-024`

#### Scenario: Member of an old struct revision
- **GIVEN** the struct `ST_Line@1` of `M12` with the member `zone` of type `ST_Zone@2`, and the newer revision `ST_Zone@3`
- **AND** the parameter `LINE` of type `ST_Line@1` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3 without `allow_outdated`
- **THEN** the system rejects the command with `E-RCP-024`

#### Scenario: New draft lists the outdated parameters
- **GIVEN** the approved version 2 of `R-100` with the parameters `SPEED` of type `INT` and `ZONE_1` of type `ST_Zone@2`, and the newer revision `ST_Zone@3`
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100` based on version 2
- **THEN** the system creates draft version 3
- **AND** the result lists `ZONE_1` and does not list `SPEED`

### Requirement: Guard of a version status write
`DiscardDraft`, `RetireVersion`, and `ApproveVersion` SHALL write a status change only to a version row that the same transaction locked. The write SHALL name the row version that the lock read. A status write that matches no row SHALL stop the command with `E-DB-008` and SHALL write nothing (R17, R29, I12).

#### Scenario: Approval of a locked draft
- **GIVEN** the draft version 3 of `R-100` with the row version 5
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3 with the expected row version 5
- **THEN** the system approves version 3
- **AND** the row version of version 3 is 6

#### Scenario: Status write without the lock
- **GIVEN** the draft version 3 of `R-100`
- **WHEN** a transaction writes the discard of version 3 without a lock of version 3
- **THEN** the system rejects the write with `E-DB-008`
- **AND** version 3 stays a live draft

### Requirement: Permission first in each recipe query
Each query of recipes, versions, and parameters SHALL check its permission as its first statement. `ListRecipes`, `GetRecipe`, `ListVersions`, `GetVersion`, `ListParameters`, `GetParameter`, `GetLimits`, and `GetTranslations` SHALL need `RecipeView`. `ListDeletedRecipes` SHALL need `RecipeRestore`. Each form query SHALL need the permission of its command (R24, R28).

#### Scenario: Operator asks for a parameter form
- **GIVEN** the Operator `mhoffman` and the draft version 3 of `R-100`
- **WHEN** `mhoffman` runs `GetParameterForm` on version 3
- **THEN** the system returns `Forbidden` and reads no port

### Requirement: Recipe list query
`ListRecipes` SHALL return at most `page.recipes` recipes of one page. It SHALL keep the recipes that are not deleted. It SHALL match `q` with a part of the reference number or the name with no difference of case. It SHALL order the rows by the bytes of the reference number (R16, R24, A19).

#### Scenario: Deleted recipe hidden
- **GIVEN** the recipes `R-100` and the deleted recipe `R-300`
- **WHEN** a ProcessEngineer runs `ListRecipes` with no filter
- **THEN** the result holds `R-100` and does not hold `R-300`

#### Scenario: Deleted recipes for the Administrator
- **GIVEN** the recipes `R-100` and the deleted recipe `R-300`
- **WHEN** an Administrator runs `ListDeletedRecipes`
- **THEN** the result holds `R-100` and `R-300`

### Requirement: Read of a deleted recipe
`GetRecipe`, `ListVersions`, `GetVersion`, and the parameter queries SHALL return the data of a deleted recipe only to a user with `RecipeRestore`. They SHALL return `E-RCP-012` to every other user (A14, R24).

#### Scenario: ProcessEngineer reads a deleted recipe
- **GIVEN** the deleted recipe `R-300`
- **WHEN** a ProcessEngineer runs `GetRecipe` on `R-300`
- **THEN** the system returns `E-RCP-012`

### Requirement: Form only for a live draft
`GetParameterForm` SHALL return the form only for a live `Draft`. For a version in another state, it SHALL return `E-RCP-002`. The check of a deleted recipe SHALL come first (R17, R25).

#### Scenario: ProcessEngineer asks for the form of an approved version
- **GIVEN** the ProcessEngineer `jsmith` and the approved version 2 of `R-100`
- **WHEN** `jsmith` runs `GetParameterForm` on version 2
- **THEN** the system returns `E-RCP-002` and gives no form

### Requirement: One read state for a draft query
`GetVersion`, `ListParameters`, `GetParameter`, `GetParameterForm`, `GetLimits`, and `GetTranslations` SHALL read every row in one read state of the database. The `row_version` of the result SHALL belong to the same state as its parameter data (R29, R31, I12).

#### Scenario: Command between two reads
- **GIVEN** the draft version 3 of `R-100` with `row_version` 7
- **WHEN** `GetVersion` reads the version and a draft command commits before the next read of the query
- **THEN** the result holds `row_version` 7 and the parameter data of `row_version` 7

### Requirement: Last change of a version
`GetVersion` SHALL return the time of the last change of the version and the login of the user of that change. The time SHALL be the `updated_at` of the version. The user SHALL be the actor of the audit entry of the recipe with that time (R20, R36).

#### Scenario: Last editor
- **GIVEN** the draft version 3 of `R-100`, which `anowak` changed last with `SetParameterValue`
- **WHEN** a ProcessEngineer runs `GetVersion` on version 3
- **THEN** the result names `anowak` and the `updated_at` of version 3

### Requirement: Value from the texts of its leaves
The system SHALL build a parameter value from one text per leaf of its type tree. A number SHALL use decimal text with a dot, and a bool SHALL use `true` or `false`. A string or a char SHALL use the string, and a time SHALL use an IEC literal. A missing leaf or an unknown leaf path SHALL give `E-RCP-005` (A11, A43, R38).

#### Scenario: Partial value
- **GIVEN** the parameter `SPEED_TABLE` of type `ARRAY[1..8] OF INT`
- **WHEN** a ProcessEngineer runs `SetParameterValue` with texts for the leaves `[1]` to `[7]`
- **THEN** the system rejects the command with `E-RCP-005` for the leaf `[8]`

#### Scenario: Decimal comma
- **GIVEN** the parameter `SETPOINT` of type `REAL`
- **WHEN** a ProcessEngineer runs `SetParameterValue` with the text `1,5`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Time literal
- **GIVEN** the parameter `HOLD` of type `TIME`
- **WHEN** a ProcessEngineer runs `SetParameterValue` with the text `T#1m30s`
- **THEN** the system stores the count `90000`

### Requirement: Texts of a value for a page
The system SHALL write the text of each leaf of a stored value for a page. A number SHALL use the canonical decimal text. A time SHALL use the canonical IEC literal. The texts SHALL build the same value again (A43).

#### Scenario: Round trip of a struct value
- **GIVEN** a stored value of type `ST_Zone@2` with the setpoint `182.5` and the hold count `90000`
- **WHEN** the system writes the texts of the leaves
- **THEN** the texts are `182.5` and `T#1m30s`
- **AND** the texts build a value equal to the stored value

### Requirement: Every fault of a value and of its limits
`AddParameter`, `UpdateParameterDefinition`, `SetParameterValue`, and `ReplaceLimits` SHALL check every leaf and every limit row. They SHALL return every fault of one parameter in one list. The faults of the leaves SHALL come first in preorder, and the faults of the limit rows SHALL follow in their order. A stored part that the command only reads SHALL instead give one `500 E-DB-008` and no list when it fails the earlier rule set (ADR-0195) (R36, A36).

#### Scenario: Two leaves out of the limit
- **GIVEN** the parameter `SPEED_TABLE` of type `ARRAY[1..8] OF INT` with the limit 0 to 3000 on `[*]`
- **WHEN** a ProcessEngineer runs `SetParameterValue` with 3500 in `[3]` and 4000 in `[6]`
- **THEN** the system rejects the command with a list of two `E-RCP-004` entries for `[3]` and `[6]`
- **AND** the value of `SPEED_TABLE` does not change

### Requirement: Texts of the new members of a rebind
`RebindTypeRevision` SHALL take the text of each new member leaf. The class of the leaf in the new revision SHALL convert the text as for a value (A29, A43).

#### Scenario: Number of a new member
- **GIVEN** the parameter `ZONE_1` of type `ST_Zone@2` and the revision `ST_Zone@3` with the new member `ramp` of type `REAL`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` with the text `12.5` for `ZONE_1` and `.ramp`
- **THEN** the system stores the value `12.5` for `.ramp` of `ZONE_1`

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

### Requirement: Limit rows in a diff
The diff SHALL compare the limit rows by their stored leaf path, with `min`, `max`, and `max_length`. A `[*]` row SHALL be one row. A change from a `[*]` row to element rows SHALL show the `[*]` row on the old side only. It SHALL show each element row on the new side only. The limits section SHALL also hold the limit rows of an added parameter. It SHALL also hold the limit rows of a parameter of the old version only (R09, R27, ADR-0022, ADR-0050).

#### Scenario: Limit of every element
- **GIVEN** `SPEED_TABLE` of type `ARRAY[1..8] OF INT` with the row `[*]` `min` 0 in version 1 and `min` 10 in version 2
- **WHEN** a ProcessEngineer runs `DiffVersions` on the versions 2 and 1
- **THEN** the limits section holds one row of `SPEED_TABLE` with the path `[*]`, the bound `min`, the old text `0`, and the new text `10`

#### Scenario: Change of the limit mode
- **GIVEN** `SPEED_TABLE` with the row `[*]` in version 1 and the rows `[1]` to `[8]` in version 2
- **WHEN** a ProcessEngineer runs `DiffVersions` on the versions 2 and 1
- **THEN** the limits section holds the row `[*]` with an empty new side
- **AND** it holds the rows `[1]` to `[8]` with an empty old side

### Requirement: Limit rows after a type change
When the type of a parameter changes, the limits section SHALL hold every limit row of both sides. This SHALL include a row with an equal stored bound. A new type can give a stored bound a new meaning (R09, R27, A43, ADR-0022, ADR-0050).

#### Scenario: Type change keeps the stored bound
- **GIVEN** `HOLD` of type `TIME` with the stored `max` 1000 in version 1 and of type `LTIME` with the same stored `max` in version 2
- **WHEN** a ProcessEngineer runs `DiffVersions` on the versions 2 and 1
- **THEN** the limits section holds the row of `HOLD` with the old text `T#1s` and the new text `LT#1us`

### Requirement: Values in a diff
The diff SHALL compare a value per leaf with the texts of the value form. A text is canonical decimal text, or an IEC literal for a duration or an instant. When the type changes, the diff SHALL show every leaf of both sides, also a leaf with an equal text. A leaf of one side only SHALL show with an empty other side. Each value row SHALL also hold the limit of the new version for that leaf (R13, A43, ADR-0039, ADR-0050).

#### Scenario: Time value
- **GIVEN** `HOLD` of type `TIME` with the value `T#5s` in version 1 and `T#7s` in version 2
- **WHEN** a ProcessEngineer runs `DiffVersions` on the versions 2 and 1
- **THEN** the values section holds a row of `HOLD` with the old text `T#5s` and the new text `T#7s`

#### Scenario: Value with a decimal comma in the UI language
- **GIVEN** `LINE_A` with `.zone.setpoint` 85.5 in version 1 and 90 in version 2
- **WHEN** a ProcessEngineer with the UI language `pl` runs `DiffVersions` on the versions 2 and 1
- **THEN** the row holds the texts `85.5` and `90`

### Requirement: One read state for the preview and the diff
`GetApprovalPreview` and `DiffVersions` SHALL read every row of both versions in one read state of the database. The `row_version` of the preview SHALL belong to the same state as its diff and its blockers (R31, I12, ADR-0050).

#### Scenario: Command between two reads of the preview
- **GIVEN** the draft version 2 of `R-100` with `row_version` 7
- **WHEN** `GetApprovalPreview` reads the draft and a draft command commits before the next read of the query
- **THEN** the result holds `row_version` 7 and the diff of `row_version` 7

### Requirement: Approval checks of the preview
`GetApprovalPreview` SHALL check its permission first. It SHALL run the state check, the separation of duties for the current user, and `check_for_approval` with `allow_outdated` set to true. The separation of duties SHALL run before `check_for_approval`, so the result can hold `E-RCP-015` with the other blockers. It SHALL write nothing. The separation of duties SHALL use the same domain function as `ApproveVersion` (R27, R28, A34, A36, ADR-0049).

#### Scenario: Operator asks for the preview
- **GIVEN** the Operator `mhoffman` and the draft version 2 of `R-100`
- **WHEN** `mhoffman` runs `GetApprovalPreview` on version 2
- **THEN** the system returns `Forbidden` and reads no port

#### Scenario: Preview of an editor
- **GIVEN** the draft version 2 of `R-100`, which `anowak` edited, and separation of duties on
- **WHEN** `anowak` runs `GetApprovalPreview` on version 2
- **THEN** the result holds the blocker `E-RCP-015`
- **AND** the system writes no audit entry and no row

#### Scenario: Preview of an editor with a missing limit
- **GIVEN** the draft version 2 of `R-100`, which `anowak` edited, with a numeric leaf of `HOLD` without a limit
- **WHEN** `anowak` runs `GetApprovalPreview` on version 2
- **THEN** the result holds the blocker `E-RCP-015` and a blocker `E-RCP-016` of `HOLD`

#### Scenario: Preview of a retired version
- **GIVEN** the retired version 1 of `R-100`
- **WHEN** a ProcessEngineer runs `GetApprovalPreview` on version 1
- **THEN** the system returns `E-RCP-007`

### Requirement: Bounds of a diff
A diff page SHALL load the parameter pairs of one page only. One page SHALL hold at most `page.diff` parameters over all its sections. Without `kind`, the sections SHALL fill the page in their order up to that bound. A section SHALL hold at most `diff.leaf_rows` rows of one parameter (R30, A26, ADR-0050).

#### Scenario: Page without a section
- **GIVEN** two versions of `R-100` with 40 parameters of changed limits and 30 parameters of changed values
- **WHEN** a ProcessEngineer runs `DiffVersions` on the two versions without `kind`
- **THEN** the page holds the 40 parameters of the limits section and 10 parameters of the values section
- **AND** the values section links to its own pages

### Requirement: Permits of a diff
At most `diff.permits` diffs SHALL run at the same time. `DiffVersions` and `GetApprovalPreview` SHALL take the permit before the first read and hold it to the end of the render. A diff that does not end within `timeout.validation` SHALL return `E-WEB-009` (R30, A26, ADR-0050).

#### Scenario: Busy diffs
- **GIVEN** `diff.permits` diffs that hold a permit
- **WHEN** another diff waits longer than `timeout.validation`
- **THEN** the system returns `E-WEB-009`

### Requirement: Number of the retired version
`ApproveVersion` SHALL return the number of the version that the approval retires, when one exists (R27, ADR-0049).

#### Scenario: Approval retires the old version
- **GIVEN** the approved version 1 and the draft version 2 of `R-100`
- **WHEN** an Administrator runs `ApproveVersion` on version 2
- **THEN** the result names version 1 as the retired version

### Requirement: DATE range on S7 platforms
On `S7_300`, `S7_1200`, and `S7_1500`, the system SHALL accept a `DATE` value only from 1990-01-01 to 2168-12-31. The count of days since 1970-01-01 SHALL be 7 305 to 72 683. A value outside this range SHALL give `E-RCP-005`. A limit outside this range SHALL give `E-RCP-006` (R12, R38, A43).

#### Scenario: Last day of the DATE range on S7_1500
- **GIVEN** the parameter `DUE` of type `DATE` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DUE` with the value `D#2168-12-31`
- **THEN** the system stores the value `72683`

#### Scenario: First day after the DATE range on S7_1200
- **GIVEN** the parameter `DUE` of type `DATE` in the draft version 3 of `R-100` on the platform `S7_1200`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DUE` with the value `D#2169-01-01`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: DATE limit after the range on S7_1500
- **GIVEN** the parameter `DUE` of type `DATE` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `DUE` with the `max` value `D#2169-06-06`
- **THEN** the system rejects the command with `E-RCP-006`

#### Scenario: Stored DATE after the range at approval
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored `DATE` value `72700` in the parameter `DUE`
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list holds the item `E-RCP-005` for `DUE`

### Requirement: Ranges narrower than the vendor range
The system SHALL keep three ranges that are narrower than the Siemens range. A `DATE_AND_TIME` value SHALL have whole seconds. A `DTL` value SHALL end at 2262-04-11-23:47:16.854775807. A `REAL` or `LREAL` value SHALL stay inside the range of a 96-bit decimal with 28 significant digits. A value outside these ranges SHALL give `E-RCP-005` (R12, R38, A43).

#### Scenario: DATE_AND_TIME with milliseconds
- **GIVEN** the parameter `START` of type `DATE_AND_TIME` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `START` with the value `DT#2026-10-12-12:30:00.500`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Last DTL instant
- **GIVEN** the parameter `STAMP` of type `DTL` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `STAMP` with the value `DTL#2262-04-11-23:47:16.854775807`
- **THEN** the system stores the value `9223372036854775807`

#### Scenario: DTL after the last instant
- **GIVEN** the parameter `STAMP` of type `DTL` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `STAMP` with the value `DTL#2262-04-11-23:47:16.854775808`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: REAL above the decimal range
- **GIVEN** the parameter `RATE` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `1e29`
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Significant digits of a REAL or LREAL number
On every platform, a `REAL` number SHALL have at most 7 significant digits, and an `LREAL` number at most 15. The rule SHALL apply to a value leaf and to the `min` and `max` of a limit. The system SHALL count the digits from the first to the last digit that is not zero. More digits SHALL give `E-RCP-055`. The system SHALL not round a number (R12, R38).

#### Scenario: REAL value with 8 significant digits
- **GIVEN** the parameter `RATE` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `16777217`
- **THEN** the system rejects the command with `E-RCP-055`

#### Scenario: REAL value with 7 significant digits
- **GIVEN** the parameter `RATE` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `1234.567`
- **THEN** the system stores the value `1234.567`

#### Scenario: Zeros at the end are not significant
- **GIVEN** the parameter `RATE` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `1000000000`
- **THEN** the system stores the value `1000000000`

#### Scenario: LREAL value with 16 significant digits
- **GIVEN** the parameter `GAIN` of type `LREAL` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `GAIN` with the JSON number `0.1234567890123456`
- **THEN** the system rejects the command with `E-RCP-055`

#### Scenario: REAL limit with 8 significant digits
- **GIVEN** the parameter `RATE` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `RATE` with the `max` value `100.00001`
- **THEN** the system rejects the command with `E-RCP-055`

#### Scenario: Stored REAL value with 8 digits at approval
- **GIVEN** the draft version 3 of `R-100` with the stored `REAL` value `16777217` in the parameter `RATE`
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list holds the item `E-RCP-055` for `RATE`

### Requirement: End of an S7 address
On every platform with an S7 address, the offset plus the S7 layout size of the type SHALL be at most 65 536 bytes. A parameter that ends after the last byte of the data block SHALL give `E-RCP-056`. `AddParameter`, `UpdateParameterDefinition`, and `RebindTypeRevision` SHALL apply the rule to the parameters that they write. `ApproveVersion` SHALL apply it to every parameter (R14, R38, A31).

#### Scenario: STRING that ends at the last byte
- **GIVEN** the machine `M7` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M7` with the type `STRING(254)` and the address `DB1.DBB65280`
- **THEN** the system adds the parameter

#### Scenario: STRING that ends after the last byte
- **GIVEN** the machine `M7` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M7` with the type `STRING(254)` and the address `DB1.DBB65282`
- **THEN** the system rejects the command with `E-RCP-056`

#### Scenario: DINT at the last word
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the type `DINT` and the address `DB1.DBD65534`
- **THEN** the system rejects the command with `E-RCP-056`

#### Scenario: BOOL at the last bit
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the type `BOOL` and the address `DB1.DBX65535.7`
- **THEN** the system adds the parameter

#### Scenario: Stored address after the end at approval
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_300` with the stored parameter `SPEED` of type `DINT` at `DB1.DBD65534`
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-056`

### Requirement: Data block number per S7 platform
On `S7_300`, the data block number of an S7 address SHALL be at most 16 000. On `S7_1200` and `S7_1500`, it SHALL be at most 59 999. A higher number SHALL give `E-RCP-057`, and the message SHALL name the highest number of the platform. The system SHALL apply the rule to the same parameters as the end rule. A stored address of another parameter SHALL not refuse a command (R03, R14, R38, A31).

#### Scenario: Highest data block on S7_300
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the type `INT` and the address `DB16000.DBW0`
- **THEN** the system adds the parameter

#### Scenario: Data block above 16000 on S7_300
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M3` with the type `INT` and the address `DB16001.DBW0`
- **THEN** the system rejects the command with `E-RCP-057`

#### Scenario: Data block above 16000 on S7_1500
- **GIVEN** the machine `M7` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M7` with the type `INT` and the address `DB16001.DBW0`
- **THEN** the system adds the parameter

#### Scenario: Highest data block on S7_1500
- **GIVEN** the machine `M7` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M7` with the type `INT` and the address `DB59999.DBW0`
- **THEN** the system adds the parameter

#### Scenario: Data block above 59999 on S7_1500
- **GIVEN** the machine `M7` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M7` with the type `INT` and the address `DB60000.DBW0`
- **THEN** the system rejects the command with `E-RCP-057`
- **AND** the message names the highest data block number `59999`

#### Scenario: Last data block of the grammar on S7_1200
- **GIVEN** the machine `M9` with the platform `S7_1200`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M9` with the type `INT` and the address `DB65535.DBW0`
- **THEN** the system rejects the command with `E-RCP-057`

#### Scenario: Stored data block above 59999 at approval
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored parameter `SPEED` of type `INT` at `DB60000.DBW0`
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-057`

#### Scenario: New parameter next to a stored data block above 59999
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored parameter `SPEED` of type `INT` at `DB60000.DBW0`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `FEED`, the type `INT`, and the address `DB2.DBW0`
- **THEN** the system adds the parameter

#### Scenario: Approval after the fix of a stored data block above 59999
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored parameter `SPEED` of type `INT` at `DB60000.DBW0` and no other fault
- **AND** a ProcessEngineer ran `UpdateParameterDefinition` on `SPEED` with the address `DB59999.DBW0`
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system approves version 3

#### Scenario: Rebind of a parameter in a data block above 59999
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the parameter `ZONE_1` of type `ST_Zone@2` at `DB60000.DBB0` and the revision `ST_Zone@3`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Zone@2` to `ST_Zone@3`
- **THEN** the system rejects the command with `E-RCP-057`
- **AND** the type of `ZONE_1` stays `ST_Zone@2`

### Requirement: Draft commands on stored data that breaks a newer rule
A draft command SHALL check the value or the limit that it writes with the current rules (R12, R14, R38). It SHALL check a stored value or limit that it reads and does not write with the earlier rule set of ADR-0120. The process-limit check between the two parts SHALL still run. A draft command SHALL apply the data block rule, the end rule, and the standard-access rule only to the parameters that it writes (ADR-0116 (e1)).

#### Scenario: Command on another parameter
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored `DATE` value `72700` in the parameter `DUE`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on the parameter `RATE` of type `REAL` with the JSON number `12.5`
- **THEN** the system stores the value `12.5`

#### Scenario: Fix of the value before the limit
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored value `72700` and the stored limit `max` `72700` in `DUE`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DUE` with the value `D#2168-12-31`
- **THEN** the system stores the value `72683`

#### Scenario: Fix of the limit after the value
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored value `72683` and the stored limit `max` `72700` in `DUE`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `DUE` with the `max` value `D#2168-12-31`
- **THEN** the system stores the limit `max` `72683`

#### Scenario: Fix of the limit before the value
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored value `72700` and the stored limit `max` `72700` in `DUE`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `DUE` without a `max` value
- **THEN** the system stores the limits of `DUE` without `max`

#### Scenario: New value that breaks the current range
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored limit `max` `72700` in `DUE`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DUE` with the value `D#2169-01-17`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: New value outside an affected stored limit
- **GIVEN** the draft version 3 of `R-100` with the stored `REAL` limit `max` `100.00001` in the parameter `RATE`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATE` with the JSON number `200`
- **THEN** the system rejects the command with `E-RCP-004`

#### Scenario: New parameter next to an affected address
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_300` with the stored parameter `SPEED` of type `DINT` at `DB1.DBD65534`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `FEED`, the type `INT`, and the address `DB2.DBW0`
- **THEN** the system adds the parameter

### Requirement: New draft from a base that breaks a newer rule
`CreateVersion` SHALL check its base with the earlier rule set of ADR-0120. It SHALL copy a base whose value and limit faults all come from ADR-0114, ADR-0117, or ADR-0139. It SHALL copy a stored S7 address that breaks ADR-0116 or ADR-0140. `CreateVersion` SHALL refuse every other fault of the base with `E-RCP-020` and create no draft (R12, R38).

#### Scenario: New draft from an affected approved version
- **GIVEN** the approved version 2 of `R-100` on the platform `S7_1500` with the stored `DATE` value `72700` in `DUE` and the stored `REAL` limit `max` `100.00001` in `RATE`
- **WHEN** a ProcessEngineer runs `CreateVersion` with the base version 2
- **THEN** the system creates the draft version 3 with the value `72700` and the limit `max` `100.00001`

#### Scenario: New draft from a base with an affected address
- **GIVEN** the approved version 2 of `R-100` on the platform `S7_1500` with the parameter `SPEED` of type `DINT` at `DB1.DBD65534`
- **WHEN** a ProcessEngineer runs `CreateVersion` with the base version 2
- **THEN** the system creates the draft version 3 with `SPEED` at `DB1.DBD65534`

#### Scenario: Approval of the copied draft before the fix
- **GIVEN** the draft version 3 of `R-100` that `CreateVersion` copied from a base with the stored `DATE` value `72700` in `DUE`
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list holds the item `E-RCP-005` for `DUE`

#### Scenario: New draft from a base with a DATE after the earlier range
- **GIVEN** the approved version 2 of `R-100` on the platform `S7_1500` with the stored `DATE` value `72900` in `DUE`
- **WHEN** a ProcessEngineer runs `CreateVersion` with the base version 2
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the system creates no draft

#### Scenario: New draft from a base with an LDT after the current range
- **GIVEN** the approved version 2 of `R-100` on the platform `TwinCat3` with the stored `LDT` value `10413792000000000000` in `STAMP`
- **WHEN** a ProcessEngineer runs `CreateVersion` with the base version 2
- **THEN** the system creates the draft version 3 with the value `10413792000000000000`

#### Scenario: New draft from a base with a data block above 59999
- **GIVEN** the approved version 2 of `R-100` on the platform `S7_1500` with the parameter `SPEED` of type `INT` at `DB60000.DBW0`
- **WHEN** a ProcessEngineer runs `CreateVersion` with the base version 2
- **THEN** the system creates the draft version 3 with `SPEED` at `DB60000.DBW0`

### Requirement: Count rules of a stored time limit
The system SHALL check each bound of a stored limit of a `Duration` or `Instant` leaf with the count rules of a stored value of that leaf. An `S5TIME` bound SHALL be one of its steps. An `LDATE` bound SHALL be a whole number of days. A bound that breaks one of these rules SHALL also fail the earlier rule set of ADR-0120 (R09, R12, A43).

#### Scenario: New draft from a base with an S5TIME limit between two steps
- **GIVEN** the approved version 2 of `R-100` on the platform `S7_1500` with the stored `S5TIME` limit `max` `15` in the parameter `DELAY`
- **WHEN** a ProcessEngineer runs `CreateVersion` with the base version 2
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list holds the item `E-RCP-006` for `DELAY`
- **AND** the system creates no draft

#### Scenario: Approval of a draft with an S5TIME limit between two steps
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored `S5TIME` limit `max` `15` in the parameter `DELAY`
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list holds the item `E-RCP-006` for `DELAY`

#### Scenario: Read of a version with an LDATE limit inside a day
- **GIVEN** the approved version 2 of `R-100` on the platform `CodesysIec` with the stored `LDATE` limit `max` `1` in the parameter `DUE`
- **WHEN** a ProcessEngineer runs `GetParameter` on `DUE` of version 2
- **THEN** the system returns `500 E-DB-008`

### Requirement: Literal of a time bound in a message
An error message of a value check or of a limit check SHALL show a `Duration` or `Instant` value and its bounds as canonical IEC literals. This SHALL also apply to a count that only the earlier rule set of ADR-0120 accepts, in each rule set of the check (R36, A43).

#### Scenario: Stored DATE value above a new limit
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored `DATE` value `72700` in the parameter `DUE`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `DUE` with the `max` value `D#2168-12-31`
- **THEN** the system rejects the command with `E-RCP-004`
- **AND** the message shows the value `D#2169-01-17` and the limit `D#1990-01-01` to `D#2168-12-31`

#### Scenario: New DATE value below a stored limit of the earlier rule set
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored `DATE` limit `min` `72700` and `max` `72800` in the parameter `DUE`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DUE` with the value `D#2168-12-31`
- **THEN** the system rejects the command with `E-RCP-004`
- **AND** the message shows the value `D#2168-12-31` and the limit `D#2169-01-17` to `D#2169-04-27`

### Requirement: Ends of the integer type ranges
The system SHALL accept each end of the range of each of the 12 integer types as a value and as a limit bound. A number one step outside an end SHALL give `E-RCP-005` for a value and `E-RCP-006` for a limit (R11, R12, R38).

#### Scenario: Lowest LINT value
- **GIVEN** the parameter `OFFSET` of type `LINT` without a process limit in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `OFFSET` with the JSON number `-9223372036854775808`
- **THEN** the system stores the value `-9223372036854775808`

#### Scenario: ULINT value above the type range
- **GIVEN** the parameter `TOTAL` of type `ULINT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `TOTAL` with the JSON number `18446744073709551616`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Highest ULINT limit
- **GIVEN** the parameter `TOTAL` of type `ULINT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `TOTAL` with the `max` value `18446744073709551615`
- **THEN** the system stores the limit `max` `18446744073709551615`

#### Scenario: SINT limit below the type range
- **GIVEN** the parameter `TRIM` of type `SINT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `TRIM` with the `min` value `-129`
- **THEN** the system rejects the command with `E-RCP-006`

### Requirement: S5TIME steps at each tier edge
The system SHALL accept an `S5TIME` count only when it is a multiple of the step of its tier in the base-unit table of `domain-model.md` §2.1. Each tier edge SHALL belong to the lower tier. A count between two steps SHALL give `E-RCP-005` for a value (R12, A43).

#### Scenario: Last count of the 10 ms tier
- **GIVEN** the parameter `DELAY` of type `S5TIME` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DELAY` with the value `S5T#9s990ms`
- **THEN** the system stores the value `9990`

#### Scenario: First step of the 100 ms tier
- **GIVEN** the parameter `DELAY` of type `S5TIME` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DELAY` with the value `S5T#10s`
- **THEN** the system stores the value `10000`

#### Scenario: Last count of the 100 ms tier
- **GIVEN** the parameter `DELAY` of type `S5TIME` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DELAY` with the value `S5T#1m39s900ms`
- **THEN** the system stores the value `99900`

#### Scenario: Last count of the 1 s tier
- **GIVEN** the parameter `DELAY` of type `S5TIME` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DELAY` with the value `S5T#16m39s`
- **THEN** the system stores the value `999000`

#### Scenario: 10 ms step inside the 100 ms tier
- **GIVEN** the parameter `DELAY` of type `S5TIME` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DELAY` with the value `S5T#10s10ms`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: 100 ms step inside the 1 s tier
- **GIVEN** the parameter `DELAY` of type `S5TIME` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DELAY` with the value `S5T#1m40s100ms`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: 1 s step inside the 10 s tier
- **GIVEN** the parameter `DELAY` of type `S5TIME` in the draft version 3 of `R-100` on the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DELAY` with the value `S5T#16m41s`
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Unit of the max_length of a string limit
The system SHALL count `max_length` of a process limit in the unit of the type length. A `STRING` limit SHALL count characters on a `Latin1` machine and UTF-8 bytes on a `Utf8` machine. A `WSTRING` limit SHALL count UTF-16 code units, and a stored character outside the Basic Multilingual Plane SHALL count 2 (R09, R11, R38, ADR-0201, ADR-0202).

#### Scenario: max_length of a WSTRING counts UTF-16 units
- **GIVEN** the parameter `NOTE` of type `WSTRING(10)` with the value `"a😀"`, stored before ADR-0201, in the draft version 3 of `R-100` on `M8`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `NOTE` with the `max_length` 2
- **THEN** the system rejects the command with `E-RCP-004`, because the value has 3 UTF-16 units

#### Scenario: max_length of a STRING counts characters
- **GIVEN** the parameter `LABEL` of type `STRING(4)` with the process limit `max_length` 2 in the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"éé"`, which has 4 UTF-8 bytes
- **THEN** the system stores the value `"éé"`

#### Scenario: max_length of a STRING counts UTF-8 bytes on a Utf8 machine
- **GIVEN** the parameter `LABEL` of type `STRING(10)` with the process limit `max_length` 3 in the draft version 3 of `R-100` on `M9` with the encoding `Utf8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"éé"`, which has 4 UTF-8 bytes
- **THEN** the system rejects the command with `E-RCP-004`

### Requirement: LDATE and LDT range on CodesysIec and TwinCat3
On `CodesysIec` and `TwinCat3`, the system SHALL accept an `LDT` value only from 1970-01-01-00:00:00 to 2262-04-11-23:47:16.854775807. The count of nanoseconds SHALL be 0 to 9 223 372 036 854 775 807. An `LDATE` value SHALL be in the same range, and its last day SHALL be 2262-04-11. A value outside the range SHALL give `E-RCP-005`. A limit outside the range SHALL give `E-RCP-006` (R03, R12, R38, A43).

#### Scenario: Last LDT instant on TwinCat3
- **GIVEN** the parameter `STAMP` of type `LDT` in the draft version 3 of `R-100` on the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `STAMP` with the value `LDT#2262-04-11-23:47:16.854775807`
- **THEN** the system stores the value `9223372036854775807`

#### Scenario: LDT after the last instant on CodesysIec
- **GIVEN** the parameter `STAMP` of type `LDT` in the draft version 3 of `R-100` on the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `STAMP` with the value `LDT#2262-04-11-23:47:16.854775808`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the value of `STAMP` and the row version of the draft do not change

#### Scenario: Last LDATE day on TwinCat3
- **GIVEN** the parameter `DUE` of type `LDATE` in the draft version 3 of `R-100` on the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DUE` with the value `LD#2262-04-11`
- **THEN** the system stores the value `9223286400000000000`

#### Scenario: LDATE after the last day on CodesysIec
- **GIVEN** the parameter `DUE` of type `LDATE` in the draft version 3 of `R-100` on the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DUE` with the value `LD#2262-04-12`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: LDT limit after the last instant
- **GIVEN** the parameter `STAMP` of type `LDT` in the draft version 3 of `R-100` on the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `STAMP` with the `max` value `LDT#2262-04-11-23:47:16.854775808`
- **THEN** the system rejects the command with `E-RCP-006`

#### Scenario: Stored LDT after the range at approval
- **GIVEN** the draft version 3 of `R-100` on the platform `TwinCat3` with the stored `LDT` value `10413792000000000000` in the parameter `STAMP`, which is `LDT#2300-01-01-00:00:00`
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list holds the item `E-RCP-005` for `STAMP`

#### Scenario: New value next to a stored LDT limit of the earlier rule set
- **GIVEN** the draft version 3 of `R-100` on the platform `TwinCat3` with the stored `LDT` limit `max` `10413792000000000000` in the parameter `STAMP`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `STAMP` with the value `LDT#2026-10-12-12:30:00`
- **THEN** the system stores the value `1791808200000000000`

### Requirement: Rebind keeps a member of one type shape
`RebindTypeRevision` SHALL keep the value and the limits of a member of one type shape. Such a member SHALL have its name in both revisions, and its two types SHALL have one type shape. Two leaf types SHALL have one shape with the same primitive and the same length. The default length of the platform SHALL count as an explicit length. Two array types SHALL need the same dimensions and element types of one shape. Two struct types SHALL need the same row (R09, R19, R31, A29).

#### Scenario: Default length of CodesysIec after an explicit length
- **GIVEN** the machine `M12` with the platform `CodesysIec`, the revision `ST_Text@1` with the member `label` of type `STRING(80)`, and the revision `ST_Text@2` with the member `label` of type `STRING`
- **AND** the parameter `LABEL_1` of type `ST_Text@1` with the value `"ABC"` and the process limit `max_length` 40 on `.label` in a draft version
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Text@1` to `ST_Text@2` without new member values
- **THEN** the type of `LABEL_1` becomes `ST_Text@2`
- **AND** the value of `.label` stays `"ABC"` and the limit on `.label` keeps its content
- **AND** the audit entry `TypeRevisionRebound` of `LABEL_1` holds no change of a value leaf or a limit row

#### Scenario: Explicit length after the default length of CodesysIec
- **GIVEN** the machine `M12` with the platform `CodesysIec`, the revision `ST_Text@1` with the member `label` of type `STRING`, and the revision `ST_Text@2` with the member `label` of type `STRING(80)`
- **AND** the parameter `LABEL_1` of type `ST_Text@1` with the value `"ABC"` and the process limit `max_length` 40 on `.label` in a draft version
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Text@1` to `ST_Text@2` without new member values
- **THEN** the type of `LABEL_1` becomes `ST_Text@2`
- **AND** the value of `.label` stays `"ABC"` and the limit on `.label` keeps its content

#### Scenario: Default length of S7_1500
- **GIVEN** a machine with the platform `S7_1500`, the revision `ST_Text@1` with the member `label` of type `STRING(254)`, and the revision `ST_Text@2` with the member `label` of type `STRING`
- **AND** the parameter `LABEL_1` of type `ST_Text@1` with the value `"ABC"` in a draft version
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Text@1` to `ST_Text@2` without new member values
- **THEN** the type of `LABEL_1` becomes `ST_Text@2` and the value of `.label` stays `"ABC"`

#### Scenario: Default length of WSTRING on TwinCat3
- **GIVEN** a machine with the platform `TwinCat3`, the revision `ST_Text@1` with the member `label` of type `WSTRING(80)`, and the revision `ST_Text@2` with the member `label` of type `WSTRING`
- **AND** the parameter `LABEL_1` of type `ST_Text@1` with the value `"ABC"` in a draft version
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Text@1` to `ST_Text@2` without new member values
- **THEN** the type of `LABEL_1` becomes `ST_Text@2` and the value of `.label` stays `"ABC"`

#### Scenario: Rebind form without a field for a kept member
- **GIVEN** the machine `M12` with the platform `CodesysIec`, the revision `ST_Text@1` with the member `label` of type `STRING(80)`, and the revision `ST_Text@2` with the member `label` of type `STRING`
- **AND** the parameter `LABEL_1` of type `ST_Text@1` in a draft version
- **WHEN** a ProcessEngineer opens the version page of the draft
- **THEN** the rebind form from `ST_Text@1` to `ST_Text@2` holds no field for `.label` of `LABEL_1`

#### Scenario: Another length is a new member
- **GIVEN** the machine `M12` with the platform `CodesysIec`, the revision `ST_Text@1` with the member `label` of type `STRING(80)`, and the revision `ST_Text@2` with the member `label` of type `STRING(81)`
- **AND** the parameter `LABEL_1` of type `ST_Text@1` with the process limit `max_length` 40 on `.label` in a draft version
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Text@1` to `ST_Text@2` without new member values
- **THEN** the system rejects the command with `E-RCP-028` for `.label` and `E-RCP-029` for the limit on `.label`
- **AND** the type of `LABEL_1` stays `ST_Text@1`

#### Scenario: Array member with the default length
- **GIVEN** the machine `M12` with the platform `CodesysIec`, the revision `ST_Text@1` with the member `lines` of type `ARRAY[1..2] OF STRING(80)`, and the revision `ST_Text@2` with the member `lines` of type `ARRAY[1..2] OF STRING`
- **AND** the parameter `LABEL_1` of type `ST_Text@1` with the value `["A", "B"]` for `.lines` in a draft version
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Text@1` to `ST_Text@2` without new member values
- **THEN** the type of `LABEL_1` becomes `ST_Text@2` and the value of `.lines` stays `["A", "B"]`

#### Scenario: Member of a newer struct revision is a new member
- **GIVEN** the revisions `ST_Zone@2` and `ST_Zone@3` with equal members, the revision `ST_Line@1` with the member `zone` of type `ST_Zone@2`, and the revision `ST_Line@2` with the member `zone` of type `ST_Zone@3`
- **AND** the parameter `LINE_1` of type `ST_Line@1` in a draft version
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Line@1` to `ST_Line@2` without new member values
- **THEN** the system rejects the command with `E-RCP-028` for each leaf of `.zone`
- **AND** the type of `LINE_1` stays `ST_Line@1`

### Requirement: A new version row is a draft
The database SHALL accept a new row of `recipe_version` only with the status `draft`, the `row_version` 1, and no deletion time. It SHALL reject any other new row with `E-RCP-037`. The rule SHALL hold for every role (R17, R29, I4).

#### Scenario: Insert of an approved version
- **GIVEN** the recipe `R-100` and a session of the role `recipe_app`
- **WHEN** an `INSERT` statement adds a version of `R-100` with the status `approved`, an approval time, an approver, and a hash
- **THEN** the database rejects the statement with `E-RCP-037`
- **AND** `R-100` has no new version

#### Scenario: Insert of a new draft
- **GIVEN** the recipe `R-100` with no live draft and a session of the role `recipe_app`
- **WHEN** a ProcessEngineer runs `CreateVersion` on `R-100`
- **THEN** the database accepts the new version with the status `draft` and the `row_version` 1

### Requirement: Array bounds of a parameter with an S7 address
On `S7_300`, `S7_1200`, and `S7_1500`, every array bound in the type tree of a parameter with an address SHALL be in `-32768..=32767`. A break SHALL give `E-RCP-058` with the tag, the address, and the reason "an array bound is outside -32768 to 32767". The system SHALL check the parameter that a command writes or rebinds, and every parameter at `ApproveVersion`. The rule SHALL run after the end rule of the address (R03, R12, R31, R38, A38, ADR-0178).

#### Scenario: Array bound above 32767 with an address
- **GIVEN** the machine `M3` with the platform `S7_300` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `BUF`, the type `ARRAY[32760..32770] OF BYTE`, and the address `DB1.DBB0`
- **THEN** the system rejects the command with `E-RCP-058`
- **AND** the message names `BUF`, `DB1.DBB0`, and the reason "an array bound is outside -32768 to 32767"
- **AND** version 3 holds no new parameter

#### Scenario: Array bound above 32767 in a struct member
- **GIVEN** the machine `M3` with the platform `S7_300`, the draft version 3 of `R-100`, and the struct `ST_Buf@1` with the member `data` of type `ARRAY[40000..40001] OF BYTE`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ST_Buf@1` and the address `DB1.DBB0`
- **THEN** the system rejects the command with `E-RCP-058`

#### Scenario: Array bound above 32767 without an address
- **GIVEN** the machine `M5` with the platform `S7_1500` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[32760..32770] OF BYTE` and no address
- **THEN** the system adds the parameter

#### Scenario: Stored array bound above 32767 at approval
- **GIVEN** the draft version 3 of `R-100` on `M3` with the platform `S7_300`
- **AND** the parameter `BUF` of type `ARRAY[32760..32770] OF BYTE` at `DB1.DBB0`, stored before ADR-0178
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-058` for `BUF`
- **AND** version 3 stays a draft

#### Scenario: Stored array bound of another parameter
- **GIVEN** the draft version 3 of `R-100` on `M3` with the parameter `BUF` of type `ARRAY[32760..32770] OF BYTE` at `DB1.DBB0`, stored before ADR-0178
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `MODE`, the type `INT`, and the address `DB2.DBW0`
- **THEN** the system adds the parameter `MODE`

#### Scenario: New version from a base with such a bound
- **GIVEN** the approved version 2 of `R-100` on `M3` with the parameter `BUF` of type `ARRAY[32760..32770] OF BYTE` at `DB1.DBB0`, stored before ADR-0178
- **WHEN** a ProcessEngineer runs `CreateVersion` from version 2
- **THEN** the system creates the draft version 3 with the parameter `BUF`

### Requirement: BOOL array with three dimensions and an S7 address
On `S7_300`, `S7_1200`, and `S7_1500`, the type tree of a parameter with an address SHALL hold no `BOOL` array with three dimensions. A break SHALL give `E-RCP-058` with the reason "a BOOL array with three dimensions has no verified S7 layout". The rule SHALL run with the rule of the array bounds (R03, R12, R31, A1, A38, ADR-0187).

#### Scenario: BOOL array with three dimensions and an address
- **GIVEN** the machine `M3` with the platform `S7_300` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..3,1..3,1..3] OF BOOL` and the address `DB1.DBB0`
- **THEN** the system rejects the command with `E-RCP-058` and the reason "a BOOL array with three dimensions has no verified S7 layout"

#### Scenario: Struct member of a BOOL array with three dimensions
- **GIVEN** the machine `M3` with the platform `S7_300` and the draft version 3 of `R-100`
- **AND** the struct `ST_Cube@1` with the member `bits` of type `ARRAY[1..2,1..2,1..2] OF BOOL`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ST_Cube@1` and the address `DB1.DBB0`
- **THEN** the system rejects the command with `E-RCP-058`

#### Scenario: BOOL array with three dimensions without an address
- **GIVEN** the machine `M5` with the platform `S7_1500` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..3,1..3,1..3] OF BOOL` and no address
- **THEN** the system adds the parameter

#### Scenario: BOOL array with two dimensions and an address
- **GIVEN** the machine `M3` with the platform `S7_300` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..3,1..3] OF BOOL` and the address `DB1.DBB0`
- **THEN** the system adds the parameter

### Requirement: WCHAR and WSTRING characters on S7
On `S7_1200` and `S7_1500`, a `WCHAR` value SHALL be one Unicode scalar in `U+0001..=U+D7FF`. Each UTF-16 code unit of a `WSTRING` value SHALL be in `0x0001..=0xCFFF`. A break SHALL give `E-RCP-005` with the expected form of the type. `CodesysIec` and `TwinCat3` SHALL use the rule of ADR-0201. The earlier rule set of ADR-0120 SHALL keep ADR-0137 for a stored value (R03, R11, R12, R19, R38, ADR-0180, ADR-0201).

#### Scenario: WCHAR above U+D7FF on S7
- **GIVEN** the parameter `MARK` of type `WCHAR` in the draft version 3 of `R-100` on the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `MARK` with the JSON string `"\uE000"`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the value of `MARK` and the row version of the draft do not change

#### Scenario: Last WCHAR on S7
- **GIVEN** the parameter `MARK` of type `WCHAR` in the draft version 3 of `R-100` on `M5`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `MARK` with the JSON string `"\uD7FF"`
- **THEN** the system stores the value

#### Scenario: WSTRING character from U+D000 on S7
- **GIVEN** the parameter `NOTE` of type `WSTRING(10)` in the draft version 3 of `R-100` on the machine `M6` with the platform `S7_1200`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `NOTE` with the JSON string `"A\uD000"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: WSTRING character outside the Basic Multilingual Plane on S7
- **GIVEN** the parameter `NOTE` of type `WSTRING(10)` in the draft version 3 of `R-100` on `M5`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `NOTE` with the JSON string `"\uD83D\uDE00"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: WSTRING character below U+D000 on S7
- **GIVEN** the parameter `NOTE` of type `WSTRING(10)` in the draft version 3 of `R-100` on `M5`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `NOTE` with the JSON string `"Ab\u20AC\uCFFF"`
- **THEN** the system stores the value

#### Scenario: WSTRING character from U+D000 on CODESYS
- **GIVEN** the parameter `NOTE` of type `WSTRING(10)` in the draft version 3 of `R-100` on the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `NOTE` with the JSON string `"A\uD000"`
- **THEN** the system stores the value

#### Scenario: New WCHAR member of a rebind on S7
- **GIVEN** the draft version 3 of `R-100` on `M5` with the parameter `CFG` of type `ST_Cfg@1`
- **AND** the revision `ST_Cfg@2` with the new member `mark` of type `WCHAR`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` on version 3 from `ST_Cfg@1` to `ST_Cfg@2` with the value `"\uE000"` for the leaf `mark` of `CFG`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** `CFG` keeps the type `ST_Cfg@1`

#### Scenario: Stored WCHAR of the earlier rule set in a draft
- **GIVEN** the draft version 3 of `R-100` on `M5` with the parameter `MARK` of type `WCHAR` and the value `"\uE000"`, stored before ADR-0180
- **WHEN** a ProcessEngineer runs `SetParameterValue` on another parameter of version 3
- **THEN** the system stores the new value
- **AND** `MARK` keeps its value

#### Scenario: Stored WCHAR of the earlier rule set at approval
- **GIVEN** the draft version 3 of `R-100` on `M5` with the parameter `MARK` of type `WCHAR` and the value `"\uE000"`, stored before ADR-0180
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list of items names `MARK`

#### Scenario: Stored WSTRING of the earlier rule set at approval
- **GIVEN** the draft version 3 of `R-100` on `M6` with the platform `S7_1200` and the parameter `NOTE` of type `WSTRING(10)` with the value `"A\uD000"`, stored before ADR-0180
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list of items names `NOTE`

#### Scenario: New version from a base with such a WCHAR
- **GIVEN** the approved version 2 of `R-100` on `M5` with the parameter `MARK` of type `WCHAR` and the value `"\uE000"`, stored before ADR-0180
- **WHEN** a ProcessEngineer runs `CreateVersion` from version 2
- **THEN** the system creates the draft version 3 with the value `"\uE000"` of `MARK`

### Requirement: Decimal text of a numeric leaf only
The text of a `Numeric` leaf SHALL be decimal text. The system SHALL reject a based literal, a typed literal, and a digit separator with `E-RCP-005` (R11, R12, R38, ADR-0183).

#### Scenario: Based literal for a BYTE leaf
- **GIVEN** the parameter `MASK` of type `BYTE` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `MASK` with the text `16#FF`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Typed literal for a REAL leaf
- **GIVEN** the parameter `GAIN` of type `REAL` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `GAIN` with the text `REAL#1.5`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Digit separator for a DWORD leaf
- **GIVEN** the parameter `COUNT` of type `DWORD` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `COUNT` with the text `1_000`
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Draft commands on a storage defect
A draft command can read a stored part that it does not write. When that part fails the earlier rule set of ADR-0120, the command SHALL give `500 E-DB-008` and write nothing. The stored parts are the value, the limits, the type, and the S7 address of a parameter. The parameter rows and the type rows of the draft are stored parts too. A stored parameter type that the platform does not hold SHALL keep `422 E-PLT-013` (R14, R35, R36).

#### Scenario: Stored limit after the earlier range
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored `DATE` limit `max` `72900` in the parameter `DUE`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DUE` with the value `D#2100-01-01`
- **THEN** the system returns `500 E-DB-008`
- **AND** the value of `DUE` does not change

#### Scenario: Stored value after the earlier range
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_1500` with the stored `DATE` value `72900` in the parameter `DUE`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `DUE` without limits
- **THEN** the system returns `500 E-DB-008`
- **AND** the limits of `DUE` do not change

#### Scenario: Stored address of another parameter with the wrong width
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_300` with the stored parameter `SPEED` of type `DINT` at `DB1.DBW0`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on the parameter `FEED` with a valid value
- **THEN** the system returns `500 E-DB-008`

#### Scenario: Two stored parameters with one tag
- **GIVEN** the draft version 3 of `R-100` with two stored parameters that have the tag `SPEED`
- **WHEN** a ProcessEngineer runs `UpsertTranslation` on one of them
- **THEN** the system returns `500 E-DB-008`

#### Scenario: Stored type with a cycle
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` of a stored struct type that contains itself
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `ZONE`
- **THEN** the system returns `500 E-DB-008`

#### Scenario: Stored array type with a cycle of array rows
- **GIVEN** the draft version 3 of `R-100` with the parameter `GRID` of a stored array type whose element rows form a cycle without a struct
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `GRID`
- **THEN** the system returns `500 E-DB-008`

#### Scenario: Stored member type that the platform does not hold
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` of a stored struct type with a member type that the platform does not hold
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `ZONE`
- **THEN** the system rejects the command with `E-PLT-013`

#### Scenario: Two stored type rows with one identifier
- **GIVEN** the draft version 3 of `R-100` on the machine `M12`, and the type rows of `M12` hold two kept rows with one identifier
- **WHEN** a ProcessEngineer runs `SetParameterValue` on the parameter `RATE`
- **THEN** the system returns `500 E-DB-008`

#### Scenario: Rebind of a stored value of the wrong form
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` of type `ST_Zone@1` and a stored value that is no JSON object
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Zone@1` to `ST_Zone@2`
- **THEN** the system returns `500 E-DB-008`
- **AND** the answer holds no list of entries

#### Scenario: Rebind of a stored limit on a path that the old type does not have
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` of type `ST_Zone@1` and a stored limit on the leaf path `.ghost`, which `ST_Zone@1` does not have
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` from `ST_Zone@1` to `ST_Zone@2`
- **THEN** the system returns `500 E-DB-008`
- **AND** the answer holds no entry `E-RCP-029`

### Requirement: Approval on a storage defect
`ApproveVersion` and `GetApprovalPreview` SHALL give `500 E-DB-008` when two stored parameters of the draft share a tag, a key, or an identifier. The system SHALL write nothing (R35, R36).

#### Scenario: Approval of a draft with two stored parameters with one tag
- **GIVEN** the draft version 3 of `R-100` with two stored parameters that have the tag `SPEED`
- **WHEN** an Administrator runs `ApproveVersion` on version 3
- **THEN** the system returns `500 E-DB-008`
- **AND** version 3 stays a draft

#### Scenario: Approval preview of a draft with two stored parameters with one identifier
- **GIVEN** the draft version 3 of `R-100` with two stored parameters that have one identifier
- **WHEN** an Administrator opens the approval preview of version 3
- **THEN** the system returns `500 E-DB-008`

### Requirement: Request part next to a storage defect
A draft command SHALL give the code of the broken rule for the part of the request, as ADR-0120 says (R38).

#### Scenario: New limit that breaks the type range
- **GIVEN** the draft version 3 of `R-100` with the stored `INT` value `5` in the parameter `RATE`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `RATE` with the `max` value `40000`
- **THEN** the system rejects the command with `E-RCP-006`

#### Scenario: Request address with the wrong width
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `FEED`, the type `DINT`, and the address `DB2.DBW0`
- **THEN** the system rejects the command with `E-RCP-054`

### Requirement: Log line of a storage defect in a command
The system SHALL write one `ERROR` line for a storage defect of a draft command. The line SHALL hold the code `E-DB-008`, the request id, and the key of the parameter when the defect has one (R35).

#### Scenario: Log line of a stored address with the wrong width
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_300` with the stored parameter `SPEED` of type `DINT` at `DB1.DBW0`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on the parameter `FEED` with a valid value
- **THEN** the system writes one `ERROR` line with the code `E-DB-008`, the request id, and the key of `SPEED`

### Requirement: New type for a parameter whose type does not resolve
`UpdateParameterDefinition` SHALL replace the type of a parameter whose stored type does not resolve. When the old type has no tree, `before_state.value` of the audit entry SHALL hold the whole stored value under the key `""` (R29, R35).

#### Scenario: New type for a parameter with a type cycle
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` of a stored struct type that contains itself
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `ZONE` with the type `INT` and the value `0`
- **THEN** the system stores `ZONE` with the type `INT` and the value `0`
- **AND** `before_state.value` of the audit entry `ParameterDefinitionUpdated` holds the old stored value under the key `""`

### Requirement: Parameter form on a stored type that does not resolve
For every purpose except `UpdateParameterDefinition`, the parameter form query SHALL give `500 E-DB-008` in three cases. The resolution of the stored parameter type fails, the stored type has no type text, or two kept type rows share one identifier. A stored member type that the platform does not hold SHALL keep `422 E-PLT-013`. The routes of `SetParameterValue`, `ReplaceLimits`, `RemoveParameter`, `UpsertTranslation`, and `RemoveTranslation` run this query first (R35, R36).

#### Scenario: Value form of a parameter with a type cycle
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` of a stored struct type that contains itself
- **WHEN** a ProcessEngineer sends the value form of `ZONE`
- **THEN** the system returns `500 E-DB-008`

#### Scenario: Removal of a parameter with a type cycle
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` of a stored struct type that contains itself
- **WHEN** a ProcessEngineer sends the removal form of `ZONE`
- **THEN** the system returns `500 E-DB-008`
- **AND** `ZONE` stays in the draft

#### Scenario: Value form of an array parameter whose element row is missing
- **GIVEN** the draft version 3 of `R-100` with the parameter `GRID` of a stored array type whose element type row the platform does not hold
- **AND** the stored type of `GRID` therefore has no type text
- **WHEN** a ProcessEngineer sends the value form of `GRID`
- **THEN** the system returns `500 E-DB-008`

#### Scenario: Value form of a parameter with a member type that the platform does not hold
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` of a stored struct type with a member type that the platform does not hold
- **WHEN** a ProcessEngineer sends the value form of `ZONE`
- **THEN** the system returns `422 E-PLT-013`

### Requirement: Edit form on a stored type that does not resolve
For the purpose `UpdateParameterDefinition`, the parameter form query SHALL return the form for a stored type that does not resolve. The form SHALL hold no rule faults of the stored parameter. Two kept type rows with one identifier SHALL still give `500 E-DB-008` (R35, R36).

#### Scenario: Edit form of a parameter with a type cycle
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` of a stored struct type that contains itself
- **WHEN** a ProcessEngineer runs the parameter form query for `UpdateParameterDefinition` on `ZONE` with the type `INT`
- **THEN** the query returns the form with the preview of `INT`
- **AND** the form holds no rule faults of `ZONE`

#### Scenario: Edit form of a parameter whose type row is missing
- **GIVEN** the draft version 3 of `R-100` with the parameter `ZONE` whose stored type row the platform does not hold
- **WHEN** a ProcessEngineer runs the parameter form query for `UpdateParameterDefinition` on `ZONE` with the type `INT`
- **THEN** the query returns the form with the preview of `INT`
- **AND** the form holds no type text of the stored type

### Requirement: Platform, width, and alignment rules on every parameter
`AddParameter`, `UpdateParameterDefinition`, `SetParameterValue`, `ReplaceLimits`, and `RebindTypeRevision` SHALL apply the platform rule to every parameter of the draft. They SHALL apply the width rule and the alignment rule to every parameter whose type resolves. A fault of these three rules in a stored address that the request does not supply SHALL give `500 E-DB-008` (ADR-0195) (R12, R14, R38).

#### Scenario: New parameter next to a stored address with the wrong width
- **GIVEN** the draft version 3 of `R-100` on the platform `S7_300` with the stored parameter `SPEED` of type `DINT` at `DB1.DBW0`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `FEED`, the type `INT`, and the address `DB2.DBW0`
- **THEN** the system returns `500 E-DB-008`
- **AND** the draft holds no parameter `FEED`

### Requirement: WSTRING characters on CODESYS and TwinCAT
On `CodesysIec` and `TwinCat3`, each UTF-16 code unit of a `WSTRING` value SHALL be in `0x0001..=0xD7FF` or `0xE000..=0xFFFF`. A break SHALL give `E-RCP-005` with the expected form of the type and the platform. The rule SHALL apply to a JSON value, to the text of a form field, and to a new leaf of a rebind. The earlier rule set of ADR-0120 SHALL keep ADR-0137 for a stored value (R03, R11, R19, R38, ADR-0201).

#### Scenario: Character outside the Basic Multilingual Plane on TwinCAT
- **GIVEN** the parameter `NOTE` of type `WSTRING(10)` in the draft version 3 of `R-100` on the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `NOTE` with the JSON string `"A😀"`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the value of `NOTE` and the row version of the draft do not change

#### Scenario: Character outside the Basic Multilingual Plane on CODESYS
- **GIVEN** the parameter `NOTE` of type `WSTRING(10)` in the draft version 3 of `R-100` on the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `NOTE` with the JSON string `"Z𝄞"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Characters at the ends of the two ranges
- **GIVEN** the parameter `NOTE` of type `WSTRING(4)` in the draft version 3 of `R-100` on `M8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `NOTE` with the JSON string `"\u0001퟿￿"`
- **THEN** the system stores the value

#### Scenario: Form text of a new parameter on TwinCAT
- **GIVEN** the draft version 3 of `R-100` on `M8`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `HOST`, the type `WSTRING(10)`, and a value text that holds `U+1F600`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the draft holds no parameter `HOST`

#### Scenario: New WSTRING member of a rebind on CODESYS
- **GIVEN** the draft version 3 of `R-100` on `M9` with the parameter `CFG` of type `ST_Cfg@1`
- **AND** the revision `ST_Cfg@2` with the new member `note` of type `WSTRING(10)`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` on version 3 from `ST_Cfg@1` to `ST_Cfg@2` with the value `"😀"` for the leaf `note` of `CFG`
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** `CFG` keeps the type `ST_Cfg@1`

#### Scenario: Stored WSTRING of the earlier rule set in a draft
- **GIVEN** the draft version 3 of `R-100` on `M8` with the parameter `NOTE` of type `WSTRING(10)` and the value `"A😀"`, stored before ADR-0201
- **WHEN** a ProcessEngineer runs `SetParameterValue` on another parameter of version 3
- **THEN** the system stores the new value
- **AND** `NOTE` keeps its value

#### Scenario: Stored WSTRING of the earlier rule set at approval
- **GIVEN** the draft version 3 of `R-100` on `M8` with the parameter `NOTE` of type `WSTRING(10)` and the value `"A😀"`, stored before ADR-0201
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system rejects the command with `E-RCP-020`
- **AND** the list of items names `NOTE`

#### Scenario: New version from a base with such a WSTRING
- **GIVEN** the approved version 2 of `R-100` on `M8` with the parameter `NOTE` of type `WSTRING(10)` and the value `"A😀"`, stored before ADR-0201
- **WHEN** a ProcessEngineer runs `CreateVersion` from version 2
- **THEN** the system creates the draft version 3 with the value `"A😀"` of `NOTE`

### Requirement: STRING values on a Utf8 machine
On a machine with the `STRING` encoding `Utf8`, a `STRING` character SHALL be any Unicode scalar except `U+0000`. A value that a command receives SHALL also hold no LF and no CR (ADR-0210). The UTF-8 bytes of the value SHALL fit the type length. A break SHALL give `E-RCP-005` with the expected form in bytes. The snapshot check, the approval, and the export check SHALL use the same rule without the rule on LF and CR (R11, R38, ADR-0202, ADR-0210).

#### Scenario: Polish letters in a STRING of a Utf8 machine
- **GIVEN** the parameter `LABEL` of type `STRING(10)` in the draft version 3 of `R-100` on the machine `M9` with the platform `CodesysIec` and the encoding `Utf8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"Łódź"`, which has 7 UTF-8 bytes
- **THEN** the system stores the value `"Łódź"`

#### Scenario: Character outside the Basic Multilingual Plane in a STRING of a Utf8 machine
- **GIVEN** the parameter `LABEL` of type `STRING(4)` in the draft version 3 of `R-100` on `M9` with the encoding `Utf8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"😀"`, which has 4 UTF-8 bytes
- **THEN** the system stores the value

#### Scenario: Too many UTF-8 bytes in a form text
- **GIVEN** the draft version 3 of `R-100` on `M9` with the encoding `Utf8`
- **WHEN** a ProcessEngineer runs `AddParameter` with the tag `HOST`, the type `STRING(2)`, and the value text `ąę`, which has 4 UTF-8 bytes
- **THEN** the system rejects the command with `E-RCP-005`
- **AND** the expected form names the length 2 in bytes

#### Scenario: U+0000 in a STRING of a Utf8 machine
- **GIVEN** the parameter `LABEL` of type `STRING(10)` in the draft version 3 of `R-100` on `M9` with the encoding `Utf8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"A\u0000"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Latin1 machine on TwinCAT keeps Latin-1
- **GIVEN** the parameter `LABEL` of type `STRING(10)` in the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"Łódź"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Too many UTF-8 bytes in a JSON value
- **GIVEN** the parameter `LABEL` of type `STRING(6)` in the draft version 3 of `R-100` on `M9` with the encoding `Utf8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"Łódź"`, which has 7 UTF-8 bytes
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: LF in a STRING of a Utf8 machine
- **GIVEN** the parameter `LABEL` of type `STRING(10)` in the draft version 3 of `R-100` on `M9` with the encoding `Utf8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"Ł\nź"`
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Long prefixes of IEC literals
The system SHALL accept the 8 long prefixes of ADR-0205 in an IEC literal on every platform. A long prefix SHALL be upper case and SHALL give the same count as its short prefix. The system SHALL show the literal with the short prefix. A limit SHALL accept the long prefixes too (R09, R11, R38, A43, ADR-0205).

#### Scenario: LTIME value with a long prefix
- **GIVEN** the parameter `DWELL` of type `LTIME` in the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DWELL` with the form text `LTIME#1h`
- **THEN** the system stores the same value as for the form text `LT#1h`
- **AND** the parameter table shows the literal with the prefix `LT#`

#### Scenario: TIME_OF_DAY value with a long prefix on S7
- **GIVEN** the parameter `START` of type `TIME_OF_DAY` in the draft version 3 of `R-100` on the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `START` with the form text `TIME_OF_DAY#06:00:00`
- **THEN** the system stores the same value as for the form text `TOD#06:00:00`

#### Scenario: Long prefix in lower case
- **GIVEN** the parameter `DWELL` of type `LTIME` in the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DWELL` with the form text `ltime#1us`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Limit with a long prefix
- **GIVEN** the parameter `CYCLE` of type `TIME` in the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer runs `ReplaceLimits` on `CYCLE` with the `min` value `TIME#1s`
- **THEN** the system stores the `min` value with the same count as `T#1s`

#### Scenario: No long prefix for S5TIME
- **GIVEN** the parameter `DELAY` of type `S5TIME` in the draft version 3 of `R-100` on `M5`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `DELAY` with the form text `S5TIME#1s`
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Order of array dimensions in a JSON value
The first dimension of an array type SHALL be the outer level of its JSON value. The last index SHALL change fastest (R13, R38, ADR-0209).

#### Scenario: Two rows of three elements
- **GIVEN** the parameter `GRID` of type `ARRAY[1..2,1..3] OF INT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `GRID` with the JSON value `[[1,2,3],[4,5,6]]`
- **THEN** the system stores the value
- **AND** the leaf `GRID[2,1]` holds `4`

#### Scenario: Three rows of two elements
- **GIVEN** the parameter `GRID` of type `ARRAY[1..2,1..3] OF INT` in the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `GRID` with the JSON value `[[1,2],[3,4],[5,6]]`
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: No NaN and no infinity in a REAL or LREAL leaf
A `REAL` or `LREAL` leaf SHALL reject a value text that names NaN or an infinity, with `E-RCP-005` (R11, R12, R38).

#### Scenario: NaN for a REAL leaf
- **GIVEN** the parameter `RATIO` of type `REAL` in the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `RATIO` with the JSON string `"NaN"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: Infinity for an LREAL leaf
- **GIVEN** the parameter `GAIN` of type `LREAL` in the draft version 3 of `R-100` on `M8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `GAIN` with the JSON string `"-Infinity"`
- **THEN** the system rejects the command with `E-RCP-005`

### Requirement: Last Latin-1 character of a STRING value
On a `Latin1` machine, `U+00FF` SHALL be the last permitted character of a `STRING` value. `U+0100` SHALL give `E-RCP-005` (R11, R12, R38, ADR-0137).

#### Scenario: Last Latin-1 character
- **GIVEN** the parameter `LABEL` of type `STRING(4)` in the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"ÿ"`
- **THEN** the system stores the value

#### Scenario: First character after Latin-1
- **GIVEN** the parameter `LABEL` of type `STRING(4)` in the draft version 3 of `R-100` on `M8` with the encoding `Latin1`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"Ā"`
- **THEN** the system rejects the command with `E-RCP-005`

#### Scenario: First character after Latin-1 on a Utf8 machine
- **GIVEN** the parameter `LABEL` of type `STRING(4)` in the draft version 3 of `R-100` on `M9` with the encoding `Utf8`
- **WHEN** a ProcessEngineer runs `SetParameterValue` on `LABEL` with the JSON string `"Ā"`, which has 2 UTF-8 bytes
- **THEN** the system stores the value `"Ā"`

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

### Requirement: Recipe needs a live machine of the sent id
The system SHALL create a recipe only on a live machine. `CreateRecipe` SHALL lock the machine of the sent machine id and SHALL require it live under that lock. The system SHALL reject an unknown machine id with `E-PLT-019` and an archived machine with `E-PLT-010` (R02, R29, A14, A32).

#### Scenario: Machine id not found
- **GIVEN** no machine with the id that the request names
- **WHEN** a ProcessEngineer runs `CreateRecipe` with that machine id
- **THEN** the system rejects the command with `E-PLT-019`
- **AND** the system creates no recipe

#### Scenario: Archived machine
- **GIVEN** the archived machine `M3`
- **WHEN** a ProcessEngineer runs `CreateRecipe` with the machine id of `M3`
- **THEN** the system rejects the command with `E-PLT-010` for the code `M3`
- **AND** the system creates no recipe

#### Scenario: Old machine id after a reuse of the code
- **GIVEN** a form of a new recipe that the server rendered before an archive of the machine `M1`
- **AND** a second user archived the old `M1` and created a new `M1`
- **WHEN** a ProcessEngineer sends the form with the machine id of the old `M1`
- **THEN** the system rejects the command with `E-PLT-010` for the code `M1`
- **AND** the new `M1` gets no recipe, and the audit log gets no entry
