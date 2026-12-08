## ADDED Requirements

### Requirement: One field for one load request in a report entry
For each applied entry, the status report SHALL never hold one load request in both fields `pending` and `claimed`. This SHALL also hold when a claim of that request commits during the report. Each field SHALL hold only a request of the machine of the entry (R29, A55).

#### Scenario: Claim during the report
- **GIVEN** the load request `L1` of `M12` in the state `pending` before its claim deadline
- **AND** a claim of `L1` by `plc-m12` that commits while the report of `plc-m12` runs
- **WHEN** `plc-m12` sends a status report for `M12` with `claim: null`
- **THEN** the entry result of `M12` holds `L1` in `pending` or in `claimed`
- **AND** the entry result does not hold `L1` in both fields

#### Scenario: Claimed request without a race
- **GIVEN** the load request `L1` of `M12` in the state `claimed` by `plc-m12`
- **WHEN** `plc-m12` sends a status report for `M12`
- **THEN** the entry result of `M12` holds `L1` in `claimed` and `null` in `pending`

#### Scenario: Claimed request of another machine of the same account
- **GIVEN** the adapter account `plc-m12` that serves `M12` and `M13`
- **AND** the load request `L2` of `M13` in the state `claimed` by `plc-m12`, and no open request of `M12`
- **WHEN** `plc-m12` sends a status report for `M12` with `claim: null`
- **THEN** the entry result of `M12` holds `null` in `pending` and `null` in `claimed`

### Requirement: Failed random source of the next load form
For an HTMX request to `POST /recipes/{ref}/versions/{n}/load`, a failed read of the random bytes of the next load form SHALL give `500 E-WEB-011`. The route SHALL then store no load request and write no audit entry. A request without HTMX SHALL need no random bytes (R29, R31, A55).

#### Scenario: Random source fails before the command
- **GIVEN** the Operator `mhoffman` with an open session and the loadable `Approved` version 3 of `R-100` on `M12`
- **AND** a system that gives no random bytes
- **WHEN** `mhoffman` sends the load form of version 3 with an HTMX request
- **THEN** the server returns `500 E-WEB-011`
- **AND** `M12` has no new load request and no new audit entry `RecipeLoadRequested`

#### Scenario: Request without HTMX and a failed random source
- **GIVEN** the Operator `mhoffman` with an open session and the loadable `Approved` version 3 of `R-100` on `M12`
- **AND** a system that gives no random bytes
- **WHEN** `mhoffman` sends the load form of version 3 with the `load_request_id` `L1` and without HTMX
- **THEN** the server returns `303` to the page of `M12`
- **AND** `M12` has the new load request `L1` and one new audit entry `RecipeLoadRequested`

#### Scenario: Fresh form after a stored request
- **GIVEN** the Operator `mhoffman` with an open session and the loadable `Approved` version 3 of `R-100` on `M12`
- **WHEN** `mhoffman` sends the load form of version 3 with the `load_request_id` `L1` and an HTMX request
- **THEN** the answer holds the request `L1` and a load form with a new `load_request_id` other than `L1`

### Requirement: Integer fields of an adapter body
An adapter route SHALL read `seq`, `version`, and `vendor_code` only from a JSON number in the range of the field. That number SHALL have only digits and an optional minus sign. Each other JSON value SHALL give `422 E-LNK-009` with the path of the field, also an object with a private key of `serde_json`. The route SHALL then change no link state, lease, load request, or audit entry (R38, A55).

#### Scenario: Object as the sequence number
- **GIVEN** the adapter account `plc-m12`
- **WHEN** `plc-m12` sends `POST /adapter/v1/reports` with `"seq": {"$serde_json::private::Number": "7"}`
- **THEN** the server returns `422 E-LNK-009` with the path `$.seq`
- **AND** the link state of `M12` does not change

#### Scenario: Object with the raw value key as the sequence number
- **GIVEN** the adapter account `plc-m12`
- **WHEN** `plc-m12` sends `POST /adapter/v1/reports` with `"seq": {"$serde_json::private::RawValue": "7"}`
- **THEN** the server returns `422 E-LNK-009` with the path `$.seq`

#### Scenario: Object as the loaded version
- **GIVEN** the adapter account `plc-m12`
- **WHEN** `plc-m12` sends a report whose entry of `M12` holds an object with the key `$serde_json::private::Number` as `loaded.version`
- **THEN** the server returns `422 E-LNK-009` with the path `$.machines[0].loaded.version`

#### Scenario: Object as the vendor code
- **GIVEN** the load request `L1` of `M12` in the state `claimed` by `plc-m12`
- **WHEN** `plc-m12` sends a `failed` result for `L1` with an object with the key `$serde_json::private::Number` as `vendor_code`
- **THEN** the server returns `422 E-LNK-009` with the path `$.vendor_code`
- **AND** `L1` stays `claimed`

#### Scenario: Integer with a zero fraction
- **GIVEN** the adapter account `plc-m12`
- **WHEN** `plc-m12` sends a report with `"seq": 1042.0`
- **THEN** the server returns `422 E-LNK-009` with the path `$.seq`
