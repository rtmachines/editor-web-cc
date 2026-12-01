# Design

## Context

- An external adapter loads approved recipes into the PLCs. It reads the connection record of the machine through the transfer route before each load (ADR-0154 (j), (jc), ADR-0227).
- `domain-model.md` §2.1 gives the record two shapes. The shape `S7` holds the host, the rack, and the slot. The shape `Iec` holds the host, the port, the address, the mode, and an optional login.
- `CommMode` has the values `Ads`, `OpcUa`, `CodesysV3`, and `ModbusTcp`. An S7 record has no mode (ADR-0154 (c), (e), (ea)).
- A parameter has a `tag` and an optional `s7_address` (A31, I5). A53 says that the adapter writes each leaf "through its symbol" on `CodesysIec` and `TwinCat3`. No document names that symbol.
- The export document v1 and its hashed body do not change after ADR-0202 (k). A load uses only the v1 document (ADR-0227 (aa)).
- Release 0.9.0 is the previous image. `crates/recipe-db/src/transaction/plc_connection.rs` maps an unknown mode, or a mode on an S7 row, to `E-DB-008`.

The owner asked for this on 2026-11-30:

> Siemens PLC: OPC UA or S7 comm. TwinCAT 3: OPC UA, ADS, or REST API. CODESYS: OPC UA or REST API. Generic: OPC UA or REST API. For OPC UA and ADS, the user can assign a name to each recipe parameter.

The owner decided these points on 2026-11-30:

1. R03 and A47 stay. The editor never opens a connection to a PLC. The mode is a stored setting of the connection record for the adapter.
2. The platform `Generic` is not in this change. A later change adds it.
3. The modes `CodesysV3` and `ModbusTcp` stay. The mode list only grows.
4. The PLC symbol of a parameter is a field of the parameter in the recipe version, like `s7_address`. Approval and the audit cover it. An approved version does not change.
5. A parameter has one symbol. The adapter derives the member names and the array indexes below it (A53).

The owner answered the open questions of the plan on 2026-11-30:

6. The symbol goes into the v1 document and its hashed body as an optional field (D7).
7. All three S7 platforms permit `S7Comm` and `OpcUa`. This changes the default of the plan for `S7_300` (D2).
8. `loadable` and `RequestRecipeLoad` do not change. The adapter decides what it does with a parameter without a symbol (D6).
9. A record in a new mode gets the connection document v2 and its route. The v1 route refuses it with `409 E-PLT-056` (D8).
10. The change stays one change (D14).

The owner saw these calls of the plan and did not change them on 2026-11-30:

- The symbol has 1 to 255 printable ASCII characters (D4).
- The symbol is unique in one version when case does not count (D4).
- `RestApi` can hold credentials with an `http://` address (D3).
- The address grammar of `RestApi` is strict (D3, owner decision 17). It has a lower case scheme and no IPv6 literal.
- The port of that grammar has no leading zero. The path holds only unreserved characters, `/`, and `%HH`.
- The repair step also drops a VALID index whose file has no record (D9, owner decision 17).

The owner decided four more points after the plan review on 2026-11-30:

11. A rollback to 0.9.0 uses only the two counts of this change. The three counts of ADR-0229 apply only to a rollback to 0.8.0 (D10).
12. The address of `RestApi` holds only a scheme, a host, an optional port, and a path. `E-PLT-055` does not hold the address text (D3, D13).
13. The unique index of the symbol repairs itself. An INVALID index of an earlier attempt does not stop the migration (D9).
14. The v2 connection document of each S7 machine holds `db_number` in every mode (D8).

The owner decided four more points on 2026-11-30, in the fourth round:

15. The repair step of D9 in the migrator, under the lock of `sqlx`, is accepted. ADR-0233 records it, and `0023` does not change.
16. On `E-PLT-055`, the answer clears the field `address`, as it clears the password field. This is an exception to ADR-0041 (D3).
17. The strict grammar of D3 and the repair of a VALID index without a record stay. The owner saw both calls and kept them.
18. The findings F14 and F15 of the plan review apply. They change the rollback query of D10, the hash test of D7, and the audit image of D11.

## Goals / Non-Goals

**Goals:**

- Let a user select the mode of each record: `S7Comm` or `OpcUa` on S7, and `RestApi` next to the current modes on `CodesysIec` and `TwinCat3`.
- Let a user give each parameter of a draft an optional PLC symbol. Approval, the audit, the diff, and the export cover it.
- Keep every stored `content_sha256` valid and every current v1 connection document unchanged.
- Keep a rollback of the image to 0.9.0 safe while no row uses a new feature.

**Non-Goals:**

- The platform `Generic` and its modes (decision 2).
- A PLC client, a check of a symbol against a PLC, or a browse of a PLC namespace (R03, A47).
- One symbol for each leaf, member, or array element (decision 5).
- A change of `loadable` or of `RequestRecipeLoad` (D6).
- A schema file of the connection document.

## Decisions

### D1. Mode of an S7 record

- `CommMode` gets the value `S7Comm`. An S7 record has the mode `S7Comm` or `OpcUa`.
- The database stores `S7Comm` as `comm_mode IS NULL` on an S7 row. Thus every existing S7 row means `S7Comm`, and no row changes.
- Release 0.9.0 writes `NULL` on each S7 row and refuses any other value (`plc_connection.rs`, `for_platform`). The stored form `NULL` keeps each `S7Comm` record readable after a rollback.
- The request field `comm_mode` on an S7 platform accepts `S7Comm`, `OpcUa`, or an empty text. An empty text means `S7Comm`, so a form of 0.9.0 still works.
- The mode `S7Comm` uses the host, the rack, and the slot, as today. The mode `OpcUa` on S7 uses the fields of `OpcUa` on IEC: the host, the port, the address, the login, and the password.
- With `OpcUa`, the address is the endpoint text, as the spec scenario "Address text with OPC UA" shows (`opc.tcp://10.0.0.9:4840`). The credential rule of ADR-0154 (ea) for `OpcUa` applies.
- The rack and the slot with `OpcUa` give `E-PLT-028`, because the platform has them and the mode does not use them. The port, the address, the login, and the password with `S7Comm` also give `E-PLT-028`.
- `E-PLT-022` stays for a field that no mode of the platform uses. That is a rack or a slot on `CodesysIec` or `TwinCat3`. On the S7 platforms, each field belongs to a mode, so a wrong field gives `E-PLT-028`.
- The column `plc_connection.db_number` stays `NOT NULL` on every S7 row in both modes. ADR-0156 (j) keeps this copy until a later contract change.
- The password rules of `SetPlcConnection` follow the mode, not the platform. An S7 record in `OpcUa` reads, keeps, replaces, and clears `password_sealed` like an IEC record.
- Each mode without credentials gives `PasswordPlan::Clear`. These modes are `S7Comm` and `ModbusTcp`. Thus a change of an S7 record from `OpcUa` to `S7Comm` deletes the stored password.
- Today an S7 shape has no plan (`shape.rs`). The comment of `crates/recipe-app/src/plant/set_plc_connection.rs` on the S7 plan changes with this rule.
- The comment at the top of `crates/recipe-db/src/transaction/plc_connection.rs` says that only an IEC row reads `password_sealed`. It changes to the rule on the mode.
- Today `data-model.md` §6 and `crates/recipe-db/src/transaction/plc_connection.rs` read `password_sealed` only on an IEC platform. Both change to a rule on the mode.
- The domain shapes get the names `S7Comm { host, rack, slot }` and `Endpoint { host, port, address, mode, login }`. `Endpoint` never holds `S7Comm`. `data-model.md` §1.2 maps the new names.

Rejected: a stored value `'S7Comm'`. Release 0.9.0 would read every new S7 row as `E-DB-008`, and the migration would update each S7 row.

### D2. `S7_300` and `OpcUa`

- Owner decision 7: `S7_300`, `S7_1200`, and `S7_1500` permit `S7Comm` and `OpcUa`. The three S7 platforms have the same mode list and the same fields.
- The plan proposed `S7Comm` only on `S7_300`, because no file of `docs/plan/review/sources/` covers OPC UA on that controller. The owner changed this default.
- `OpcUa` on an S7 platform never gives `E-PLT-025`. `E-PLT-025` stays for `S7Comm` on an IEC platform and for a mode of another IEC platform.
- I5 and A31 do not change. An `S7_300` parameter still needs `s7_address`, also when the record has the mode `OpcUa`. No draft rule reads the mode (D5).

### D3. Mode `RestApi`

- `CodesysIec` and `TwinCat3` get the mode `RestApi`. The mode uses the fields of `OpcUa`: the host, the port, and the address. `PlcHost` stays a host and never holds a URL.
- With `RestApi`, the address is the base URL of the API. An address outside the grammar below gives the new code `E-PLT-055`.
- This is the analog of the AMS Net ID rule of `Ads` (`E-PLT-026`). The rule needs no new column.

Grammar of the `RestApi` address (owner decision 12). The domain, the in-memory store, and the check `plc_connection_rest_address` apply the same rules:

1. The form is `scheme "://" host [":" port] [path]`. The address also keeps the current rules: 1 to 200 characters and no control character.
2. The scheme is `http` or `https` in lower case only. `HTTP://` and `Https://` give `E-PLT-055`.
3. The host is required. It follows the rule of `PlcHost` and of the check `plc_connection_host_format`. It is a dotted IPv4 address, or a DNS name that is not only digits and dots.
4. An IPv6 literal is not in the grammar, as `PlcHost` refuses it today.
5. The port is optional. It is a decimal number from 1 to 65535 without a leading zero.
6. The path is optional. It starts with `/` and holds only letters, digits, `-`, `.`, `_`, `~`, `/`, and `%` with two hex digits.
7. The characters `@`, `?`, and `#` are not in the grammar. Thus the address can hold no userinfo, no query, and no fragment.

The form pattern is this POSIX text. It is also a valid pattern of the Rust crate `regex`:

```text
^https?://([^:/]+)(:(6553[0-5]|655[0-2][0-9]|65[0-4][0-9]{2}|6[0-4][0-9]{3}|[1-5][0-9]{4}|[1-9][0-9]{0,3}))?(/([A-Za-z0-9._~/-]|%[0-9A-Fa-f]{2})*)?$
```

- The check `plc_connection_rest_address` is a conjunction. The address matches the form pattern, and the first group of the pattern passes the two conditions of `plc_connection_host_format`.
- The check gets the first group with `substring(address from '^https?://([^:/]+)')`. The pattern of the host has no `@`, `?`, or `#`, so the host rule refuses userinfo.
- The domain holds the form pattern as one `static` regex of `PlcAddress`. It parses the first group with `PlcHost::parse`. It does not use `TcpPort::parse`, because the port rule is in the pattern.
- One table of cases runs against the domain (task 2.4), the in-memory store (task 3.2), and the check (task 4.2). Each case gets the same answer in the three places.
- Credentials of `RestApi` follow the rule of `Ads` in ADR-0154 (ea): both the login and the password, or neither.
- The editor does not compare the host and the port with the URL. The `OpcUa` address has the same rule today.
- The editor accepts credentials with an `http://` address. The adapter decides the transport. The owner saw this call and did not change it.
- Owner decision 16: the answer of `E-PLT-055` clears the field `address`, as it clears the password field. The sent address does not come back in the HTML of the answer.
- This is an exception to ADR-0041, which keeps each sent value in the form. The other fields keep their sent values. ADR-0230 records the exception.

### D4. Value object of the symbol

- Rust: the value object `PlcSymbol` with one `parse`. SQL: the column `parameter.plc_symbol TEXT NULL`. The form field, the export field, and the audit key are `plc_symbol`.
- Grammar: 1 to 255 characters of printable ASCII (0x20 to 0x7E). The first and the last character are not a space. A bad text gives `422 E-WEB-008` for the field `plc_symbol`.
- ASCII keeps the case rule of the domain equal to `lower()` of PostgreSQL with `LC_CTYPE` `C.UTF-8`. The IEC names that the adapter appends below the symbol are ASCII too (ADR-0143).
- The brief proposed an opaque text without a control character. The design limits the text to ASCII, because the case rule of the domain must equal `lower()` of the unique index.
- The grammar holds an OPC UA node text such as `ns=4;s=MAIN.Recipe.Speed` and an ADS symbol such as `MAIN.fbRecipe.nSpeed`. The editor does not parse the parts.
- Two parameters of one version never have the same symbol when case does not count. The domain check gives the new code `E-RCP-059`, as `DuplicateTag` (`E-RCP-014`) does.
- A unique index `(recipe_version_id, lower(plc_symbol)) WHERE plc_symbol IS NOT NULL` is the last line, as ADR-0143 (b) does for names. The new invariant I29 records the rule.
- `data-model.md` §1.3 gets the limit 255. The owner saw the ASCII rule, the limit, and the case rule and did not change them.

### D5. Platform and mode rule of the symbol

- The symbol is optional on every platform. It can stand next to `s7_address` on each S7 platform.
- On `S7_300`, `s7_address` stays required next to a symbol (I5, A31). The mode of the record does not change this rule.
- No draft rule and no approval rule reads the mode of the record. The mode is mutable and outside the version (ADR-0154 (k)). A version never changes after its approval (I3).
- An empty field text means no symbol. `UpdateParameterDefinition` can set, change, or delete the symbol of a parameter of a draft.

### D6. Load rule

- Owner decision 8: `loadable` of ADR-0119 does not change. `RequestRecipeLoad` does not read the mode or the symbols.
- The adapter decides what it does with a parameter without a symbol. `api.md` §10 gets one line on that duty.
- Rejected: a load refusal for a parameter without a symbol in `OpcUa` or `Ads`. It needs a new `E-LNK-019` and a read of the record. The change does not use `E-LNK-019`.

### D7. Symbol in the export documents

- Owner decision 6: the v1 and v2 documents get the optional field `parameters[].plc_symbol`. The field is present only when the parameter has a symbol. It is never null.
- The field is in the hashed body v1 and in the scope body v2 when it is present. A version without a symbol therefore gives the same bytes, the same hashed body, and the same `content_sha256` as before.
- Every stored hash and every golden file stays valid. New golden files cover a version with a symbol.
- Both schema files get the optional property with the pattern of D4 and `maxLength` 255. Both keep `additionalProperties: false`.
- The description of each schema file says that a new field needs a new `schema_version`. Each description names `plc_symbol` as an exception, as ADR-0202 (j5) did for `string_encoding`.
- An old consumer fails closed on a document with a symbol. The old schema refuses the extra field. A rebuilt hashed body without the field also differs from `content_sha256` (`api.md` §6.3). This is the reasoning of ADR-0202 (j4), (j5).
- The symbol must be in v1, because a load uses only v1 (ADR-0227 (aa)). This amends ADR-0202 (k), the v1 rule of `api.md` §6.4, and ADR-0109 for this one optional field. It is no breaking change under ADR-0019 and ADR-0189.
- Rejected: the field in v2 only. No load would get the symbol.
- Rejected: a field `null` in every document. It changes the hashed body of every version and gives `E-EXP-002` for each stored hash.

### D8. Connection document

- The route `GET /export/v1/machines/{code}/connection` keeps the document of `api.md` §6.5 byte for byte for `S7Comm` and for `Ads`, `OpcUa`, `CodesysV3`, and `ModbusTcp` on IEC.
- Owner decision 9: a record with `OpcUa` on S7 or with `RestApi` gets `409 E-PLT-056` on the v1 route. The answer comes before the audit insert. The answer names the mode of the record and holds no other field of the record (no host, port, address, db_number, login, or password).
- D7 adds an optional field to the export document, because that document has a schema file and a hash. An old consumer of it fails closed by itself. The connection document has neither, so an old adapter can misread it.
- An adapter of 0.9.0 reads `rack` and `slot` on every S7 document. An S7 document without them, or a new mode value, makes it read a field in a new way. ADR-0189 calls that a breaking change, and ADR-0019 then needs `"2"` and `/export/v2/`.
- The new route `GET /export/v2/machines/{code}/connection?recipe={ref}` gives `schema_version` `"2"` for every record. It has the guard, the Basic check, the permission, the audit entry, and the errors of the v1 route.
- In the v2 document, `connection.comm_mode` is always present, with `S7Comm` for an S7 record in that mode.
- Owner decision 14: the v2 document of each S7 machine holds `connection.db_number` in every mode. The rack and the slot are present only with `S7Comm`. The port and the address are present with every other mode.
- On the v1 route, the check of `E-PLT-056` runs after the read of the record and its `E-PLT-027`. It runs before `cipher.open`. Thus the route never opens the ciphertext of a refused record.
- `PlcConnectionExported` holds the schema version of the route (`data-model.md` §10). The v2 route stays available in read-only mode, as every export route (A24).
- The v1 route stays for the adapters of 0.9.0.
- Rejected: one v1 route with a new mode value. An adapter of 0.9.0 would read the record in a new way.

### D9. Migration

- `0021_plc_comm_driver.sql` adds the column `parameter.plc_symbol TEXT` without a default, so no table rewrite runs.
- The same file adds the `CHECK` `parameter_plc_symbol_format` (length and pattern of D4) as `NOT VALID`. It runs `GRANT UPDATE (plc_symbol) ON parameter TO recipe_app`.
- The same file drops and adds again, as `NOT VALID`, the checks `plc_connection_shape`, `plc_connection_credentials`, and `plc_connection_mode_value`. This is the pattern of `0009_export_client_role.sql`.
- `plc_connection_shape` gets a second S7 form. In it, `comm_mode`, the port, the address, and `db_number` are not null. The rack and the slot are null.
- `plc_connection_mode_value` permits `NULL` or `OpcUa` on `S7_300`, `S7_1200`, and `S7_1500`. It adds `RestApi` on `CodesysIec` and `TwinCat3`.
- `plc_connection_credentials` gives `RestApi` the rule of `Ads`. A new check `plc_connection_rest_address` requires the grammar of D3 with `RestApi`, as `NOT VALID`.
- `0022_plc_comm_driver_validate.sql` makes the five checks valid, as `0015` does for `0013`.
- `0023_parameter_plc_symbol_unique.sql` starts with `-- no-transaction` and holds the one statement `CREATE UNIQUE INDEX CONCURRENTLY` of D4. It is the first `-- no-transaction` file of `migrations/`.
- The statement has no `IF NOT EXISTS`. With it, an INVALID index of an earlier attempt would make the statement do nothing, and `sqlx` would record the file as applied.

Repair of a concurrent index (owner decisions 13 and 15). The problem: a lock timeout `55P03` in the wait phase of `CREATE INDEX CONCURRENTLY` leaves an INVALID index. The next attempt then stops on `42P07`.

1. `sqlx` 0.8.6 records a `-- no-transaction` file only after its statement succeeds. So a failed attempt leaves no record, and the next attempt runs `0023` again.
2. `crates/recipe-db/src/migrator.rs` gets the list `CONCURRENT_INDEXES` of pairs of a migration version and an index name. Its one entry is `(23, "parameter_plc_symbol_ci_unique")`.
3. Each attempt of the migrator runs a repair step on its connection before `migrator.run`. First the step takes the advisory lock of `sqlx` with `Migrate::lock`.
4. Under that lock, the step first looks up each listed index of schema `public`. When the index does not exist, the step does nothing more for it.
5. The step drops an existing index when `pg_index.indisvalid` is false. It also drops it when `_sqlx_migrations` has no successful row of its version. The step reads that table only when the index exists.
6. The second case covers a stop after the index build and before the bookkeeping insert of `sqlx`. The index is then VALID, but no attempt recorded the file.
7. The step drops with `DROP INDEX CONCURRENTLY IF EXISTS public.<name>`, which runs outside a transaction and does not block reads of `parameter`.
8. `migrator.run` then takes the same advisory lock again. A session lock of PostgreSQL stacks, so no gap opens between the repair and the migration. The close of the connection releases both.
9. A `55P03` of the repair step is a failure of the attempt. The retry loop of the migrator handles it as a `55P03` of a migration.

- The lock matters. Without it, a second migrator could take the build of the first migrator for a leftover and drop it.
- The step is Rust code. `deploy/ci/migration_rewrite.py` reads only `migrations/*.sql`, so it needs no change. The file `0023` keeps the rules of `.claude/rules/sql.md`: `-- no-transaction` and one statement.
- The step uses the lock of the `sqlx` migrator through its own API, so the rule on `pg_advisory_lock(bigint)` holds.
- A test compares `CONCURRENT_INDEXES` with the `-- no-transaction` files of `migrations/`. Each such file creates one listed index of its version.
- ADR-0233 records the step. It amends ADR-0031, which holds the retry rules of the migrator, and the migrator text of `reliability.md` §5.
- The change updates `crates/recipe-db/tests/grants.expected`, `deploy/pgtools/restore-roles.expected`, and `deploy/pgtools/restore-code.expected` (ADR-0103 (m)).
- The change also updates the blocks of `data-model.md` §3.12, §3.18, §5.2, and §8, because the document test compares them with the migration files.
- No backfill runs. No existing row changes. The migrations follow the expand pattern.
- `data-model.md` §3.18 says that `plc_connection_shape` "stays as it is" for the rollback. D10 replaces that rule with the rollback counts.

### D10. Rollback and upgrade

Release 0.9.0 on the new schema reads the new rows in this way:

- An S7 row with `OpcUa` or a row with `RestApi` gives `E-DB-008` on the machine page and on the connection route. The adapter of that machine gets no connection document.
- 0.9.0 does not read `plc_symbol`. An approved version with a symbol gives `500 E-EXP-002` on every export, because 0.9.0 builds the hashed body without the symbol.
- 0.9.0 approves a draft with a symbol with a hash without the symbol. The new release then gives `E-EXP-002` for that version.
- `CreateVersion` of 0.9.0 copies a version without the symbols. The copy loses them without an error.
- Rule: the previous image runs on the new schema only when two counts are 0. These are `driver_records` (S7 rows with a mode, and rows with `RestApi`) and `symbol_parameters` (parameter rows with a symbol).
- When a count is not 0, the operator rolls forward or restores the `_premigrate` set (ADR-0229 (j), ADR-0202 (q4)).
- The runbook gets one new query with the two counts. The existing queries stay separate (ADR-0229 (h)).
- `crates/recipe-db/tests/storage/rollback_query.rs` reads the first SQL block after the heading `#### Roll back on the newer schema`. The new query therefore gets its own heading after the list of ADR-0229.
- That heading is `##### Counts of a rollback to 0.9.0`. A new test reads the first SQL block after it and runs it. The existing test reads its block as before.
- The change adds no audit action, so no audit count is needed.
- Before the two counts, the operator stops each adapter and deletes the `app` container, as ADR-0229 requires for its counts.
- Owner decision 11: a rollback to 0.9.0 uses only the two counts of this change. The three counts of ADR-0229 apply only to a rollback from 0.9.0 to 0.8.0.
- The runbook section "Roll back on the newer schema" therefore gets a new list for a rollback to 0.9.0. The list of ADR-0229 names its scope "from 0.9.0 to 0.8.0", as today.

### D11. Readers and writers of a parameter definition

Each place that reads or writes `s7_address` gets `plc_symbol` in the same way.

- Domain (`recipe-domain`): `PlcSymbol`, the parameter definition, the draft add and update rules, `DuplicatePlcSymbol`, the definition diff, and the export parameter and its hashed body.
- Application (`recipe-app`): `AddParameter`, `UpdateParameterDefinition`, `CreateVersion`, `RebindTypeRevision` (keeps the symbol), the approval preview, the parameter queries, the audit diff, and the in-memory adapters.
- The audit diff of `ParameterDefinitionUpdated` holds the key `plc_symbol` when it changes. The full row of `ParameterAdded` and `ParameterRemoved` holds `plc_symbol`.
- The database image is `to_jsonb(p)` (`draft_writes.rs`). So a parameter without a symbol gets `"plc_symbol": null` in each new image, and the image fixtures of the tests change.
- The in-memory image of `crates/recipe-app/src/memory/recipe/parameter_image.rs` also writes a null `plc_symbol`. A test compares the two images of one parameter.
- Storage (`recipe-db`): the draft writes, the version copy, the parameter reads and rows, and the diff reads. The copy `INSERT ... SELECT` names its columns, so it needs the new column explicitly. The diff adds one `IS DISTINCT FROM` term.
- Export (`recipe-export`): the document writer, both schema files, and new golden files.
- Web (`recipe-web`): the parameter forms, the summary, the version parameter table, the diff and preview rows, and the connection form.
- Web (`recipe-web`) also: both `fluent` bundles with their approval files, the XSS corpus, and the adapter conformance fixtures.
- `examples/dev_server.rs` keeps its seed of one machine. Its test `the_server_seeds_the_machine_m12_and_no_other_machine` requires that. The browser tests create their own machines and parameters through the forms.
- Browser suite: `e2e/tests/connection.spec.ts` and one parameter flow with a symbol.
- The diff of ADR-0050 counts a changed symbol as a changed definition.
- Four places rebuild the hashed body. They do not all copy the fields in the same way:
  - `crates/recipe-web/tests/adapter_conformance.rs` copies each parameter field except `name_en`. It keeps `plc_symbol` without a code change.
  - `e2e/compose/support/jcs.ts` copies only the fields of its list `PARAMETER_FIELDS`. The list gets `plc_symbol`. The function `pick` copies a field only when it is present.
  - `deploy/ci/upgrade_smoke.py` copies the fields of its tuple `PARAMETER_FIELDS` with `row[key]`. It gets `plc_symbol` only when the row has it, because `row[key]` fails on a missing key.
  - `docs/user/how-to-check-an-export-document.md` describes the rebuild. It is accurate only after the task of `api.md` §6.1 adds the field.
- `docs/ops/transfer-client.md` names the v1 connection route. It gets the v2 route and the duty to read `plc_symbol`.

### D12. Documents

New ADRs, one decision each. Task 1.1 checks the free numbers on `main`.

- ADR-0230: the modes of each platform, `S7Comm` as `NULL`, `OpcUa` on S7, `RestApi` with its URL rule, and the rollback count `driver_records`.
- ADR-0230 also records the cleared field `address` of the answer of `E-PLT-055`, an exception to ADR-0041.
- ADR-0231: the PLC symbol of a parameter in the version, its grammar, and its uniqueness. It also covers its export in v1 and v2, and the rollback count `symbol_parameters`.
- ADR-0232: the connection document v2 and its route, the refusal `E-PLT-056` on the v1 route, and `db_number` in every S7 mode.
- ADR-0233: the repair step of the migrator for a concurrent index (D9).

New and changed Assumptions in `overview.md` §9, with the copies of `domain-model.md` §8:

- A56 (new, the next free number, because A54 stays reserved for the grid write check): a parameter may hold one PLC symbol. The adapter uses it with the modes that address a variable by name.
- A31: add one sentence. The symbol is optional on every platform and is not an address.
- A53: the adapter writes each leaf below the symbol of a parameter on every platform with a mode that uses names. It derives the member names and the array indexes.
- A47 keeps its text (decision 1). ADR-0230 names it.

ADRs that get an "Amended by" note:

- ADR-0154 (c), (e), (ea), (j): fields of each mode, modes of each platform, credentials of `RestApi`, the v2 route.
- ADR-0156 (k) and the rollback sentence of `data-model.md` §3.18: the shape check changes before the contract change.
- ADR-0202 (k), ADR-0109, and ADR-0019: the optional field `plc_symbol` in v1.
- ADR-0207 (a): the symbol of A53. ADR-0227 (aa): the v1 document holds the symbol for a load.
- ADR-0050: a changed symbol is a changed definition.
- ADR-0031: the migrator runs the repair step of D9 before each attempt.
- ADR-0041: the answer of `E-PLT-055` clears the field `address` (ADR-0230).
- ADR-0229 (g) to (j): its three counts apply only to a rollback from 0.9.0 to 0.8.0 (D10).

Sections of `docs/architecture/`:

- `domain-model.md` §2.1 (modes, shapes, `PlcSymbol`), §2.2 (parameter table), §3 (I3, new I29), and §8.
- `domain-model.md` §5.1 and §5.2 (new errors of four commands) and §7 (the terms "PLC symbol" and "communication mode").
- `data-model.md` §1.2, §1.3, §3.12, §3.18, §5.2, §6, §8 (with the repair step of D9), §10.
- `api.md` §2.2, §2.6, §2.7, §6.1, §6.3, §6.4, §6.5, §10.
- `reliability.md` §1.2 and §5 (the repair step of D9). `overview.md` §7 (R03, R14) and §9.
- `docs/ops/runbook.md` section "Roll back on the newer schema". `docs/user/` gets the new fields where a guide names the connection form or the parameter form.

### D13. Error codes

The next free codes on `main` are `E-PLT-055`, `E-RCP-059`, `E-EXP-006`, `E-WEB-019`, and `E-LNK-019` (`reliability.md` §1.2). `E-WEB-018` stays reserved (ADR-0223 (x), ADR-0225 (p)).

| Code | Variant | Status | Use |
|---|---|---|---|
| `E-PLT-055` | `PlantError::AddressNotHttpUrl { code }` | 422 | The address of `RestApi` is outside the grammar of D3 |
| `E-PLT-056` | `PlantError::ConnectionNeedsDocumentV2 { code, mode }` | 409 | The v1 route gets a record in `OpcUa` on S7 or in `RestApi` |
| `E-RCP-059` | `RecipeError::DuplicatePlcSymbol { symbol, number }` | 409 | Two parameters of one version have the same symbol |

- The variant `AddressNotHttpUrl` and its message hold the machine code and no address text. A refused address can hold a secret, for example userinfo (owner decision 12).
- A bad symbol text gives `E-WEB-008`, as every value object (`reliability.md` §4.3).
- The change does not use `E-LNK-019` (owner decision 8).
- Each row goes into `reliability.md` §1.2 before its variant and its row in `crates/recipe-domain/src/error_codes.rs`.

### D14. One change

Owner decision 10: the change stays one change. A split would follow this seam:

- Change A, the communication modes: D1, D2, D3, D8, the `plc_connection` part of D9, `driver_records`, ADR-0230, ADR-0232, `E-PLT-055`, and `E-PLT-056`.
- Change B, the PLC symbol: D4 to D7, the parameter part of D9 with `0023` and its repair step, `symbol_parameters`, ADR-0231, ADR-0233, and `E-RCP-059`.
- Only the rollback requirement of `operations` and the file `0022` hold parts of both.

## Risks / Trade-offs

- Risk: a user enters a wrong symbol. The editor cannot check it against the PLC (R03). Mitigation: approval and the audit cover the symbol. The adapter and the PLC interlock refuse a variable that does not exist.
- Risk: the symbol of one parameter is a prefix of the symbol of another, for example `MAIN.r` and `MAIN.r.speed`. Then two parameters can write one variable. The editor checks equal symbols only. The adapter guide names this case.
- Risk: OPC UA node texts are case-sensitive, and the uniqueness of D4 ignores case. Then two different nodes that differ only in case cannot both get a symbol. The owner saw this rule and kept it.
- Risk: an image rollback after a first use of a new mode or symbol. Mitigation: the two counts of D10 and the runbook step.
- Risk: an adapter of 0.9.0 reads a record in a new mode. Mitigation: the v1 route refuses it with `E-PLT-056`, and the adapter stops.
- Trade-off: the S7 form shows the fields of both modes, because the project has no script for a dynamic form (`api.md` §9). The answer lists each field that the selected mode does not use.
- Trade-off: the host and the port stand next to a URL in the address of `OpcUa` and `RestApi`. The design keeps the rule of the current `OpcUa` record.
- Trade-off: the v1 document gets an optional field. An adapter that checks the schema must update before the first symbol.
- Trade-off: the grammar of the `RestApi` address is narrower than RFC 3986. It refuses an IPv6 literal, an upper case scheme, and the sub-delimiters in the path. A later change can widen the check.
- Risk: the repair step of D9 drops a VALID index whose file has no record. The next statement builds it again, which takes time on a large table. Only a stop in that short gap causes this.

## Migration Plan

1. Release N runs `0021`, `0022`, and `0023` of D9. No row changes. No existing hash changes.
2. Each existing S7 record shows the mode `S7Comm`. Each existing IEC record keeps its mode.
3. The operator updates each adapter to the v2 connection route and to `plc_symbol`. The update comes before the first new mode and the first symbol.
4. A rollback of the image follows D10. With a count above 0, the operator rolls forward or restores the `_premigrate` set.
5. At a code rollback, the `recipe-pgtools` image of the newer schema stays (ADR-0083 (c)).

## Open Questions

None. Owner decision 11 closed the question about the counts of a rollback to 0.9.0 (D10).
