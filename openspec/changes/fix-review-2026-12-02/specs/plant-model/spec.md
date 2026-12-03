## ADDED Requirements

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

## MODIFIED Requirements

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
