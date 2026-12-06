# Tasks

The plan merges as its own docs pull request before the implementation. No task changes a crate, `deploy/ci/load.sh`, or a step of `.github/workflows/ci.yml` (ADR-0241 (g)).

- Tasks 2.1 to 2.3 each change `deploy/ci/load_flood.py` and `deploy/ci/test_load_flood.py`. Run them one after the other.
- No task changes the fixture `OHA_JSON`. `deploy/ci/test_load_sh.py` reads it (`design.md` D3).
- "Both values of `slowest`" means one run with `summary.slowest` of 3.0 and one run with 6.0 (`design.md` D3).
- "No report" means that `check_flood` raises `FloodError` and `error.report is None`.

## 1. Status of the decision

- [ ] 1.1 (docs/adr) [mechanical] After the owner approves this file, accept ADR-0241.
  - First run `rg -n '^Status: Accepted' docs/adr/0241-numeric-validity-of-the-oha-output.md` and `rg -n '^\| \[0241\].*\| Accepted\.' docs/adr/README.md`. Each command finds no line and exits with 1.
  - Then change "Proposed." to "Accepted." in the Status of ADR-0241. Keep its amend notes. Change its row in `docs/adr/README.md` the same way.
  - In the Decision of ADR-0241, replace "This ADR proposes **Option 1**. The owner accepts or refuses it with the plan of the change `oha-output-numeric-check`."
  - Use the text "The project uses **Option 1**. The owner selected it on <date of the approval>."
  - Check: the two `rg` commands now find one line each and exit with 0. `openspec validate oha-output-numeric-check --strict` passes, and `ste-lint.py` reports 0 hard violations.

## 2. Flood check

- [ ] 2.1 (deploy/ci) Sign of each time (ADR-0241 (a), `design.md` D2 step 3). Write the failing tests first in `deploy/ci/test_load_flood.py`.
  - `test_time_with_a_negative_sign_has_no_report`: use the paths of `test_each_time_field_has_a_finite_value` except `summary.total`. Set one path at a time to `-0.0`.
  - For the path `summary.slowest`, the case sets only that value. Every other path runs with both values of `slowest`.
  - Add each field of `metrics.latency_ms` with the value `-1e-321`, one field at a time. The other five fields stay positive (R5-02).
  - Add each histogram with the key `"-0"` and then with the key `"-1e-400"`. The key replaces the key `"0.5"` or `"0.25"` and keeps its count (R7-03).
  - Each run expects "times must be nonnegative" and no report. The tests fail today, because `-0.0 < 0` is false.
  - Guard `test_negative_zero_total_time_has_no_report`: `summary.total` of `-0.0` expects "total time must be positive" and no report (`design.md` D2). It passes today.
  - Guard `test_zero_time_and_zero_boundary_pass` (R7-03): `summary.fastest`, `latencyPercentiles.p10`, and `metrics.latency_ms.min` get `0`. Each histogram gets the key `"0"` in place of its first key.
  - The guard expects a report with an empty list `failures`. It passes today.
  - Then change the test in `check_flood` (`load_flood.py:125` at `c86cafd6`) to the sign test of ADR-0241 (a).
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` fails before the change and passes after it.
- [ ] 2.2 (deploy/ci) Login rate (ADR-0241 (c), `design.md` D1, D2 step 4). Write the failing test first in `deploy/ci/test_load_flood.py`.
  - `test_login_rate_that_is_not_finite_has_no_report`: `summary.total` of `1e-307`, with both values of `slowest`.
  - Each run expects the pattern "login rate" and no report (`design.md` D3). It fails today, because the check returns or attaches a report with an infinite rate.
  - Then compute the rate before the report in `check_flood` (`load_flood.py:130` to `:133` at `c86cafd6`). Keep the key `logins_per_second`.
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` fails before the change and passes after it.
- [ ] 2.3 (deploy/ci) Token `-0` and JSON text (ADR-0241 (b), `design.md` D1, D3). Write the failing tests first in `deploy/ci/test_load_flood.py`.
  - Each case below replaces one substring of `OHA_JSON`. It first asserts that `OHA_JSON` holds that substring once.
  - `test_decoded_negative_time_has_no_report`: decode the text with `decode_oha`, then run `check_flood` with both values of `slowest`. Each run expects "times must be nonnegative" and no report.
  - The cases are `"p99": -0` for `"p99": 2.75` (R7-04), `"p99": -1e-400` for `"p99": 2.75`, `"min": -1e-400` for `"min": 500.0`, and `"-1e-400": 10` for `"0.5": 10` (N6-02).
  - `test_negative_zero_count_fails_the_schema`: `"503": -0` for `"503": 100` expects "expected a nonnegative integer" and no report (ADR-0241 (b)).
  - Guard `test_decode_oha_keeps_the_other_integers`: `decode_oha(OHA_JSON)` equals `json.loads(OHA_JSON)`. `statusCodeDistribution["401"]` has the type `int`.
  - `run_check_cli` accepts a `str` and writes it unchanged (`design.md` D3).
  - `test_check_cli_rejects_a_negative_zero_token` (R7-04): use the text `"p99": -0` for `"p99": 2.75`, with both values of `slowest`. For 6.0, replace `"slowest": 3.0,` with `"slowest": 6.0,`.
  - Use the app log of `test_check_cli_writes_metrics_and_fails_safely` with 100 permit lines.
  - Each run expects exit 1, "times must be nonnegative" in `stderr`, no file `report.json`, and no `Flood:` line in the summary.
  - The unit tests fail at the start of the task, because `decode_oha` does not exist. After task 2.1, the cases with `-1e-400` guard rule (a) on decoded text.
  - The CLI test fails at the start of the task, because `json.loads` reads `-0` as `0`. With 3.0, the CLI then exits with 0.
  - Then add `decode_oha` and call it in `main` (`load_flood.py:313` at `c86cafd6`).
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` fails before the change and passes after it.

## 3. Changelog

- [ ] 3.1 (CHANGELOG.md) [mechanical] Add one entry under `[Unreleased]`, `### Changed`, after the entry of `ADR-0240`.
  - Text: "The flood check of the job `load` fails without a report when a time of the `oha` output has a negative sign, also `-0`. It also fails when the login rate is not finite (`ADR-0241`)."
  - Check: `rg -n 'ADR-0241' CHANGELOG.md` finds one line, and `ste-lint.py` reports 0 hard violations.

## 4. Gate

- [ ] 4.1 (deploy/ci) Run every command below from the root of the repository. Each command exits with 0.
  - `python3 -I -B deploy/ci/test_load_flood.py` and `python3 -I -B deploy/ci/test_load_sh.py`.
  - `bash deploy/ci/check.sh`.
  - The STE lint command of `CLAUDE.md`, and `python -I tools/ste-lint/ste-lint.py openspec/changes/oha-output-numeric-check/*.md openspec/changes/oha-output-numeric-check/specs/operations/spec.md`. Each reports 0 hard violations.
  - `openspec validate --all --strict`.
  - `git diff --name-only origin/main` lists only `deploy/ci/load_flood.py`, `deploy/ci/test_load_flood.py`, `CHANGELOG.md`, and files under `docs/` and `openspec/`.
