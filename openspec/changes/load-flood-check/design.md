# Design: budget path of the login flood check

## Context

See `proposal.md` - Why. On 2026-12-06, the owner decided the approach, the upper bound on both paths, and the amendment of ADR-0128 (t) and its Risks. The owner also kept the range after the review of the pair delay. ADR-0240 records the decision and the bound of the range. ADR-0128 (s) to (x) and ADR-0129 give the flood and its other rules. `reliability.md` §6 (Load row) and §7.11 give the settings.

The check lives in `check_flood` of `deploy/ci/load_flood.py`. `publish` of the same file writes the JSON report and the metrics line of the step summary. The function `flood` of `deploy/ci/load.sh` reads the app log and calls the check. `deploy/ci/check.sh` runs `deploy/ci/test_load_flood.py` and `deploy/ci/test_load_sh.py` from the root of the repository in the job `ci-scripts`.

## Goals / Non-Goals

**Goals:**

- Nearly every outcome of a correct server passes the check. The pair delay case of ADR-0240 (Risks) is the exception (ADR-0240 (b), (d)).
- A `401` count above `login.ip_budget` + `argon2.permits` - 1 fails, on both paths (ADR-0240 (c)).
- The metrics line of the step summary and the JSON report name the path of each run (ADR-0240 (e)).
- An unread app log never lets the budget path pass (ADR-0240 (i)).

**Non-Goals:**

- A change of the server, of a setting, or of the steps of `ci.yml` (ADR-0240 (g)).
- A change of the 2 000 body lines of ADR-0128 (u).
- A lower bound of the `401` count for a flood with `503` answers.
- A check that the semaphore exists on the budget path. The unit tests of ADR-0240 (Risks) keep that role.

## Decisions

### D1. Pass range

The pass range without a `503` answer is from `login.ip_budget` to `login.ip_budget` + `argon2.permits` - 1. With the defaults, the range is 100 to 103 (ADR-0240 (b), (d)). The diagnosis gave the same range. The code gives no other upper bound:

- `Login` takes the permit before T1 and holds it during T1 (`crates/recipe-app/src/identity/login.rs` `execute` and `judge`).
- T1 inserts a failed attempt only below the budget (`crates/recipe-db/src/login_attempts.rs` `begin_attempt`, `crates/recipe-domain/src/identity/throttle.rs` `budget_reached`).
- The UI login takes a permit from the full semaphore. The Basic gates of `reliability.md` §7.11 take no permit in the flood.

The lower bound has one exception. T1 inserts the attempt before the check of the pair delay (`crates/recipe-app/src/identity/throttle.rs` `begin_attempt`). A login that `oha -Z` picks four times within 1 s thus inserts a row and gets `429`. ADR-0240 (Risks) gives the rate. The owner keeps the range.

Alternative: the one value 100. Refused, because earlier runs gave up to 102 answers `401` from concurrent T1.

### D2. Order of the rules in `check_flood`

1. Count the statuses as now. Add the zero default for `401`, `429`, and `503` as now.
2. Fail when the `401` count is above `IP_BUDGET + PERMITS - 1`, also with `503` answers. The message names the upper bound.
3. When the `503` count is 0, fail only when the `401` count is below `IP_BUDGET`. The message names the missing `503` and the range.
4. Fail when the app log was not read (D5).
5. Keep every other rule of ADR-0128 (w): 200 answers, 5 s, the error list of `oha`, an unexpected status, and the permit log count.

Each failure goes into the list `failures`, as now. A run can thus report two failures at once. The message of step 3 keeps the text "no 503 answer", so the log of the job stays easy to read.

### D3. Path in the report, the metrics line, and the notice

`check_flood` adds the field `path` to the report. Its value is `semaphore` when the `503` count is above 0, else `budget`. The report of a failed check also holds the field.

`publish` adds `path=semaphore` or `path=budget` to the existing metrics line of the step summary. It writes one more line only for a passed check with `path` equal to `budget`. That line holds the notice "budget filled before the permit timeout". `publish` reads the list `failures` of the report for this rule.

Alternative: a GitHub annotation `::notice::`. Refused, because the owner asked for the step summary only.

### D4. Constants

`load_flood.py` gets `IP_BUDGET = 100` and `PERMITS = 4`. A comment cites `reliability.md` §7.11, as `load_seed.py` does for its setting.

A unit test reads `const ADDRESS_BUDGET: u32 = 100;` from `crates/recipe-domain/src/identity/throttle.rs` and `const DEFAULT_ARGON2_PERMITS: usize = 4;` from `crates/recipe-app/src/identity/settings.rs`. It compares the numbers with the two constants. A missing line fails the test.

Alternative: read the Rust files at run time of the job. Refused, because the job then needs the source tree, and a parse fault ends the flood check.

### D5. Unread app log

The function `flood` of `load.sh` keeps the exit status of `docker logs` in its own variable. When that status is not 0, it calls `check` with the new flag `--log-unread`. The step still returns a status other than 0, as now.

`check_flood` takes the flag as an argument. With the flag, it adds the failure "app log of the flood window was not read". The check then fails, and `publish` writes no notice (D3).

Alternative: `load.sh` skips the check after a failed log read. Refused, because the job then writes no metrics for the run.

### D6. Legs

The check fails on both images (ADR-0240 (j)). The flood step of the leg `cc-debian13` keeps `continue-on-error` (`ci.yml`, ADR-0128 (i)). Thus only the leg `musl` fails its job and blocks a release. The workflow needs no change.

## Risks / Trade-offs

- [A correct server can give 99 answers `401` without a `503`] → ADR-0240 (Risks) gives a rate of at most 0.74 % per run. The mitigation is a re-run. The message names the counts and the range.
- [A server without the semaphore can pass on the budget path] → ADR-0240 (Risks) names the unit tests. They check the permit and its timeout.
- [A changed default in the code] → the test of D4 fails in the job `ci-scripts`.
- [The fixture of `test_no_503_fails` now passes] → task 2.2 moves that test to the lower bound of the range. It adds the failing case below it.

## Migration Plan

No migration. The change affects only the CI check. A revert of the pull request restores the old check.
