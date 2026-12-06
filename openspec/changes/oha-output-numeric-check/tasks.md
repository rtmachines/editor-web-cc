# Tasks

The plan merges as its own docs pull request before the implementation. No task changes a crate, `deploy/ci/load.sh`, or a step of `.github/workflows/ci.yml` (ADR-0241 (g)).

- Tasks 2.1 to 2.3 each change `deploy/ci/load_flood.py` and `deploy/ci/test_load_flood.py`. Run them one after the other.
- No task changes the fixture `OHA_JSON`. `deploy/ci/test_load_sh.py` reads it (`design.md` D3).
- The case matrix below is the one list of test cases. ADR-0241 and `design.md` D3 link to it.

## Case matrix

### Terms of the matrix

- "Text case": the case replaces one exact substring of a JSON text and first asserts that the text holds that substring once. Then it decodes the text with `decode_oha`.
- "Budget text": `OHA_JSON` with `"401": 80, "429": 20, "503": 100` replaced by `"401": 101, "429": 99, "503": 0`. Its permit count is 0. Decoded, it passes the check.
- "3 and 6": one run with `summary.slowest` of 3.0 and one run with 6.0. A text case replaces `"slowest": 3.0,` with `"slowest": 6.0,`.
- "No report": `check_flood` raises `FloodError`, `str(error)` equals the message of the row, and `error.report is None`.
- "Report": the check returns a report, or it raises `FloodError` with `error.report` that is not `None`. `str(error)` equals the message of the row.
- "Fails today": the case fails on `main` at `c86cafd6`. "Guard": the case passes at `c86cafd6` and stops a wrong implementation.
- A probe is an object whose comparison, arithmetic, and truth methods raise `AssertionError("bound rule ran")`.
- "The probes": the row gives a probe as `oha_status`. `unittest.mock.patch.multiple` also replaces `IP_BUDGET`, `PERMITS`, `REQUESTS`, and `MAX_SECONDS` of `load_flood` with a probe for the run.
  - The row also adds the probe key with the count 1 to `statusCodeDistribution`.
  - The probe key is a subclass of `str` with the value `"500"`. Its `__eq__` and `__ne__` raise `AssertionError("bound rule ran")`. Its `__hash__` is `str.__hash__`.
- "The counter": `unittest.mock.patch.object` replaces `flood_report` of `load_flood` with a wrapper for the run. The wrapper counts its calls, calls the original function, and keeps the returned object.

### Messages

| Name | Exact text of `str(error)` |
|---|---|
| S | `oha schema: times must be nonnegative` |
| R | `oha schema: the login rate must be finite` |
| I | `oha schema: expected a nonnegative integer` |
| D | `oha schema: duplicate field names` |
| T | `flood total time must be positive` |
| G | `CI flood input could not be read.` (the handler of `__main__`) |

### Single bound failures

Each row changes the dict of `OHA_JSON` and gives exactly one bound failure on a valid output.

| Id | Change | Failure |
|---|---|---|
| B1 | Statuses `401` 104, `429` 0, `503` 96. Permit count 96 | `flood 401 count 104 exceeds the upper bound 103` |
| B2 | Statuses `401` 99, `429` 101, `503` 0. Permit count 0 | `flood has no 503 answer and its 401 count 99 is below the range 100 to 103` |
| B3 | Permit count `None` | `the flood check could not read the app log of the flood window` |
| B4 | `oha_status=7`. Permit count 100 | `oha exited with status 7` |
| B5 | Statuses `401` 80, `429` 20, `503` 99. Permit count 99 | `flood must have exactly 200 answers` |
| B6 | `errorDistribution` of `{"connection closed": 1}`. Permit count 100 | `oha reported errors` |
| B7 | Statuses `401` 80, `429` 20, `503` 99, `500` 1. Permit count 99 | `unexpected HTTP status: 500` |
| B8 | Permit count 99 | `password hash permit count differs from 503 count` |
| B9 | Statuses `401` 100, `429` 97, `503` 3. Permit count 3. `summary.slowest` of 6.0 | `slowest request exceeds 5 s` |

### Cases

| Id | Task | Input | `slowest` | Message | Report | Today |
|---|---|---|---|---|---|---|
| S1 | 2.1 | Each path of `test_each_time_field_has_a_finite_value` except `summary.total` and `summary.slowest`, one at a time. The value is `-0.0`, then `-1.0` | 3 and 6 | S | No | Fails (`-0.0`). Guard (`-1.0`) |
| S2 | 2.1 | `summary.slowest` of `-0.0`, then `-1.0` | the value of the case | S | No | Fails (`-0.0`). Guard (`-1.0`) |
| S3 | 2.1 | Each field of `metrics.latency_ms` of `-1e-321`, one at a time. The other five fields stay positive | 3 and 6 | S | No | Fails |
| S4 | 2.1 | Each histogram, with the key `"-0"`, `"-1e-400"`, or `"-0.25"` in place of its first key. The key keeps its count | 3 and 6 | S | No | Fails (`"-0"`, `"-1e-400"`). Guard (`"-0.25"`) |
| S5 | 2.1 | `latencyPercentiles.p99` of `-0.0` with each row B1 to B9, one at a time | 3.0 (B9: 6.0) | S | No | Fails |
| S6 | 2.1 | `latencyPercentiles.p99` of `-0.0` and the probes | 3.0 | S, each probe stays unused | No | Fails |
| S7 | 2.1 | R1 with `latencyPercentiles.p99` of `-0.0` | 3.0 | S | No | Fails |
| S8 | 2.1 | `latencyPercentiles.p99` of `-0.0` and the `401` count of `10**400`. `summary.total` stays 4.0. Permit count 100 | 3.0 | S | No | Fails (`OverflowError`) |
| B0 | 2.1 | Each row B1 to B9 alone | 3.0 (B9: 6.0) | The failure of the row | Yes, one failure | Guard |
| P1 | 2.1 | B9 with the permit count 2 | 6.0 | `slowest request exceeds 5 s. password hash permit count differs from 503 count` | Yes, two failures. The report has `status_counts["503"]` 3 and `permit_log_count` 2 | Guard |
| G1 | 2.1 | `summary.total` of `-0.0` | 3.0 | T | No | Guard |
| G2 | 2.1 | `summary.fastest`, `latencyPercentiles.p10`, and `metrics.latency_ms.min` of `0`. Each histogram has the key `"0"` in place of its first key | 3.0 | None | Yes, `failures` empty | Guard |
| R1 | 2.2 | `summary.total` of `1e-307`. Statuses `401` 80, `429` 20, `503` 100. Permit count 100 | 3 and 6 | R | No | Fails |
| R2 | 2.2 | R1 with each row B1 to B9, one at a time | 3.0 (B9: 6.0) | R | No | Fails |
| R3 | 2.2 | R1 and the probes | 3.0 | R, each probe stays unused | No | Fails |
| R4 | 2.2 | `summary.total` of `1e-307`. Statuses `401` 17, `429` 0, `503` 183. Permit count 183 | 3.0 | None | Yes, `failures` empty, `logins_per_second` equals `17 / 1e-307` | Guard |
| R5 | 2.2 | `503` count of `10**400`. Permit count `10**400` | 3.0 | `flood must have exactly 200 answers` | Yes, `logins_per_second` equals 25.0 | Guard |
| R6 | 2.2 | CLI: `401` count of `10**400` in the dict. App log with 100 permit lines | 3.0 | `stderr` equals G and a newline | No `report.json`, no `Flood:` line, empty `stdout`, exit 1 | Guard |
| R7 | 2.2 | The counter, with the inputs of S1 to S8, G1, and R1 to R3. Then the counter with the inputs of B0, P1, G2, R4, R5, and R9 | As in each row | As in each row | See the note on R7 | Fails |
| R8 | 2.2 | CLI, two runs: `summary.total` of the `int` `10**400`. Then the `429` count of `10**400` with `summary.total` of the `int` 1. App log with 100 permit lines | 3.0 | `stderr` equals G and a newline | No `report.json`, no `Flood:` line, empty `stdout`, exit 1 | Guard |
| R9 | 2.2 | `429` count of `10**400`. `summary.total` of the `int` `10**300`. Permit count 100 | 3.0 | `flood must have exactly 200 answers` | Yes, `logins_per_second` equals `(80 + 10**400) / 10**300` | Guard |
| T1 | 2.3 | Text cases of `OHA_JSON`: `"p99": -0` and `"p99": -1e-400` for `"p99": 2.75`. `"min": -1e-400` for `"min": 500.0`. `"-1e-400": 10` for `"0.5": 10` | 3 and 6 | S | No | Fails |
| T2 | 2.3 | Text cases of the budget text. The values of `"503": 0`, `"totalData": 20000`, `"sizePerRequest": 100`, `"0.5": 10`, and `"0.25": 10` become `-0`, `-0.0`, and `-0e0`, one at a time | 3.0 | I | No | Fails |
| T3 | 2.3 | Text cases of the budget text. `"errorDistribution": {}` becomes `"errorDistribution": {"x": <token>}` for each token `-0`, `-0.0`, and `-0e0` | 3.0 | I | No | Fails |
| T4 | 2.3 | Text cases of the budget text. `"min": 20.0` of `rps` (type `number`) and `"stddev": null` (type `nullable`) become `-0`, `-0.0`, `-0e0`, and `-1`, one at a time | 3.0 | None | Yes, `failures` empty | Fails |
| T5 | 2.3 | Text cases of `OHA_JSON`: `"p99": -0, "p99": 2.75` for `"p99": 2.75`. `"p99": 2.75, "p99": 2.75` for `"p99": 2.75`. `"statusCodeDistribution": {"401": 80, "401": 80,` for `"statusCodeDistribution": {"401": 80,`. At the top level, `"errorDistribution": {}, "errorDistribution": {}` for `"errorDistribution": {}` | Not used | D, raised by `decode_oha` | No | Fails |
| T6 | 2.3 | Text case of the budget text: `"fastest": 0,` for `"fastest": 0.5,` and `"totalData": 9007199254740993` for `"totalData": 20000`. Also `OHA_JSON` without a change | 3.0 | None | Yes, `failures` empty. See task 2.3 | Fails |
| T7 | 2.3 | CLI: text case `"p99": -0` for `"p99": 2.75`. App log with 100 permit lines | 3 and 6 | `stderr` equals S and a newline | No `report.json`, no `Flood:` line, empty `stdout`, exit 1 | Fails |
| T8 | 2.3 | CLI: text case `"p99": -0, "p99": 2.75` for `"p99": 2.75`. App log with 100 permit lines | 3.0 | `stderr` equals D and a newline | No `report.json`, no `Flood:` line, empty `stdout`, exit 1 | Fails |

"Fails" for T1 to T6 means that `decode_oha` does not exist at the start of task 2.3. After task 2.1, T1 also guards rule (a) on decoded text.
After task 2.1, S7 and S8 guard the order of `design.md` D2 steps 4 and 5 in task 2.2.

Note on R7: task 2.3 adds the inputs of T1 to T4 and T6 to the listed inputs. Each listed input with "No" in the column Report gives zero calls of the counter. Each other listed input gives exactly one call.
The report of that input, returned or in `error.report`, is the object that the call returned. The test reads no source line.

### Kill check

Each wrong implementation below fails at least one row.

| Wrong implementation | Row that fails |
|---|---|
| The sign test rejects only a negative zero (C1-04) | S1 and S4 with `-1.0` and `"-0.25"` |
| The validity runs only inside `if failures`, or only when no bound fails | S1 with 3.0, S5, R1 with 3.0, R2 |
| The check computes the bound rules before the validity (C1-05) | S6 and R3, because a bound rule uses a probe |
| The check evaluates the count of 200 answers early and adds its failure later (C2-05) | R3, because `REQUESTS` is a probe |
| The check keeps a list of unexpected statuses from before the validity and adds its failures later. The list compares each status key with `==` or `in` on a tuple (C3-03) | S6 and R3, because the comparison with the probe key raises |
| The check builds the report before the validity (C1-05) | R7, because an invalid input gives one call |
| The check stores a validity error, or calls a validator, after it builds the report (C2-05, C3-02) | R7, because an invalid input gives one call |
| The check builds the report without `flood_report` (C3-02) | R7, because a valid input gives zero calls |
| The check tests the rate before the sign (C2-06) | S7 |
| The check divides for the rate before the sign test and tests the rate after it (C3-01) | S8, because the division raises `OverflowError` |
| The check tests the count of 200 answers before the validity (C1-05) | S5 and R2 with B5 |
| The check rejects a small total time in place of a rate that is not finite (C1-01) | R4 |
| The check wraps an `OverflowError` of `finite` or of the rate division in `FloodError` (C3-05) | R6 and R8 |
| The check drops the report of a large `503` count | R5 |
| The check converts the total time to `float` before the division (C2-07) | R9, because the division then raises `OverflowError` |
| The cause check adds a failure when another bound fails (C2-08) | B0 with B9 |
| The cause check runs only when no other bound fails (C3-04) | P1 |
| `parse_int` uses `int(float(token))` (C1-06) | T6, because `totalData` becomes 9007199254740992 |
| `parse_int` gives `-0.0` for the token `0` (O1-01) | T6, because `json.dumps` shows `-0.0` and the check fails |
| The decoder keeps the last duplicate member (C1-08) | T5 |
| `main` uses only the `parse_int` hook of `decode_oha` (C2-04) | T8 |
| The signed-zero rule or a rule `value < 0` also covers a field of the schema type `number` or `nullable` (C2-10) | T4 with `-0` and `-1` |
| The message appends a value of the input, or the CLI writes a report to `stdout` (C1-10) | Each row, because it compares the exact message. T7, T8, and R6 require an empty `stdout` |

## 1. Status of the decision

- [x] 1.1 (docs/adr) [mechanical] After the owner approves this file, accept ADR-0241.
  - First run `rg -n '^Status: Accepted' docs/adr/0241-numeric-validity-of-the-oha-output.md` and `rg -n '^\| \[0241\].*\| Accepted\.' docs/adr/README.md`. Each command finds no line and exits with 1.
  - Then change "Proposed." to "Accepted." in the Status of ADR-0241. Keep its amend notes. Change its row in `docs/adr/README.md` the same way.
  - In the Decision of ADR-0241, replace "This ADR proposes **Option 1**. The owner accepts or refuses it with the plan of the change `oha-output-numeric-check`."
  - Use the text "The project uses **Option 1**. The owner selected it on <date of the approval>."
  - Check: the two `rg` commands now find one line each and exit with 0. `openspec validate oha-output-numeric-check --strict` passes, and `ste-lint.py` reports 0 hard violations.

## 2. Flood check

- [x] 2.1 (deploy/ci) Sign of each time (ADR-0241 (a), `design.md` D2 step 4). Write the failing tests first in `deploy/ci/test_load_flood.py`.
  - Add the rows S1 to S8, B0, P1, G1, and G2 of the case matrix. Add a helper for the rows B1 to B9 and for the probes. Task 2.2 uses them again.
  - `test_time_with_a_negative_sign_has_no_report` holds S1 to S4. `test_negative_time_with_a_bound_failure_has_no_report` holds S5 and S6.
  - `test_sign_rule_precedes_the_rate_rule` holds S7 and S8.
  - `test_each_single_bound_failure_has_a_report` holds B0. `test_cause_mismatch_with_a_slow_request_names_both_failures` holds P1.
  - `test_negative_zero_total_time_has_no_report` holds G1. `test_zero_time_and_zero_boundary_pass` holds G2.
  - The rows S1 to S8 fail today, because `-0.0 < 0` is false. In S8 the division of the report then raises `OverflowError`.
  - Then change the test in `check_flood` (`load_flood.py:125` at `c86cafd6`) to the sign test of ADR-0241 (a).
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` fails before the change and passes after it.
- [x] 2.2 (deploy/ci) Login rate (ADR-0241 (c), `design.md` D1, D2 step 5). Write the failing tests first in `deploy/ci/test_load_flood.py`.
  - Add the rows R1 to R9 of the case matrix.
  - `test_login_rate_that_is_not_finite_has_no_report` holds R1 to R3. `test_rate_at_the_smallest_total_time_passes` holds R4.
  - `test_large_503_count_keeps_its_report` holds R5. `test_check_cli_keeps_the_generic_failure_of_a_rate_overflow` holds R6.
  - `test_invalid_output_never_builds_a_report` holds R7. `test_check_cli_keeps_the_generic_failure_of_an_integer_overflow` holds R8.
  - `test_finite_quotient_of_large_integers_keeps_its_report` holds R9.
  - The rows R1, R2, and R3 fail today, because the check returns or attaches a report with an infinite rate. R7 fails today, because `flood_report` does not exist.
  - Then compute the rate before the report in `check_flood` (`load_flood.py:130` to `:133` at `c86cafd6`). Keep the key `logins_per_second`. Do not catch `OverflowError`.
  - Move the `report` literal into the function `flood_report` of `design.md` D1. Call it after each validity rule.
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` fails before the change and passes after it.
- [x] 2.3 (deploy/ci) Decoder (ADR-0241 (b), `design.md` D1, D3). Write the failing tests first in `deploy/ci/test_load_flood.py`.
  - Add the rows T1 to T8 of the case matrix. `run_check_cli` accepts a `str` and writes it unchanged (`design.md` D3).
  - Add the inputs of T1 to T4 and T6 to the counter runs of R7.
  - `test_decoded_negative_time_has_no_report` holds T1. `test_signed_zero_integer_fails_the_schema` holds T2 and T3.
  - `test_signed_zero_number_passes` holds T4. `test_decode_oha_rejects_a_duplicate_member` holds T5.
  - `test_decode_oha_keeps_the_other_integers` holds T6 with three assertions:
    - For both texts, `json.dumps(decode_oha(text))` equals `json.dumps(json.loads(text))`.
    - `summary.totalData` of the changed text is the `int` 9007199254740993.
    - `check_flood` of the changed text with the permit count 0 returns a report with an empty list `failures`.
  - `test_check_cli_rejects_a_negative_zero_token` holds T7. It expects `stderr` equal to the message S and a newline. It uses the app log of `test_check_cli_writes_metrics_and_fails_safely`.
  - `test_check_cli_rejects_a_duplicate_member` holds T8. It expects `stderr` equal to the message D and a newline. It uses the same app log.
  - The CLI tests fail today. `json.loads` reads `-0` as `0` and keeps the last duplicate member. With 3.0, the CLI then exits with 0.
  - Then add `decode_oha` with the two hooks of `design.md` D1. Call it in `main` (`load_flood.py:313` at `c86cafd6`).
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` fails before the change and passes after it.

## 3. Changelog

- [x] 3.1 (CHANGELOG.md) [mechanical] Add one entry under `[Unreleased]`, `### Changed`, after the entry of `ADR-0240`.
  - First run `rg -n 'ADR-0241' CHANGELOG.md`. It finds no line and exits with 1.
  - Text: "The flood check of the job `load` fails without a report when a time of the `oha` output has a negative sign, also `-0`. It also fails when the login rate is not finite or an object repeats a member name (`ADR-0241`)."
  - Check: `rg -n 'ADR-0241' CHANGELOG.md` finds one line and exits with 0. `ste-lint.py` reports 0 hard violations.

## Final acceptance checks

The orchestrator runs these commands from the root of the repository after task 3.1. Each command exits with 0. They are not a task.

- `python3 -I -B deploy/ci/test_load_flood.py` and `python3 -I -B deploy/ci/test_load_sh.py`.
- `bash deploy/ci/check.sh`.
- The STE lint command of `CLAUDE.md`, and `python -I tools/ste-lint/ste-lint.py openspec/changes/oha-output-numeric-check/*.md openspec/changes/oha-output-numeric-check/specs/operations/spec.md`. Each reports 0 hard violations.
- `openspec validate --all --strict`.
- `git diff --name-only origin/main` lists only `deploy/ci/load_flood.py`, `deploy/ci/test_load_flood.py`, `CHANGELOG.md`, and files under `docs/` and `openspec/`.
