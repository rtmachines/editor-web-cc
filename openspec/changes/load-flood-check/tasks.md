# Tasks

The plan merges as its own docs pull request before the implementation. No task changes a crate or a step of `.github/workflows/ci.yml` (`design.md` D7).

- Tasks 2.1 to 2.5 each change `deploy/ci/load_flood.py` and `deploy/ci/test_load_flood.py`. Tasks 2.4 and 2.5 also change `deploy/ci/load.sh` and `deploy/ci/test_load_sh.py`. Run them one after the other.
- `deploy/ci/check.sh` runs each `deploy/ci/test_*.py` from the root of the repository. A test can thus read a file of `crates/`.

## 1. Status of the decision

- [ ] 1.1 (docs/adr) [mechanical] After the owner approves this file, accept ADR-0240.
  - First run `rg -n '^Status: Accepted' docs/adr/0240-budget-path-of-the-login-flood-check.md` and `rg -n '^\| \[0240\].*\| Accepted\.' docs/adr/README.md`. Each command finds no line and exits with 1.
  - Then set the Status of ADR-0240 to "Accepted". Keep its amend notes of ADR-0128 (t), (w), and Risks. Change its row in `docs/adr/README.md` the same way.
  - Check: the two `rg` commands now find one line each and exit with 0. `openspec validate load-flood-check --strict` passes, and `ste-lint.py` reports 0 hard violations.

## 2. Flood check

- [ ] 2.1 (deploy/ci) Constants (`design.md` D4). Write the failing test first in `deploy/ci/test_load_flood.py`.
  - The test `test_budget_constants_equal_the_defaults_in_the_code` finds the root as `pathlib.Path(__file__).resolve().parents[2]`.
  - It reads `const ADDRESS_BUDGET: u32 = <n>;` of `crates/recipe-domain/src/identity/throttle.rs` and `const DEFAULT_ARGON2_PERMITS: usize = <n>;` of `crates/recipe-app/src/identity/settings.rs`.
  - It requires exactly one match in each file and compares `<n>` with `IP_BUDGET` and `PERMITS` of `load_flood.py`.
  - Then add `IP_BUDGET = 100` and `PERMITS = 4` to `deploy/ci/load_flood.py`. Their comment cites `login.ip_budget` and `argon2.permits` of `reliability.md` section 7.11 and ADR-0240 (f).
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` fails before the constants and passes after them.
- [ ] 2.2 (deploy/ci) Pass range and path (`design.md` D2, D3). Write the failing tests first in `deploy/ci/test_load_flood.py`.
  - `401=101, 429=99, 503=0`, permit log count 0: passes, and the report has `path` equal to `budget`.
  - Change `test_no_503_fails` to `test_budget_path_at_the_lower_bound_passes`. Its fixture `401=100, 429=100`, permit log count 0, now passes.
  - `401=103, 429=97, 503=0`, permit log count 0: passes.
  - `401=99, 429=101, 503=0`, permit log count 0: fails. The message holds "no 503 answer" and the range from 100 to 103. `error.report["path"]` is `budget`.
  - `401=104, 429=96, 503=0`, permit log count 0: fails. The message names the upper bound 103.
  - `401=104, 503=96`, permit log count 96: fails, also with `503` answers. The message names the upper bound 103. `error.report["path"]` is `semaphore`.
  - `401=103, 503=97`, permit log count 97: passes, and the report has `path` equal to `semaphore`.
  - `401=101, 429=99, 503=0`, permit log count 1: fails with "password hash permit count differs from 503 count" (ADR-0240 (b)).
  - The default fixture `401=80, 429=20, 503=100` passes, and the report has `path` equal to `semaphore`.
  - Then change `check_flood` of `deploy/ci/load_flood.py` as `design.md` D2 and D3 give. Add ADR-0240 to the module docstring.
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` passes.
- [ ] 2.3 (deploy/ci) Path and notice in the step summary (`design.md` D3). Write the failing tests first in `deploy/ci/test_load_flood.py`.
  - Each CLI run of this task and of tasks 2.4 and 2.5 gets a new empty summary file. The test checks the `Flood:` line of that run only.
  - A new CLI test writes the document `401=101, 429=99, 503=0` and an empty app log. It runs `check` with `GITHUB_STEP_SUMMARY`.
  - The run exits with 0. Its `Flood:` line holds `path=budget`, and its summary holds "budget filled before the permit timeout".
  - A second CLI test writes `401=101, 429=99, 503=0` with a slowest request of 6 s. The run exits with 1. Its `Flood:` line holds `path=budget`, and its summary does not hold the notice.
  - A third CLI test writes `401=101, 429=99, 503=0` with one matching permit log line. The run exits with 1. Its `Flood:` line holds `path=budget`, and its summary does not hold the notice.
  - Change `test_check_cli_writes_metrics_and_fails_safely` to use a new summary file for each of its two runs. The `Flood:` line of each run holds `path=semaphore`, and no summary holds the notice.
  - Then change `publish` of `deploy/ci/load_flood.py`. It adds `path=<path>` to the `Flood:` line. It writes the notice line only when `path` is `budget` and the list `failures` is empty.
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` passes.
- [ ] 2.4 (deploy/ci) Unread app log (`design.md` D5). Write the failing tests first.
  - `deploy/ci/test_load_flood.py`: a CLI test runs `check` with `--log-unread` on the document `401=101, 429=99, 503=0` and an app log path that does not exist.
  - The run exits with 1. The report names the unread log and keeps `logins_per_second` and `path=budget`. The summary does not hold the notice.
  - The report has the key `permit_log_count`, and its value is `null`. The fixture is otherwise valid.
  - Its list `failures` holds exactly one entry: the unread-log failure. Thus it holds no permit count mismatch.
  - An in-process test calls `main` with `--log-unread` and a spy. The spy is a Python audit hook (`sys.addaudithook`) on the event `open`.
  - The event `open` also comes from `os.open`. Python cannot remove an audit hook, so the hook records only while the test arms it.
  - The hook records each event `open` whose path equals the app log path. The test creates that app log file before the first call.
  - With the flag, the hook records no open of the app log.
  - The same test asserts that the `FloodError` or the written report names the unread log. This assertion fails today.
  - Positive control: the same hook and a `main` call without the flag on the same existing app log file record at least one open.
  - A second CLI test runs `check` without the flag on the same document and a missing app log file. It gives the same failure and the same report.
  - A third CLI test runs `check` without the flag on an app log file that is not UTF-8. It gives the same failure and the same report.
  - Each of the three CLI tests asserts the key `permit_log_count` with the value `null`. It also asserts exactly one entry in `failures`.
  - `deploy/ci/test_load_sh.py`: add the stub switches `STUB_LOGS_STATUS` (exit status of `docker logs`) and `STUB_LOGS_EMPTY` (no log output). Use `STUB_OHA_JSON` with `401=101, 429=99, 503=0`.
  - With `STUB_LOGS_EMPTY=1` and `STUB_LOGS_STATUS=0`: `load.sh flood` exits with 0. `load-flood.json` has an empty list `failures` and `path` equal to `budget`. The summary holds the notice. This control passes when the task starts.
  - With `STUB_LOGS_EMPTY=1` and `STUB_LOGS_STATUS=1`: `load.sh flood` exits with a status other than 0. The list `failures` of `load-flood.json` holds exactly one entry, the unread log. The key `permit_log_count` holds `null`. The summary does not hold the notice.
  - With `STUB_OHA_STATUS=0`, `STUB_LOGS_EMPTY=1`, and `STUB_LOGS_STATUS=23`: `load.sh flood` exits with 1, the status of the check, and not with 23.
  - The list `failures` names the unread log. This test fails when the task starts, because the check passes and the step returns 23.
  - `test_only_the_flood_log_window_reaches_the_checker` still passes. Its `load-flood.json` has an empty list `failures`.
  - Then add the flag to `deploy/ci/load_flood.py`. With the flag, `main` does not open the log file. Map an `OSError` or a `UnicodeError` of the log read to the same failure.
  - Keep the status of `docker logs` in its own variable in the function `flood` of `deploy/ci/load.sh`, and pass the flag when it is not 0.
  - Keep the order of exit statuses of `design.md` D6 for the new variable.
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` and `python3 -I -B deploy/ci/test_load_sh.py` pass.
- [ ] 2.5 (deploy/ci) Status and valid output of `oha` (`design.md` D6, ADR-0240 (k)). Write the failing tests first.
  - `deploy/ci/test_load_flood.py`: a CLI test runs `check` with `--oha-status 7` on the document `401=101, 429=99, 503=0` and an empty app log.
  - The run exits with 1. The report names the status 7 and keeps `logins_per_second` and `path=budget`. The summary does not hold the notice.
  - `deploy/ci/test_load_sh.py`: with `STUB_OHA_STATUS=7`, `STUB_OHA_JSON` with `401=101, 429=99, 503=0`, and `STUB_LOGS_EMPTY=1`, `load.sh flood` exits with 7.
  - `load-flood.json` keeps the metrics and names the status 7 in its list `failures`. The summary does not hold the notice.
  - Extend the existing test with `STUB_OHA_STATUS=7` and the default `STUB_OHA_JSON` (`503=100`). The shell exits with 7. `load-flood.json` names the status 7 in `failures` and has `path` equal to `semaphore`.
  - Add a shell test with `STUB_OHA_STATUS=0`, `STUB_LOGS_EMPTY=1`, `STUB_LOGS_STATUS=0`, and `STUB_OHA_JSON` with `401=104, 429=96, 503=0`.
  - `load.sh flood` exits with a status other than 0. The list `failures` holds exactly one entry, the upper bound 103.
  - This case guards `design.md` D6 and passes when the task starts. Task 2.2 supplies its result, and task 2.4 supplies the stub switches.
  - Add a shell test with `STUB_OHA_STATUS=7` and a `STUB_OHA_JSON` that passes the schema with `summary.total` equal to 0.
  - `load.sh flood` exits with 7 and writes no `load-flood.json`. The summary holds no `Flood:` line. This case guards ADR-0240 (k) and passes today.
  - `deploy/ci/test_load_flood.py`: the three numeric tests below call `check_flood` on the default fixture with `summary.slowest` equal to 6.
  - Each numeric test expects the validity error and `error.report is None`. A check that tests validity after the bound rule fails them.
  - Rate test: `summary.total` is `1e-307`. The `FloodError` names the login rate. It fails today, because the check attaches a report with an infinite rate.
  - Sign test: it runs once for each field of `metrics.latency_ms`. That field gets `-1e-321`, and the other five fields stay positive.
  - Each run expects "times must be nonnegative". It fails today, because the conversion gives `-0.0`.
  - Zero test: it loads the JSON text of the default fixture with `-1e-400` in `latencyPercentiles.p99`. `json.loads` gives `-0.0`.
  - It expects "times must be nonnegative". It fails today, because the check accepts `-0.0` and attaches a report.
  - Keep the order of exit statuses of `load.sh` that `design.md` D6 gives. The shell tests above give the expected exits.
  - Then add the option `--oha-status` to `deploy/ci/load_flood.py`. Pass `--oha-status "$oha_status"` in the function `flood` of `deploy/ci/load.sh`.
  - Change `check_flood` by ADR-0240 (k).
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` and `python3 -I -B deploy/ci/test_load_sh.py` pass.

## 3. Changelog

- [ ] 3.1 (CHANGELOG.md) [mechanical] Add the entry below under `[Unreleased]`, `### Changed`. Do not change `[0.10.1]`.
  - The check command reads only the block `### Changed` of `[Unreleased]`. It requires one line equal to the complete entry, with the notice and the upper bound:

    ```bash
    awk -v e='- The flood check of the job `load` passes without a `503` answer when 100 to 103 logins get `401` and the other flood checks pass. It then writes a notice into the step summary. More than 103 answers `401` always fail the check (`ADR-0240`).' '/^## \[Unreleased\]/{u=1;next} /^## \[/{u=0} u&&/^### /{c=($0=="### Changed");next} u&&c&&$0==e{f=1} END{exit !f}' CHANGELOG.md
    ```

  - First run the check command. It exits with 1.
  - Then add the entry. Check: the check command exits with 0, and `ste-lint.py` reports 0 hard violations on `CHANGELOG.md`.
  - Negative control: run the check command on a temporary copy of `CHANGELOG.md` with "always fail" changed to "always pass". It exits with 1.
  - Entry, one line, equal to the value `e` of the check command:

    ```markdown
    - The flood check of the job `load` passes without a `503` answer when 100 to 103 logins get `401` and the other flood checks pass. It then writes a notice into the step summary. More than 103 answers `401` always fail the check (`ADR-0240`).
    ```

## Final verification

Run these commands after task 3.1 and show their output. They are not a tracked task. Each command passes, and `ste-lint.py` reports 0 hard violations.

- `python3 -I -B deploy/ci/test_load_flood.py`
- `python3 -I -B deploy/ci/test_load_sh.py`
- `bash deploy/ci/check.sh`
- The `ste-lint.py` command of `CLAUDE.md` (scope of ADR-0023 and ADR-0135)
- `openspec validate --all --strict`
- `git diff --name-only "$(git merge-base HEAD origin/main)"` lists only the four files of task 2, `CHANGELOG.md`, `docs/adr/`, and this change.

## Workflow follow-up

- Review the code with `code-review`. Fix every CRITICAL, HIGH, and MEDIUM finding.
- After the merge, start `ci.yml` with `workflow_dispatch` on `main`. Record the path of the flood of each leg from the step summary.
- Archive the change with `openspec-archive-change` after `cargo test` and `openspec validate` pass.
