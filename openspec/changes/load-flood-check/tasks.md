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
  - The report has `permit_log_count` equal to `null`. Its list `failures` holds the unread-log failure and no permit count mismatch.
  - An in-process test calls `main` with `--log-unread` and a spy on `pathlib.Path.read_text` and `pathlib.Path.open`. The spy records no call for the app log path.
  - A second CLI test runs `check` without the flag on the same document and a missing app log file. It gives the same failure and the same report, also `permit_log_count` equal to `null`.
  - A third CLI test runs `check` without the flag on an app log file that is not UTF-8. It gives the same failure and the same report.
  - `deploy/ci/test_load_sh.py`: add the stub switches `STUB_LOGS_STATUS` (exit status of `docker logs`) and `STUB_LOGS_EMPTY` (no log output). Use `STUB_OHA_JSON` with `401=101, 429=99, 503=0`.
  - With `STUB_LOGS_EMPTY=1` and `STUB_LOGS_STATUS=0`: `load.sh flood` exits with 0. `load-flood.json` has an empty list `failures` and `path` equal to `budget`. The summary holds the notice.
  - With `STUB_LOGS_EMPTY=1` and `STUB_LOGS_STATUS=1`: `load.sh flood` exits with a status other than 0. The list `failures` of `load-flood.json` names the unread log. The summary does not hold the notice.
  - `test_only_the_flood_log_window_reaches_the_checker` still passes. Its `load-flood.json` has an empty list `failures`.
  - Then add the flag to `deploy/ci/load_flood.py`. With the flag, `main` does not open the log file. Map an `OSError` or a `UnicodeError` of the log read to the same failure.
  - Keep the status of `docker logs` in its own variable in the function `flood` of `deploy/ci/load.sh`, and pass the flag when it is not 0.
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` and `python3 -I -B deploy/ci/test_load_sh.py` pass.
- [ ] 2.5 (deploy/ci) Status of `oha` (`design.md` D6). Write the failing tests first.
  - `deploy/ci/test_load_flood.py`: a CLI test runs `check` with `--oha-status 7` on the document `401=101, 429=99, 503=0` and an empty app log.
  - The run exits with 1. The report names the status 7 and keeps `logins_per_second` and `path=budget`. The summary does not hold the notice.
  - `deploy/ci/test_load_sh.py`: with `STUB_OHA_STATUS=7`, `STUB_OHA_JSON` with `401=101, 429=99, 503=0`, and `STUB_LOGS_EMPTY=1`, `load.sh flood` exits with 7.
  - `load-flood.json` keeps the metrics and names the status 7 in its list `failures`. The summary does not hold the notice.
  - Extend the existing test with `STUB_OHA_STATUS=7` and the default `STUB_OHA_JSON` (`503=100`). The shell exits with 7. `load-flood.json` names the status 7 in `failures` and has `path` equal to `semaphore`.
  - Add a shell test with `STUB_OHA_STATUS=0`, a read log, and `STUB_OHA_JSON` with `401=104, 429=96, 503=0`. `load.sh flood` exits with a status other than 0, and `failures` names the upper bound 103.
  - Keep the order of exit statuses of `load.sh` (`design.md` D6). A status of `oha` other than 0 comes first. Else the step returns the status of the log read or of the check.
  - Then add the option `--oha-status` to `deploy/ci/load_flood.py`. Pass `--oha-status "$oha_status"` in the function `flood` of `deploy/ci/load.sh`.
  - Check: `python3 -I -B deploy/ci/test_load_flood.py` and `python3 -I -B deploy/ci/test_load_sh.py` pass.

## 3. Changelog

- [ ] 3.1 (CHANGELOG.md) [mechanical] Add the entry below under `[Unreleased]`, `### Changed`. Do not change `[0.10.1]`.
  - The check command reads only the block `### Changed` of `[Unreleased]`. It needs the text of the entry, not only the name ADR-0240:
    `awk '/^## \[Unreleased\]/{u=1;next} /^## \[/{u=0} u&&/^### /{c=($0=="### Changed");next} u&&c&&/100 to 103 logins get/&&/other flood checks pass/&&/ADR-0240/{f=1} END{exit !f}' CHANGELOG.md`
  - First run the check command. It exits with 1.
  - Then add the entry. Check: the check command exits with 0, and `ste-lint.py` reports 0 hard violations on `CHANGELOG.md`.
  Entry: "The flood check of the job `load` passes without a `503` answer when 100 to 103 logins get `401` and the other flood checks pass. It then writes a notice into the step summary. More than 103 answers `401` always fail the check (`ADR-0240`)."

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
