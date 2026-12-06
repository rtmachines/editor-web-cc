# Design: budget path of the login flood check

## Context

See `proposal.md` - Why. On 2026-12-06, the owner decided the approach, the upper bound on both paths, and the amendment of ADR-0128 (t) and its Risks. The owner also kept the range after the review of the pair delay. ADR-0240 records the decision and the bound of the range. ADR-0128 (s) to (x) and ADR-0129 give the flood and its other rules. `reliability.md` §6 (Load row) and §7.11 give the settings.

The check lives in `check_flood` of `deploy/ci/load_flood.py`. `publish` of the same file writes the JSON report and the `Flood:` line of the step summary. The function `flood` of `deploy/ci/load.sh` reads the app log and calls the check. `deploy/ci/check.sh` runs `deploy/ci/test_load_flood.py` and `deploy/ci/test_load_sh.py` from the root of the repository in the job `ci-scripts`.

## Goals / Non-Goals

**Goals:**

- Nearly every outcome of a correct server passes the check. The pair delay case of ADR-0240 (Risks) is the exception (ADR-0240 (b), (d)).
- A `401` count above the upper bound of ADR-0240 (c) fails the check on both paths.
- When the check writes a report, the report and the `Flood:` line of the step summary name the path (ADR-0240 (e), (k)).
- An unread app log or a failed `oha` never lets the budget path pass (ADR-0240 (i), (k)).

**Non-Goals:**

- A change of the server, of a setting, or of the steps of `ci.yml` (ADR-0240 (g)).
- A change of the 2 000 body lines of ADR-0128 (u).
- A lower bound of the `401` count for a flood with `503` answers.
- A check that the semaphore exists on the budget path. The unit tests of ADR-0240 (Risks) keep that role.

## Decisions

### D1. Pass range

ADR-0240 (b) gives the pass range without a `503` answer and its values with the defaults. ADR-0240 (d) gives the derivation of both bounds. ADR-0240 (Risks) gives the case of the pair delay and the upper limit of its rate. The diagnosis gave the same range.

Alternative: the one value 100. Refused, because earlier runs gave up to 102 answers `401` from concurrent T1.

### D2. Order of the rules in `check_flood`

1. Count the statuses as now. Add the zero default for `401`, `429`, and `503` as now.
2. Fail when the `401` count is above `IP_BUDGET + PERMITS - 1`, also with `503` answers. The message names the upper bound.
3. When the `503` count is 0, fail only when the `401` count is below `IP_BUDGET`. The message names the missing `503` and the range.
4. Fail when the check could not read the app log (D5), or when the status of `oha` is not 0 (D6).
5. Keep every other rule of ADR-0128 (w): 200 answers, 5 s, the error list of `oha`, an unexpected status, and the permit log count.

Each failure goes into the list `failures`, as now. A run can thus report two failures at once. The message of step 3 keeps the text "no 503 answer", so the log of the job stays easy to read.

### D3. Path in the report, the `Flood:` line, and the notice

The check tests the validity of the output of `oha` before step 2 of D2. ADR-0240 (k) defines a valid output. An output that is not valid gives an error without a report, and thus without a path, as now. For a valid output, `check_flood` adds the field `path` to the report. Its value is `semaphore` when the `503` count is above 0, else `budget`. The report of a failed check also holds the field.

`publish` adds `path=semaphore` or `path=budget` to the `Flood:` line of the step summary. It writes one more line only for a passed check with `path` equal to `budget`. That line holds the notice "budget filled before the permit timeout". `publish` reads the list `failures` of the report for this rule.

Alternative: a GitHub annotation `::notice::`. Refused, because the owner asked for the step summary only.

### D4. Constants

`load_flood.py` gets `IP_BUDGET = 100` and `PERMITS = 4`. A comment cites `reliability.md` §7.11, as `load_seed.py` does for its setting.

A unit test reads `const ADDRESS_BUDGET: u32 = 100;` from `crates/recipe-domain/src/identity/throttle.rs` and `const DEFAULT_ARGON2_PERMITS: usize = 4;` from `crates/recipe-app/src/identity/settings.rs`. It compares the numbers with the two constants. A missing line fails the test.

Alternative: read the Rust files at run time of the job. Refused, because the job then needs the source tree, and a parse fault ends the flood check.

### D5. Unread app log

The function `flood` of `load.sh` keeps the exit status of `docker logs` in its own variable. When that status is not 0, it calls `check` with the new flag `--log-unread`. The step still returns a status other than 0, as now.

With the flag, `main` of `load_flood.py` does not open the log file. It passes "log not read" to `check_flood`. Without the flag, `main` reads the file. An `OSError` or a `UnicodeError` of that read also counts as "log not read".

`check_flood` then adds the failure "the flood check could not read the app log of the flood window". The check fails, and `publish` writes no notice (D3).

When the output of `oha` is valid by ADR-0240 (k), the report keeps the metrics of `oha`. A report with status counts keeps the path. Else the check writes no report (ADR-0240 (i), (k)).

An unread log gives no permit log count. The report sets `permit_log_count` to `null`, and the check skips the rule of the permit log count. A count of 0 would claim a measurement that did not occur.

Alternative: `load.sh` skips the check after a failed log read. Refused, because the job then writes no metrics for the run.

### D6. Status of `oha`

The function `flood` of `load.sh` passes the exit status of `oha` to `check` with the new option `--oha-status <n>`. The option accepts one decimal value from 0 to 255. A value other than 0 adds the failure "oha exited with status <n>" before `publish` runs.

When the output of `oha` is valid by ADR-0240 (k), the report keeps the metrics of `oha`. A report with status counts keeps the path. The step summary then gets no notice. Else the check writes no report, as now (ADR-0240 (k)). Thus a document with a total time of 0 gives no report.

`load.sh` keeps its order of exit statuses after the check, as now:

1. A status of `oha` other than 0 comes first.
2. Else a status of the check other than 0 comes next. It replaces the status of the log read, as the shared variable `status` does now.
3. Else the step returns the status of the log read.

Thus a run with `oha` status 0, a read log, and 104 answers `401` fails the step. A run with `oha` status 0, log read status 23, and check status 1 returns 1.

### D7. Legs

The check fails on both images (ADR-0240 (j)). The flood step of the leg `cc-debian13` keeps `continue-on-error` (`ci.yml`, ADR-0128 (i)). Thus only the leg `musl` fails its job for a failed check and blocks a release. A missing measurement still fails the job of either leg in the step "Require the values from each leg". The workflow needs no change.

## Risks / Trade-offs

- [A correct server can give 99 answers `401` without a `503`] → ADR-0240 (Risks) gives the upper limit of its rate per run. The mitigation is a re-run. The message names the counts and the range.
- [A server without the semaphore can pass on the budget path] → ADR-0240 (Risks) names the unit tests. They check the permit and its timeout.
- [A changed default in the code] → the test of D4 fails in the job `ci-scripts`.
- [The fixture of `test_no_503_fails` now passes] → task 2.2 moves that test to the lower bound of the range. It adds the failing case below it.

## Migration Plan

No migration. The change affects only the CI check. A revert of the pull request restores the old check.
