# ADR-0232: Connection document v2

Status: Proposed. Amends ADR-0154 (j) (the route of the connection document v2, and the refusal `E-PLT-056` on the v1 route)
Date: 2026-11-30
Deciders: project owner

## Context

An external adapter loads approved recipes into the PLCs. It reads the connection record of the machine through the transfer route before each load (ADR-0154 (j), (jc), ADR-0227).

ADR-0230 adds new communication modes to the connection record. An S7 record can have the mode `S7Comm` or `OpcUa`. `CodesysIec` and `TwinCat3` get the mode `RestApi`.

These facts shape the decision:

- `GET /export/v1/machines/{code}/connection?recipe={ref}` gives the connection document v1 of `api.md` §6.5.
- An S7 document v1 holds the host, the rack, the slot, and `db_number`. It holds no `comm_mode`. An IEC document v1 holds the port, the address, and `comm_mode`.
- An adapter of release 0.9.0 reads `rack` and `slot` on every S7 document. It knows only the modes `Ads`, `OpcUa`, `CodesysV3`, and `ModbusTcp` on IEC.
- An S7 record in `OpcUa` has no rack and no slot. A record in `RestApi` has a mode value that 0.9.0 does not know.
- ADR-0189 calls a change breaking when it makes a consumer read a field in a new way. ADR-0019 then needs the next prefix, here `/export/v2/`.
- The export document has a schema file and a hash. An old consumer of it therefore refuses a new field by itself (ADR-0231).
- The connection document has no schema file and no hash. An old adapter therefore cannot detect a new form of the record. It can misread the record.

The owner decided these points of the connection document on 2026-11-30:

1. A record in a new mode gets the connection document v2 and its route. The v1 route refuses it with `409 E-PLT-056`.
2. The v2 connection document of each S7 machine holds `db_number` in every mode.

In this ADR, "a record in a new mode" has one of two forms. It is a record with the mode `OpcUa` on `S7_300`, `S7_1200`, or `S7_1500`. Or it is a record with the mode `RestApi`. A record with `OpcUa` on `CodesysIec` or `TwinCat3` is not in a new mode.

## Decision drivers

- An adapter of 0.9.0 never reads a record in a new way (ADR-0019, ADR-0189).
- The v1 document of each current record stays the same, byte for byte.
- A PLC password is a secret (R31, ADR-0154 (h)). A refused read never opens the ciphertext.
- Each successful read of the record has an audit entry before the answer (R20, ADR-0154 (jb)).
- The editor never opens a connection to a PLC (R03, A47).

## Considered options

### Option A: A v2 route next to the v1 route, and a refusal on the v1 route

- Pros: an adapter of 0.9.0 gets each current record as before. It gets an error for a record in a new mode and stops. An updated adapter gets every record from one route.
- Cons: a second route, and a second document form to test.

### Option B: One v1 route with the new mode values

- Pros: one route and one document.
- Cons: an adapter of 0.9.0 reads a record in a new mode in a new way. It finds no rack and no slot on an S7 document, or a mode value that it does not know. The document has no schema file, so the adapter does not fail closed. ADR-0189 calls this a breaking change.

## Decision

The project uses **Option A**.

- (a) v1 document. `GET /export/v1/machines/{code}/connection?recipe={ref}` keeps the document of `api.md` §6.5 byte for byte. This applies to a record with `S7Comm` and to a record with `Ads`, `OpcUa`, `CodesysV3`, or `ModbusTcp` on `CodesysIec` or `TwinCat3`. An S7 document v1 still holds no `comm_mode`.
- (b) Refusal on the v1 route. The v1 route refuses a record in a new mode with `409 E-PLT-056`. The answer comes before the audit insert. The answer names the mode of the record and holds no other field of the record (no host, port, address, db_number, login, or password). The v1 route stays for the adapters of 0.9.0.
- (c) Error code. `E-PLT-056` is the variant `PlantError::ConnectionNeedsDocumentV2 { code, mode }` with the status 409. Its row goes into `reliability.md` §1.2 before the variant.
- (d) Order of the v1 route. The v1 route checks in this order:
  1. The archive state of the machine (`E-PLT-010`).
  2. The machine of the recipe (`E-PLT-029`).
  3. The record (`E-PLT-027`).
  4. The mode of the record (`E-PLT-056`).
  5. `CredentialCipher::open` of `password_sealed` (`E-WEB-014`).
  6. The audit insert and the commit.
- (e) Effect of the order. The check of `E-PLT-056` runs after the read of the record and its `E-PLT-027`, and before `cipher.open`. Thus the v1 route never opens the ciphertext of a refused record. A refused read writes no audit entry.
- (f) v2 route. `GET /export/v2/machines/{code}/connection?recipe={ref}` gives the connection document v2 for every record, with `schema_version` `"2"`. The use case `ExportPlcConnection` serves both routes and gets the schema version of the route.
- (g) Rules of the v2 route. The v2 route has the navigation guard (ADR-0055), the Basic check (ADR-0109 (m)), the permission `VersionExport`, and the audit entry of the v1 route. It has the errors of the v1 route. It never gives `E-PLT-056`.
- (h) Fields of the v2 document. `connection.comm_mode` is always present. An S7 record in the mode `S7Comm` gets the value `"S7Comm"`.
- (i) `db_number`. The v2 document of each S7 machine holds `connection.db_number` in every mode (owner decision 2). The value comes from `machine.db_number`, not from the record (ADR-0156 (g)).
- (j) Mode fields. The rack and the slot are present only with `S7Comm`. The port and the address are present with every other mode. The login and the password are present only when the record has credentials, as in v1.
- (k) Field table. `api.md` §6.5 holds the field table of the document v2 next to the table of v1. A field that the table limits is absent from every other document. It is never null.
- (l) Audit entry. `PlcConnectionExported` already holds the schema version (`data-model.md` §10). Its value is `"1"` on the v1 route and `"2"` on the v2 route. The change adds no audit action and no audit field.
- (m) Read-only mode. The v2 route stays available in read-only mode, as every export route (A24, ADR-0154 (l)).
- (n) Scope of the version number. The value `"2"` counts the versions of the connection document only. The export document v2 of `api.md` §6.4 is a different document.
- (o) No hash. The connection document v2 is not part of `content_sha256` or `scope_sha256`, as v1 (ADR-0154 (k)). The change adds no schema file of the connection document.

## Consequences

### Positive

- An adapter of 0.9.0 keeps its function for each record in a current mode.
- An adapter of 0.9.0 stops on a record in a new mode. It never reads such a record in a new way.
- A refused read opens no ciphertext and writes no audit entry.
- An updated adapter reads every record from one route, with one rule for `comm_mode`.

### Negative

- Two routes give the same record in two forms. The tests of the guard, of the read-only mode, and of the document leak cover both routes.
- One new error code with texts in the bundles `pl` and `en`.
- The operator updates each adapter to the v2 route before the first record in a new mode (`docs/ops/transfer-client.md`).

### Risks and mitigations

- Risk: a user sets a new mode on a machine before its adapter reads v2. Mitigation: the v1 route refuses the record with `E-PLT-056`, and the adapter stops before a load.
- Risk: a wrong order runs `cipher.open` on a refused record. The route then opens a ciphertext that it does not need. An unreadable password then gives `E-WEB-014` in place of `E-PLT-056`. Mitigation: the order of item (d), and a test that reads a refused record with a ciphertext of another key. That test gets `E-PLT-056`, not `E-WEB-014`.

## Related

- ADR-0019 (export versions), ADR-0055 (navigation guard), ADR-0109 (HTTP Basic), ADR-0154 (connection settings), ADR-0156 (data block number), ADR-0189 (breaking change), ADR-0227 (adapter link)
- ADR-0230 (communication modes), ADR-0231 (PLC symbol of a parameter)
- `api.md` §2.7, §6.5. `data-model.md` §6, §10. `domain-model.md` §5. `reliability.md` §1.2
- `overview.md` §7: R03, R20, R31. §9: A24, A32, A45, A47
- Change `openspec/changes/plc-comm-driver`
