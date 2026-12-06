# Design: numeric validity of the oha output

## Context

See `proposal.md` - Why. ADR-0241 gives the rules and amends ADR-0240 (k) and its Risks. ADR-0128 (w) and (x) give the fail rules and the login rate of the flood.

The check lives in `check_flood` of `deploy/ci/load_flood.py`. `validate_schema` and `finite` test the types. `time_fields` gives each time in seconds. `main` decodes the file of `oha` with `json.loads`. `publish` writes the report and the `Flood:` line.

`rg -l oha deploy/ci` finds four files. Only `load_flood.py` parses the output of `oha` (ADR-0241 (g)).

- `load.sh` runs `oha` and gives the output file and the exit status to the check. It reads no value of the output.
- `test_load_sh.py` reads the fixture `OHA_JSON` of `test_load_flood.py` and gives it to a stub of `oha`.

## Goals / Non-Goals

**Goals:**

- The check applies ADR-0241 (a) to (d) to each occurrence of a member in each JSON text that `json.loads` accepts. ADR-0241 (Negative consequences) names the exceptions.
- Each rule of ADR-0241 has a test that fails on `main` at `c86cafd6`. A test also fails when a later edit moves the rule after a bound rule or after the report.
- A valid time of 0 and a histogram boundary of 0 still pass.

**Non-Goals:**

- A change of `load.sh`, of `test_load_sh.py`, of the server, or of the steps of `ci.yml`.
- A sign rule for a field of the schema type `number` or `nullable`.
- A specific message for an `OverflowError` of `finite` or of the rate division (ADR-0241, Negative consequences).

## Decisions

### D1. Places in the code

| Rule | Place on `main` at `c86cafd6` | Change |
|---|---|---|
| ADR-0241 (a) | `load_flood.py:125` | The test `value < 0` becomes the sign test of ADR-0241 (a). |
| ADR-0241 (b) | `load_flood.py:313` | A new function `decode_oha(text)` holds the two decoder hooks. `main` calls it in place of `json.loads`. |
| ADR-0241 (c) | `load_flood.py:133` | The rate moves out of the `report` literal to a local value. The finite test follows the sign test. |
| ADR-0241 (d) | `load_flood.py:121` to `:137` | A new function `flood_report(document, counts, rate, permit_count)` returns the `report` literal without `failures`. Each validity rule runs before its call. |

A named decoder lets a unit test call rule (b) without a subprocess. The CLI tests T7 and T8 of task 2.3 still cover the call in `main`.

A named report function lets row R7 count its calls with a wrapper. A literal `report = {` gives no such point.

`decode_oha` calls `json.loads` with two hooks:

- `parse_int` gives `-0.0` for the token `-0` and `int(token)` for each other integer token.
- `object_pairs_hook` builds each object. It raises `FloodError` with the message of ADR-0241 (e) when a member name occurs two times.

`main` calls `decode_oha` outside its `try` block. The handler of `__main__` then writes the message of a `FloodError` and exits with 1.

Alternative: a `parse_int` hook that refuses the token `-0`. Refused, because the generic handler then gives "CI flood input could not be read" and not the message of ADR-0241 (e).

### D2. Order in `check_flood`

1. `decode_oha` in `main`, with the duplicate rule of ADR-0241 (b).
2. `validate_schema` as now.
3. The positive total time as now (ADR-0240 (k)).
4. The sign test of ADR-0241 (a) on each value of `time_fields`.
5. The login rate and its finite test of ADR-0241 (c). An `OverflowError` of the division stays unhandled (ADR-0241, Negative consequences).
6. Then `flood_report` and the bound rules of ADR-0240 (a) to (d), as now.

Step 3 runs before step 4. Thus a negative sign in `summary.total` gives the message "flood total time must be positive".

### D3. Shape of the tests

The case matrix in `tasks.md` gives each case, its runs, its exact message, and its expected report. This section gives the reasons for its shape.

- A run with `summary.slowest` of 6 s adds the failure of the bound of 5 s. A check that tests the validity only inside `if failures` then attaches a report.
- A run with 3 s has no bound failure. A check that skips the validity then returns a report.
- Rows S5 and R2 run one invalid output of rule (a) and one of rule (c) with each single bound failure B1 to B9. A check that tests the validity only when no bound fails then attaches a report.
- Rows S6 and R3 give probes as `oha_status`, as the bound constants of `load_flood`, and as the status key `500`. A probe raises `AssertionError` when a bound rule uses it. Thus a test sees a bound rule that runs before the validity, also without a report.
- Row R7 wraps `flood_report` with a counter. An invalid output gives zero calls. A valid output gives one call, and the check returns or attaches the report of that call. Thus a test sees a report that the check builds before the validity, also when it raises the error later.
- Row S7 gives an output with a negative sign and an infinite rate. Row S8 gives a negative sign and a rate division that raises `OverflowError`. Both rows require the message of rule (a), in the order of D2.
- Row P1 adds a cause mismatch to the slow request of B9. A check that tests the cause only when no other bound fails then names one failure.
- Rows R6 and R8 give the CLI an integer that `float` cannot convert. They require the generic message, also for an integer quotient.
- Each test compares the exact message with `str(error)`. The CLI tests also require an empty `stdout`.
- The tests do not change `OHA_JSON`. A JSON text case replaces one exact substring of `OHA_JSON` and asserts that the substring occurs once.
- `run_check_cli` accepts a `str` as the document and writes it unchanged. A `dict` still goes through `json.dumps`.

### D4. Decision record

ADR-0241 starts as Proposed. Task 1.1 accepts it after the owner approves `tasks.md`, as task 1.1 of the change `load-flood-check` did for ADR-0240.

## Risks / Trade-offs

- [A signed zero in a field of the schema type `integer` now fails the schema] → `oha` does not write it. ADR-0241 (b) records the rule.
- [A future version of `oha` writes `-0.0` for a zero time] → The check then fails each run. `load.sh` pins `oha` v1.16.0 with `OHA_VERSION` and a checksum. A new version of `oha` needs a change of that pin.
- [The case matrix holds many runs] → Each run calls `check_flood` in memory. Only the CLI cases of the matrix start a subprocess.
