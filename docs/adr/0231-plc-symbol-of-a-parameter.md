# ADR-0231: PLC symbol of a parameter

Status: Accepted. Amends ADR-0202 (k) (the v1 document and its hashed body get the optional field `parameters[].plc_symbol`). Amends ADR-0109 (the v1 document and the scope hashed body hold the field when it is present). Amends ADR-0019 (one optional field in v1 without a new `schema_version`). Amends ADR-0207 (a) (the adapter writes each leaf below the symbol of a parameter). Amends ADR-0227 (aa) (the v1 document of a load holds the symbol). Amends ADR-0050 (a changed symbol is a changed definition)
Date: 2026-11-30
Deciders: project owner

## Context

The modes `OpcUa` and `Ads` of a connection record address a PLC variable by its name (ADR-0154 (e)). The change `plc-comm-driver` also permits `OpcUa` on the S7 platforms (ADR-0230).

These facts shape the decision:

- A parameter has a `tag` and an optional `s7_address` (A31, I5). No field of a parameter holds the name of its PLC variable.
- A53 says that the adapter writes each leaf "through its symbol" on `CodesysIec` and `TwinCat3` (ADR-0207 (a)). No document names that symbol.
- The connection record and its mode are mutable and are not part of a recipe version (ADR-0154 (k)). A version does not change after its approval (I3).
- The v1 document, the v1 schema file, the v1 hashed body, and `content_sha256` do not change after ADR-0202 (k). A load uses only the v1 document (ADR-0227 (aa)).
- Both schema files refuse a field that they do not name (`additionalProperties: false`). A consumer builds the hashed body from the document and compares its hash with `content_sha256` (`api.md` §6.3).
- The cluster uses `LC_CTYPE` `C.UTF-8`. On ASCII text, `lower()` of PostgreSQL then changes only the letters `A` to `Z` (ADR-0143 (j2)).
- Release 0.9.0 is the previous image. It does not know a symbol column.

The owner asked for this on 2026-11-30:

> For OPC UA and ADS, the user can assign a name to each recipe parameter.

The owner decided these points on 2026-11-30. The numbers are the numbers of the owner decisions in `design.md` of the change:

- Decision 4: the PLC symbol of a parameter is a field of the parameter in the recipe version, like `s7_address`. Approval and the audit cover it. An approved version does not change.
- Decision 5: a parameter has one symbol. The adapter derives the member names and the array indexes below it (A53).
- Decision 6: the symbol goes into the v1 document and its hashed body as an optional field.
- Decision 8: `loadable` and `RequestRecipeLoad` do not change. The adapter decides what it does with a parameter without a symbol.

## Decision drivers

- The editor never communicates with a PLC (R03, A47). It cannot check a symbol against a PLC.
- The domain checks all external input (R38).
- Every change has an audit entry (R20). An approved version never changes (I3).
- No stored hash changes without the user (R31, `reliability.md` §4.4). The export contract stays stable (ADR-0019).
- The domain rule and the database rule of the uniqueness give the same answer for each pair of symbols.

## Considered options

### The grammar of the symbol

#### Option A: 1 to 255 characters of printable ASCII

- Pros: the case rule of the domain equals `lower()` of the unique index. The IEC names that the adapter appends below the symbol are ASCII too (ADR-0143).
- Cons: a symbol with a character outside ASCII is not possible.

#### Option B: an opaque text without a control character

- Cons: the case rule of the domain and `lower()` of PostgreSQL can give different answers outside ASCII. The domain and the index can then disagree on a pair of symbols.

### The load rule

#### Option C: no change of `loadable` and of `RequestRecipeLoad`

- Pros: no new code and no read of the connection record in a load request.
- Cons: the adapter must decide what it does with a parameter without a symbol.

#### Option D: a load refusal for a parameter without a symbol in `OpcUa` or `Ads`

- Cons: it needs the new code `E-LNK-019` and a read of the connection record.

### The place of the symbol in the export documents

#### Option E: an optional field in v1 and v2, present only with a symbol

- Pros: a version without a symbol gives the same bytes and the same hash as before. A load gets the symbol from the v1 document.
- Cons: an old consumer refuses a document with a symbol.

#### Option F: the field in v2 only

- Cons: a load uses only the v1 document (ADR-0227 (aa)). No load would get the symbol.

#### Option G: a field `null` in every document

- Cons: it changes the hashed body of every version. Each stored hash then gives `E-EXP-002`.

## Decision

The decision selects Options A, C, and E. It rejects Options B, D, F, and G.

The value object:

- (a) A parameter of a recipe version may hold one PLC symbol. The Rust value object is `PlcSymbol` with one `parse` and no public `new` (`reliability.md` §4.3).
  - The SQL column is `parameter.plc_symbol TEXT NULL`. The form field, the export field, and the audit key are `plc_symbol`.
- (b) A symbol has 1 to 255 characters. Each character is printable ASCII, from 0x20 to 0x7E. The first character and the last character are not a space.
  - A bad text gives `422 E-WEB-008` for the field `plc_symbol`, as for every value object.
  - An empty field text means no symbol.
  - `data-model.md` §1.3 gets the limit 255. The check `parameter_plc_symbol_format` holds the same length and the same characters.
- (c) The editor does not parse the parts of a symbol. The grammar holds an ADS symbol such as `MAIN.fbRecipe.nSpeed`. It also holds an OPC UA node text such as this one:

```text
ns=4;s=MAIN.Recipe.Speed
```

The uniqueness:

- (d) Two parameters of one version never have the same symbol when case does not count. The new invariant I29 records the rule.
  - The domain gives the new code `E-RCP-059` (`RecipeError::DuplicatePlcSymbol { symbol, number }`, status 409), as `DuplicateTag` gives `E-RCP-014`. The command writes nothing.
- (e) The unique index `parameter_plc_symbol_ci_unique` on `parameter (recipe_version_id, lower(plc_symbol)) WHERE plc_symbol IS NOT NULL` is the last line. ADR-0143 (j) uses the same pattern for names.
  - The symbol is ASCII and the cluster uses `C.UTF-8`. Thus `lower()` changes only the letters `A` to `Z`, and the case rule of the domain gives the same answer.
- (f) The migration `0023_parameter_plc_symbol_unique.sql` builds the index with `CREATE UNIQUE INDEX CONCURRENTLY`. ADR-0233 records the repair step of the migrator for this index.

The platform and the mode:

- (g) The symbol is optional on every platform. It can stand next to `s7_address` on each S7 platform.
- (h) On `S7_300`, `s7_address` stays required next to a symbol (I5, A31). The mode of the connection record does not change this rule.
- (i) No draft rule and no approval rule reads the mode of the connection record. Thus a parameter can hold a symbol also when the record uses `S7Comm` or `ModbusTcp`.
- (j) A parameter has one symbol (owner decision 5). The editor holds no symbol for a leaf, a member, or an array element. The adapter derives the member names and the array indexes below the symbol.
- (k) `overview.md` §9 holds the rows of the Assumptions. This ADR adds A56 and changes A31 and A53:
  - A56: a parameter may hold one PLC symbol. The adapter uses it with the modes that address a variable by name.
  - A31: the symbol is optional on every platform and is not an address.
  - A53: the adapter writes each leaf below the symbol of a parameter on every platform with a mode that uses names. It derives the member names and the array indexes. This item amends ADR-0207 (a).

The version, the approval, and the audit:

- (l) The symbol is a field of the parameter definition in the recipe version, like `s7_address` (owner decision 4).
  - `AddParameter` sets it. `UpdateParameterDefinition` sets, changes, or deletes it in a live draft. An empty field text deletes it.
  - A version that is not a draft keeps its symbols (I3).
- (m) `CreateVersion` copies the symbol of each parameter. `RebindTypeRevision` keeps it. Approval covers it through the hashed body of item (q).
- (n) The full row of `ParameterAdded` and `ParameterRemoved` holds `plc_symbol`, with `null` for a parameter without a symbol. The diff of `ParameterDefinitionUpdated` holds the key `plc_symbol` only when the symbol changes (`data-model.md` §10).
- (o) The diff of two versions counts a changed symbol as a changed definition. The diff page and the approval preview show the old text and the new text. This item amends the list of the definition fields of ADR-0050.

The load rule:

- (p) `loadable` of ADR-0119 does not change. `RequestRecipeLoad` does not read the mode or the symbols (owner decision 8).
  - The adapter decides what it does with a parameter without a symbol. `api.md` §10 gets one line on that duty.

The export documents:

- (q) The v1 document and the v2 document get the optional field `parameters[].plc_symbol` (owner decision 6).
  - The field is present only when the parameter has a symbol. It is never `null`.
  - When the field is present, the hashed body v1 and the scope hashed body v2 hold it.
  - `api.md` §6.1 holds the place of the field in the field order of the document.
- (r) A version without a symbol gives the same bytes, the same hashed body, and the same `content_sha256` as before. Every stored hash and every golden file stays valid. New golden files cover a version with a symbol.
- (s) Both schema files get the optional property `plc_symbol` with the grammar of item (b) and `maxLength` 255. Both files keep `additionalProperties: false`.
  - The description of each schema file says that a new field needs a new `schema_version`. Each description names `plc_symbol` as an exception, as ADR-0202 (j5) did for `string_encoding`.
- (t) An old consumer fails closed on a document with a symbol, for two reasons. This is the reasoning of ADR-0202 (j4) and (j5).
  - The old schema file refuses the extra field.
  - A hashed body that the consumer builds without the field differs from `content_sha256` (`api.md` §6.3).
- (u) The symbol must be in v1, because a load uses only the v1 document (ADR-0227 (aa)).
  - This item amends ADR-0202 (k), the v1 rule of `api.md` §6.4, ADR-0109, ADR-0019, and ADR-0227 (aa) for this one optional field.
  - It is no breaking change under ADR-0019 and ADR-0189. Each existing document and each existing hash stays valid.
- (v) Only a version with a symbol gives a new document, and no such version exists before this ADR. This is the ground of ADR-0202 (j5). Thus the symbol needs no new `schema_version`.

The rollback to 0.9.0:

- (w) Release 0.9.0 on the new schema reads a symbol in this way:
  - It does not read `plc_symbol`. An approved version with a symbol gives `500 E-EXP-002` on every export, because 0.9.0 builds the hashed body without the symbol.
  - It approves a draft with a symbol with a hash without the symbol. The new release then gives `E-EXP-002` for that version.
  - Its `CreateVersion` copies a version without the symbols. The copy loses them without an error.
- (x) The count `symbol_parameters` is the number of parameter rows with a symbol, in every version. The runbook query gives it next to the count `driver_records` of ADR-0230.
  - The previous image runs on the new schema only when both counts are 0. ADR-0230 gives the scope of the counts of a rollback to 0.9.0 and the steps before them.
  - When a count is not 0, the operator rolls forward or restores the `_premigrate` set (ADR-0229 (j), ADR-0202 (q4)).

The owner saw these calls of the plan and did not change them on 2026-11-30:

- The ASCII grammar of item (b).
- The limit of 255 characters of item (b).
- The case rule of item (d): two symbols that differ only in case are equal.

## Consequences

### Positive

- The adapter gets the name of the PLC variable of each parameter from the approved version.
- Approval, the audit, and the diff cover each symbol. An approved version keeps its symbols.
- No stored hash, no golden file, and no existing document changes.

### Negative

- A new column, a new check, a new unique index, a new invariant, and a new code.
- An adapter that checks the schema must update before the first symbol.
- A symbol cannot hold a character outside ASCII.
- After the first symbol, the image 0.9.0 cannot run on the new schema. The operator then rolls forward or restores the `_premigrate` set.

### Risks and mitigations

- Risk: a user enters a wrong symbol. The editor cannot check it against the PLC (R03).
  - Mitigation: approval and the audit cover the symbol. The adapter and the PLC interlock refuse a variable that does not exist.
- Risk: the symbol of one parameter is a prefix of the symbol of another, for example `MAIN.r` and `MAIN.r.speed`. Then two parameters can write one variable.
  - Mitigation: the adapter guide names this case. The editor checks only equal symbols.
- Risk: OPC UA node texts are case-sensitive, but the uniqueness of item (d) ignores case. Two nodes that differ only in case cannot both get a symbol.
  - Mitigation: none. The owner saw this rule and kept it.
- Risk: an image rollback after the first symbol.
  - Mitigation: the count `symbol_parameters` of item (x) and the runbook step.
- Risk: a stop of the migrator leaves an INVALID index or a VALID index without a record.
  - Mitigation: the repair step of ADR-0233.

## Related

- ADR-0019 (export contract), ADR-0050 (diff of two versions), ADR-0109 (export document v2), ADR-0119 (`loadable`), ADR-0143 (j), (j2) (case rule of names)
- ADR-0154 (k) (the connection record is outside the export documents), ADR-0189 (breaking change), ADR-0202 (j4), (j5), (k), (q4), ADR-0207 (a), ADR-0227 (aa), ADR-0229 (j)
- ADR-0230 (communication modes), ADR-0232 (connection document v2), ADR-0233 (repair of a concurrent index)
- `domain-model.md` §2.2, §3 (I3, I5, I29), §5, `data-model.md` §1.3, §10, `api.md` §6.1, §6.3, §6.4, §10, `reliability.md` §1.2, §4.3, `docs/ops/runbook.md` ("Roll back on the newer schema")
- `overview.md` §7: R03, R20, R31, R38. `overview.md` §9: A31, A47, A53, A56
- Change `openspec/changes/plc-comm-driver`, design D4 to D7 and D10
