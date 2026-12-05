# ADR-0235: Machine identity and stored password of a connection save

Status: Accepted. Amends ADR-0154 (h) (the password stays on its connection target) and (i) (the save checks the machine id and the `row_version` of its unlocked read). Amends ADR-0230 (c) (a form without `machine_id` gets `422 E-WEB-008`) and (f) (the stored password stays only on the same connection target). Amended by ADR-0239 (Consequences, Negative: the rename form, the data block form, and the STRING encoding form also send `machine_id`).
Date: 2026-12-03
Deciders: project owner

## Context

The full repository review of 2026-12-02 found two faults in `POST /machines/{code}/connection`. These facts shape the decision:

- `/machines/{code}` and every route under it resolve to the live machine with that code. After an archive, a new machine can use the code (A32, `api.md` §2).
- The connection form holds only the code in its `action` and the `row_version` of the record. A first save stores `row_version` 1, so the records of two machines can have equal values.
- A form that the server rendered before an archive and a reuse of the code therefore passes the `row_version` compare of ADR-0154 (i). It writes its fields into the record of the new machine.
- A mode without credentials then deletes the stored password of the new machine. A mode with credentials and an empty password field pairs that password with the old host.
- The status part of the link panel already sends the hidden field `machine_id` and refuses the id of another machine (ADR-0227, `openspec/specs/web-ui/spec.md` "End of the poll").
- ADR-0154 (h) keeps the stored password on an empty password field. No rule compares the host, the port, the address, and the mode of the request with the stored record.
- A person with `MachineManage` can therefore set a new host or address and keep the stored password. The adapter then sends the password to that host.
- ADR-0154 Risks says that the password reaches only an `ExportClient` account. The case of a changed host is not in that text.
- The mode and the login decide the password rule (ADR-0230 (f)). Each mode that uses a password requires one (ADR-0154 (ea), `domain-model.md` §2.1).
- `SetPlcConnection` reads the stored record without a lock before its transaction. Under the lock, it compares the locked `row_version` only with the sent value.

## Decision drivers

- A form never changes the record of a machine other than the machine that the server rendered (R29, A32).
- The stored PLC password goes only to the connection target that it was entered for (R31, A47).
- The domain checks all external input, and every refusal names its field (R38, ADR-0041).
- No migration and no new route.

## Considered options

### Machine identity of the form

- Option 1: the hidden field `machine_id`. Pros: the same pattern as the link panel, no new route. Cons: one more field in the form.
- Option 2: a route `/machines/by-id/{uuid}/connection`. Pros: the URL names the machine. Cons: a new route, a new navigation path, and new links.
- Option 3: the existing answer `409 E-WEB-013`. Pros: no new code. Cons: its text tells the user to apply the change again, but the change belongs to another machine.

### Stored password on a new connection target

- Option A: refuse. A save can change the connection target and send no password while its mode and login use a password. It then gets `422 E-PLT-058` on `password`.
  Pros: the stored password never moves to a new connection target, and the line names the cause. Cons: one new code with two bundle texts.
- Option D: delete the stored password when the connection target changes. Every mode that uses a password requires one (ADR-0154 (ea)), so this option gives the result of Option B of the section "Alternatives".

## Decision

The project uses **Option 1** for the machine identity and **Option A** for the stored password. The owner selected Option A on 2026-12-03.

- (a) Form identity. The connection form holds the hidden field `machine_id`. Its value is the id of the machine that the server rendered. The form of a `GET`, the saved form, and the refused form hold it.
- (b) Order of the checks. `SetPlcConnection` checks the permission first (ADR-0013). Then it resolves the code to the live machine and compares the id with `machine_id`.
  - No live machine with the code gives `404 E-WEB-005`, as before.
  - A live machine with another id gives `409 E-PLT-057`, `PlantError::ConnectionMachineMismatch { code }`. The record does not change.
  - The field checks, the seal of a new password, and the transaction come after the compare. The transaction locks the machine by its id (ADR-0015).
- (c) Bad field. `recipe-web` reads `machine_id` as an optional text, so a missing field reaches the parser.
  - A missing or malformed `machine_id` gets `422 E-WEB-008` for the field `machine_id` with the reason reload, as `row_version` does (`reliability.md` §4.2).
  - A form of a release before this decision has no `machine_id`. It gets this answer, also on an S7 platform with an empty `comm_mode`. This amends the form promise of ADR-0230 (c).
- (d) Refused form. Before a refusal renders the form again, the web layer compares the id of the live machine with the sent `machine_id`. A mismatch gives `409 E-PLT-057` and no connection form.
- (e) Answer of `E-PLT-057`. An HTMX request gets the fragment `error.html` in `#error-panel`, as for `E-PLT-010` (`api.md` §5). A request without `HX-Request` gets the error page with status 409. Neither answer holds a connection form.
- (f) Connection target. The connection target of a record is its mode, its host, its port, and its address. The login is not part of it, because a new login sends the password to the same host.
  - The domain compares these four parsed values. It never compares the whole shape `Endpoint`, because that shape also holds the login.
  - The domain does not compare the host and the port with the URL in the address (ADR-0230 (d)).
- (g) Stored password on a new connection target. The rule applies only where the domain decides that the mode and the login use a password (ADR-0230 (f)).
  - An empty password field keeps the stored password only when the connection target does not change.
  - A changed connection target gives `422 E-PLT-058`, `PlantError::PasswordForNewTarget { code }`, on the field `password`. It joins the list of the other field faults (ADR-0041).
  - A new password replaces the stored one on every connection target.
  - A mode without credentials deletes the stored password, as before. This includes `Ads` and `RestApi` without a login, also on a changed connection target.
- (h) Read of the stored record. `SetPlcConnection` reads the stored record and its `row_version` without a lock before the transaction. A machine without a record counts as 0.
  - Under the lock, the locked `row_version` must equal the sent value and the value of the unlocked read. Any difference gives `409 E-WEB-013` and no write.
  - This one compare proves that the domain checked the locked record. It covers the connection target and the password state of ADR-0154 (i).
  - The compare stays under the lock, so the order of `data-model.md` §6 does not change. A field fault still comes before `E-WEB-013`.
- (i) Stored rows. A reader of a stored row in `recipe-db` or in the in-memory store passes the connection target of that row. Thus the compare of item (g) never refuses a stored row.
- (j) No migration, no new column, and no new audit action. `PlcConnectionSet` keeps its fields.

## Alternatives

The owner did not select these options on 2026-12-03:

- Option B: count the stored password as absent when the connection target changes. The existing rule then gives `422 E-PLT-023` on the field `password`. Cons: the line says that the field needs a value, while the form says that a password is stored.
- Option C: keep the current rule and accept the risk. The audit entry `PlcConnectionSet` records the new host. Cons: a person with `MachineManage` can still send the password to a host of his choice.

## Consequences

### Positive

- An old connection form of an archived machine never changes the connection record of a new machine with the same code.
- The stored password goes only to the connection target that a person entered it for.
- The connection form and the link panel use the same identity check.

### Negative

- Two new error codes with texts in the bundles `pl` and `en`.
- A person who changes the host, the port, the address, or the mode of a record with credentials enters the password again.
- A connection form of a release before this decision in an open tab gets `422 E-WEB-008` after the upgrade. The person reloads the page.
- The rename form, the data block form, and the STRING encoding form of a machine still identify the machine by its code only. An old tab of one of these forms can change a new machine with the same code. A follow-up change covers these forms.

### Risks and mitigations

- Risk: a person with `MachineManage` and the password can still send it to a new connection target. Mitigation: that person knows the password already. The audit entry `PlcConnectionSet` records the new host.
- Risk: a host name with other upper-case letters counts as a new connection target. Mitigation: the person enters the password again. No password moves.

## Related

- ADR-0013 (permissions), ADR-0015 (lock order), ADR-0041 (error lists)
- ADR-0154 (PLC connection settings), ADR-0227 (link panel), ADR-0230 (communication modes)
- `overview.md` §7: R29, R31, R38. §9: A32, A47
- Change `openspec/changes/fix-review-2026-12-02`
