# Design: numeric validity of the oha output

## Context

See `proposal.md` - Why. ADR-0241 gives the rules and amends ADR-0240 (k) and its Risks. ADR-0128 (w) and (x) give the fail rules and the login rate of the flood.

The check lives in `check_flood` of `deploy/ci/load_flood.py`. `validate_schema` and `finite` test the types. `time_fields` gives each time in seconds. `main` decodes the file of `oha` with `json.loads`. `publish` writes the report and the `Flood:` line.

`rg -l oha deploy/ci` finds four files. Only `load_flood.py` parses the output of `oha` (ADR-0241 (g)).

- `load.sh` runs `oha` and gives the output file and the exit status to the check. It reads no value of the output.
- `test_load_sh.py` reads the fixture `OHA_JSON` of `test_load_flood.py` and gives it to a stub of `oha`.

## Goals / Non-Goals

**Goals:**

- The check applies ADR-0241 (a) to (d) to each JSON text that `json.loads` accepts.
- Each rule of ADR-0241 has a test that fails on `main` at `c86cafd6`. The test also fails when a later edit moves the rule after a bound rule.
- A valid time of 0 and a histogram boundary of 0 still pass.

**Non-Goals:**

- A change of `load.sh`, of `test_load_sh.py`, of the server, or of the steps of `ci.yml`.
- A sign rule for a field of the schema type `number`.
- A specific message for a status count above the range of a float (ADR-0241, Consequences).

## Decisions

### D1. Places in the code

| Rule | Place on `main` at `c86cafd6` | Change |
|---|---|---|
| ADR-0241 (a) | `load_flood.py:125` | The test `value < 0` becomes the sign test of ADR-0241 (a). |
| ADR-0241 (b) | `load_flood.py:313` | A new function `decode_oha(text)` holds the decoder hook. `main` calls it in place of `json.loads`. |
| ADR-0241 (c) | `load_flood.py:133` | The rate moves out of the `report` literal to a local value. The finite test follows the sign test. |
| ADR-0241 (d) | `load_flood.py:121` to `:130` | Each validity rule runs before the line `report = {`. |

A named decoder lets a unit test call rule (b) without a subprocess. The CLI test of task 2.3 still covers the call in `main`.

Alternative: a `parse_int` hook that refuses the token `-0`. Refused, because the generic handler then gives "CI flood input could not be read" and not the message of ADR-0241 (e).

### D2. Order in `check_flood`

1. `validate_schema` as now.
2. The positive total time as now (ADR-0240 (k)).
3. The sign test of ADR-0241 (a) on each value of `time_fields`.
4. The login rate and its finite test of ADR-0241 (c).
5. Then the report and the bound rules of ADR-0240 (a) to (d), as now.

Step 2 runs before step 3. Thus a negative sign in `summary.total` gives the message "flood total time must be positive".

### D3. Shape of the tests

- Each numeric case runs twice, with `summary.slowest` of 3 s and of 6 s. Each run expects the message of ADR-0241 (e) and `error.report is None`.
  - With 6 s, the bound rule of 5 s adds a failure. A check that tests the validity only inside `if failures` then attaches a report and fails the test.
  - With 3 s, no bound rule fails. A check that skips the validity then returns a report and fails the test.
- The tests do not change `OHA_JSON`. A JSON text case replaces one exact substring of `OHA_JSON` and asserts that the substring occurs once.
- `run_check_cli` accepts a `str` as the document and writes it unchanged. A `dict` still goes through `json.dumps`.
- The rate test matches "login rate". The pattern "finite" also matches the schema message of `finite`.

### D4. Decision record

ADR-0241 starts as Proposed. Task 1.1 accepts it after the owner approves `tasks.md`, as task 1.1 of the change `load-flood-check` did for ADR-0240.

## Risks / Trade-offs

- [The token `-0` in a count now fails the schema] → `oha` does not write it. ADR-0241 (b) records the new message.
- [A future version of `oha` writes `-0.0` for a zero time] → The check then fails each run. `load.sh` pins `oha` v1.16.0 with `OHA_VERSION` and a checksum. A new version of `oha` needs a change of that pin.
- [Two runs of each case double the test count] → Each run calls `check_flood` in memory. Only the two CLI cases start a subprocess.
