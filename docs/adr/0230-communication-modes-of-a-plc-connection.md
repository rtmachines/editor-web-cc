# ADR-0230: Communication modes of a PLC connection

Status: Accepted. Amends ADR-0154 (c), (e), (ea) (the modes and the fields of each platform). Amends ADR-0156 (k) (a second S7 form of `plc_connection_shape` before the contract step). Amends ADR-0041 (e) (the answer of a refused `RestApi` form clears the field `address`). Amends ADR-0229 (g) to (j) (its three counts apply only to a rollback to 0.8.0). Amended by ADR-0235 (item (c): a form without `machine_id`, also a form of 0.9.0, gets `422 E-WEB-008`. Item (f): the stored password stays only on the same connection target)
Date: 2026-11-30
Deciders: project owner

## Context

An external adapter loads approved recipes into the PLCs. It reads the connection record of the machine through the transfer route before each load (ADR-0154 (j), (jc), ADR-0227).

These facts shape the decision:

- `domain-model.md` §2.1 gives the record two shapes. The S7 shape holds the host, the rack, and the slot. The IEC shape holds the host, the port, the address, the mode, and an optional login.
- `CommMode` has the values `Ads`, `OpcUa`, `CodesysV3`, and `ModbusTcp`. An S7 record has no mode (ADR-0154 (c), (e), (ea)).
- Release 0.9.0 is the previous image. Its file `crates/recipe-db/src/transaction/plc_connection.rs` writes `comm_mode` `NULL` on each S7 row.
- The same file of 0.9.0 maps an unknown mode, or a mode on an S7 row, to `E-DB-008`.
- `PlcHost` holds a host and never a URL. The mode `Ads` already has an address rule: the AMS Net ID of `E-PLT-026`.
- ADR-0041 (e) keeps each sent text in the form of an error answer. ADR-0154 (h) already keeps the password out of every form value.
- The migration `0012_plc_connection.sql` enforces the shape, the modes, and the credentials of each platform with check constraints.

The owner asked for this on 2026-11-30:

> Siemens PLC: OPC UA or S7 comm. TwinCAT 3: OPC UA, ADS, or REST API. CODESYS: OPC UA or REST API. Generic: OPC UA or REST API. For OPC UA and ADS, the user can assign a name to each recipe parameter.

The owner decided these points of the modes on 2026-11-30:

- R03 and A47 stay. The editor never opens a connection to a PLC. The mode is a stored setting of the connection record for the adapter.
- The platform `Generic` is not in this change. A later change adds it.
- The modes `CodesysV3` and `ModbusTcp` stay. The mode list only grows.
- All three S7 platforms permit `S7Comm` and `OpcUa`. The plan proposed `S7Comm` only on `S7_300`, because no source file of the project covers OPC UA on that controller. The owner changed this default.
- A rollback to 0.9.0 uses only the two counts of this change. The three counts of ADR-0229 apply only to a rollback to 0.8.0.
- The address of `RestApi` holds only a scheme, a host, an optional port, and a path. `E-PLT-055` does not hold the address text.
- If the mode of the sent form is `RestApi` and the server refuses the form, the answer clears the field `address`. This is the same clearing as for the password field. The rule covers `E-PLT-055`, a parse failure of the address, and an `E-WEB-008` of any other field. The address can hold userinfo, which is a secret, so the answer never shows it again. This is an exception to ADR-0041.
- The strict grammar of the `RestApi` address stays. The owner saw this call and kept it.

ADR-0231 records the PLC symbol of a parameter. ADR-0232 records the connection document v2 and its route. ADR-0233 records the migrator step for a concurrent index.

## Decision drivers

- The editor never communicates with a PLC (R03, A47).
- Data safety has priority (R31). A rollback of the image must not misread a stored record.
- The domain checks all external input (R38). A refused text can hold a secret, so no error holds it.
- Every existing row and every current connection document stays unchanged.

## Considered options

### Option A: The database stores `S7Comm` as `comm_mode` `NULL` on an S7 row

- Pros: every existing S7 row already means `S7Comm`, and no row changes. Release 0.9.0 reads each `S7Comm` record after a rollback.
- Cons: the stored value and the domain value differ for one mode. The full row of `PlcConnectionSet` in the audit holds `comm_mode` null for `S7Comm`.

### Option B: The database stores the value `'S7Comm'`

- Pros: the stored value equals the domain value.
- Cons: release 0.9.0 reads every new S7 row as `E-DB-008`. The migration updates each S7 row.

## Decision

The project uses **Option A**.

- (a) Reading of R03. The mode is a stored setting of the connection record for the adapter. The editor opens no connection in any mode. A47 keeps its text.
- (b) Modes of each platform. `CommMode` gets the values `S7Comm` and `RestApi`. The mode list only grows.
  - `S7_300`, `S7_1200`, and `S7_1500` permit `S7Comm` and `OpcUa`. The three S7 platforms have the same mode list and the same fields.
  - `CodesysIec` permits `OpcUa`, `CodesysV3`, `ModbusTcp`, and `RestApi`.
  - `TwinCat3` permits `Ads`, `OpcUa`, `ModbusTcp`, and `RestApi`.
  - The platform `Generic` is not in this decision. A later ADR adds it.
  - I5 and A31 do not change. An `S7_300` parameter still needs `s7_address`, also when the record has the mode `OpcUa`. No draft rule reads the mode.
- (c) Stored form of `S7Comm`. The database stores `S7Comm` as `comm_mode IS NULL` on an S7 row. The system reads an S7 row with `comm_mode` `NULL` as a record in `S7Comm`.
  - The request field `comm_mode` on an S7 platform accepts `S7Comm`, `OpcUa`, or an empty text. An empty text means `S7Comm`, so a form of 0.9.0 still works.
- (d) Fields of each mode. The domain shapes get the names `S7Comm { host, rack, slot }` and `Endpoint { host, port, address, mode, login }`. `Endpoint` never holds `S7Comm`.
  - `S7Comm` uses the host, the rack, and the slot.
  - `OpcUa`, `Ads`, `CodesysV3`, `ModbusTcp`, and `RestApi` use the host, the port, and the address. A mode with credentials also uses the login and the password.
  - With `OpcUa` on an S7 platform, the address is the endpoint text, for example `opc.tcp://10.0.0.9:4840`.
  - The editor does not compare the host and the port with the URL in the address. This rule applies to `OpcUa` and to `RestApi`.
- (e) Errors of a field and a mode.
  - A field that the platform has and the mode does not use gives `E-PLT-028`. On an S7 platform, the rack and the slot with `OpcUa` give it. The port, the address, the login, and the password with `S7Comm` also give it.
  - `E-PLT-022` stays for a field that no mode of the platform uses. That is a rack or a slot on `CodesysIec` or `TwinCat3`.
  - `OpcUa` on an S7 platform never gives `E-PLT-025`. `E-PLT-025` stays for `S7Comm` on an IEC platform and for a mode of another platform.
- (f) Credentials. The rules of the password follow the mode, not the platform.
  - `OpcUa` keeps its rule of ADR-0154 (ea) on every platform. `RestApi` gets the rule of `Ads`: both the login and the password, or neither.
  - Each mode without credentials gives `PasswordPlan::Clear`. These modes are `S7Comm` and `ModbusTcp`.
  - An S7 record in `OpcUa` reads, keeps, replaces, and clears `password_sealed` like an IEC record. A change of an S7 record from `OpcUa` to `S7Comm` deletes the stored password.
  - The editor accepts credentials with an `http://` address of `RestApi`. The adapter decides the transport. The owner saw this call and kept it.
- (g) Data block number. The column `plc_connection.db_number` stays `NOT NULL` on every S7 row in both modes. ADR-0156 (j) keeps this copy until its contract step.
- (h) Database rules. The check constraints of `plc_connection` enforce the modes, the fields, and the credentials of items (b) to (f), as ADR-0154 (b) and (ea) require.
  - `plc_connection_shape` gets a second S7 form. In it, `comm_mode`, the port, the address, and `db_number` are not null. The rack and the slot are null.
  - This change of `plc_connection_shape` comes before the contract step of ADR-0156 (k). That step still drops the copy `db_number`.
  - A new check `plc_connection_rest_address` requires the grammar of item (i) with `RestApi`. No existing row changes.
- (i) Address of `RestApi`. The address is the base URL of the API. The domain, the in-memory store, and the check `plc_connection_rest_address` apply the same rules:
  1. The form is `scheme "://" host [":" port] [path]`. The address also keeps the current rules: 1 to 200 characters and no control character.
  2. The scheme is `http` or `https` in lower case only. `HTTP://` and `Https://` give `E-PLT-055`.
  3. The address needs a host. The host follows the rule of `PlcHost` and of the check `plc_connection_host_format`. It is a dotted IPv4 address, or a DNS name that is not only digits and dots.
  4. An IPv6 literal is not in the grammar, as `PlcHost` refuses it today.
  5. The port is optional. It is a decimal number from 1 to 65535 without a leading zero.
  6. The path is optional. It starts with `/` and holds only letters, digits, `-`, `.`, `_`, `~`, `/`, and `%` with two hex digits.
  7. The characters `@`, `?`, and `#` are not in the grammar. Thus the address can hold no userinfo, no query, and no fragment.
- (ia) Form pattern. The pattern below is POSIX text and also a valid pattern of the Rust crate `regex`. The domain holds it as one `static` regex of `PlcAddress`. It parses the first group with `PlcHost::parse`.

  ```text
  ^https?://([^:/]+)(:(6553[0-5]|655[0-2][0-9]|65[0-4][0-9]{2}|6[0-4][0-9]{3}|[1-5][0-9]{4}|[1-9][0-9]{0,3}))?(/([A-Za-z0-9._~/-]|%[0-9A-Fa-f]{2})*)?$
  ```

  - The check `plc_connection_rest_address` is a conjunction. The address matches the form pattern, and the first group passes the two conditions of `plc_connection_host_format`.
  - The pattern of the host has no `@`, `?`, or `#`, so the host rule refuses userinfo.
  - One table of cases runs against the domain, the in-memory store, and the check. Each case gets the same answer in the three places.
  - The grammar is narrower than RFC 3986. The owner saw this call and kept it. A later ADR can widen the check.
- (j) Error code. An address of `RestApi` outside the grammar gives `422 E-PLT-055`, `PlantError::AddressNotHttpUrl { code }`. The variant and its message hold the machine code and no address text.
- (k) Exception to ADR-0041 (e). If the mode of the sent form is `RestApi` and the server refuses the form, the answer clears the field `address`. The clearing matches the password field. The sent address does not come back in the HTML of the answer.
  - The rule covers `E-PLT-055`, a parse failure of the address, and an `E-WEB-008` of any other field.
  - The other fields keep their sent values. Each error line stands under its own field, as ADR-0041 requires.
- (l) Count `driver_records`. Release 0.9.0 cannot read an S7 row with a mode or a row with `RestApi`. Such a row gives `E-DB-008` on the machine page and on the connection route.
  - The count `driver_records` is the number of S7 rows with a mode plus the number of rows with `RestApi`. ADR-0231 adds the count `symbol_parameters`.
  - The previous image runs on the new schema only when both counts are 0. When a count is not 0, the operator rolls forward or restores the `_premigrate` set (ADR-0229 (j), ADR-0202 (q4)).
  - Before the two counts, the operator stops each adapter and deletes the `app` container, as ADR-0229 (i) requires for its counts.
- (m) Scope of the counts. A rollback to 0.9.0 uses only the two counts of this change. The three counts of ADR-0229 (g) apply only to a rollback from 0.9.0 to 0.8.0.
  - The runbook section "Roll back on the newer schema" gets a new list and one new query for a rollback to 0.9.0. The list of ADR-0229 keeps its scope "from 0.9.0 to 0.8.0".
- (n) Connection route. ADR-0232 gives a record in `OpcUa` on S7 or in `RestApi` to the adapter through the connection document v2. The v1 route refuses such a record with `E-PLT-056`.

## Consequences

### Positive

- A user selects the mode of each record. The adapter reads the mode from the record.
- No existing row changes, and no migration updates a row. Every existing S7 record shows the mode `S7Comm`.
- Release 0.9.0 reads each record in `S7Comm` and each IEC record in an old mode after a rollback.
- No error value and no form answer holds a refused address of `RestApi`.

### Negative

- The S7 form shows the fields of both modes, because the project has no script for a dynamic form (`api.md` §9). The answer lists each field that the selected mode does not use.
- The host and the port stand next to a URL in the address of `OpcUa` and `RestApi`. The design keeps the rule of the current `OpcUa` record.
- One new error code `E-PLT-055` with texts in the bundles `pl` and `en`.
- A user who sends a bad address of `RestApi` enters the full address again.

### Risks and mitigations

- Risk: an image rollback after a first record in a new mode. Mitigation: the count `driver_records` and the runbook step of item (l).
- Risk: the external adapter of 0.9.0 reads a record in a new mode. Mitigation: the v1 route refuses it with `E-PLT-056`, and the adapter stops (ADR-0232).
- Risk: the strict grammar refuses a valid URL of a PLC, for example an IPv6 literal or a sub-delimiter in the path. Mitigation: a later ADR can widen the check.
- Risk: credentials of `RestApi` go over `http://`. Mitigation: the adapter decides the transport. The owner saw this call and kept it.

## Related

- ADR-0041 (error lists), ADR-0154 (PLC connection settings), ADR-0156 (data block number)
- ADR-0202 (rollback counts), ADR-0227 (adapter link), ADR-0229 (upgrade path from 0.8.0)
- ADR-0231 (PLC symbol of a parameter), ADR-0232 (connection document v2), ADR-0233 (migrator step for a concurrent index)
- `overview.md` §7: R03, R15, R20, R31, R38. §9: A31, A47
- Change `openspec/changes/plc-comm-driver`
