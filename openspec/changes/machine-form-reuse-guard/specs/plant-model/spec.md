## ADDED Requirements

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
