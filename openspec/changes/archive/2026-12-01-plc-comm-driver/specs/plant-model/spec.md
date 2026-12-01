## ADDED Requirements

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

## MODIFIED Requirements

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
The system SHALL accept as the password a text of 1 to 128 characters in every mode except `S7Comm`. A record with a login MUST have a password, and a record without a login MUST NOT have one. An empty password field SHALL keep the stored password. A mode without credentials SHALL delete the stored password (R38, A47).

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
- **WHEN** a ProcessEngineer sends the record with an empty password field
- **THEN** the stored password does not change

#### Scenario: Empty field without a stored password
- **GIVEN** the machine `M8` with the platform `TwinCat3` and without a record
- **WHEN** a ProcessEngineer sends the mode `OpcUa`, the login `adapter`, and an empty password field
- **THEN** the system rejects the command with `422 E-PLT-023` for the field `password`

#### Scenario: Password too long
- **WHEN** a ProcessEngineer sends a password of 129 characters
- **THEN** the system rejects the command with `422 E-WEB-008` for the field `password`

#### Scenario: Password on an S7 platform
- **GIVEN** the machine `M3` with the platform `S7_300`
- **WHEN** a ProcessEngineer sends the host, the rack, the slot, no mode, and a password
- **THEN** the system rejects the command with `422 E-PLT-028` for the field `password`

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
