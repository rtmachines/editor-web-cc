# plant-model Specification

## Purpose
The plant model describes the machines of one production line, their unit trees, their PLC platforms, and the PLC data types that recipe parameters use.

## Requirements

### Requirement: Machine code
The system SHALL identify a machine by a machine code from `M1` to `M9999999`. A machine code SHALL be unique among the live machines (R05, A32, I11).

#### Scenario: Code of a live machine
- **GIVEN** the live machine `M12`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M12`
- **THEN** the system rejects the command with `E-PLT-001`
- **AND** the system creates no machine and no unit

#### Scenario: Code of an archived machine
- **GIVEN** the archived machine `M12` and no live machine `M12`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M12`
- **THEN** the system creates a new live machine `M12`

### Requirement: Machine with one PLC platform and a first unit
The system SHALL create a machine with exactly one PLC platform and with the main unit `U1` in one transaction. The PLC platform SHALL be `CodesysIec`, `TwinCat3`, `S7_1200`, `S7_1500`, or `S7_300`. A machine on `S7_300`, `S7_1200`, or `S7_1500` SHALL get its data block number in the same transaction (R06, R15, A48).

#### Scenario: Create a machine
- **GIVEN** no live machine `M7`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M7`, the platform `S7_300`, the data block number `10`, and the main unit name `Infeed`
- **THEN** the system creates the machine `M7` with the platform `S7_300` and the data block number `10`
- **AND** the system creates the unit `U1` with the name `Infeed`
- **AND** the audit log holds the actions `MachineCreated` and `UnitAdded`

### Requirement: Frozen PLC platform
The system SHALL NOT change the PLC platform of a machine that has a recipe. A new controller SHALL be a new machine (R15, A32, I21).

#### Scenario: Platform change after the first recipe
- **GIVEN** the machine `M12` with the platform `S7_300` and one recipe
- **WHEN** an `UPDATE` statement as the table owner `recipe_migrator` changes the platform of `M12` to `S7_1500`
- **THEN** the database rejects the statement with `E-PLT-030`

### Requirement: Rename of a live machine
The system SHALL rename a machine only while the machine is live (A14).

#### Scenario: Rename an archived machine
- **GIVEN** the archived machine `M3`
- **WHEN** a ProcessEngineer runs `RenameMachine` on `M3`
- **THEN** the system rejects the command with `E-PLT-010`
- **AND** the name of `M3` does not change

### Requirement: Archive of a machine
The system SHALL archive a machine only when no recipe of the machine has a live draft. The machine SHALL also have no load request in the effective state `claimed` or `unknown`. Such a request SHALL give `409 E-LNK-003`. The recipes of an archived machine SHALL stay readable and exportable (R05, A14, A55).

#### Scenario: Machine with a live draft
- **GIVEN** the machine `M12` and its recipe `R-100` with a live draft
- **WHEN** a ProcessEngineer runs `ArchiveMachine` on `M12`
- **THEN** the system rejects the command with `E-PLT-011`
- **AND** `M12` stays live

#### Scenario: Machine without a live draft
- **GIVEN** the machine `M12` and its recipe `R-100` with an approved version and no draft
- **WHEN** a ProcessEngineer runs `ArchiveMachine` on `M12`
- **THEN** the system sets the archive time of `M12`
- **AND** the recipe `R-100` and its versions stay readable
- **AND** the audit log holds the action `MachineArchived`

#### Scenario: Machine with a claimed request
- **GIVEN** the machine `M12` without a live draft and a load request of `M12` in the state `claimed`
- **WHEN** a ProcessEngineer runs `ArchiveMachine` on `M12`
- **THEN** the system rejects the command with `E-LNK-003`
- **AND** `M12` stays live

#### Scenario: Machine with an unknown request
- **GIVEN** the machine `M12` without a live draft and a load request of `M12` in the stored state `claimed` after its result deadline
- **WHEN** a ProcessEngineer runs `ArchiveMachine` on `M12`
- **THEN** the system rejects the command with `E-LNK-003`
- **AND** `M12` stays live

### Requirement: Unit path
The system SHALL accept a unit path `U<s1>[.<s2>[.<s3>[.<s4>[.<s5>]]]]` with 1 to 5 segments. Each segment SHALL be a number from 1 to 64 (R06, R07, R38, A6, A30, I9).

#### Scenario: Sixth level
- **GIVEN** the machine `M12` with the live unit `U1.2.4.5.6`
- **WHEN** a ProcessEngineer runs `AddUnit` with the parent path `U1.2.4.5.6` and the segment `1`
- **THEN** the system rejects the command with `E-PLT-002`
- **AND** the system creates no unit

#### Scenario: Segment outside 1 to 64
- **GIVEN** the machine `M12` with the live unit `U1`
- **WHEN** a ProcessEngineer runs `AddUnit` with the parent path `U1` and the segment `65`
- **THEN** the system rejects the command with `E-PLT-017`

### Requirement: Live parent unit
The system SHALL add a unit only on a live machine. A unit below the main level SHALL have a live parent unit in the same machine (R07, A14, I10).

#### Scenario: Parent does not exist
- **GIVEN** the machine `M12` with the unit `U1` and no unit `U1.3`
- **WHEN** a ProcessEngineer runs `AddUnit` with the parent path `U1.3` and the segment `2`
- **THEN** the system rejects the command with `E-PLT-003`

#### Scenario: Archived parent
- **GIVEN** the machine `M12` with the archived unit `U1.2`
- **WHEN** a ProcessEngineer runs `AddUnit` with the parent path `U1.2` and the segment `1`
- **THEN** the system rejects the command with `E-PLT-009`

#### Scenario: Archived machine
- **GIVEN** the archived machine `M3`
- **WHEN** a ProcessEngineer runs `AddUnit` on `M3` with an empty parent path and the segment `2`
- **THEN** the system rejects the command with `E-PLT-010`

### Requirement: Unique unit path in a machine
The system SHALL keep each unit path unique inside one machine (R06).

#### Scenario: Duplicate unit path
- **GIVEN** the machine `M12` with the units `U1` and `U1.2`
- **WHEN** a ProcessEngineer runs `AddUnit` with the parent path `U1` and the segment `2`
- **THEN** the system rejects the command with `E-PLT-004`

### Requirement: Rename of a live unit
The system SHALL rename a unit only while the unit is live (R06, A14).

#### Scenario: Rename an archived unit
- **GIVEN** the machine `M12` with the archived unit `U1.2`
- **WHEN** a ProcessEngineer runs `RenameUnit` on `U1.2`
- **THEN** the system rejects the command with `E-PLT-009`

### Requirement: Archive of a unit and its descendants
The system SHALL archive a unit and all its descendants in one transaction. The system SHALL NOT delete a unit (R06, R29, A14).

#### Scenario: Archive a unit with a child
- **GIVEN** the machine `M12` with the units `U1`, `U1.2`, and `U1.2.1`
- **AND** no parameter on `U1.2` or `U1.2.1`
- **WHEN** a ProcessEngineer runs `ArchiveUnit` on `U1.2`
- **THEN** the system sets the archive time of `U1.2` and `U1.2.1`
- **AND** the audit log holds one action `UnitArchived` for each of the two units

### Requirement: Archive of a unit in use
The system SHALL NOT archive a unit while a live draft or an approved version has a parameter on the unit or on a descendant. The command SHALL then archive no unit (R06, R29, I19).

#### Scenario: Unit in a live draft
- **GIVEN** the units `U1.2` and `U1.2.1` of the machine `M12`
- **AND** a live draft of the recipe `R-100` with a parameter on `U1.2.1`
- **WHEN** a ProcessEngineer runs `ArchiveUnit` on `U1.2`
- **THEN** the system rejects the command with `E-PLT-012`
- **AND** `U1.2` and `U1.2.1` stay live

#### Scenario: Unit in an approved version
- **GIVEN** the approved version of the recipe `R-100` with a parameter on the unit `U1.2` of `M12`
- **WHEN** a ProcessEngineer runs `ArchiveUnit` on `U1.2`
- **THEN** the system rejects the command with `E-PLT-014`

### Requirement: Last main unit
The system SHALL keep at least one live main unit in every live machine (R06).

#### Scenario: Archive the last main unit
- **GIVEN** the machine `M12` with `U1` as its only live main unit
- **WHEN** a ProcessEngineer runs `ArchiveUnit` on `U1`
- **THEN** the system rejects the command with `E-PLT-008`

### Requirement: Primitive type catalog
The system SHALL provide the primitive types of the matrix in `data-model.md` section 7 for each PLC platform. The system SHALL NOT support `ENUM`, subrange, or alias types (R11, R12, A3, A39).

#### Scenario: Primitive type from the catalog
- **GIVEN** the machine `M12` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `INT`
- **THEN** the system uses the global primitive `INT` of the catalog
- **AND** the system creates no type

### Requirement: Type on the platform of the machine
Every type that a parameter or a struct member uses SHALL exist on the PLC platform of the machine. A type text that a command writes SHALL also follow the rule of ADR-0148. On `S7_1200` and `S7_1500`, the element of an array is not an array. A stored type SHALL keep the earlier rule set of ADR-0120, so a stored array of an array stays valid (R11, R12, I6, ADR-0148).

#### Scenario: Parameter type not on the platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `WSTRING(10)` on a draft of a recipe of `M3`
- **THEN** the system rejects the command with `E-PLT-013`

#### Scenario: Member type not on the platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Label` with a member of the type `WSTRING(10)`
- **THEN** the system rejects the command with `E-PLT-006`

#### Scenario: Database backstop
- **GIVEN** a draft of a recipe of the machine `M3` with the platform `S7_300`
- **WHEN** an `INSERT` statement adds a parameter with a type that does not exist on `S7_300`
- **THEN** the database rejects the statement with `E-PLT-031`

#### Scenario: Type of another machine
- **GIVEN** the machines `M3` and `M4` with the platform `S7_300`
- **AND** the type `STRING(20)` of `M4` and a draft of a recipe of `M3`
- **WHEN** an `INSERT` statement adds a parameter of the type `STRING(20)` of `M4` to the draft of `M3`
- **THEN** the database rejects the statement with `E-PLT-032`

### Requirement: Type expression
The system SHALL accept a type in a request only as a type expression of `domain-model.md` section 2.1. An array SHALL have 1 to 3 dimensions (R13, R38, A38).

#### Scenario: Array with four dimensions
- **GIVEN** the machine `M12` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `ARRAY[1..2,1..2,1..2,1..2] OF INT`
- **THEN** the system rejects the command with `E-PLT-013`

#### Scenario: Unknown struct revision
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revisions 1 to 3
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `ST_Zone@9`
- **THEN** the system rejects the command with `E-PLT-013`

### Requirement: Derived types on demand
The system SHALL create a `STRING(n)`, `WSTRING(n)`, or array type of a machine at its first use. After that, the system SHALL use the existing type. A new derived type SHALL exist only on the platform of its machine (R13, I6).

#### Scenario: First use of a sized string
- **GIVEN** the machine `M12` with the platform `TwinCat3` and no type `STRING(20)`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `STRING(20)`
- **THEN** the system creates the type `STRING(20)` for `M12` with the platform `TwinCat3` only
- **AND** the audit log holds the action `DerivedTypeCreated`

#### Scenario: Second use of a sized string
- **GIVEN** the machine `M12` with the type `STRING(20)`
- **WHEN** a ProcessEngineer runs `AddParameter` for a second parameter with the type `STRING(20)`
- **THEN** the system uses the existing type `STRING(20)`
- **AND** the system writes no action `DerivedTypeCreated`

### Requirement: Size limits of a type
The system SHALL reject a type with more than 16 384 leaves or more than 32 levels. The system SHALL reject a struct with more than 1024 members. `DefineUdt` and `EnsureDerivedType` SHALL reject a type with a leaf path longer than `budget.leaf_path_bytes` (128 bytes) with `E-PLT-018`. A stored type with a longer leaf path SHALL stay readable (R13, A26, ADR-0211).

#### Scenario: Array above the size limit
- **GIVEN** the machine `M12` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `ARRAY[1..20000] OF INT`
- **THEN** the system rejects the command with `E-PLT-018`
- **AND** the system creates no type

#### Scenario: Struct above the size limit
- **GIVEN** the machine `M12`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Big` with 1025 members
- **THEN** the system rejects the command with `E-PLT-018`

#### Scenario: Leaf path above the length limit
- **GIVEN** the machine `M12` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Deep` with a member path whose longest leaf path has 129 bytes
- **THEN** the system rejects the command with `E-PLT-018`
- **AND** the system creates no type

#### Scenario: Leaf path at the length limit
- **GIVEN** the machine `M12` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Deep` with a member path whose longest leaf path has 128 bytes
- **THEN** the system creates `ST_Deep@1`

#### Scenario: Stored type with a longer leaf path
- **GIVEN** the stored struct `ST_Old@1` with a leaf path of 200 bytes from before ADR-0211, used by the parameter `OLD` of the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer opens the parameter `OLD`
- **THEN** the system shows the value of `OLD`

### Requirement: Struct definition
The system SHALL create a struct only with at least one member. A new struct SHALL NOT use the name of an existing struct of the same machine. The compare of the two names SHALL ignore the case of the letters (R13, I22, ADR-0143).

#### Scenario: Struct without members
- **GIVEN** the machine `M12`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Empty` with no member
- **THEN** the system rejects the command with `E-PLT-016`

#### Scenario: Name of an existing struct
- **GIVEN** the machine `M12` with the struct `ST_Zone`
- **WHEN** a ProcessEngineer runs `DefineUdt` for a new struct with the name `ST_Zone`
- **THEN** the system rejects the command with `E-PLT-015`

#### Scenario: Name of an existing struct in another case
- **GIVEN** the machine `M12` with the struct `ST_Zone`
- **WHEN** a ProcessEngineer runs `DefineUdt` for a new struct with the name `st_zone`
- **THEN** the system rejects the command with `E-PLT-015`
- **AND** the system creates no type

#### Scenario: Two names in two cases at one time
- **GIVEN** the machine `M12` with no struct `ST_Zone`
- **WHEN** two ProcessEngineers run `DefineUdt` for the new structs `ST_Zone` and `st_zone` at one time
- **THEN** one command creates its struct
- **AND** the other command fails with `E-PLT-015`

#### Scenario: Struct row in another case in the database
- **GIVEN** the stored struct `ST_Zone@1` of the machine `M12`
- **WHEN** an `INSERT` statement as `recipe_app` adds the struct row `st_zone` with the revision 1 on `M12`
- **THEN** the database rejects the statement on the unique index `plc_type_struct_name_ci_unique`

#### Scenario: One name on two machines
- **GIVEN** the machine `M12` with the struct `ST_Zone` and the machine `M7` with no struct
- **WHEN** a ProcessEngineer runs `DefineUdt` on `M7` for a new struct with the name `st_zone`
- **THEN** the system creates `st_zone@1` on `M7`

#### Scenario: Struct row without a member at commit
- **GIVEN** a transaction that inserts the struct row `ST_Empty` and no member row
- **WHEN** the transaction commits
- **THEN** the database rejects the commit with `E-PLT-036`

### Requirement: Struct revision
A change of a struct SHALL create a new revision with the next revision number. A parameter that uses the old revision SHALL keep it (R19, A29, I22).

`DefineUdt` in the mode `Revision` SHALL refuse members equal to the members of the latest revision with `E-PLT-052`. The command SHALL then write nothing (R06, R07, R19, A29, ADR-0159).

#### Scenario: New revision
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revision 2
- **AND** a draft with a parameter of the type `ST_Zone@2`
- **WHEN** a ProcessEngineer runs `DefineUdt` for a new revision of `ST_Zone`
- **THEN** the system creates the revision 3 of `ST_Zone`, which supersedes the revision 2
- **AND** the parameter keeps the type `ST_Zone@2`
- **AND** the system marks the parameter as outdated
- **AND** the audit log holds the action `UdtDefined`

#### Scenario: Unchanged revision
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revision 2
- **WHEN** a ProcessEngineer runs `DefineUdt` for a new revision of `ST_Zone` with the members of `ST_Zone@2` in the same order
- **THEN** the system rejects the command with `E-PLT-052`
- **AND** the system creates no type row and no derived type
- **AND** the system writes no audit entry

### Requirement: Equality of member lists of a revision
Two member lists SHALL be equal when they have the same count and the same member name and type at each position. The name comparison SHALL use the exact letter case (R19, A29, ADR-0159).

#### Scenario: Changed letter case of a member name
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revision 2 with the member `temp_max`
- **WHEN** a ProcessEngineer runs `DefineUdt` for a new revision of `ST_Zone` with the members of `ST_Zone@2` and the name `Temp_Max` in place of `temp_max`
- **THEN** the system creates the revision 3 of `ST_Zone`

### Requirement: Struct without a cycle
A struct SHALL NOT contain itself, directly or through its members. Two revisions of one struct SHALL count as one type for this rule (R13, I8, ADR-0038).

#### Scenario: Circular member
- **GIVEN** the machine `M12`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Loop` with a member whose type tree contains `ST_Loop`
- **THEN** the system rejects the command with `E-PLT-005`
- **AND** the system creates no type

#### Scenario: Earlier revision of the same struct
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revisions 1 and 2
- **WHEN** a ProcessEngineer runs `DefineUdt` for a new revision of `ST_Zone` with a member of the type `ST_Zone@1`
- **THEN** the system rejects the command with `E-PLT-005` for `ST_Zone`
- **AND** the system creates no type

#### Scenario: One struct on two paths
- **GIVEN** the machine `M12` with the struct `ST_Zone@2`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Pair` with the members `a` and `b`, both of the type `ST_Zone@2`
- **THEN** the system creates `ST_Pair@1`

### Requirement: Immutable type rows
The system SHALL NOT change a stored type or the members of a stored type. A member insert SHALL pass only in the transaction that inserted its struct row. The trigger SHALL compare the transaction of the struct row with the current transaction, and its `created_at` with the start time of that transaction. A member insert without a visible struct row SHALL fail (R13, I22, ADR-0212).

#### Scenario: Change of a stored type
- **GIVEN** the stored struct `ST_Zone@2`
- **WHEN** an `UPDATE` statement as the table owner `recipe_migrator` changes the row of `ST_Zone@2`
- **THEN** the database rejects the statement with `E-PLT-033`

#### Scenario: New member of a stored type
- **GIVEN** the stored struct `ST_Zone@2`
- **WHEN** an `INSERT` statement adds a member to `ST_Zone@2`
- **THEN** the database rejects the statement with `E-PLT-034`

#### Scenario: Member of a primitive type
- **GIVEN** the primitive type `INT` of the catalog
- **WHEN** an `INSERT` statement adds a member to `INT`
- **THEN** the database rejects the statement with `E-PLT-035`

#### Scenario: Member from a second transaction with the same start time
- **GIVEN** the committed struct `ST_Zone@2` and an open transaction B
- **AND** a superuser sets `created_at` of `ST_Zone@2` to the `now()` of B and commits
- **WHEN** B inserts a member of `ST_Zone@2`
- **THEN** the database rejects the statement with `E-PLT-034`

#### Scenario: Member without a visible struct row
- **GIVEN** a struct identifier that no row of `plc_type` visible to the transaction holds
- **WHEN** an `INSERT` statement adds a member with that struct identifier
- **THEN** the database rejects the statement with `E-PLT-035`

#### Scenario: Member in the transaction of the struct
- **GIVEN** a transaction that inserts the struct `ST_New@1`
- **WHEN** the same transaction inserts the members of `ST_New@1`
- **THEN** the database accepts the members

### Requirement: Frozen machine code and unit path
The system SHALL NOT change a machine code while a version that is not a draft uses it. The same rule SHALL apply to the path and the machine of a unit (R05, R07, I23).

#### Scenario: Machine code in an approved version
- **GIVEN** the machine `M12` and an approved version of a recipe of `M12`
- **WHEN** an `UPDATE` statement as the table owner `recipe_migrator` changes the code of `M12`
- **THEN** the database rejects the statement with `E-PLT-037`

#### Scenario: Unit path in an approved version
- **GIVEN** the unit `U1.2` of `M12` and an approved version with a parameter on `U1.2`
- **WHEN** an `UPDATE` statement as the table owner `recipe_migrator` changes the path of `U1.2`
- **THEN** the database rejects the statement with `E-PLT-038`

### Requirement: String length per platform
The length of a `STRING(n)` or a `WSTRING(n)` SHALL be inside the range of the `StringLength` table of `domain-model.md` section 2.1 for the platform of the machine. On `CodesysIec` and `TwinCat3`, the range SHALL stay 1 to 255, also when the controller accepts a longer string. A `STRING` or a `WSTRING` without a length SHALL mean the seed type of that platform (R11, R12, R13).
#### Scenario: STRING length above the S7 range
- **GIVEN** the machine `M12` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `STRING(255)`
- **THEN** the system rejects the command with `E-PLT-013`
- **AND** the system creates no type

#### Scenario: STRING length inside the TwinCat3 range
- **GIVEN** the machine `M7` with the platform `TwinCat3` and no type `STRING(255)`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `STRING(255)`
- **THEN** the system creates the type `STRING(255)` for `M7`

#### Scenario: WSTRING length above the TwinCat3 range
- **GIVEN** the machine `M7` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `WSTRING(256)`
- **THEN** the system rejects the command with `E-PLT-013`

#### Scenario: STRING without a length
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `STRING`
- **THEN** the system uses the seed type `STRING(254)` of `S7_300`
- **AND** the system writes no action `DerivedTypeCreated`

#### Scenario: STRING length above the CodesysIec range
- **GIVEN** the machine `M12` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `STRING(256)`
- **THEN** the system rejects the command with `E-PLT-013`
- **AND** the system creates no type

#### Scenario: WSTRING length inside the CodesysIec range
- **GIVEN** the machine `M12` with the platform `CodesysIec` and no type `WSTRING(255)`
- **WHEN** a ProcessEngineer runs `AddParameter` with the type `WSTRING(255)`
- **THEN** the system creates the type `WSTRING(255)` for `M12`

### Requirement: Unique member names of a struct
The system SHALL reject a struct with two members of the same name. The compare of two member names SHALL ignore the case of the letters (R13, I22, ADR-0143).

#### Scenario: Two members with one name
- **GIVEN** the machine `M12`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Pair` with the members `a` of type `INT` and `a` of type `REAL`
- **THEN** the system rejects the command with `E-PLT-021`
- **AND** the system creates no type

#### Scenario: Two member names in two cases
- **GIVEN** the machine `M12`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Drive` with the members `speed` of type `INT` and `Speed` of type `REAL`
- **THEN** the system rejects the command with `E-PLT-021` for the member `Speed`
- **AND** the system creates no type

#### Scenario: Member rows in two cases in the database
- **GIVEN** a transaction that inserts the struct row `ST_Drive` on the machine `M12`
- **WHEN** an `INSERT` statement as `recipe_app` adds the members `speed` and `Speed` to `ST_Drive`
- **THEN** the database rejects the statement on the unique index `plc_type_member_name_ci_unique`

### Requirement: Order of the derived type locks
A command that can insert a type row SHALL take the advisory locks of derived types in the ascending order of their key values. It SHALL take each key value once. The command SHALL take every lock that its type expressions need before its first insert of a type row. `EnsureDerivedType` SHALL take no lock of its own (R29, R31, ADR-0144).

#### Scenario: Array of sized strings in a new parameter
- **GIVEN** the machine `M12` with the platform `TwinCat3` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..4] OF STRING(16)`
- **THEN** the command takes the locks `STRING` and `ARRAY` of `M12` in the ascending order of their key values
- **AND** the command takes both locks before it inserts the type `STRING(16)`

#### Scenario: Struct with an array member
- **GIVEN** the machine `M12` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Zone` with the member `temps` of type `ARRAY[1..2] OF REAL`
- **THEN** the command takes the locks `ST_Zone` and `ARRAY` of `M12` in the ascending order of their key values
- **AND** the command takes both locks before it inserts a type row

#### Scenario: Seed string without a length
- **GIVEN** the machine `M12` with the platform `TwinCat3` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `STRING`
- **THEN** the command uses the seed row `STRING(80)`
- **AND** the command takes no advisory lock of derived types

#### Scenario: Stored struct ARRAY next to an array of sized strings
- **GIVEN** the machine `M12` with the stored struct `ARRAY@1` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `DefineUdt` for a new revision of `ARRAY` with a member of type `STRING(5)`
- **AND** another ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..2] OF STRING(5)` at the same time
- **THEN** both commands take the locks of `M12` in one order
- **AND** no command fails with `40P01`
- **AND** `DefineUdt` fails with `E-PLT-013` and the reason "reserved name", because `ARRAY` is a reserved name

#### Scenario: Two key texts with one key value
- **GIVEN** two key texts of the machine `M12` with one key value
- **WHEN** a command needs the keys of both texts
- **THEN** the command takes one lock for that key value

### Requirement: Archive of an archived unit
The system SHALL reject `ArchiveUnit` with `E-PLT-009` when the unit is already archived. The command SHALL then change no unit and write no audit entry (R06, R29).

#### Scenario: Unit archived before
- **GIVEN** the machine `M12` with the archived unit `U1.2`
- **WHEN** a ProcessEngineer runs `ArchiveUnit` on `U1.2`
- **THEN** the system rejects the command with `E-PLT-009`
- **AND** the archive time of `U1.2` does not change

### Requirement: Stable identifiers of the seed types
Each primitive row of the matrix in `data-model.md` section 7 SHALL have one identifier that never changes. A second run of the migrator SHALL NOT add, change, or delete a seed row (R11, R12, A3).

#### Scenario: Seed rows after the first migration
- **GIVEN** the database `recipe` after the first run of `recipe-server migrate`
- **WHEN** a user reads the global primitive rows
- **THEN** the system has 31 global primitive rows: one row for each other type of the matrix, and two rows each for `STRING` and `WSTRING`
- **AND** each row has the identifier of the seed file

#### Scenario: Second run of the migrator
- **GIVEN** the database `recipe` with the seed rows
- **WHEN** the operator runs `recipe-server migrate` again
- **THEN** the seed rows keep their identifiers
- **AND** the number of global primitive rows stays the same

### Requirement: Machine list
The query `ListMachines` SHALL return the live machines in the order of the code number, `page.machines` rows per page. A search text SHALL match a part of the code or of the name, with no difference between upper and lower case. With `show_archived`, the list SHALL also hold the archived machines, each with its identifier (R05, R24, A32).

#### Scenario: Order of the code number
- **GIVEN** the live machines `M10`, `M2`, and `M1`
- **WHEN** the Operator `mhoffman` runs `ListMachines` with no search text
- **THEN** the list holds `M1`, `M2`, and `M10` in this order

#### Scenario: Search text with another case
- **GIVEN** the live machine `M4` with the name `Piec hartowniczy` and the live machine `M5` with the name `Prasa`
- **WHEN** a ProcessEngineer runs `ListMachines` with the search text `PIEC`
- **THEN** the list holds `M4` and not `M5`

#### Scenario: Archived machine
- **GIVEN** the archived machine `M12` and the live machine `M12` that replaces it
- **WHEN** a ProcessEngineer runs `ListMachines` with `show_archived`
- **THEN** the list holds both machines `M12`
- **AND** the row of the archived machine holds its identifier and its archive time

#### Scenario: Second page
- **GIVEN** 101 live machines and `page.machines` set to 100
- **WHEN** a ProcessEngineer runs `ListMachines` for the second page
- **THEN** the list holds one machine and no next page

#### Scenario: Page after the end
- **GIVEN** 3 live machines and `page.machines` set to 100
- **WHEN** a ProcessEngineer runs `ListMachines` for the third page
- **THEN** the list holds no machine and no next page

### Requirement: Archive message
The query `ListMachines` SHALL carry a machine code as an archive message only when an archived machine has that code and no live machine has it. The query `GetMachine` SHALL carry a unit path as an archive message only when the machine holds that unit archived (R05, R06, R39).

#### Scenario: Message of an archived machine
- **GIVEN** the archived machine `M7` and no live machine `M7`
- **WHEN** a ProcessEngineer runs `ListMachines` with the archive message `M7`
- **THEN** the result carries the archive message `M7`

#### Scenario: Code of a live machine
- **GIVEN** the live machine `M7`
- **WHEN** a ProcessEngineer runs `ListMachines` with the archive message `M7`
- **THEN** the result carries no archive message

#### Scenario: Path of a live unit
- **GIVEN** the live machine `M7` with the live unit `U1.2`
- **WHEN** a ProcessEngineer runs `GetMachine` for `M7` with the archive message `U1.2`
- **THEN** the result carries no archive message

### Requirement: Unit tree of a machine
The queries `GetMachine` and `GetUnitTree` SHALL return the machine with the units of its tree. For a live machine, the tree SHALL hold the live units. For an archived machine that `GetMachine` finds by its identifier, the tree SHALL hold every unit of the machine (R06, R07, A30, A32).

#### Scenario: Tree of five levels
- **GIVEN** the live machine `M7` with the live units `U1`, `U1.2`, `U1.2.4`, `U1.2.4.5`, and `U1.2.4.5.6`
- **WHEN** the Operator `mhoffman` runs `GetUnitTree` for `M7`
- **THEN** the tree holds the five units, each under its parent

#### Scenario: Archived unit of a live machine
- **GIVEN** the live machine `M7` with the live unit `U1` and the archived unit `U2`
- **WHEN** a ProcessEngineer runs `GetMachine` for the code `M7`
- **THEN** the tree holds `U1` and not `U2`

#### Scenario: Archived machine by identifier
- **GIVEN** the archived machine `M12` with the unit `U1` and the archived unit `U2`
- **WHEN** a ProcessEngineer runs `GetMachine` with the identifier of the archived `M12`
- **THEN** the tree holds `U1` and `U2`
- **AND** `U2` carries its archive time

#### Scenario: Unknown machine code
- **GIVEN** no live machine `M99`
- **WHEN** a ProcessEngineer runs `GetUnitTree` for `M99`
- **THEN** the system rejects the query with `E-WEB-005`

### Requirement: Proposal of a new unit
The query `GetUnitForm` SHALL offer as a parent each live unit of depth 1 to 4. It SHALL propose the lowest segment from 1 to 64 that no unit under the parent uses, live or archived. A parent that is not a live unit SHALL give `E-WEB-005`. A live parent of depth 5 SHALL give `E-PLT-002` (R06, R07, A30).

#### Scenario: Segment after an archived unit
- **GIVEN** the live machine `M7` with the live unit `U1.1` and the archived unit `U1.2`
- **WHEN** a ProcessEngineer runs `GetUnitForm` for `M7` with the parent `U1`
- **THEN** the form proposes the segment `3`

#### Scenario: All segments in use
- **GIVEN** the live machine `M7` with 64 units under `U1`
- **WHEN** a ProcessEngineer runs `GetUnitForm` for `M7` with the parent `U1`
- **THEN** the form proposes no segment

#### Scenario: Parent of depth 5
- **GIVEN** the live machine `M7` with the live unit `U1.2.4.5.6`
- **WHEN** a ProcessEngineer runs `GetUnitForm` for `M7` with the parent `U1.2.4.5.6`
- **THEN** the system rejects the query with `E-PLT-002`

#### Scenario: List of parents
- **GIVEN** the live machine `M7` with the live unit `U1.2.4.5.6`
- **WHEN** a ProcessEngineer runs `GetUnitForm` for `M7`
- **THEN** the list of parents does not hold `U1.2.4.5.6`

#### Scenario: Form without the permission
- **GIVEN** the live machine `M7`
- **WHEN** the Operator `mhoffman` runs `GetUnitForm` for `M7`
- **THEN** the system rejects the query with `E-WEB-002`

### Requirement: Type list of a machine
The query `ListTypes` SHALL return one row per struct revision of the machine. The rows SHALL come in the byte order of the struct name. Inside one name, the latest revision SHALL come first and SHALL carry a mark (R13, R19).

#### Scenario: Two revisions of one struct
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revisions 1 and 2 and the struct `ST_Axis` in the revision 1
- **WHEN** the Operator `mhoffman` runs `ListTypes` for `M12`
- **THEN** the rows are `ST_Axis@1`, `ST_Zone@2`, and `ST_Zone@1` in this order
- **AND** the rows `ST_Axis@1` and `ST_Zone@2` carry the mark of the latest revision

### Requirement: Type tree of a revision
The query `GetTypeTree` SHALL return the resolved type tree of the latest revision of a struct, or of the revision that the request names. A struct or a revision that the machine does not hold SHALL give `E-WEB-005` (R13, R19).

#### Scenario: Earlier revision
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revisions 1 and 2
- **WHEN** the Operator `mhoffman` runs `GetTypeTree` for `ST_Zone` with the revision 1
- **THEN** the system returns the type tree of `ST_Zone@1`
- **AND** the result lists the revisions 2 and 1

#### Scenario: Unknown revision
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revision 2
- **WHEN** the Operator `mhoffman` runs `GetTypeTree` for `ST_Zone` with the revision 9
- **THEN** the system rejects the query with `E-WEB-005`

### Requirement: Form of a new revision
The query `GetUdtForm` with the name of a struct SHALL return the members of the latest revision of that struct. Each member SHALL carry its name and its type as a type expression that parses to the same type. The type proposals of that form SHALL hold no revision of that struct (R13, R19, ADR-0038).

#### Scenario: Members of the latest revision
- **GIVEN** the machine `M12` with the struct `ST_Zone@2` and its members `temp_max` of the type `REAL` and `names` of the type `ARRAY[1..4] OF STRING(16)`
- **WHEN** a ProcessEngineer runs `GetUdtForm` for `M12` with the name `ST_Zone`
- **THEN** the form holds `temp_max` with `REAL` and `names` with `ARRAY[1..4] OF STRING(16)` in this order

#### Scenario: Proposals without the revised struct
- **GIVEN** the machine `M12` with the struct `ST_Zone` in the revisions 1 and 2
- **WHEN** a ProcessEngineer runs `GetUdtForm` for `M12` with the name `ST_Zone`
- **THEN** the type proposals hold no revision of `ST_Zone`

#### Scenario: Unknown struct
- **GIVEN** the machine `M12` without the struct `ST_Axis`
- **WHEN** a ProcessEngineer runs `GetUdtForm` for `M12` with the name `ST_Axis`
- **THEN** the system rejects the query with `E-WEB-005`

### Requirement: Type usage
The query `GetTypeUsage` SHALL return each parameter whose type uses the struct revision, directly or through another type, once. It SHALL list the versions `Draft`, `Approved`, and `Retired` of the recipes that are not deleted, `page.type_usage` rows per page. A row SHALL name the recipe, the version, its state, the tag, the key of the parameter, and the type of the parameter (R19, A29).

#### Scenario: Use through another struct
- **GIVEN** the machine `M12` with the struct `ST_Line@1` that has a member of the type `ARRAY[1..4] OF ST_Zone@2`
- **AND** the draft version 3 of the recipe `R-100` with the parameter `LINE` of the type `ST_Line@1`
- **WHEN** the Operator `mhoffman` runs `GetTypeUsage` for `ST_Zone` with the revision 2
- **THEN** the list holds the row `R-100`, version 3, `Draft`, `LINE`, `ST_Line@1`
- **AND** the row holds the key of the parameter `LINE`

#### Scenario: Two members of one struct
- **GIVEN** the struct `ST_Pair@1` with the members `a` and `b`, both of the type `ST_Zone@2`
- **AND** the draft version 1 of the recipe `R-400` with the parameter `PAIR` of the type `ST_Pair@1`
- **WHEN** a ProcessEngineer runs `GetTypeUsage` for `ST_Zone` with the revision 2
- **THEN** the list holds one row for the parameter `PAIR`

#### Scenario: Deleted recipe and discarded draft
- **GIVEN** the deleted recipe `R-200` with a parameter of the type `ST_Zone@2`
- **AND** a discarded draft of the recipe `R-300` with a parameter of the type `ST_Zone@2`
- **WHEN** a ProcessEngineer runs `GetTypeUsage` for `ST_Zone` with the revision 2
- **THEN** the list holds no row of `R-200` and no row of the discarded draft

#### Scenario: Revision without use
- **GIVEN** the struct `ST_Zone@1` that no parameter uses
- **WHEN** a ProcessEngineer runs `GetTypeUsage` for `ST_Zone` with the revision 1
- **THEN** the list is empty

### Requirement: Reserved struct names
The system SHALL reject a new struct name that equals a reserved word of ADR-0143 in any case. The reserved words SHALL be the 182 keywords of ADR-0143 (d) and the 29 primitive names (R11, R12, R13, R38).

#### Scenario: Primitive name in another case
- **GIVEN** the machine `M12`
- **WHEN** a ProcessEngineer sends the form of a new struct with the name `Int` or `real`
- **THEN** the system rejects the form with `E-WEB-008` for the field `type_name`
- **AND** the system creates no type

#### Scenario: IEC keyword as a struct name
- **GIVEN** the machine `M12`
- **WHEN** a ProcessEngineer sends the form of a new struct with the name `ARRAY`, `OF`, `STRUCT`, or `end_struct`
- **THEN** the system rejects the form with `E-WEB-008` for the field `type_name`

#### Scenario: New revision of a stored struct with a reserved name
- **GIVEN** the machine `M12` with the struct `Int@1`, stored before ADR-0143
- **WHEN** a ProcessEngineer runs `DefineUdt` for a new revision of `Int`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"
- **AND** the system creates no type

#### Scenario: Keyword as a member name
- **GIVEN** the machine `M12`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Text` with the member `REAL` of type `INT`
- **THEN** the system creates `ST_Text@1`

### Requirement: Stored struct from before the identifier rules
The system SHALL read a stored struct whose name is a reserved word of ADR-0143. A stored parameter type SHALL keep such a struct. A type text that a command writes SHALL NOT name such a struct. The lookup of a struct SHALL use the exact stored spelling (R19, ADR-0120, ADR-0143).

#### Scenario: Stored struct with a primitive name
- **GIVEN** the machine `M12` with the struct `Int@1`, stored before ADR-0143
- **WHEN** a ProcessEngineer opens the page of the type `Int`
- **THEN** the system shows `Int@1` and its members

#### Scenario: Parameter of a stored struct with a primitive name
- **GIVEN** the draft version 3 of `R-100` on `M12` with the parameter `ZONE` of type `Int@1`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `ZONE` with the type `Int@1` and a new name
- **THEN** the system stores the new name
- **AND** `ZONE` keeps the type `Int@1`

#### Scenario: New parameter of a stored struct with a primitive name
- **GIVEN** the machine `M12` with the struct `Int@1`, stored before ADR-0143, and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `Int@1`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"
- **AND** the system adds no parameter

#### Scenario: Changed type to a stored struct with a primitive name
- **GIVEN** the draft version 3 of `R-100` on `M12` with the parameter `SPEED` of type `INT` and the stored struct `Int@1`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with the type `Int@1`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"
- **AND** `SPEED` keeps the type `INT`

#### Scenario: Struct reference in another case
- **GIVEN** the machine `M12` with the struct `ST_Zone@1` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `st_zone@1`
- **THEN** the system rejects the command with `E-PLT-013`

### Requirement: Lower subscript of stored array bounds
The database SHALL accept an array type row only when its two bound arrays start at the subscript 1 (R13, A38, ADR-0145).

#### Scenario: Lower bounds at the subscript 0
- **GIVEN** the function `dims_valid`
- **WHEN** a statement calls `dims_valid('[0:0]={5}', '{0}')` and `dims_valid('[0:0]={0}', '{65536}')`
- **THEN** both calls give `false`

#### Scenario: Upper bounds at the subscript 0
- **GIVEN** the function `dims_valid`
- **WHEN** a statement calls `dims_valid('{1}', '[0:0]={8}')`
- **THEN** the call gives `false`

#### Scenario: Insert of an array row at the subscript 0
- **GIVEN** the machine `M12` and the primitive type `INT`
- **WHEN** an `INSERT` statement adds an array row of `INT` on `M12` with the bounds `'[0:0]={5}'` and `'{0}'`
- **THEN** the database rejects the statement on the constraint `plc_type_array_shape`

#### Scenario: Bounds at the subscript 1
- **GIVEN** the function `dims_valid`
- **WHEN** a statement calls `dims_valid('{1}', '{8}')`
- **THEN** the call gives `true`

### Requirement: Check of the stored type rows before the new rules
The migration that adds the rules of ADR-0143 and ADR-0145 SHALL stop and change nothing when the stored rows break the new rules. An array row with another start subscript breaks the new rules. Two struct names or two member names that differ only in case also break them (R31, ADR-0143, ADR-0145).

#### Scenario: Stored struct names in two cases
- **GIVEN** the structs `st_zone@1` and `ST_Zone@1` of the machine `M12`, stored before ADR-0143
- **WHEN** the migrator applies the migration `0011`
- **THEN** the migration `0011` stops with a message that names the number of each kind of row
- **AND** the function `dims_valid` does not change
- **AND** the database holds neither `plc_type_struct_name_ci_unique` nor `plc_type_member_name_ci_unique`

#### Scenario: Stored rows that follow the new rules
- **GIVEN** stored type rows that follow the rules of ADR-0143 and ADR-0145
- **WHEN** the migrator applies the migration `0011`
- **THEN** the database holds the new `dims_valid` and the indexes `plc_type_struct_name_ci_unique` and `plc_type_member_name_ci_unique`

### Requirement: No array of an array on S7-1200 and S7-1500
On a machine with `S7_1200` or `S7_1500`, the system SHALL reject a written type text that holds an array as the element of an array. The type of `AddParameter`, a changed type of `UpdateParameterDefinition`, and a member type of `DefineUdt` are such texts. An array with two or three dimensions in one prefix SHALL stay valid (R12, R13, R38, A38, ADR-0148).

#### Scenario: Parameter of an array of an array
- **GIVEN** the machine `M5` with the platform `S7_1500` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..2] OF ARRAY[1..3] OF BYTE`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "the type does not exist on the platform of the machine"
- **AND** the system creates no type

#### Scenario: Stored array type in a new parameter
- **GIVEN** the machine `M5` with the platform `S7_1500` and the draft version 3 of `R-100`
- **AND** the array type `ARRAY[1..2] OF ARRAY[1..3] OF BYTE` of `M5`, stored before ADR-0148
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..2] OF ARRAY[1..3] OF BYTE`
- **THEN** the system rejects the command with `E-PLT-013`
- **AND** version 3 holds no new parameter

#### Scenario: Member of an array of an array
- **GIVEN** the machine `M6` with the platform `S7_1200`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Grid` with the member `cells` of type `ARRAY[1..3] OF ARRAY[1..3] OF BOOL`
- **THEN** the system rejects the command with `E-PLT-006` for the member `cells`
- **AND** the system creates no type

#### Scenario: New revision of a stored struct with an array of an array
- **GIVEN** the machine `M5` with the platform `S7_1500` and the struct `ST_Grid@1` with the member `cells` of type `ARRAY[1..2] OF ARRAY[1..3] OF BYTE`, stored before ADR-0148
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Grid` with the members of `ST_Grid@1` and the new member `mode` of type `BYTE`
- **THEN** the system rejects the command with `E-PLT-006` for the member `cells`
- **AND** the system creates no revision `ST_Grid@2`

#### Scenario: Changed type to an array of an array
- **GIVEN** the draft version 3 of `R-100` on `M5` with the parameter `SPEED` of type `INT`
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `SPEED` with the type `ARRAY[1..2] OF ARRAY[1..2] OF INT`
- **THEN** the system rejects the command with `E-PLT-013`
- **AND** `SPEED` keeps the type `INT`

#### Scenario: Array with two dimensions
- **GIVEN** the machine `M5` with the platform `S7_1500` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..2,1..3] OF BYTE`
- **THEN** the system adds the parameter

#### Scenario: Array of a struct with an array member
- **GIVEN** the machine `M5` with the struct `ST_Zone@1` and its member `ramps` of type `ARRAY[1..3] OF INT`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M5` with the type `ARRAY[1..2] OF ST_Zone@1`
- **THEN** the system adds the parameter

#### Scenario: Array of an array on TwinCAT 3
- **GIVEN** the machine `M12` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `AddParameter` on a draft of `M12` with the type `ARRAY[1..2] OF ARRAY[1..3] OF INT`
- **THEN** the system adds the parameter

### Requirement: Stored array of an array on S7-1200 and S7-1500
The system SHALL read a stored array type on `S7_1200` or `S7_1500` whose element is an array. A stored parameter type SHALL keep such a type while a command does not change the type. `RebindTypeRevision` SHALL keep the array levels of such a parameter type (R19, R31, ADR-0120, ADR-0148).

#### Scenario: Type page of a stored array of an array
- **GIVEN** the machine `M5` with the platform `S7_1500` and the struct `ST_Grid@1` with the member `cells` of type `ARRAY[1..2] OF ARRAY[1..3] OF BYTE`, stored before ADR-0148
- **WHEN** a ProcessEngineer opens the page of the type `ST_Grid`
- **THEN** the system shows `ST_Grid@1` and its member `cells`

#### Scenario: Parameter keeps a stored array of an array
- **GIVEN** the draft version 3 of `R-100` on `M5` with the parameter `CELLS` of type `ARRAY[1..2] OF ARRAY[1..3] OF BYTE`, stored before ADR-0148
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `CELLS` with the same type and a new name
- **THEN** the system stores the new name
- **AND** `CELLS` keeps its type

#### Scenario: Rebind of a stored array of an array
- **GIVEN** the draft version 3 of `R-100` on `M5` with the parameter `ZONES` of type `ARRAY[1..2] OF ARRAY[1..2] OF ST_Zone@1`, stored before ADR-0148
- **AND** the struct `ST_Zone@2` with the members of `ST_Zone@1`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` on version 3 from `ST_Zone@1` to `ST_Zone@2`
- **THEN** `ZONES` gets the type `ARRAY[1..2] OF ARRAY[1..2] OF ST_Zone@2`

### Requirement: PLC connection record of a machine
The system SHALL keep at most one PLC connection record for each machine. The system SHALL store the record only. It MUST NOT open a network connection to a PLC (R03, A47).

#### Scenario: Machine without a record
- **GIVEN** the live machine `M12` without a PLC connection record
- **WHEN** a user with `RecipeView` opens the page of `M12`
- **THEN** the page shows that `M12` has no PLC connection

#### Scenario: First record of a machine
- **GIVEN** the live machine `M12` with the platform `S7_1500`, the data block number `100`, and no record
- **WHEN** a ProcessEngineer runs `SetPlcConnection` on `M12` with the host `10.0.0.5`, the rack `0`, and the slot `1`
- **THEN** the system stores the record of `M12` with `row_version` 1
- **AND** the system sends no network traffic to `10.0.0.5`

### Requirement: Connection fields of the platform
The system SHALL accept a field only when a mode of the platform uses it. `S7_300`, `S7_1200`, and `S7_1500` use the host, the rack, the slot, the mode, the port, the address, the login, and the password. `CodesysIec` and `TwinCat3` use the host, the port, the address, the mode, the login, and the password. The system SHALL treat an empty field text as no value (R15, A47).

#### Scenario: All fields of an S7 platform
- **GIVEN** the live machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `SetPlcConnection` on `M3` with the host, the rack, and the slot
- **THEN** the system stores the record

#### Scenario: Field of another platform
- **GIVEN** the live machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `SetPlcConnection` on `M8` with all fields of the mode `Ads` and the slot `1`
- **THEN** the system rejects the command with `422 E-PLT-022` for the field `slot`
- **AND** the record of `M8` does not change

#### Scenario: Missing field of the platform
- **GIVEN** the live machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `SetPlcConnection` on `M3` without the slot
- **THEN** the system rejects the command with `422 E-PLT-023` for the field `slot`

#### Scenario: Data block number in a connection request
- **GIVEN** the live machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends `POST /machines/M3/connection` with all S7 fields and the field `db_number`
- **THEN** the system rejects the request with one line `422 E-WEB-008`
- **AND** the record of `M3` does not change

#### Scenario: Empty field of another platform
- **GIVEN** the live machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `SetPlcConnection` on `M3` with all S7 fields and an empty port field
- **THEN** the system stores the record

#### Scenario: Several bad fields
- **GIVEN** the live machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `OpcUa`, the rack `0`, and no login
- **THEN** the answer lists `E-PLT-022` for `rack` and `E-PLT-023` for `login` together

### Requirement: Platform of the connection record
The database SHALL keep the platform of a connection record equal to the platform of its machine. It SHALL refuse a record that holds a field of another platform (R15, A47, I21).

#### Scenario: Record with another platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** an `INSERT` statement as `recipe_app` writes a record of `M3` with the platform `TwinCat3`
- **THEN** the database rejects the statement with a foreign key violation

#### Scenario: Record with a field of another platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** an `INSERT` statement as `recipe_app` writes a record of `M3` with a port
- **THEN** the database rejects the statement with a check violation

#### Scenario: Record with a login and no password
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** an `INSERT` statement as `recipe_app` writes a record of `M8` with a login and without a ciphertext
- **THEN** the database rejects the statement with a check violation

#### Scenario: Direct change of the row version
- **GIVEN** the record of `M8`
- **WHEN** an `UPDATE` statement as `recipe_app` sets `row_version` of the record
- **THEN** the database rejects the statement with a permission error

### Requirement: PLC host
The system SHALL accept as the host an IPv4 address in dotted decimal form. It SHALL also accept a host name of RFC 1123 with at most 253 characters. It SHALL refuse every other text (R38, A47).

#### Scenario: IPv4 address
- **WHEN** a ProcessEngineer sends the host `192.168.1.20`
- **THEN** the system accepts the host

#### Scenario: Host name
- **WHEN** a ProcessEngineer sends the host `plc-line1.plant.local`
- **THEN** the system accepts the host

#### Scenario: Bad IPv4 address
- **WHEN** a ProcessEngineer sends the host `192.168.1.300`
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `host`

#### Scenario: Bad host text
- **WHEN** a ProcessEngineer sends the host `plc_01:102` or `fe80::1`
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `host`

#### Scenario: Ambiguous host text
- **WHEN** a ProcessEngineer sends the host `010.0.0.1`, `1.2.3`, or `plc.local.`
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `host`

#### Scenario: Bad host label
- **WHEN** a ProcessEngineer sends a host with a label of 64 characters or a label that starts with a hyphen
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `host`

#### Scenario: Empty host
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends all S7 fields with an empty host field
- **THEN** the system rejects the command with `422 E-PLT-023` for the field `host`

### Requirement: Rack
The system SHALL accept a rack number from 0 to 7 on `S7_300`, `S7_1200`, and `S7_1500` with the mode `S7Comm` (R38, A47).

#### Scenario: Rack in range
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends the rack `7`
- **THEN** the system accepts the rack

#### Scenario: Rack out of range
- **WHEN** a ProcessEngineer sends the rack `8`
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `rack`

#### Scenario: Rack on a platform without a rack
- **GIVEN** the machine `M8` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer sends the rack `0`
- **THEN** the system rejects the command with `422 E-PLT-022` for the field `rack`

### Requirement: Slot
The system SHALL accept a slot number from 0 to 31 on `S7_300`, `S7_1200`, and `S7_1500` with the mode `S7Comm` (R38, A47).

#### Scenario: Slot in range
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends the slot `2`
- **THEN** the system accepts the slot

#### Scenario: Slot out of range
- **WHEN** a ProcessEngineer sends the slot `32`
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `slot`

#### Scenario: Slot on a platform without a slot
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the slot `1`
- **THEN** the system rejects the command with `422 E-PLT-022` for the field `slot`

### Requirement: Port
The system SHALL accept a TCP port from 1 to 65535 on `CodesysIec` and `TwinCat3`. It SHALL also accept a port on `S7_300`, `S7_1200`, and `S7_1500` with the mode `OpcUa` (R38, A47).

#### Scenario: Port in range
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the port `48898`
- **THEN** the system accepts the port

#### Scenario: Port out of range
- **WHEN** a ProcessEngineer sends the port `0` or `65536`
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `port`

#### Scenario: Port on an S7 platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends the host, the rack, the slot, no mode, and the port `102`
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `port`

#### Scenario: Port with OPC UA on an S7 platform
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer sends the mode `OpcUa` and the port `4840`
- **THEN** the system accepts the port

### Requirement: Communication mode
The system SHALL accept the modes `S7Comm` and `OpcUa` on `S7_300`, `S7_1200`, and `S7_1500`. It SHALL accept `OpcUa`, `CodesysV3`, `ModbusTcp`, and `RestApi` on `CodesysIec`. It SHALL accept `Ads`, `OpcUa`, `ModbusTcp`, and `RestApi` on `TwinCat3` (R38, A47).

#### Scenario: ADS on TwinCAT 3
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `Ads`
- **THEN** the system accepts the mode

#### Scenario: ADS on CODESYS
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer sends the mode `Ads`
- **THEN** the system rejects the command with `422 E-PLT-025` for the field `comm_mode`

#### Scenario: Unknown mode
- **WHEN** a ProcessEngineer sends the mode `Profinet`
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `comm_mode`

#### Scenario: OPC UA on an S7-1500 platform
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer sends the mode `OpcUa`
- **THEN** the system accepts the mode

#### Scenario: Mode on an S7 platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends the mode `OpcUa`
- **THEN** the system accepts the mode

#### Scenario: S7 comm on an IEC platform
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer sends the mode `S7Comm`
- **THEN** the system rejects the command with `422 E-PLT-025` for the field `comm_mode`

#### Scenario: REST API on CODESYS
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer sends the mode `RestApi`
- **THEN** the system accepts the mode

#### Scenario: ADS on an S7 platform
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer sends the mode `Ads`
- **THEN** the system rejects the command with `422 E-PLT-025` for the field `comm_mode`

#### Scenario: REST API on an S7 platform
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer sends the mode `RestApi`
- **THEN** the system rejects the command with `422 E-PLT-025` for the field `comm_mode`

### Requirement: Connection address
The system SHALL accept as the address a text of 1 to 200 characters without a control character. With the mode `Ads`, the address MUST be an AMS Net ID: six numbers from 0 to 255 with a dot between two numbers. With the mode `RestApi`, the address MUST be `http` or `https` in lower case, `://`, a host, an optional port, and an optional path. It MUST NOT hold userinfo, a query, or a fragment (R38, A47).

#### Scenario: AMS Net ID with ADS
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `Ads` and the address `192.168.1.10.1.1`
- **THEN** the system accepts the address

#### Scenario: Short AMS Net ID with ADS
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `Ads` and the address `192.168.1.10.1`
- **THEN** the system rejects the command with `422 E-PLT-026` for the field `address`

#### Scenario: Address text with OPC UA
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer sends the mode `OpcUa` and the address `opc.tcp://10.0.0.9:4840`
- **THEN** the system accepts the address

#### Scenario: Address text too long
- **WHEN** a ProcessEngineer sends an address of 201 characters
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `address`

#### Scenario: Address on an S7 platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends the host, the rack, the slot, no mode, and the address `10.0.0.5.1.1`
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `address`

#### Scenario: Base URL with REST API
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer sends the mode `RestApi` and the address `https://10.0.0.9:8443/api`
- **THEN** the system accepts the address

#### Scenario: Address without a URL scheme with REST API
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `RestApi` and the address `10.0.0.8/api`
- **THEN** the system rejects the command with `422 E-PLT-055` for the field `address`

#### Scenario: Address with userinfo with REST API
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `RestApi` and the address `https://adapter:secret@10.0.0.8/api`
- **THEN** the system rejects the command with `422 E-PLT-055` for the field `address`
- **AND** the body of the answer and the error value do not hold the text `adapter:secret`
- **AND** the field `address` of the form in the answer is empty, and each other field keeps its sent value

#### Scenario: Address with a query with REST API
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `RestApi` and the address `https://10.0.0.8/api?token=abc`
- **THEN** the system rejects the command with `422 E-PLT-055` for the field `address`

#### Scenario: Address with a fragment with REST API
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `RestApi` and the address `https://10.0.0.8/api#main`
- **THEN** the system rejects the command with `422 E-PLT-055` for the field `address`

#### Scenario: Upper case scheme with REST API
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `RestApi` and the address `HTTPS://10.0.0.8/api`
- **THEN** the system rejects the command with `422 E-PLT-055` for the field `address`

### Requirement: Connection login
The system SHALL accept as the login a text of 1 to 64 characters without a control character in every mode except `S7Comm`. The mode `OpcUa` on every platform and the mode `CodesysV3` MUST have a login. The modes `Ads` and `RestApi` permit a login. The modes `ModbusTcp` and `S7Comm` SHALL refuse a login (R38, A47).

#### Scenario: OPC UA without a login
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer sends the mode `OpcUa` and no login
- **THEN** the system rejects the command with `422 E-PLT-023` for the field `login`

#### Scenario: OPC UA on an S7 platform without a login
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer sends the mode `OpcUa`, the host, the port, the address, and no login
- **THEN** the system rejects the command with `422 E-PLT-023` for the field `login`

#### Scenario: ADS without a login
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `Ads`, an AMS Net ID, and no login and no password
- **THEN** the system stores the record without a login and without a password

#### Scenario: REST API without a login
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `RestApi`, a base URL, and no login and no password
- **THEN** the system stores the record without a login and without a password

#### Scenario: Modbus TCP with a login
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer sends the mode `ModbusTcp` and the login `adapter`
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `login`

#### Scenario: Login in range
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the login `adapter`
- **THEN** the system accepts the login

#### Scenario: Login too long
- **WHEN** a ProcessEngineer sends a login of 65 characters
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `login`

#### Scenario: Login on an S7 platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends the host, the rack, the slot, no mode, and the login `adapter`
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `login`

#### Scenario: Login with S7 comm
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer sends the mode `S7Comm`, all fields of `S7Comm`, and the login `adapter`
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `login`

### Requirement: Connection password
The system SHALL accept as the password a text of 1 to 128 characters in every mode except `S7Comm`. A record with a login MUST have a password, and a record without a login MUST NOT have one. An empty password field SHALL keep the stored password only when the connection target does not change. A mode without credentials, or `Ads` or `RestApi` without a login, SHALL delete the stored password (R31, R38, A47).

#### Scenario: ADS with a password and no login
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the mode `Ads`, a password, and no login
- **THEN** the system rejects the command with `422 E-PLT-023` for the field `login`

#### Scenario: Modbus TCP with a password
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer sends the mode `ModbusTcp` and a password
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `password`

#### Scenario: Change to a mode without credentials
- **GIVEN** the record of `M9` with the mode `OpcUa`, a login, and a stored password
- **WHEN** a ProcessEngineer saves the record with the mode `ModbusTcp`, no login, and an empty password field
- **THEN** the system stores the record without a login and without a password
- **AND** the audit entry `PlcConnectionSet` holds `password_changed` with the value `true`

#### Scenario: Change of an S7 record from OPC UA to S7 comm
- **GIVEN** the record of `M5` with the platform `S7_1500`, the mode `OpcUa`, a login, and a stored password
- **WHEN** a ProcessEngineer saves the record with the mode `S7Comm`, the host, the rack, the slot, and an empty password field
- **THEN** the system stores the record without a login and without a password
- **AND** the audit entry `PlcConnectionSet` holds `password_changed` with the value `true`

#### Scenario: S7 record without a password
- **GIVEN** the record of `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer saves the record with a new host and an empty password field
- **THEN** the system stores the record without a password

#### Scenario: New password
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends a password of 20 characters
- **THEN** the system stores the new password

#### Scenario: Empty field keeps the password
- **GIVEN** the record of `M8` with a stored password
- **WHEN** a ProcessEngineer sends the record with the same mode, host, port, and address and an empty password field
- **THEN** the stored password does not change

#### Scenario: New login with an empty password field
- **GIVEN** the record of `M8` with the mode `OpcUa`, the login `adapter`, and a stored password
- **WHEN** a ProcessEngineer sends the same connection target, the login `adapter2`, and an empty password field
- **THEN** the system stores the login `adapter2` and keeps the stored password

#### Scenario: New host with an empty password field
- **GIVEN** the record of `M8` with the mode `OpcUa`, the host `10.0.0.8`, a login, and a stored password
- **WHEN** a ProcessEngineer sends the host `10.0.0.99`, the same login, and an empty password field
- **THEN** the system rejects the command with `422 E-PLT-058` for the field `password`
- **AND** the record and the stored password do not change

#### Scenario: New mode and address with an empty password field
- **GIVEN** the record of `M9` with the platform `CodesysIec`, the mode `OpcUa`, a login, and a stored password
- **WHEN** a ProcessEngineer sends the mode `RestApi`, the address `http://10.0.0.50/`, the same login, and an empty password field
- **THEN** the system rejects the command with `422 E-PLT-058` for the field `password`

#### Scenario: New host in Ads without a login
- **GIVEN** the record of `M8` with the platform `TwinCat3`, the mode `Ads`, the host `10.0.0.8`, a login, and a stored password
- **WHEN** a ProcessEngineer sends the mode `Ads`, the host `10.0.0.99`, no login, and an empty password field
- **THEN** the system stores the record without a login and without a password

#### Scenario: New address in RestApi without a login
- **GIVEN** the record of `M9` with the platform `CodesysIec`, the mode `RestApi`, a login, and a stored password
- **WHEN** a ProcessEngineer sends the mode `RestApi`, the address `http://10.0.0.51/`, no login, and an empty password field
- **THEN** the system stores the record without a login and without a password

#### Scenario: Stored record with a password stays readable
- **GIVEN** the stored record of `M8` with the mode `OpcUa`, a login, and a stored password
- **WHEN** a ProcessEngineer opens the connection form of `M8`
- **THEN** the system reads the record without `E-DB-008`, and the form shows that a password is stored

#### Scenario: New host with a new password
- **GIVEN** the record of `M8` with the mode `OpcUa`, the host `10.0.0.8`, a login, and a stored password
- **WHEN** a ProcessEngineer sends the host `10.0.0.9`, the same login, and a new password
- **THEN** the system stores the new host and the new password

#### Scenario: Empty field without a stored password
- **GIVEN** the machine `M8` with the platform `TwinCat3` and without a record
- **WHEN** a ProcessEngineer sends the mode `OpcUa`, the login `adapter`, and an empty password field
- **THEN** the system rejects the command with `422 E-PLT-023` for the field `password`

#### Scenario: Password too long
- **GIVEN** the machine `M8` with the platform `TwinCat3` and a ProcessEngineer with an open session
- **AND** a connection form in the mode `OpcUa` with the login `adapter` and all other fields valid
- **WHEN** a ProcessEngineer sends a password of 129 characters
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `password`

#### Scenario: Password on an S7 platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends the host, the rack, the slot, no mode, and a password
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `password`

### Requirement: Encrypted connection password
The system SHALL store the PLC password only as AES-256-GCM ciphertext. The key MUST come from the Docker secret `plc_credential_key`. The file MUST hold exactly one line with the 32 bytes of the key as 64 lower-case hex characters. The server SHALL refuse to start without such a key (R31, A47).

#### Scenario: Stored password
- **GIVEN** a stored record with the password `S3cret-PLC`
- **WHEN** a query reads the row of the record from the database
- **THEN** no column holds the text `S3cret-PLC`

#### Scenario: Missing key file
- **GIVEN** the file of the secret `plc_credential_key` is in one of four bad states
- **AND** the bad states are a missing file, 62 or 66 hex characters, a character other than lower-case hex, and a second line
- **WHEN** the operator runs `recipe-server serve`
- **THEN** the server writes one `ERROR` line and exits with code 1

#### Scenario: Ciphertext of another machine
- **GIVEN** the records of `M8` and `M9`
- **WHEN** a statement copies the ciphertext of `M9` into the record of `M8`
- **THEN** a read of the password of `M8` fails with `500 E-WEB-014`

### Requirement: Secrecy of the connection password
The system MUST NOT show the PLC password. This covers HTML, a form field value, an audit entry, a log line, an error, and `Debug` output. Only the transfer route of the connection gives the password (R31, A47).

#### Scenario: Edit form
- **GIVEN** the record of `M8` with a stored password
- **WHEN** a ProcessEngineer opens the edit form of the connection of `M8`
- **THEN** the password field is empty
- **AND** the form shows the state of the stored password

#### Scenario: Refused save
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the password `S3cret-PLC` and the port `0`
- **THEN** the answer holds `E-WEB-008` for the field `port`
- **AND** the answer body and the log line do not hold `S3cret-PLC`

#### Scenario: Successful save
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer saves a valid record with the password `S3cret-PLC`
- **THEN** no answer body, log line, or audit entry holds `S3cret-PLC`

#### Scenario: Audit entry of a password change
- **WHEN** a ProcessEngineer changes the password of `M8`
- **THEN** the audit entry `PlcConnectionSet` holds `password_changed` with the value `true`
- **AND** the entry does not hold the password or its ciphertext

### Requirement: Permission to edit the connection
`SetPlcConnection` and its form query `GetPlcConnectionForm` SHALL check `MachineManage` as the first statement (R28, A9).

#### Scenario: Operator saves a connection
- **GIVEN** a user with the role Operator
- **WHEN** the user sends `POST /machines/M8/connection`
- **THEN** the system answers `403 E-WEB-002`
- **AND** the system writes one `security_event` row and no record

#### Scenario: Operator opens the edit form
- **GIVEN** a user with the role Operator
- **WHEN** the user opens `GET /machines/M8/connection/edit`
- **THEN** the system answers `403 E-WEB-002`

### Requirement: Connection edit in read-only mode
In read-only mode, `SetPlcConnection` SHALL return `503 E-WEB-006` and write nothing (A24).

#### Scenario: Save in read-only mode
- **GIVEN** the system is in read-only mode
- **WHEN** a ProcessEngineer runs `SetPlcConnection` on `M8`
- **THEN** the system answers `503 E-WEB-006`
- **AND** the record and the audit log do not change

### Requirement: Concurrent edit of the connection
`SetPlcConnection` SHALL compare the sent `row_version` with the `row_version` of the record. A machine without a record has the `row_version` 0. A mismatch SHALL refuse the command (R29, A47).

#### Scenario: Matching row version
- **GIVEN** the record of `M8` with `row_version` 4
- **WHEN** a ProcessEngineer sends a valid record with `row_version` 4
- **THEN** the system stores the record with `row_version` 5
- **AND** the answer sets `HX-Trigger: {"rowVersion": 5}`

#### Scenario: Stale row version
- **GIVEN** the record of `M8` with `row_version` 5
- **WHEN** a ProcessEngineer sends a valid record with `row_version` 4
- **THEN** the system answers `409 E-WEB-013`
- **AND** the record does not change

#### Scenario: Two first saves
- **GIVEN** the machine `M8` without a record
- **WHEN** two users send a first record with `row_version` 0 at the same time
- **THEN** the system stores one record
- **AND** the other request gets `409 E-WEB-013`

#### Scenario: Two saves of one row version
- **GIVEN** the record of `M8` with `row_version` 4
- **WHEN** two users send a valid record with `row_version` 4 at the same time
- **THEN** the system stores one record with `row_version` 5
- **AND** the other request gets `409 E-WEB-013`

#### Scenario: Save during an archive
- **GIVEN** the live machine `M8` with a record
- **WHEN** a ProcessEngineer saves the record while a second user archives `M8`
- **THEN** either the save commits before the archive, or the save gets `409 E-PLT-010`

### Requirement: Audit of a connection edit
Each successful `SetPlcConnection` SHALL write one audit entry `PlcConnectionSet` in its transaction. The entry holds the record before and after the change without the password (R20, A47).

#### Scenario: Change of the host
- **GIVEN** the record of `M3` with the host `10.0.0.5`
- **WHEN** a ProcessEngineer changes the host to `10.0.0.6`
- **THEN** the audit log holds one entry `PlcConnectionSet` with the aggregate of `M3`
- **AND** the before state holds `10.0.0.5` and the after state holds `10.0.0.6`

#### Scenario: Failed audit insert
- **GIVEN** the audit insert of `SetPlcConnection` fails
- **WHEN** a ProcessEngineer saves the record of `M3`
- **THEN** the transaction rolls back and the record does not change

### Requirement: Connection of an archived machine
`SetPlcConnection` and the transfer route of the connection SHALL refuse an archived machine. The page of an archived machine SHALL still show its record without the password (A14, A32, A47).

#### Scenario: Transfer read on an archived machine
- **GIVEN** the archived machine `M3` with a record and no live machine with the code `M3`
- **WHEN** the `ExportClient` account reads the connection of `M3` for the recipe `R-100` of `M3`
- **THEN** the system answers `409 E-PLT-010` without a field of the record

#### Scenario: Save on an archived machine
- **GIVEN** the archived machine `M3` with a record and no live machine with the code `M3`
- **WHEN** a ProcessEngineer sends a save of the connection of `M3`
- **THEN** the system answers `404 E-WEB-005`
- **AND** the record does not change

### Requirement: Transfer route of the connection
`GET /export/v1/machines/{code}/connection?recipe={ref}` SHALL give the record with the password as JSON to an `ExportClient` account with HTTP Basic. The recipe `{ref}` MUST belong to the live machine `{code}`. Each successful read SHALL commit one audit entry `PlcConnectionExported` without the password before the answer. A record in a new mode SHALL get `409 E-PLT-056` (A32, A45, A47).

#### Scenario: Read of a TwinCAT 3 record
- **GIVEN** the record of `M8` with the mode `Ads`, a login, and a stored password
- **AND** the recipe `R-300` of `M8`
- **WHEN** the `ExportClient` account `transfer01` sends the request for `M8` and `R-300` with HTTP Basic
- **THEN** the system answers `200 application/json` with the fields of `TwinCat3` and the password
- **AND** the answer sets `Cache-Control: no-store`
- **AND** the audit log holds one entry `PlcConnectionExported` with the actor `transfer01`

#### Scenario: Machine without a record
- **GIVEN** the live machine `M12` without a record and with the recipe `R-400`
- **WHEN** the `ExportClient` account sends the request for `M12` and `R-400`
- **THEN** the system answers `404 E-PLT-027`

#### Scenario: Missing recipe value
- **WHEN** the `ExportClient` account sends the request for `M8` without the query value `recipe`
- **THEN** the system answers `404 E-WEB-005` and gives no field of the record

#### Scenario: Recipe of a reused machine code
- **GIVEN** the recipe `R-100` of the archived machine `M8`
- **AND** a new live machine `M8` with a record
- **WHEN** the `ExportClient` account sends the request for `M8` and `R-100`
- **THEN** the system answers `404 E-PLT-029` and gives no field of the record

#### Scenario: Failed audit insert of a read
- **GIVEN** the audit insert of the read fails
- **WHEN** the `ExportClient` account reads the record of `M8` for `R-300`
- **THEN** the system answers `500` without the password
- **AND** the audit log holds no `PlcConnectionExported` entry

#### Scenario: Timeout of a read
- **GIVEN** the read of the record of `M8` runs longer than `timeout.export`
- **WHEN** the `ExportClient` account reads the record of `M8` for `R-300`
- **THEN** the system answers `503 E-WEB-009` without the password
- **AND** the audit log holds no `PlcConnectionExported` entry

#### Scenario: Person account
- **GIVEN** the ProcessEngineer account `anna`
- **WHEN** a request for `M8` carries the Basic credentials of `anna`
- **THEN** the system answers `401 E-IDN-003` and gives no field of the record

#### Scenario: HTMX request
- **WHEN** a request for `M8` carries the header `HX-Request: true`
- **THEN** the navigation guard answers `403 E-WEB-007` before the Basic check

#### Scenario: Read in read-only mode
- **GIVEN** the system is in read-only mode
- **WHEN** the `ExportClient` account reads the record of `M8` for `R-300`
- **THEN** the system answers `200` and writes the audit entry `PlcConnectionExported`

#### Scenario: Unreadable ciphertext
- **GIVEN** the key of `plc_credential_key` differs from the key of the stored ciphertext of `M8`
- **WHEN** the `ExportClient` account reads the record of `M8` for `R-300`
- **THEN** the system answers `500 E-WEB-014` without a password
- **AND** the system writes no audit entry

### Requirement: Connection outside the export documents
The export documents v1 and v2 SHALL NOT hold a field of the connection record. A change of the record SHALL NOT change `content_sha256` (R03, A47).

#### Scenario: Export after a connection change
- **GIVEN** the approved version 3 of the recipe `R-100` of the machine `M3`
- **WHEN** a ProcessEngineer changes the record of `M3` and the transfer client exports version 3
- **THEN** the export succeeds with the stored `content_sha256`
- **AND** the document holds no field of the record

### Requirement: Data block number of a machine
Each live machine with the platform `S7_300`, `S7_1200`, or `S7_1500` SHALL have exactly one data block number. An archived S7 machine from before this change MAY have no number. A machine with the platform `CodesysIec` or `TwinCat3` SHALL have no data block number. The number is the default data block for a parameter without `s7_address`. The number MUST NOT change the address of a parameter (R14, R15, A14, A48).

#### Scenario: Recipe with several data blocks
- **GIVEN** the machine `M5` with the data block number `100` and a PLC connection record
- **AND** the approved version of `R-200` of `M5` with the addresses `DB1.DBW0` and `DB2.DBW0`
- **WHEN** the transfer client exports the version
- **THEN** the document holds the addresses `DB1.DBW0` and `DB2.DBW0` unchanged

#### Scenario: Database refuses an S7 machine without a number
- **GIVEN** the role `recipe_app`
- **WHEN** an `INSERT` statement adds a machine with the platform `S7_1500` and no `db_number`
- **THEN** the database rejects the statement with SQLSTATE `23514`

#### Scenario: Database refuses a number on an IEC machine
- **GIVEN** the role `recipe_app`
- **WHEN** an `INSERT` statement adds a machine with the platform `TwinCat3` and the `db_number` `10`
- **THEN** the database rejects the statement with SQLSTATE `23514`

#### Scenario: Page of an archived S7 machine without a number
- **GIVEN** the archived machine `M4` with the platform `S7_300` and no data block number
- **WHEN** a user with `RecipeView` opens the page of `M4`
- **THEN** the page shows that `M4` has no data block number

### Requirement: Data block number at machine creation
`CreateMachine` SHALL require a data block number on `S7_300`, `S7_1200`, and `S7_1500`. It SHALL refuse a data block number on `CodesysIec` and `TwinCat3`. The system SHALL treat an empty field text as no value (R15, R38, A48).

#### Scenario: Create an S7-1500 machine with a number
- **GIVEN** no live machine `M7`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M7`, the platform `S7_1500`, the data block number `100`, and the main unit name `Infeed`
- **THEN** the system creates the machine `M7` with the data block number `100`
- **AND** the entry `MachineCreated` holds the data block number `100`

#### Scenario: S7 machine without a number
- **GIVEN** no live machine `M7`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M7`, the platform `S7_300`, and an empty field `db_number`
- **THEN** the system rejects the command with `422 E-PLT-050` for the field `db_number`
- **AND** the system creates no machine

#### Scenario: IEC machine with a number
- **GIVEN** no live machine `M8`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M8`, the platform `CodesysIec`, and the data block number `10`
- **THEN** the system rejects the command with `422 E-PLT-051` for the field `db_number`

#### Scenario: IEC machine with an empty field
- **GIVEN** no live machine `M8`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M8`, the platform `TwinCat3`, and an empty field `db_number`
- **THEN** the system creates the machine `M8` without a data block number

### Requirement: Data block limit of the platform
The system SHALL accept a data block number from 1 to 16000 on `S7_300` and from 1 to 59999 on `S7_1200` and `S7_1500`. `CreateMachine` and `SetMachineDataBlock` SHALL apply the same limits (R14, R38, A48).

#### Scenario: Highest number on S7-300
- **GIVEN** the live machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `SetMachineDataBlock` on `M3` with the number `16000`
- **THEN** the system stores the number `16000`

#### Scenario: Number above the S7-300 limit
- **GIVEN** the live machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `SetMachineDataBlock` on `M3` with the number `16001`
- **THEN** the system rejects the command with `422 E-PLT-024`
- **AND** the message names the highest number `16000`

#### Scenario: Number above the S7-1500 limit at creation
- **GIVEN** no live machine `M5`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M5`, the platform `S7_1500`, and the number `60000`
- **THEN** the system rejects the command with `422 E-PLT-024`
- **AND** the message names the highest number `59999`

#### Scenario: Number outside the grammar
- **WHEN** a ProcessEngineer sends the data block number `0` or `65536`
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `db_number`

### Requirement: Change of the data block number
`SetMachineDataBlock` SHALL set the data block number of a live machine on `S7_300`, `S7_1200`, or `S7_1500`. Each successful run SHALL write one audit entry `MachineDataBlockSet` with the machine before and after the change in its transaction (R20, R29, A48).

#### Scenario: New number of an S7 machine
- **GIVEN** the live machine `M5` with the platform `S7_1500` and the data block number `100`
- **WHEN** a ProcessEngineer runs `SetMachineDataBlock` on `M5` with the number `200`
- **THEN** the machine `M5` has the data block number `200`
- **AND** the audit log holds one entry `MachineDataBlockSet` with `100` before and `200` after

#### Scenario: Empty number
- **GIVEN** the live machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetMachineDataBlock` on `M5` with an empty field `db_number`
- **THEN** the system rejects the command with `422 E-PLT-050`
- **AND** the number of `M5` does not change

#### Scenario: Number on an IEC machine
- **GIVEN** the live machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `SetMachineDataBlock` on `M8` with the number `10`
- **THEN** the system rejects the command with `422 E-PLT-051`
- **AND** the audit log does not change

#### Scenario: Number of an archived machine
- **GIVEN** the archived machine `M3` and no live machine with the code `M3`
- **WHEN** a ProcessEngineer sends `POST /machines/M3/data-block`
- **THEN** the system answers `404 E-WEB-005`
- **AND** the number of `M3` does not change

#### Scenario: Failed audit insert
- **GIVEN** the audit insert of `SetMachineDataBlock` fails
- **WHEN** a ProcessEngineer runs `SetMachineDataBlock` on `M5` with the number `200`
- **THEN** the number of `M5` does not change

### Requirement: Permission to set the data block number
`SetMachineDataBlock` SHALL check `MachineManage` as the first statement (R28, A9).

#### Scenario: Operator sets a number
- **GIVEN** a user with the role Operator
- **WHEN** the user sends `POST /machines/M5/data-block`
- **THEN** the system answers `403 E-WEB-002`
- **AND** the system writes one `security_event` row and does not change the machine

### Requirement: Data block number in read-only mode
In read-only mode, `SetMachineDataBlock` SHALL return `503 E-WEB-006` and write nothing (A24).

#### Scenario: Set in read-only mode
- **GIVEN** the system is in read-only mode
- **WHEN** a ProcessEngineer runs `SetMachineDataBlock` on `M5`
- **THEN** the system answers `503 E-WEB-006`
- **AND** the machine and the audit log do not change

### Requirement: Data block number in the connection document
The connection document of every S7 record SHALL hold the data block number of the machine in the field `connection.db_number`. This applies to the mode `S7Comm` and to the mode `OpcUa` in the document v2 (A47, A48).

#### Scenario: Read after a change of the number
- **GIVEN** the machine `M5` with a PLC connection record and the recipe `R-200`
- **AND** a ProcessEngineer ran `SetMachineDataBlock` on `M5` with the number `200`
- **WHEN** the `ExportClient` account reads the connection of `M5` for `R-200`
- **THEN** the field `connection.db_number` of the answer is `200`

#### Scenario: Document v2 of an OPC UA record
- **GIVEN** the machine `M5` with the data block number `200` and a record in the mode `OpcUa`
- **WHEN** the `ExportClient` account reads the connection of `M5` for `R-200` through the v2 route
- **THEN** the field `connection.db_number` of the answer is `200`
- **AND** the answer holds no rack and no slot

### Requirement: Copy of the data block number in the connection record
Until a later change deletes the column `plc_connection.db_number`, each command SHALL keep that column equal to the data block number of the machine. The previous release reads that column after a rollback. A number that the previous release saves in that column SHALL also become the data block number of the machine (R31, A48).

#### Scenario: Copy after a change of the number
- **GIVEN** the machine `M5` with a PLC connection record and the data block number `100`
- **WHEN** a ProcessEngineer runs `SetMachineDataBlock` on `M5` with the number `200`
- **THEN** the column `plc_connection.db_number` of `M5` is `200`

#### Scenario: Copy in a new connection record
- **GIVEN** the machine `M5` with the data block number `100` and no PLC connection record
- **WHEN** a ProcessEngineer runs `SetPlcConnection` on `M5` with the host, the rack, and the slot
- **THEN** the column `plc_connection.db_number` of the new record is `100`

#### Scenario: Current number keeps the connection record
- **GIVEN** the machine `M5` with a PLC connection record at `row_version` `3` and the data block number `100`
- **WHEN** a ProcessEngineer runs `SetMachineDataBlock` on `M5` with the number `100`
- **THEN** the PLC connection record of `M5` stays at `row_version` `3`
- **AND** the audit log holds one new entry `MachineDataBlockSet`

#### Scenario: The previous release saves a new data block number
- **GIVEN** the machine `M5` with the platform `S7_1500`, a PLC connection record, and the data block number `100`
- **WHEN** the previous release saves the PLC connection of `M5` with the data block number `200`
- **THEN** the machine `M5` has the data block number `200`
- **AND** the connection document of `M5` holds `200` in the field `connection.db_number`

### Requirement: Migration of the data block number
The migration SHALL copy the data block number of each PLC connection record into its machine. When a live S7 machine has no PLC connection record, the migration SHALL stop before it changes the schema. The message SHALL name the code of each such machine (R31, A48).

#### Scenario: Copy of a stored number
- **GIVEN** the machine `M5` with the platform `S7_1500` and a PLC connection record with the data block number `100`
- **WHEN** the migrator applies the migrations of this change
- **THEN** the machine `M5` has the data block number `100`

#### Scenario: S7 machine without a connection record
- **GIVEN** the live machine `M12` with the platform `S7_1500` and no PLC connection record
- **WHEN** the migrator applies the migrations of this change
- **THEN** the migration fails with a message that names `M12`
- **AND** the database holds no column `machine.db_number`

### Requirement: No array of an array on S7-300
On a machine with `S7_300`, the system SHALL reject a written type text that holds an array as the element of an array. It SHALL use the codes of the rule on `S7_1200` and `S7_1500`. A stored type of this kind SHALL stay readable, and approval and export SHALL not check it (R12, R13, R19, R38, A38, ADR-0177).

#### Scenario: Parameter of an array of an array on S7-300
- **GIVEN** the machine `M3` with the platform `S7_300` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..2] OF ARRAY[1..3] OF BYTE` and the address `DB1.DBB0`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "the type does not exist on the platform of the machine"
- **AND** the system creates no type

#### Scenario: Member of an array of an array on S7-300
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Grid` with the member `cells` of type `ARRAY[1..3] OF ARRAY[1..3] OF BOOL`
- **THEN** the system rejects the command with `E-PLT-006` for the member `cells`
- **AND** the system creates no type

#### Scenario: Stored array of an array on S7-300 stays approvable
- **GIVEN** the draft version 3 of `R-100` on `M3` with the platform `S7_300`
- **AND** the parameter `GRID` of type `ARRAY[1..2] OF ARRAY[1..3] OF BYTE` at `DB1.DBB0`, stored before ADR-0177
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system approves version 3

#### Scenario: Array of an array on CODESYS
- **GIVEN** the machine `M9` with the platform `CodesysIec` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..2] OF ARRAY[1..3] OF BYTE`
- **THEN** the system adds the parameter

### Requirement: Nesting limit of a type on S7
On a machine with `S7_300`, `S7_1200`, or `S7_1500`, the system SHALL reject a written type with more than `type.s7_max_nesting` levels with `E-PLT-018`. A struct SHALL count one level, also at the top. An array of a struct SHALL count three levels in place of one. A primitive, a string, and an array of them SHALL count no level. A stored type over the limit SHALL stay readable and approvable (R12, R13, R19, R38, A38, ADR-0179).

#### Scenario: New struct with nine levels
- **GIVEN** the machine `M5` with the platform `S7_1500` and the struct `ST_Deep@1` with eight levels in the S7 count
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Top` with the member `inner` of type `ST_Deep@1`
- **THEN** the system rejects the command with `E-PLT-018` with the name `ST_Top` and the limit 8
- **AND** the system creates no type

#### Scenario: Parameter of an array of a deep struct
- **GIVEN** the machine `M5` with the platform `S7_1500`, the draft version 3 of `R-100`, and the struct `ST_Mid@1` with seven levels in the S7 count
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..2] OF ST_Mid@1`
- **THEN** the system rejects the command with `E-PLT-018` with the type text and the limit 8
- **AND** version 3 holds no new parameter

#### Scenario: Type with eight levels
- **GIVEN** the machine `M5` with the platform `S7_1500`, the draft version 3 of `R-100`, and the struct `ST_Mid@1` with six levels in the S7 count
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..2] OF ST_Mid@1`
- **THEN** the system adds the parameter

#### Scenario: No nesting limit on TwinCAT
- **GIVEN** the machine `M8` with the platform `TwinCat3` and the struct `ST_Deep@1` with eight levels in the S7 count
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Top` with the member `inner` of type `ST_Deep@1`
- **THEN** the system creates `ST_Top@1`

#### Scenario: Stored struct over the limit stays readable
- **GIVEN** the machine `M5` with the platform `S7_1500` and the struct `ST_Top@1` with nine levels in the S7 count, stored before ADR-0179
- **WHEN** a ProcessEngineer opens the page of the type `ST_Top`
- **THEN** the system shows `ST_Top@1` and its members

#### Scenario: Stored parameter over the limit stays approvable
- **GIVEN** the draft version 3 of `R-100` on `M5` with the platform `S7_1500`
- **AND** the parameter `TOP` of type `ST_Top@1` with nine levels in the S7 count, stored before ADR-0179
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system approves version 3

### Requirement: Nesting limit of a moved type on S7
On `S7_300`, `S7_1200`, and `S7_1500`, `RebindTypeRevision` SHALL count the resulting type of each parameter that it moves. A resulting type over `type.s7_max_nesting` SHALL give `E-PLT-018`, and the command SHALL change nothing. A parameter that the command does not move SHALL keep its stored type (R12, R13, R19, R38, A38, ADR-0179).

#### Scenario: Rebind to a deeper revision on S7
- **GIVEN** the machine `M5` with the platform `S7_1500` and the draft version 3 of `R-100`
- **AND** the struct `ST_Mid@1` with six levels and its revision `ST_Mid@2` with eight levels in the S7 count
- **AND** the parameter `BUF` of type `ARRAY[1..2] OF ST_Mid@1`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` on version 3 from `ST_Mid@1` to `ST_Mid@2`
- **THEN** the system rejects the command with `E-PLT-018` with the type text `ARRAY[1..2] OF ST_Mid@2` and the limit 8
- **AND** `BUF` keeps the type `ARRAY[1..2] OF ST_Mid@1`

### Requirement: Siemens reserved struct names on S7
On `S7_300`, `S7_1200`, and `S7_1500`, the system SHALL reject a new struct name that equals a Siemens reserved name of ADR-0186 in any case. It SHALL also reject a written struct reference with such a name. Both SHALL give `E-PLT-013` with the reason "reserved name". A member name SHALL stay free of this rule. A stored struct with such a name SHALL stay readable (R11, R12, R13, R38, A50, ADR-0186).

#### Scenario: Siemens timer type as a struct name
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `TON_TIME` or `pid_compact`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"
- **AND** the system creates no type

#### Scenario: Siemens telegram name as a struct name
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `PD_TEL3`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"
- **AND** the system creates no type

#### Scenario: Siemens name on CODESYS
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `TON_TIME`
- **THEN** the system creates `TON_TIME@1`

#### Scenario: Siemens name as a member name
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Clock` with the member `TIMER` of type `INT`
- **THEN** the system creates `ST_Clock@1`

#### Scenario: Parameter of a stored struct with a Siemens name
- **GIVEN** the machine `M5` with the platform `S7_1500`, the struct `PID_Compact@1`, stored before ADR-0186, and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `PID_Compact@1`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"
- **AND** the type proposals of the parameter form do not hold `PID_Compact@1`

#### Scenario: Rebind of a stored struct with a Siemens name
- **GIVEN** the machine `M5` with the platform `S7_1500` and the draft version 3 of `R-100`
- **AND** the struct `PID_Compact@1` and its revision `PID_Compact@2`, both stored before ADR-0186
- **AND** the parameter `PID` of type `PID_Compact@1`
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` on version 3 from `PID_Compact@1` to `PID_Compact@2`
- **THEN** the system moves `PID` to `PID_Compact@2`

#### Scenario: Stored struct with a Siemens name stays readable
- **GIVEN** the machine `M5` with the platform `S7_1500` and the struct `PID_Compact@1`, stored before ADR-0186
- **WHEN** a ProcessEngineer opens the page of the type `PID_Compact`
- **THEN** the system shows `PID_Compact@1` and its members

### Requirement: STRING(n) notation of a type text
A type text SHALL give the length of a `STRING` or a `WSTRING` only in round brackets. The system SHALL reject the notation `STRING[n]` and `WSTRING[n]` with `E-PLT-013` (R11, R13, R38, ADR-0183).

#### Scenario: STRING with square brackets
- **GIVEN** the machine `M5` with the platform `S7_1500` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `STRING[10]`
- **THEN** the system rejects the command with `E-PLT-013`
- **AND** version 3 holds no new parameter

#### Scenario: STRING with round brackets
- **GIVEN** the machine `M5` with the platform `S7_1500` and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `STRING(10)`
- **THEN** the system adds the parameter

### Requirement: STRING encoding of a machine
Each machine SHALL have one `STRING` encoding: `Latin1` or `Utf8`. A machine on `S7_300`, `S7_1200`, or `S7_1500` SHALL have `Latin1`. `CreateMachine` SHALL take the encoding and SHALL reject `Utf8` on an S7 platform with `422 E-PLT-053`. A machine from before this change SHALL have `Latin1` (R11, R15, R38, ADR-0202).

#### Scenario: CODESYS machine with UTF-8
- **GIVEN** no live machine `M10`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M10`, the platform `CodesysIec`, the encoding `Utf8`, and the main unit name `Infeed`
- **THEN** the system creates the machine `M10` with the encoding `Utf8`
- **AND** the entry `MachineCreated` holds the encoding `Utf8`

#### Scenario: UTF-8 on an S7 machine
- **GIVEN** no live machine `M7`
- **WHEN** a ProcessEngineer runs `CreateMachine` with the code `M7`, the platform `S7_1500`, the data block number `100`, and the encoding `Utf8`
- **THEN** the system rejects the command with `422 E-PLT-053` for the field `string_encoding`
- **AND** the system creates no machine

#### Scenario: Database refuses UTF-8 on an S7 machine
- **GIVEN** the role `recipe_app` and the live machine `M5` with the platform `S7_1500`
- **WHEN** an `UPDATE` statement sets the `string_encoding` of `M5` to `Utf8`
- **THEN** the database rejects the statement with SQLSTATE `23514`

#### Scenario: Database refuses an unknown encoding
- **GIVEN** the role `recipe_app` and the live machine `M9` with the platform `CodesysIec`
- **WHEN** an `UPDATE` statement sets the `string_encoding` of `M9` to `Ascii`
- **THEN** the database rejects the statement with SQLSTATE `23514`

### Requirement: Change of the STRING encoding
`SetMachineStringEncoding` SHALL set the `STRING` encoding of a live machine only while no recipe of the machine has a version row. Each row SHALL count: every status, a discarded draft, and a version of a deleted recipe. A version row SHALL give `409 E-PLT-054`. Each successful run SHALL write one audit entry `MachineStringEncodingSet` with the machine before and after the change (R11, R20, R31, ADR-0202).

#### Scenario: New encoding of a machine without a version
- **GIVEN** the live machine `M9` with the platform `CodesysIec`, the encoding `Latin1`, and no recipe
- **WHEN** a ProcessEngineer runs `SetMachineStringEncoding` on `M9` with the encoding `Utf8`
- **THEN** the machine `M9` has the encoding `Utf8`
- **AND** the audit log holds one entry `MachineStringEncodingSet` with `Latin1` before and `Utf8` after

#### Scenario: Machine with a draft version
- **GIVEN** the live machine `M9` with the recipe `R-300` and its draft version 1
- **WHEN** a ProcessEngineer runs `SetMachineStringEncoding` on `M9` with the encoding `Utf8`
- **THEN** the system rejects the command with `409 E-PLT-054`
- **AND** the encoding of `M9` and the audit log do not change

#### Scenario: Machine with only a discarded draft
- **GIVEN** the live machine `M9` with the recipe `R-300` and only its discarded draft version 1
- **WHEN** a ProcessEngineer runs `SetMachineStringEncoding` on `M9` with the encoding `Utf8`
- **THEN** the system rejects the command with `409 E-PLT-054`

#### Scenario: Machine with a version of a deleted recipe
- **GIVEN** the live machine `M9` with the deleted recipe `R-300` and its version 1
- **WHEN** a ProcessEngineer runs `SetMachineStringEncoding` on `M9` with the encoding `Utf8`
- **THEN** the system rejects the command with `409 E-PLT-054`

#### Scenario: UTF-8 on an S7 machine
- **GIVEN** the live machine `M5` with the platform `S7_1500` and no recipe
- **WHEN** a ProcessEngineer runs `SetMachineStringEncoding` on `M5` with the encoding `Utf8`
- **THEN** the system rejects the command with `422 E-PLT-053`
- **AND** the audit log does not change

#### Scenario: Encoding of an archived machine
- **GIVEN** the archived machine `M4` and no live machine with the code `M4`
- **WHEN** a ProcessEngineer sends `POST /machines/M4/string-encoding`
- **THEN** the system answers `404 E-WEB-005` at the lookup
- **AND** the encoding of `M4` does not change
- **AND** the audit log holds no success entry

#### Scenario: Machine archived after the lookup
- **GIVEN** the live machine `M9` with the platform `CodesysIec` and no recipe
- **AND** an Administrator archives `M9` after the lookup of `SetMachineStringEncoding` and before its machine lock
- **WHEN** the command takes the machine lock
- **THEN** the system rejects the command with `409 E-PLT-010` (ADR-0202 (d2))
- **AND** the encoding of `M9` does not change
- **AND** the audit log holds no entry `MachineStringEncodingSet`

#### Scenario: Failed audit insert
- **GIVEN** the audit insert of `SetMachineStringEncoding` fails
- **WHEN** a ProcessEngineer runs `SetMachineStringEncoding` on `M9` with the encoding `Utf8`
- **THEN** the encoding of `M9` does not change

### Requirement: No new version during a change of the STRING encoding
`SetMachineStringEncoding` SHALL lock the machine row before it reads the version rows. `CreateRecipe`, `RestoreRecipe`, and `CreateVersion` SHALL wait for that lock. Thus no version row SHALL appear between the check and the commit (R31, ADR-0015, ADR-0202).

#### Scenario: Encoding change and a new recipe at the same time
- **GIVEN** the live machine `M9` with no recipe
- **AND** `SetMachineStringEncoding` on `M9` holds the lock of the machine row
- **WHEN** a ProcessEngineer runs `CreateRecipe` on `M9`
- **THEN** `CreateRecipe` waits until `SetMachineStringEncoding` commits
- **AND** the system creates the recipe on `M9` with the encoding `Utf8`

#### Scenario: New recipe first
- **GIVEN** the live machine `M9` with no recipe
- **AND** `CreateRecipe` on `M9` holds its lock of the machine row
- **WHEN** a ProcessEngineer runs `SetMachineStringEncoding` on `M9` with the encoding `Utf8`
- **THEN** `SetMachineStringEncoding` waits until `CreateRecipe` commits
- **AND** the system rejects the command with `409 E-PLT-054`

### Requirement: Permission to set the STRING encoding
`SetMachineStringEncoding` SHALL check `MachineManage` as the first statement (R28, A9).

#### Scenario: Operator sets an encoding
- **GIVEN** a user with the role Operator
- **WHEN** the user sends `POST /machines/M9/string-encoding`
- **THEN** the system answers `403 E-WEB-002`
- **AND** the system writes one `security_event` row and does not change the machine

### Requirement: STRING encoding in read-only mode
In read-only mode, `SetMachineStringEncoding` SHALL return `503 E-WEB-006` and write nothing (A24).

#### Scenario: Set in read-only mode
- **GIVEN** the system is in read-only mode
- **WHEN** a ProcessEngineer sends `POST /machines/M9/string-encoding`
- **THEN** the system answers `503 E-WEB-006`
- **AND** the encoding of `M9` and the audit log do not change

### Requirement: Reserved names on CODESYS and TwinCAT
On `CodesysIec` and `TwinCat3`, a command SHALL reject a struct name of the 15 names of ADR-0203 (c), in any case. It SHALL reject a member name of the 184 keywords of ADR-0203 (d), in any case. It SHALL check the data that it writes and the stored struct revision that a written type text names directly. A stored struct stays readable. The preview of the parameter form SHALL run the same check. An unchanged stored type and `RebindTypeRevision` SHALL keep it (R11, R13, R38, ADR-0203).

#### Scenario: Compiler type name as a struct name on TwinCAT
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `VERSION` with the members `major` and `minor` of type `INT`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"
- **AND** the system creates no type

#### Scenario: Library type name in another case on CODESYS
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `st_amsaddr` with the members `port` and `net` of type `UINT`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"

#### Scenario: Keyword as a member name on CODESYS
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Coil` with the members `END_IF` and `S` of type `BOOL`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved member name"
- **AND** the system creates no type

#### Scenario: UNION as a member name on TwinCAT
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Pair` with the members `union` and `b` of type `INT`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved member name"

#### Scenario: Type name as a member name on CODESYS
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Flags` with the members `BIT` and `XWORD` of type `BOOL`
- **THEN** the system creates the struct `ST_Flags@1`

#### Scenario: Keyword as a member name on S7
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Coil` with the members `END_IF` and `S` of type `BOOL`
- **THEN** the system creates the struct `ST_Coil@1`

#### Scenario: Type text with a stored reserved struct
- **GIVEN** the machine `M8` with the struct `VERSION@1`, stored before ADR-0203, and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `VERSION@1`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"

#### Scenario: Valid struct name with a stored keyword member
- **GIVEN** the machine `M9` with the platform `CodesysIec` and the struct `ST_Coil@1` with the members `END_IF` and `S`, stored before ADR-0203
- **AND** the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ST_Coil@1`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved member name"
- **AND** the draft does not change

#### Scenario: Member type that names a stored reserved struct
- **GIVEN** the machine `M8` with the struct `VERSION@1`, stored before ADR-0203
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Build` with the members `ver` of type `VERSION@1` and `count` of type `INT`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name"
- **AND** the system creates no type

#### Scenario: Stored reserved struct in the preview of the parameter form
- **GIVEN** the draft version 3 of `R-100` on `M8` with the parameter `VER` of type `VERSION@1` and the parameter `START` of type `INT`, both stored before ADR-0203
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form, and of the edit form of `START`, with the type text `VERSION@1`
- **THEN** each form shows `E-PLT-013` with the reason "reserved name" (ADR-0203 (j1))
- **AND** the preview of the edit form of `VER` with the type text `VERSION@1` shows the value fields and no error

#### Scenario: Stored keyword member in the preview of the parameter form
- **GIVEN** the struct `ST_Coil@1` on `M9` with the members `END_IF` and `S`, stored before ADR-0203
- **AND** the draft version 3 of `R-100` on `M9` with the parameter `COIL` of type `ST_Coil@1` and the parameter `START` of type `INT`
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form, and of the edit form of `START`, with the type text `ST_Coil@1`
- **THEN** each form shows `E-PLT-013` with the reason "reserved member name" (ADR-0203 (j1))
- **AND** the preview of the edit form of `COIL` with the type text `ST_Coil@1` shows the value fields and no error

#### Scenario: Unchanged stored type keeps a reserved struct
- **GIVEN** the draft version 3 of `R-100` on `M8` with the parameter `VER` of type `VERSION@1`, stored before ADR-0203
- **WHEN** a ProcessEngineer runs `UpdateParameterDefinition` on `VER` with a new description and the same type text
- **THEN** the system stores the new description
- **AND** the parameter `VER` keeps the type `VERSION@1`

#### Scenario: Rebind keeps a reserved struct
- **GIVEN** the draft version 3 of `R-100` on `M8` with the parameter `VER` of type `VERSION@1`, stored before ADR-0203
- **WHEN** a ProcessEngineer runs `RebindTypeRevision` on version 3
- **THEN** the system does not reject the command with `E-PLT-013`
- **AND** the parameter `VER` keeps the type `VERSION@1`

#### Scenario: Stored reserved struct stays approvable
- **GIVEN** the draft version 3 of `R-100` on `M8` with the parameter `VER` of type `VERSION@1`, stored before ADR-0203
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system approves version 3

#### Scenario: Proposals leave out a stored reserved struct
- **GIVEN** the machine `M8` with the structs `VERSION@1`, stored before ADR-0203, and `ST_Zone@1`
- **WHEN** a ProcessEngineer opens the parameter form of a draft of `M8`
- **THEN** the type proposals hold `ST_Zone@1`
- **AND** the type proposals do not hold `VERSION@1`

### Requirement: Two members of a struct on CODESYS
On `CodesysIec`, the system SHALL create a struct only with 2 to 1024 members. One member SHALL give `E-PLT-013` with the reason "too few members". No member SHALL still give `E-PLT-016` on every platform. A command SHALL also apply the rule to the stored struct revision that a written type text names directly. The preview of the parameter form SHALL run the same check. A stored struct with one member SHALL stay readable, and `RebindTypeRevision` SHALL keep it (R11, R13, R38, ADR-0204).

#### Scenario: One member on CODESYS
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_One` with the member `value` of type `INT`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "too few members"
- **AND** the system creates no type

#### Scenario: One member on TwinCAT
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_One` with the member `value` of type `INT`
- **THEN** the system creates the struct `ST_One@1`

#### Scenario: No member on CODESYS
- **GIVEN** the machine `M9` with the platform `CodesysIec`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Empty` with no member
- **THEN** the system rejects the command with `E-PLT-016`

#### Scenario: Type text with a stored one-member struct
- **GIVEN** the machine `M9` with the struct `ST_One@1` with one member, stored before ADR-0204, and the draft version 3 of `R-100`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[1..4] OF ST_One@1`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "too few members"

#### Scenario: Member type that names a stored one-member struct
- **GIVEN** the machine `M9` with the struct `ST_One@1` with one member, stored before ADR-0204
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Pair` with the members `first` of type `ST_One@1` and `second` of type `INT`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "too few members"
- **AND** the system creates no type

#### Scenario: Stored one-member struct in the preview of the parameter form
- **GIVEN** the struct `ST_One@1` with one member on `M9`, stored before ADR-0204
- **AND** the draft version 3 of `R-100` on `M9` with the parameter `ONE` of type `ST_One@1` and the parameter `START` of type `INT`
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form, and of the edit form of `START`, with the type text `ST_One@1`
- **THEN** each form shows `E-PLT-013` with the reason "too few members" (ADR-0204 (d1))
- **AND** the preview of the edit form of `ONE` with the type text `ST_One@1` shows the value fields and no error

#### Scenario: Stored one-member struct stays approvable
- **GIVEN** the draft version 3 of `R-100` on `M9` with the parameter `ONE` of type `ST_One@1`, stored before ADR-0204
- **WHEN** a ProcessEngineer runs `ApproveVersion` on version 3
- **THEN** the system approves version 3

#### Scenario: Proposals leave out a stored one-member struct
- **GIVEN** the machine `M9` with the structs `ST_One@1` with one member, stored before ADR-0204, and `ST_Zone@1` with two members
- **WHEN** a ProcessEngineer opens the parameter form of a draft of `M9`
- **THEN** the type proposals hold `ST_Zone@1`
- **AND** the type proposals do not hold `ST_One@1`

#### Scenario: Proposals leave out a name whose latest revision is refused
- **GIVEN** the machine `M9` with the struct `ST_X@1` with two members and the struct `ST_X@2` with one member, both stored before ADR-0204
- **WHEN** a ProcessEngineer opens the parameter form of a draft of `M9`
- **THEN** the type proposals hold no revision of `ST_X`

### Requirement: Vendor aliases of type names
A written type text SHALL accept the aliases `TOD`, `DT`, `LTIME_OF_DAY`, and `LDATE_AND_TIME` of a primitive name on every platform. The system SHALL store, show, and export the catalog name. `DT@1` SHALL stay a struct reference text. A written `DT@1`, `TOD@1`, `LTIME_OF_DAY@1`, or `LDATE_AND_TIME@1` SHALL give `E-PLT-013` with the reason "reserved name". `T`, `D`, and `LD` SHALL stay grammar errors (R11, R12, R38, ADR-0206).

#### Scenario: TOD as a parameter type
- **GIVEN** the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `START` and the type `TOD`
- **THEN** the system adds the parameter `START` with the type `TIME_OF_DAY`
- **AND** the export document of a later approved version holds `TIME_OF_DAY` for `START`

#### Scenario: Alias as the element of an array
- **GIVEN** the draft version 3 of `R-100` on `M5`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the tag `STAMPS` and the type `ARRAY[1..2] OF DT`
- **THEN** the system adds the parameter `STAMPS` with the type `ARRAY[1..2] OF DATE_AND_TIME`

#### Scenario: Alias as a member type
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer runs `DefineUdt` for `ST_Shift` with the members `start` of type `LTIME_OF_DAY` and `stamp` of type `LDATE_AND_TIME`
- **THEN** the system creates the struct `ST_Shift@1` with the member types `LTOD` and `LDT`

#### Scenario: Alias with a revision number
- **GIVEN** the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `DT@1`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "reserved name" (ADR-0206 (d1))
- **AND** the draft does not change

#### Scenario: Alias in the parameter form
- **GIVEN** the draft version 3 of `R-100` on `M9` with the parameter `START` of type `INT`
- **WHEN** a ProcessEngineer sends the edit form of `START` with the type text `TOD`
- **THEN** the system stores the type `TIME_OF_DAY` for `START`

#### Scenario: Literal prefix as a type name
- **GIVEN** the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `T`
- **THEN** the system rejects the command with `E-PLT-013` and the reason "the text does not match the type grammar"

### Requirement: Reserved struct reference in the preview of the parameter form
The preview of the parameter form SHALL check the type text of the add form and a changed type text of the edit form. A parsed struct reference with a reserved name of ADR-0143 (c), or of ADR-0186 (a) on S7, SHALL give `E-PLT-013` with the reason "reserved name". An unchanged type text SHALL keep its stored struct. Its parsed canonical text equals the stored type text of the edited parameter (R11, R12, R38, ADR-0206).

#### Scenario: Alias with a revision number in the preview of the parameter form
- **GIVEN** the draft version 3 of `R-100` on `M9`, and `M9` has no struct `DT@1`
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form with the type text `DT@1`
- **THEN** the form shows `E-PLT-013` with the reason "reserved name" and not the reason "unknown struct" (ADR-0206 (d3))

#### Scenario: Alias with a revision number of a stored struct in the preview of the add form
- **GIVEN** the draft version 3 of `R-100` on `M9`, and `M9` holds the struct `DT@1`, stored before ADR-0143
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form with the type text `DT@1`
- **THEN** the form shows `E-PLT-013` with the reason "reserved name" (ADR-0206 (d3))

#### Scenario: Changed type text with an alias and a revision number in the preview of the edit form
- **GIVEN** the draft version 3 of `R-100` on `M9` with the parameter `START` of type `INT`, and `M9` holds the struct `DT@1`, stored before ADR-0143
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the edit form of `START` with the type text `DT@1`
- **THEN** the form shows `E-PLT-013` with the reason "reserved name" (ADR-0206 (d3))

#### Scenario: Unchanged type text with an alias and a revision number in the preview of the edit form
- **GIVEN** the draft version 3 of `R-100` on `M9` with the parameter `STAMP` of type `DT@1`, and `M9` holds the struct `DT@1`, stored before ADR-0143
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the edit form of `STAMP` with the type text `DT@1`
- **THEN** the form shows the value fields of `DT@1` and no error (ADR-0143 (i2), ADR-0206 (d3))

#### Scenario: Siemens reserved name in the preview of the add form
- **GIVEN** the draft version 3 of `R-100` on `M5` with the platform `S7_1500`, and a draft of `M8` with the platform `TwinCat3`
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form of each draft with the type text `BEGIN@9`
- **THEN** the form of `M5` shows `E-PLT-013` with the reason "reserved name" (ADR-0186 (a), ADR-0206 (d3))
- **AND** the form of `M8` shows `E-PLT-013` with the reason "unknown struct"

#### Scenario: Canonical text of an unchanged type in the preview of the edit form
- **GIVEN** the struct `DT@1` on `M9`, stored before ADR-0143
- **AND** the draft version 3 of `R-100` on `M9` with the parameter `STAMPS` of type `ARRAY[0..7] OF DT@1`
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the edit form of `STAMPS` with the type text `ARRAY[-0..007] OF DT@1`
- **THEN** the form shows the value fields of `ARRAY[0..7] OF DT@1` and no error, because the parsed text writes `ARRAY[0..7] OF DT@1` (ADR-0206 (d3))

#### Scenario: Primitive name in exact case in the preview of the add form
- **GIVEN** the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form with the type text `INT@1`
- **THEN** the form shows `E-PLT-013` with the reason "unknown struct" of the request parser (ADR-0206 (d3))

### Requirement: Type texts outside the type grammar
The system SHALL reject an open array, a pointer, and a reference as a type text with `E-PLT-013` on every platform (R11, R12, R38, ADR-0209).

#### Scenario: Open array
- **GIVEN** the draft version 3 of `R-100` on `M9`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `ARRAY[*] OF INT`
- **THEN** the system rejects the command with `E-PLT-013`

#### Scenario: Pointer and reference
- **GIVEN** the draft version 3 of `R-100` on `M8`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `POINTER TO INT` or `REFERENCE TO INT`
- **THEN** the system rejects each command with `E-PLT-013`

### Requirement: WSTRING length of zero
The system SHALL reject the type text `WSTRING(0)` with `E-PLT-013` on every platform with `WSTRING` (R11, R12, R38).

#### Scenario: WSTRING of length zero on TwinCAT
- **GIVEN** the draft version 3 of `R-100` on `M8`
- **WHEN** a ProcessEngineer runs `AddParameter` on version 3 with the type `WSTRING(0)`
- **THEN** the system rejects the command with `E-PLT-013`

### Requirement: Archive of a machine with a pending load request
`ArchiveMachine` SHALL end a `pending` load request of the machine in its commit. A live `pending` request, before its claim deadline, SHALL get the state `cancelled` and one `RecipeLoadCancelled` entry. The actor of that entry SHALL be the person who runs `ArchiveMachine`. An overdue `pending` request SHALL get the state `expired` and one `RecipeLoadExpired` entry (R05, R20, A55).

#### Scenario: Machine with a pending request
- **GIVEN** the machine `M12` without a live draft and a load request of `M12` in the state `pending` before its claim deadline
- **WHEN** a ProcessEngineer runs `ArchiveMachine` on `M12`
- **THEN** the system sets the archive time of `M12`
- **AND** the load request has the state `cancelled`
- **AND** the audit log holds one `RecipeLoadCancelled` entry and one `MachineArchived` entry

#### Scenario: Machine with an overdue pending request
- **GIVEN** the machine `M12` without a live draft and a load request of `M12` in the stored state `pending` after its claim deadline
- **WHEN** a ProcessEngineer runs `ArchiveMachine` on `M12`
- **THEN** the system sets the archive time of `M12`
- **AND** the load request has the state `expired`
- **AND** the audit log holds one `RecipeLoadExpired` entry and one `MachineArchived` entry

### Requirement: Fields of each communication mode
The system SHALL accept a connection field only when the mode of the record uses it. `S7Comm` uses the host, the rack, and the slot. `OpcUa`, `Ads`, `CodesysV3`, `ModbusTcp`, and `RestApi` use the host, the port, and the address. A field that the platform has and the mode does not use SHALL give `E-PLT-028` (R15, R38, A47).

#### Scenario: OPC UA record of an S7-1500 machine
- **GIVEN** the live machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer runs `SetPlcConnection` on `M5` with the mode `OpcUa`, the host `10.0.0.5`, the port `4840`, the address `opc.tcp://10.0.0.5:4840`, the login `adapter`, and a password
- **THEN** the system stores the record with the mode `OpcUa` and without a rack and a slot

#### Scenario: Rack with OPC UA on an S7 platform
- **GIVEN** the live machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer sends the mode `OpcUa`, all fields of `OpcUa`, and the rack `0`
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `rack`
- **AND** the record of `M5` does not change

#### Scenario: Port with S7 comm
- **GIVEN** the live machine `M5` with the platform `S7_1500`
- **WHEN** a ProcessEngineer sends the mode `S7Comm`, the host, the rack, the slot, and the port `102`
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `port`

#### Scenario: Port missing with OPC UA on an S7 platform
- **GIVEN** the live machine `M5` with the platform `S7_1200`
- **WHEN** a ProcessEngineer sends the mode `OpcUa`, the host, the address, the login, a password, and no port
- **THEN** the system rejects the command with `422 E-PLT-023` for the field `port`

### Requirement: Stored form of the mode S7Comm
The database SHALL store the mode `S7Comm` as `comm_mode` null. The system SHALL read an S7 record with `comm_mode` null as a record in the mode `S7Comm`. An empty mode field on an S7 platform SHALL select `S7Comm` (R31, A47).

#### Scenario: S7 record from the previous release
- **GIVEN** the S7 record of `M5` that the previous release stored with `comm_mode` null
- **WHEN** a user with `RecipeView` opens the page of `M5`
- **THEN** the page shows the mode `S7Comm`

#### Scenario: Save with the mode S7Comm
- **GIVEN** the live machine `M5` with the platform `S7_1500` and no record
- **WHEN** a ProcessEngineer runs `SetPlcConnection` on `M5` with the mode `S7Comm`, the host, the rack, and the slot
- **THEN** the row of `M5` in `plc_connection` holds `comm_mode` null

#### Scenario: Save with an empty mode field
- **GIVEN** the live machine `M3` with the platform `S7_300` and no record
- **WHEN** a ProcessEngineer sends the host, the rack, the slot, and an empty mode field
- **THEN** the system stores the record in the mode `S7Comm`

### Requirement: Database rule of the communication modes
The database SHALL refuse a connection row whose mode the platform does not permit. It SHALL refuse an S7 row in `OpcUa` with a rack or a slot, or without a port, an address, or `db_number`. It SHALL refuse a row in `RestApi` whose address breaks the address rule of `RestApi`. An address with userinfo, a query, or a fragment breaks it (R15, R38, A47, I21).

#### Scenario: OPC UA row of an S7-1500 machine
- **GIVEN** the machine `M5` with the platform `S7_1500` and the data block number `100`
- **WHEN** an `INSERT` as `recipe_app` writes a row of `M5` in `OpcUa` with a port, an address, `db_number` `100`, a login, a ciphertext, and no rack
- **THEN** the database stores the row

#### Scenario: OPC UA row of an S7-300 machine
- **GIVEN** the machine `M3` with the platform `S7_300` and the data block number `10`
- **WHEN** an `INSERT` as `recipe_app` writes a row of `M3` in `OpcUa` with a port, an address, `db_number` `10`, a login, a ciphertext, and no rack
- **THEN** the database stores the row

#### Scenario: REST row of an S7 machine
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** an `INSERT` statement as `recipe_app` writes a row of `M5` with the mode `RestApi`
- **THEN** the database rejects the statement with a check violation

#### Scenario: OPC UA row with a rack
- **GIVEN** the machine `M5` with the platform `S7_1500`
- **WHEN** an `INSERT` statement as `recipe_app` writes a row of `M5` with the mode `OpcUa` and the rack `0`
- **THEN** the database rejects the statement with a check violation

#### Scenario: REST row with an OPC UA address
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** an `INSERT` statement as `recipe_app` writes a row of `M8` with the mode `RestApi` and the address `opc.tcp://10.0.0.8:4840`
- **THEN** the database rejects the statement with a check violation

#### Scenario: REST row with userinfo in the address
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** an `INSERT` statement as `recipe_app` writes a row of `M8` with the mode `RestApi` and the address `https://adapter:secret@10.0.0.8/api`
- **THEN** the database rejects the statement with a check violation

#### Scenario: REST row with a query in the address
- **GIVEN** the machine `M8` with the platform `TwinCat3`
- **WHEN** an `INSERT` statement as `recipe_app` writes a row of `M8` with the mode `RestApi` and the address `https://10.0.0.8/api?token=abc`
- **THEN** the database rejects the statement with a check violation

### Requirement: Record in a new mode on the connection route v1
`GET /export/v1/machines/{code}/connection?recipe={ref}` SHALL refuse a record in `OpcUa` on an S7 platform or in `RestApi` with `409 E-PLT-056`. The refusal SHALL come before the audit insert. The answer SHALL name the mode of the record and hold no other field of the record (no host, port, address, db_number, login, or password). The route SHALL keep the document of every other record (R03, R31, A47).

#### Scenario: OPC UA record of an S7 machine on the v1 route
- **GIVEN** the record of `M5` with the platform `S7_1500` and the mode `OpcUa`
- **AND** the recipe `R-200` of `M5`
- **WHEN** the `ExportClient` account sends the request of the v1 route for `M5` and `R-200`
- **THEN** the system answers `409 E-PLT-056` and with the mode of the record and no other field (no host, port, address, db_number, login, or password)
- **AND** the audit log holds no new `PlcConnectionExported` entry

#### Scenario: S7 comm record on the v1 route
- **GIVEN** the record of `M5` with the platform `S7_1500` and the mode `S7Comm`
- **WHEN** the `ExportClient` account sends the request of the v1 route for `M5` and `R-200`
- **THEN** the document holds `schema_version` `"1"`, the host, the rack, the slot, and `db_number`
- **AND** the document holds no field `comm_mode`

#### Scenario: REST record on the v1 route
- **GIVEN** the record of `M8` with the platform `TwinCat3` and the mode `RestApi`
- **WHEN** the `ExportClient` account sends the request of the v1 route for `M8` and `R-300`
- **THEN** the system answers `409 E-PLT-056` and with the mode of the record and no other field (no host, port, address, db_number, login, or password)

### Requirement: Connection document v2
`GET /export/v2/machines/{code}/connection?recipe={ref}` SHALL give the record of every mode with `schema_version` `"2"`. It SHALL have the guard, the HTTP Basic check, the permission, the errors, and the audit entry of the v1 route. `connection.comm_mode` SHALL always be present (R03, A32, A45, A47).

#### Scenario: S7 comm record in the document v2
- **GIVEN** the record of `M5` with the platform `S7_1500`, the mode `S7Comm`, and the data block number `100`
- **WHEN** the `ExportClient` account sends the request of the v2 route for `M5` and `R-200`
- **THEN** the document holds `schema_version` `"2"` and `connection.comm_mode` `"S7Comm"`
- **AND** the document holds the host, the rack, the slot, and `db_number` `100`, and no port and no address

#### Scenario: OPC UA record of an S7 machine in the document v2
- **GIVEN** the record of `M5` with the platform `S7_1500`, the mode `OpcUa`, a login, a stored password, and the data block number `100`
- **WHEN** the `ExportClient` account sends the request of the v2 route for `M5` and `R-200`
- **THEN** the document holds the host, the port, the address, `comm_mode` `"OpcUa"`, the login, the password, and `db_number` `100`
- **AND** the document holds no rack and no slot

#### Scenario: REST record in the document v2
- **GIVEN** the record of `M8` with the platform `TwinCat3`, the mode `RestApi`, and the address `https://10.0.0.8/api`
- **WHEN** the `ExportClient` account sends the request of the v2 route for `M8` and `R-300`
- **THEN** the document holds `comm_mode` `"RestApi"` and the address `https://10.0.0.8/api`
- **AND** the audit log holds one entry `PlcConnectionExported` with the schema version `"2"` and without the password

#### Scenario: Person account on the v2 route
- **GIVEN** the ProcessEngineer account `anna`
- **WHEN** a request of the v2 route for `M8` carries the Basic credentials of `anna`
- **THEN** the system answers `401 E-IDN-003` and gives no field of the record

#### Scenario: Read of the v2 route in read-only mode
- **GIVEN** the system is in read-only mode
- **WHEN** the `ExportClient` account reads the record of `M8` through the v2 route for `R-300`
- **THEN** the system answers `200` and writes the audit entry `PlcConnectionExported`

### Requirement: Machine identity of a connection save
`SetPlcConnection` SHALL compare the sent `machine_id` with the id of the live machine with the code. Another id SHALL refuse the command with `409 E-PLT-057`. The refusal SHALL come before every field fault, and the record SHALL NOT change (R29, R31, A32, A47).

#### Scenario: Form of an archived machine after a reuse of the code
- **GIVEN** a connection form of the old machine `M1` with `row_version` 1 and the mode `S7Comm`
- **AND** a second user archived the old `M1`, created a new `M1` on the same platform, and saved its record in `OpcUa` with a password
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1` and `row_version` 1
- **THEN** the system answers `409 E-PLT-057`
- **AND** the record and the stored password of the new `M1` do not change, and the audit log gets no entry

#### Scenario: Form of another machine with a bad field
- **GIVEN** the new machine `M1` after a reuse of the code `M1`
- **WHEN** a ProcessEngineer sends the form of the old `M1` with the port `0`
- **THEN** the system answers `409 E-PLT-057` and no field line

#### Scenario: Form of the live machine
- **GIVEN** the record of `M8` with `row_version` 4
- **WHEN** a ProcessEngineer sends a valid record with the `machine_id` of `M8` and `row_version` 4
- **THEN** the system stores the record with `row_version` 5

### Requirement: Row version of the unlocked read of a connection save
`SetPlcConnection` SHALL read the stored record and its `row_version` without a lock before the transaction. Under the lock, the locked `row_version` SHALL equal the sent value and the value of the unlocked read. Any difference SHALL refuse the command with `409 E-WEB-013`, and the record SHALL NOT change (R29, R31, A47).

#### Scenario: Save between the unlocked read and the lock
- **GIVEN** the record of `M8` with `row_version` 4, the mode `OpcUa`, the host `10.0.0.8`, a login, and a stored password
- **AND** request R sends the host `10.0.0.8`, an empty password field, and `row_version` 5, and R reads `row_version` 4 without a lock
- **WHEN** another save commits the host `10.0.0.99` and a new password with `row_version` 5 before R takes the lock
- **THEN** R gets `409 E-WEB-013`
- **AND** the record keeps the host `10.0.0.99` and the new password, and the audit log gets no entry for R

#### Scenario: No race
- **GIVEN** the record of `M8` with `row_version` 4
- **WHEN** a ProcessEngineer sends a valid record with `row_version` 4 and no other save runs
- **THEN** the system stores the record with `row_version` 5

### Requirement: Machine identity of a machine command
`RenameMachine`, `ArchiveMachine`, `SetMachineDataBlock`, and `SetMachineStringEncoding` SHALL compare the sent `machine_id` with the id of the live machine with the code. Another id SHALL refuse the command with `409 E-PLT-059` before every field fault. The machine SHALL NOT change, and the audit log SHALL get no entry (R29, R38, A32).

#### Scenario: Old rename form after a reuse of the code
- **GIVEN** a rename form of the old machine `M1` that the server rendered before an archive of `M1`
- **AND** a second user archived the old `M1` and created a new `M1`
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1` and a new name
- **THEN** the system answers `409 E-PLT-059`
- **AND** the name of the new `M1` does not change, and the audit log gets no entry

#### Scenario: Old archive form after a reuse of the code
- **GIVEN** an archive form of the old machine `M1` after an archive of `M1` and a new machine with the code `M1`
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1`
- **THEN** the system answers `409 E-PLT-059`
- **AND** the new `M1` stays live, and the audit log gets no entry

#### Scenario: Old data block form after a reuse of the code
- **GIVEN** a data block form of the old S7 machine `M1` after an archive of `M1` and a new S7 machine with the code `M1`
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1` and the number `200`
- **THEN** the system answers `409 E-PLT-059`
- **AND** the data block number of the new `M1` and its connection record do not change

#### Scenario: Old STRING encoding form after a reuse of the code
- **GIVEN** a STRING encoding form of the old `CodesysIec` machine `M1` after an archive of `M1` and a new `CodesysIec` machine with the code `M1`
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1` and the encoding `Utf8`
- **THEN** the system answers `409 E-PLT-059`
- **AND** the encoding of the new `M1` does not change

#### Scenario: Reuse of the code during a data block command
- **GIVEN** a data block form of the S7 machine `M1` with the `machine_id` of `M1`
- **AND** a second user archives `M1` and creates a new S7 machine `M1` after the command reads the machine
- **WHEN** the command locks the machine
- **THEN** the command locks the machine of its one read and refuses the archived machine
- **AND** the data block number of the new `M1` does not change

#### Scenario: Old form with a bad field
- **GIVEN** a STRING encoding form of the old `CodesysIec` machine `M1`
- **AND** the new S7 machine `M1` after an archive of the old `M1` and a reuse of the code
- **WHEN** a ProcessEngineer sends the old form with the encoding `Utf8`
- **THEN** the system answers `409 E-PLT-059` and not `422 E-PLT-053`

#### Scenario: Form of the live machine
- **GIVEN** the live machine `M8`
- **WHEN** a ProcessEngineer sends the rename form with the `machine_id` of `M8` and a new name
- **THEN** the system stores the new name and writes one `MachineRenamed` entry

### Requirement: Machine identity of a unit or UDT command
`AddUnit`, `RenameUnit`, `ArchiveUnit`, and `DefineUdt` SHALL compare the sent `machine_id` with the id of the live machine with the code. Another id SHALL refuse the command with `409 E-PLT-059` before every field fault. No unit and no type SHALL change, and the audit log SHALL get no entry (R29, R38, A32).

#### Scenario: Old add form of a unit after a reuse of the code
- **GIVEN** an add form of a unit under `U1` of the old machine `M1`
- **AND** a second user archived the old `M1` and created a new `M1`
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1` and the segment `2`
- **THEN** the system answers `409 E-PLT-059`
- **AND** the new `M1` gets no unit `U1.2`

#### Scenario: Old rename form of the main unit after a reuse of the code
- **GIVEN** a rename form of the unit `U1` of the old machine `M1` after an archive of `M1` and a new machine with the code `M1`
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1` and a new name
- **THEN** the system answers `409 E-PLT-059`
- **AND** the name of `U1` of the new `M1` does not change

#### Scenario: Old archive form of a unit after a reuse of the code
- **GIVEN** an archive form of the unit `U1.2` of the old machine `M1`
- **AND** a new machine `M1` with a live unit `U1.2` after an archive of the old `M1`
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1`
- **THEN** the system answers `409 E-PLT-059`
- **AND** the unit `U1.2` of the new `M1` stays live

#### Scenario: Old UDT form after a reuse of the code
- **GIVEN** a UDT form of the old machine `M1` after an archive of `M1` and a new machine with the code `M1`
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1`, a new type name, and one valid member
- **THEN** the system answers `409 E-PLT-059`
- **AND** the type catalog of the new `M1` does not change

#### Scenario: Old revision form of a UDT after a reuse of the code
- **GIVEN** a revision form of the type `ST_Zone` of the old machine `M1`
- **AND** a new machine `M1` with its own type `ST_Zone` after an archive of the old `M1`
- **WHEN** a ProcessEngineer sends the old form with the `machine_id` of the old `M1` and a changed member
- **THEN** the system answers `409 E-PLT-059`
- **AND** `ST_Zone` of the new `M1` gets no new revision

#### Scenario: Unit form of the live machine
- **GIVEN** the live machine `M8`
- **WHEN** a ProcessEngineer sends the add form of a unit with the `machine_id` of `M8`, the parent `U1`, and the segment `2`
- **THEN** the system adds the unit `U1.2` to `M8` and writes one audit entry

### Requirement: Leaf path length in the preview of the parameter form
When the preview of the parameter form adds an array row in memory, it SHALL check the longest leaf path of the tree like `EnsureDerivedType`. A path above `budget.leaf_path_bytes` bytes SHALL give `E-PLT-018` under the field `type` before a save. A preview that adds no array row SHALL run no such check (R13, R39, A26, ADR-0244).

#### Scenario: New array with a long leaf path
- **GIVEN** the draft version 3 of `R-100` on `M9`, and `M9` holds the struct `ST_Deep@1` with a longest leaf path of 125 bytes
- **AND** `M9` has no array type `ARRAY[1000..1001] OF ST_Deep@1`
- **AND** the add form holds no previous preview type
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form with that type text
- **THEN** the form shows `E-PLT-018` for the leaf path length under the field `type`
- **AND** the preview shows no leaf rows

#### Scenario: Refused preview keeps the previous grid
- **GIVEN** the add form of the draft version 3 of `R-100` on `M9` with the previous preview type `ARRAY[1..4] OF ST_Motor@1`
- **AND** a sent value text in each leaf row of that grid
- **WHEN** a ProcessEngineer sends the preview `fields=1` with the type text `ARRAY[1000..1001] OF ST_Deep@1`
- **THEN** the form shows `E-PLT-018` under the field `type`
- **AND** the preview shows the leaf rows of `ARRAY[1..4] OF ST_Motor@1`
- **AND** each leaf row keeps its sent value text

#### Scenario: Stored array with a long leaf path
- **GIVEN** the draft version 3 of `R-100` on `M9`, and `M9` holds a stored array type whose longest leaf path has 140 bytes
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form with the type text of that stored array
- **THEN** the preview shows the leaf rows of the array and no `E-PLT-018`

#### Scenario: New array with a short leaf path
- **GIVEN** the draft version 3 of `R-100` on `M9`, and `M9` holds the struct `ST_Motor@1` with a longest leaf path of 20 bytes
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form with the type text `ARRAY[1..4] OF ST_Motor@1`
- **THEN** the preview shows the leaf rows of the array and no `E-PLT-018`
