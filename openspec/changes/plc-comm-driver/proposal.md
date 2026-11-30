# Proposal

## Why

The owner wants a choice of the communication driver for each machine. Siemens uses OPC UA or S7 comm. TwinCAT 3 uses OPC UA, ADS, or REST API. CODESYS uses OPC UA or REST API.

For OPC UA and ADS, the adapter needs the PLC variable of each parameter. No document names it today (A53).

The change satisfies R03 in the reading of A47 and A55, and R14, R15, R20, R27, R31, and R38. It uses A31, A53, and the new A56.

## What Changes

- An S7 connection record gets the mode `S7Comm` or `OpcUa`. An existing S7 record means `S7Comm`.
- `CodesysIec` and `TwinCat3` get the mode `RestApi`. Its address is the base URL of the API.
- A parameter of a draft gets an optional PLC symbol, `plc_symbol`, unique in its version.
- Approval, the audit, the diff, the version copy, and the preview cover the symbol.
- The export documents v1 and v2 hold `plc_symbol` only when it exists. Every stored `content_sha256` stays valid.
- The new route `/export/v2/machines/{code}/connection` gives every mode. The v1 route refuses a new mode with `E-PLT-056`.
- New codes `E-PLT-055`, `E-PLT-056`, and `E-RCP-059`.
- Three forward migrations change the checks of `plc_connection` and add the symbol column.
- A rollback of the image only needs two counts of 0.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `plant-model`: modes, fields of each mode, connection document v2.
- `recipe-management`: the symbol, its uniqueness, the copy, the diff.
- `export`: `plc_symbol` in v1, v2, both hashed bodies, both schema files.
- `web-ui`: the mode field and the symbol field.
- `audit`: the symbol and the mode in the audit state.
- `operations`: the migrations and the two rollback counts.

## Impact

- Five crates (all except `recipe-server`), three migrations, `deploy/pgtools/*.expected`, and `e2e/`.
- ADR-0230, ADR-0231, ADR-0232, A56, and changed rows A31 and A53.
- Six documents of `docs/architecture/` and the runbook.
- An adapter must update before the first new mode and the first symbol.

## Out of scope

- The platform `Generic`. A later change adds it.
- A PLC client, a check of a symbol against a PLC, and a browse of a PLC.
- A symbol for each member, leaf, or array element.
- A change of `loadable` or of `RequestRecipeLoad`.
- A schema file of the connection document.
