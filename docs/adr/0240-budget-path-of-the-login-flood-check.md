# ADR-0240: Budget path of the login flood check

Status: Proposed. Amends ADR-0128 (w) (a pass without a `503` answer when the `401` count is in the budget range). Amends ADR-0128 (w) (a fail above the upper bound of the `401` count, also with `503` answers). Amends ADR-0128 (w) (a fail on an unread app log or on an exit status of `oha` other than 0). Amends ADR-0128 (t) and its Risks (on a fast runner, the `429` path can replace the semaphore path).
Date: 2026-12-06
Deciders: project owner

## Context

The job `load` sends a login flood of 200 requests (ADR-0128 (s) to (x)). `deploy/ci/load_flood.py` fails the job when no answer has the status `503`. These facts shape the decision:

- `Login` takes an Argon2 permit first. A request that gets no permit in `argon2.acquire_timeout` gets `503 E-WEB-009` (`login.rs` `execute`, `gate.rs` `acquire`).
- T1 of `Login` runs only while the request holds its permit. Thus at most `argon2.permits` T1 run at one time (`login.rs` `judge`).
- T1 counts the committed failures of the address. It inserts a failed attempt only when that count is less than `login.ip_budget` (`login_attempts.rs` `begin_attempt`, `throttle.rs` `budget_reached`).
- After the budget, a request gets `429 E-IDN-005` and drops its permit at once.
- The flood uses random logins, so no login exists. An inserted attempt gives one `401` answer, unless the pair delay refuses it.
- `oha -Z` picks the body lines with replacement (ADR-0128 (u)). Thus one login can come more than once.
- T1 inserts the attempt before the check of the pair delay (`throttle.rs` `decide`). After `login.delay_after_failures`, the next attempt of the pair within 1 s inserts a row and gets `429`.
- Item (t) makes sure that the table `login_attempt` holds no failed login before the flood.

On a fast runner, the app completes about 100 hashes in less than 2 s. The budget then fills before any permit wait reaches its timeout. The rest of the requests get `429`, and no request gets `503`.

- Run 47633204211 gave `401=101, 429=99, 503=0`. Run 46317382905 gave `401=100, 429=100, 503=0`. Its re-run passed. Run 47627442330 of the same tree as 47633204211 passed.
- 14 of 54 Load jobs from 2026-11-27 had `429` answers.
- Item (t) states that the `429` path of `login.ip_budget` cannot replace the path of the semaphore. On a fast runner, this statement does not hold.
- The Risks of ADR-0128 name a flood without a `503` answer on a fast runner. The mitigation of item (t) gives only a margin.

The owner decided on 2026-12-06 to change the check and not the server.

## Decision drivers

- A correct server does not fail the job, except in the rare case of the pair delay in Risks (R30).
- A `401` count above the bound still fails the check (R30). The check cannot see an extra insert that the pair delay turns into a `429` answer.
- No change of the server, of a setting, of the CPU limit of item (t), or of the body lines of item (u).
- The check takes its bounds from the settings of `reliability.md` §7.11 and not from new numbers.

## Considered options

- Option 1: accept the budget path when the `401` count is in a known range. Pros: nearly every outcome of a correct server passes. No change of the server. Cons: a run on the budget path does not show the `503` path from end to end.
- Option 2: give the app 0.5 CPU. Pros: more margin for the `503` path. Cons: no deterministic result. It changes item (t).
- Option 3: send logins with a correct password. Cons: it changes item (u) and creates sessions.
- Option 4: a smaller budget or a shorter timeout only in CI. Cons: the settings are defaults in the code (`plan.rs`). A CI value would test another configuration.

## Decision

The project uses **Option 1**. The owner selected it on 2026-12-06. On the same day, the owner also decided item (c) and the amendment of item (t) and of the Risks of ADR-0128. The owner kept the range after the review of the pair delay.

- (a) Semaphore path. A flood with at least one `503` answer keeps the rules of item (w). Item (c) also applies to it. The count of the `E-WEB-009` lines with the cause "password hash permit" equals the count of `503` answers (ADR-0129).
- (b) Budget path. A flood without a `503` answer passes only when the `401` count is from `login.ip_budget` to `login.ip_budget` + `argon2.permits` - 1. With the defaults, the range is 100 to 103.
  - The other answers are `429`. The rules of item (w) for 200 answers, for 5 s, and for the error list of `oha` stay.
  - The permit log count must then be 0, because it equals the count of `503` answers. One permit log line fails the check.
- (c) Upper bound. A `401` count above `login.ip_budget` + `argon2.permits` - 1 fails the check, also with `503` answers.
- (d) Bounds of the range. An inserted attempt gives `401`, unless the pair delay refuses it with `429`.
  - A `429` answer of the address budget needs `login.ip_budget` committed failures. Thus the budget path inserts at least `login.ip_budget` attempts.
  - A T1 sees only committed rows. At most `argon2.permits` - 1 other T1 run at the same time.
  - Thus the flood inserts at most `login.ip_budget` + `argon2.permits` - 1 failed attempts. The upper bound of the `401` count holds on both paths.
  - The lower bound of the `401` count holds when the pair delay refuses no inserted attempt. The Risks give the rate of the other case.
- (e) Path and notice. The JSON report and the `Flood:` line of the step summary name the path: `path=semaphore` or `path=budget`.
  - Only a passed check on the budget path writes the notice "budget filled before the permit timeout" into the step summary.
- (f) Settings. `load_flood.py` holds `login.ip_budget` and `argon2.permits` in two named constants with a comment that cites `reliability.md` §7.11.
  - A unit test of `deploy/ci/test_load_flood.py` compares each constant with its default in the code.
  - The defaults are `ADDRESS_BUDGET` of `crates/recipe-domain/src/identity/throttle.rs` and `DEFAULT_ARGON2_PERMITS` of `crates/recipe-app/src/identity/settings.rs`.
  - A changed default therefore fails the test of the constants.
- (g) No change of the server, of a setting, of the checks of item (t), of item (u), or of the steps of `ci.yml`.
- (h) Amendment of ADR-0128. The sentence of item (t) on the `429` path no longer holds. On a fast runner, the `429` path can replace the path of the semaphore. Item (b) then applies.
  - The risk of ADR-0128 "no `503` on a fast runner" is no failure of the job any more. Item (b) accepts that outcome, and the step summary names it.
- (i) Log read. `load.sh` tells the check when `docker logs` of the flood window fails. The check then does not open the log file. It fails and writes no notice.
  - A local read error of the log file gives the same failure.
  - For a valid output of `oha` (item (k)), the report keeps the metrics of `oha` and the path. Else the check writes no report.
  - Without this rule, an empty log gives a permit log count of 0. A budget path could then pass on a log that nobody read.
- (j) Legs. The check fails on both images when a rule of (a) to (d), (i), or (k) fails. Only the leg `musl` fails its job for these rules and blocks a release (ADR-0128 (i)).
  - The flood step of the leg `cc-debian13` keeps `continue-on-error`. Its job therefore stays green after a failed check.
  - A missing measurement still fails the job of either leg in the step that requires the values of each leg.
- (k) Status of `oha`. `load.sh` gives the exit status of `oha` to the check. A status other than 0 adds a failure to the report of the check.
  - The output of `oha` is valid when it passes the schema and has a total time above 0. It also has no negative time and a finite login rate.
  - A time with a negative sign is negative, also `-0`. The check tests the sign, for example with `math.copysign(1.0, value) < 0`.
  - The check tests each raw time in milliseconds before it converts that time to seconds.
  - The report holds the login rate of ADR-0128 (x) as `logins_per_second`.
  - For a valid output, the report keeps the metrics of `oha` and the path. The step summary then gets no notice.
  - Else the check writes no report. A finite total time of 0 thus gives no report. The step that requires the values then fails the job of either leg.

## Consequences

### Positive

- The job `load` gives the same result for nearly each run of a correct server. The Risks name the exception.
- A `401` count above the range still fails the check.
- The step summary shows which path the flood took.

### Negative

- A run on the budget path does not show the `503` path from end to end.
- The CI check holds a copy of two defaults. The unit test of item (f) keeps the copy equal.

### Risks and mitigations

- Risk: a correct server gives fewer than `login.ip_budget` answers `401` on the budget path, and the check fails.
  - This occurs when `oha -Z` picks one of the 2 000 lines four times, and the fourth pick comes within the delay of 1 s.
  - The chance that some line comes four times in 200 picks is 0.745 % per run. This ADR uses 0.75 % as the upper limit.
  - The real rate is lower, because the fourth pick must also come before the budget fills, on the budget path.
  - Mitigation: a re-run. The message of the failure names the counts and the range. The owner keeps the 2 000 lines of item (u).
- Risk: a server without the semaphore still takes a slot of `identity.detached_tasks` before T1. It can then insert from 100 to 107 failed attempts, so it can pass on the budget path.
  - Mitigation: the unit tests `the_fifth_acquire_waits_for_the_timeout_and_gives_e_web_009` of `crates/recipe-app/src/identity/gate/tests.rs` and `no_free_permit_gives_e_web_009_before_any_transaction` of `crates/recipe-app/src/identity/login/tests.rs` check the permit.
  - On a slower runner, the `503` answers of such a server come from the slot wait (stage "security step slot"). The permit log rule of item (a) then fails the check.
- Risk: a semaphore that never times out passes on a fast runner. Mitigation: the same unit tests check the timeout.

## Related

- ADR-0128 (i) (legs), (s) to (x) (login flood), ADR-0129 (cause of each `503` answer)
- `reliability.md` §6 (Load row), §7.11 (`login.ip_budget`, `login.delay_after_failures`, `login.delay_formula`, `argon2.permits`, `argon2.acquire_timeout`, `identity.detached_tasks`)
- `overview.md` §7: R30, R31
- Change `openspec/changes/load-flood-check`
