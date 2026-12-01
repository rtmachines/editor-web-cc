# Transfer client guide

This guide gives the steps to set up and run a transfer client.
A transfer client is a program that pulls an `Approved` recipe from the recipe editor and loads it into a PLC.
The rules behind the steps are in ADR-0109, ADR-0232, `api.md` sections 2.7, 6, and 7.7, and `reliability.md` section 7.11.
Replace each value in angle brackets or in capital letters.
The examples use the placeholders `recipe.example`, `M12`, `R-100`, and `U1.2`.

**Contents**

- [Before you start](#before-you-start)
- [Create the account](#create-the-account)
- [Rotate the password](#rotate-the-password)
- [Trust the CA and use port 443](#trust-the-ca-and-use-port-443)
- [Send the header on every request](#send-the-header-on-every-request)
- [The five routes](#the-five-routes)
- [Read the connection document](#read-the-connection-document)
- [Choose the route by communication mode](#choose-the-route-by-communication-mode)
- [Read the connection document v2](#read-the-connection-document-v2)
- [Use the PLC symbol of a parameter](#use-the-plc-symbol-of-a-parameter)
- [Poll for a change](#poll-for-a-change)
- [Check a document before a load](#check-a-document-before-a-load)
- [Handle the response codes](#handle-the-response-codes)
- [Related](#related)

## Before you start

The client needs these items:

- The host name or address of the editor. The examples use `recipe.example`.
- The certificate of the plant CA that signed the certificate of Caddy.
- The login and the password of an account with the role `ExportClient`.
- A route from the client host to TCP port 443 of the editor.

The client uses HTTP Basic on the five routes of this guide.
The client never uses the session cookie and never opens the UI.
The account of the client holds only the permission `VersionExport`.
It cannot log in to the UI, and it cannot change data.

## Create the account

An Administrator creates one account for each client.
A person and a client never share one account.
The role of an account cannot change to `ExportClient` or from `ExportClient`.
The system gives `409 E-IDN-011` for such a change.

1. Log in to the UI as an Administrator.
2. Open `/users/new`.
3. Enter the login of the client, for example `plc-m12`.
4. Select the role `ExportClient`.
5. Submit the form.
6. Copy the generated password from the page.
7. Store the password in the secret store of the client host.

The page shows the password once.
The administrator does not choose the password.
The system does not set `must_change_password` for this account, so the generated password is the permanent credential of the client.
The login has 1 to 64 characters.
The client sends a password of 1 to 128 characters.

## Rotate the password

Rotate the password after each suspected leak.
Rotate it also after the client sent the password over plain HTTP.
Caddy refuses an `/export/` request over plain HTTP, but the client has already sent the password in that request.

1. Log in to the UI as an Administrator.
2. Open `/users/<login>` for the account of the client.
3. Use the reset password action of that page.
4. Copy the new password from the fragment.
5. Store the new password in the secret store of the client host.
6. Restart the client, or reload its credentials.
7. Check that the client reads the list route with the new password.

The old password stops working at once.
A request that runs during the reset may fail with `401 E-IDN-003`.
The reset does not set `must_change_password` for an `ExportClient` account.
To stop a client for good, an Administrator deactivates the account.

## Trust the CA and use port 443

Caddy handles TLS with a certificate of the plant PKI.
A public CA did not sign it.
The client must trust the plant CA, or every request fails the TLS handshake.

1. Ask the operator for the certificate of the plant CA.
2. Copy the certificate to the client host in PEM form.
3. Give the path of the file to the HTTP library of the client.
4. Use `https://` and the default port 443 in every address.
5. Ask the operator to permit TCP port 443 from the client host.

The HTTP site of Caddy answers each path under `/export/` with `403` and no redirect.
A client with an `http://` address therefore fails on the first request.
Do not disable the certificate check to work around a TLS error.
When a plant device stands in front of Caddy, the operator follows the section "A plant device in front of Caddy" of the [runbook](runbook.md#a-plant-device-in-front-of-caddy).

## Send the header on every request

The client sends `Authorization: Basic` on the first request.
It does not wait for a challenge.
A `401` answer has the header `WWW-Authenticate: RecipeExport realm="export"`.
A browser does not know this scheme.
An HTTP library that waits for a `Basic` challenge before it sends credentials therefore never connects.
Configure such a library for preemptive authentication.

The header value is `Basic ` and the Base64 text of `<login>:<password>`.
The Base64 text is standard Base64 with padding.
The system splits the decoded text at the first `:`, so the password can hold `:`.
The system refuses these cases with `401 E-WEB-012` and runs no password check:

- More than one `Authorization` header.
- A header longer than 1 024 bytes (`export.basic_header_max`).
- A scheme other than `Basic`.
- Text that is not standard Base64 with padding, or bytes that are not UTF-8.
- Decoded text without `:`.
- A login outside 1 to 64 characters, a password outside 1 to 128 characters, or a control character in either part.

Each request costs one password check on the server.
At most 1 Basic check waits for or holds a hash permit at the same time (`export.basic_permits`).
Send the requests of one client one after the other.

The following command shows the header with `curl`.
The option `--user` sends `Authorization: Basic` on the first request.
Store the password in the variable `EXPORT_PASSWORD` and never write it in a script.

```bash
curl --fail-with-body --cacert plant-ca.pem \
  --user "plc-m12:${EXPORT_PASSWORD}" \
  "https://recipe.example/export/v1/machines/M12/recipes"
```

The client sends no `HX-Request` header and no `Sec-Fetch-Site` header other than `same-origin` or `none`.
A navigation guard refuses such a request with `403 E-WEB-007` before the password check.
A program that is not a browser sends neither header.

## The five routes

All five routes use `GET` and return `application/json`.
The scheme of all five routes is HTTP Basic.
A request with a session cookie but without `Authorization` gets `401 E-WEB-012`.

| Route | Result |
|---|---|
| `GET /export/v1/machines/{code}/recipes` | The list of the recipes of the machine that have an `Approved` version. Writes no audit entry |
| `GET /export/v1/machines/{code}/recipes/{ref}/approved` | The v1 document of the `Approved` version of one recipe |
| `GET /export/v2/machines/{code}/recipes/{ref}/approved/units/{path}` | The v2 document of one unit and its descendant units |
| `GET /export/v1/machines/{code}/connection?recipe={ref}` | The v1 PLC connection record of the machine, with the PLC password. Gives `409 E-PLT-056` for a record in a new mode. Writes the audit entry `PlcConnectionExported` |
| `GET /export/v2/machines/{code}/connection?recipe={ref}` | The v2 PLC connection record of every machine, with the PLC password. Writes the audit entry `PlcConnectionExported` |

The list body has the object `machine` and the array `recipes[]`.
The object `machine` holds `code`, `plc_platform`, and `archived`.
Each row of `recipes[]` holds `reference_number`, `name`, `version_number`, `approved_at`, and `content_sha256`.
The rows follow the byte order of the reference number.

The following commands show one request for each route.

```bash
BASE="https://recipe.example"
AUTH="plc-m12:${EXPORT_PASSWORD}"

curl --fail-with-body --cacert plant-ca.pem --user "$AUTH" \
  "$BASE/export/v1/machines/M12/recipes"

curl --fail-with-body --cacert plant-ca.pem --user "$AUTH" \
  "$BASE/export/v1/machines/M12/recipes/R-100/approved"

curl --fail-with-body --cacert plant-ca.pem --user "$AUTH" \
  "$BASE/export/v2/machines/M12/recipes/R-100/approved/units/U1.2"

curl --fail-with-body --cacert plant-ca.pem --user "$AUTH" \
  "$BASE/export/v1/machines/M12/connection?recipe=R-100"

curl --fail-with-body --cacert plant-ca.pem --user "$AUTH" \
  "$BASE/export/v2/machines/M12/connection?recipe=R-100"
```

The machine code names the live machine with that code.
When no live machine has the code, it names the archived machine that the system archived last.
A unit path is `U` and 1 to 5 numbers with a dot between two numbers.
A recipe of another machine gives `404 E-WEB-005` on the recipe routes.
Both connection routes give `404 E-PLT-029` for such a recipe.

## Read the connection document

The v1 connection route gives the PLC connection record of one machine to the client.
This section describes the v1 route. The section [Read the connection document v2](#read-the-connection-document-v2) describes the v2 route.
The body holds the fields `schema_version`, `machine`, `recipe`, `row_version`, and `connection` in this order.
The object `connection` holds only the fields of the platform of the machine.
An S7 platform gives `host`, `rack`, `slot`, and `db_number`.
`CodesysIec` and `TwinCat3` give `host`, `port`, `address`, and `comm_mode`.
The fields `login` and `password` exist only when the record has credentials.

The route needs the query value `recipe`.
Its value is the reference number of the recipe that the client loads, for example `R-100`.
The recipe must belong to the machine of `{code}`.
A recipe of another machine gives `404 E-PLT-029`.
A missing, malformed, or unknown `recipe` gives `404 E-WEB-005`.
A machine without a connection record gives `404 E-PLT-027`.
An archived machine gives `409 E-PLT-010`.
A record in a new mode gives `409 E-PLT-056` (see the next section).

The value of `db_number` comes from the machine (`machine.db_number`).
The user sets it at `CreateMachine` or with the data block form of the machine page.
The field name and type do not change (ADR-0156 (g)).
The field `db_number` is the default data block of the machine.
The adapter uses `db_number` only for a parameter without `s7_address`.
A parameter with `s7_address` keeps the data block of its address.
The connection record never changes an address of an export document.

Read the connection document directly before each load.
Do not cache it.
The document has no change marker, and a change of the record does not change `content_sha256`.
The answer has `Cache-Control: no-store` and holds the PLC password in clear text.
The client keeps the password only in memory.
Do not write the password to a file or to a log.
Each read writes the audit entry `PlcConnectionExported`, without the password.

## Choose the route by communication mode

Each PLC connection record has one communication mode.
The mode is the way that the adapter reaches the PLC.
The editor stores the mode and never opens a connection to a PLC.
`domain-model.md` section 2.1 and ADR-0230 give the modes of each platform.

| Platform | Modes |
|---|---|
| `S7_300`, `S7_1200`, `S7_1500` | `S7Comm`, `OpcUa` |
| `CodesysIec` | `OpcUa`, `CodesysV3`, `ModbusTcp`, `RestApi` |
| `TwinCat3` | `Ads`, `OpcUa`, `ModbusTcp`, `RestApi` |

A record in a new mode is a record with `OpcUa` on an S7 platform or a record with `RestApi`.
The v1 route gives every other record as before, byte for byte.
The v1 route refuses a record in a new mode with `409 E-PLT-056`.
That answer holds no field of the record and writes no audit entry.
The v1 route never opens the stored password for a refused record.

Choose the route in this way:

1. Read the platform and the mode in the configuration of the adapter.
2. Use the v2 route when the adapter serves a record in a new mode.
3. Use the v2 route for every machine when you update the adapter to a release after 0.9.0.
4. Keep the v1 route only for an adapter of release 0.9.0.

An adapter of release 0.9.0 reads only the v1 document.
It stops on `409 E-PLT-056`, so it never loads a machine in a new mode.
Update each adapter to the v2 route before a user sets a new mode on its machine.
`api.md` section 6.5 and ADR-0232 give the rules.

## Read the connection document v2

The v2 route serves every record and never gives `409 E-PLT-056`.
It has the same guard, the same Basic check, the same permission, and the same errors as the v1 route.
It writes the audit entry `PlcConnectionExported` with the schema version `"2"`.
It stays available in read-only mode.

The route needs the query value `recipe`, with the same rules as the v1 route.
Read the document directly before each load.
Do not cache it, and do not write the password to a file or to a log.

The body has the fields `schema_version`, `machine`, `recipe`, `row_version`, and `connection` in this order.
The value of `schema_version` is `"2"`.
The number counts the versions of the connection document only.
It is not the version of an export document.
`api.md` section 6.5.1 gives the field table.
The list below gives the differences from v1:

- `connection.comm_mode` is always present on every platform. An S7 record in `S7Comm` has the value `"S7Comm"`.
- `connection.rack` and `connection.slot` are present only on an S7 platform with `S7Comm`.
- `connection.db_number` is present on every S7 platform in every mode.
- `connection.port` and `connection.address` are present with every mode except `S7Comm`.
- `connection.address` is an AMS Net ID with `Ads`. It is a base URL with `RestApi`. It is the endpoint text with `OpcUa` on an S7 platform.
- `connection.login` and `connection.password` are present only when the record has credentials.

A field that is not in the list for a record is absent. It is never null.
The adapter reads `comm_mode` first and then reads the fields of that mode.
The adapter uses `db_number` only for a parameter without `s7_address`, as in v1.
The v2 document is not part of any hash, so the checks of this guide do not apply to it.

## Use the PLC symbol of a parameter

A parameter of an export document can hold the optional field `plc_symbol`.
It is the name of the PLC variable of the parameter.
The field is present only when the parameter has a symbol. It is never null.
It comes directly after `s7_address`.
The hashed body holds the field when it is present, so the checks of the next section cover it.

The adapter must read `plc_symbol` of each parameter before it writes the parameter.
A mode that addresses a variable by name needs the symbol.
These modes are `OpcUa` and `Ads`.
The adapter writes each leaf below the symbol.
It derives the member names and the array indexes.

The editor does not refuse a load for a parameter without a symbol.
The adapter decides what it does with such a parameter.
Define this decision in the adapter before the first load.
The editor cannot check a symbol against a PLC, so a wrong symbol appears only when the adapter reads back the leaf.
`api.md` section 10.9 gives the duties of the adapter, and ADR-0231 gives the rules of the symbol.

## Poll for a change

Each export writes one audit entry.
A client that exports on a timer fills the audit log.
Use the list route to find a change, and export only after a change.

1. Read the list route.
2. Find the row of your recipe by `reference_number`.
3. Compare `content_sha256` of the row with the value that you stored last.
4. If the values are equal, stop. Do not run an export.
5. If the values differ, run the export route.
6. Load the document only after the checks of the next section pass.
7. Store `content_sha256` of the document, not the value of the list row.

An approval can occur between the read of the list and the export.
The client therefore trusts `version.number` and `content_sha256` of the document, not the values of the list row.
Use the list row only to decide whether to run an export.
The system does not state a polling interval.
The operator chooses it. The list route writes no audit entry.

## Check a document before a load

The client must check each document before it loads the document into a PLC.
The checks differ a little for v1 and v2.
The connection documents have no hash, so these checks do not apply to them.

1. Check that `loadable` is `true`.
2. Build the hashed body from the document with the array order of `api.md` section 6.3.
3. Compute the SHA-256 of the hashed body.
4. For a v1 document, compare the result with `content_sha256`.
5. For a v2 document, build the scope hashed body and compare its hash with `scope_sha256`.
6. Load the document only when the hashes are equal.
7. Refuse the load and report the fault when a hash differs.

The v2 client cannot rebuild `content_sha256` from a v2 document.
A v2 document holds only the parameters of one unit.
The v2 client uses `content_sha256` only to find a change in any part of the version.
The scope hash is the lower-case hex SHA-256 of the RFC 8785 (JCS) canonical form of the scope hashed body.
`api.md` section 6.4 gives the fields of that body.

The client trusts `content_sha256` and `version.number` of the document.
It does not trust the list row for these values.

## Handle the response codes

The client handles these codes.
Every error body is JSON with the code `E-<CTX>-<nnn>`.

| Status | Code | Meaning and client action |
|---|---|---|
| `200` | - | The document or the list. Run the checks before a load |
| `401` | `E-WEB-012` | The header is not valid. Fix the header. Do not retry in a loop |
| `401` | `E-IDN-003` | Unknown login, inactive account, wrong password, or an account of a person. Ask the Administrator. Do not retry in a loop |
| `403` | `E-WEB-007` | The navigation guard refused the request. Remove the browser headers |
| `403` | none | Caddy refused a plain HTTP request. Use `https://` and rotate the password |
| `404` | `E-WEB-005` | No such machine, recipe, or unit, or no query value `recipe` on a connection route. Check the request |
| `404` | `E-EXP-001` | The recipe has no `Approved` version. Do not load |
| `404` | `E-EXP-005` | The unit has no parameter in its scope. Do not load |
| `404` | `E-PLT-027` | The machine has no connection record. Ask a user with `MachineManage` to enter it. Do not load |
| `404` | `E-PLT-029` | The recipe belongs to another machine. Use a recipe of the machine in the path |
| `409` | `E-PLT-010` | The system archived the machine, so a connection route gives no record. Do not load |
| `409` | `E-PLT-056` | The v1 route cannot give a record in a new mode. Use the v2 route. Do not retry the v1 route |
| `422` | `E-PLT-017`, `E-PLT-002` | The unit path is not valid. Fix the path |
| `429` | `E-IDN-005` | Too many failed logins. Wait for the seconds in `Retry-After`, then retry |
| `500` | `E-EXP-002` | The content hash does not match. Do not load. Tell the Administrator |
| `500` | `E-EXP-004` | The server cannot create the document. Tell the Administrator |
| `500` | `E-WEB-014` | The server cannot read the stored PLC password. The answer has no password. Do not load. Tell the Administrator |
| `500` | `E-AUD-001` | The server cannot write the audit entry. The answer has no password. Do not load. Tell the Administrator |
| `503` | `E-WEB-009` | The request took too long or no hash permit was free. Wait for `Retry-After`, then retry |

A wrong password counts as a failed login.
The login delay and the budget per address of the UI login also apply to the Basic check.
A client with a wrong password therefore gets slower answers. After 100 failed attempts in 15 minutes, the address gets `429 E-IDN-005` for every login.
In read-only mode, the five routes stay available, so the client gets no `503 E-WEB-006`.

Every `401` answer has the header `WWW-Authenticate: RecipeExport realm="export"`.
The answer language follows the request.
The default language of the `message` field is `pl`.
Do not parse the message. Use the code.

## Related

- [ADR-0109](../adr/0109-export-api-for-transfer-clients.md): Export API for transfer clients with HTTP Basic
- [ADR-0154](../adr/0154-plc-connection-settings.md): PLC connection settings of a machine
- [ADR-0230](../adr/0230-communication-modes-of-a-plc-connection.md): Communication modes of a PLC connection
- [ADR-0231](../adr/0231-plc-symbol-of-a-parameter.md): PLC symbol of a parameter
- [ADR-0232](../adr/0232-connection-document-v2.md): Connection document v2
- [api.md](../architecture/api.md): sections 2.7, 6, 7.7, and 10.9. Sections 6.5 and 6.5.1 give the connection documents
- [reliability.md](../architecture/reliability.md): section 1.2 for the error codes, section 7.11 for the settings
- [Runbook](runbook.md): certificate rotation and a plant device in front of Caddy
