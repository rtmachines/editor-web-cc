# ADR-0240: Budget path of the login flood check

Status: Proposed. Amends ADR-0128 (w) (the flood passes without a `503` answer when the `401` count is in the budget range). Amends ADR-0128 (t) and its Risks (on a fast runner, the `429` path can replace the semaphore path).
Date: 2026-12-06
Deciders: project owner

## Context

The job `load` sends a login flood of 200 requests (ADR-0128 (s) to (x)). `deploy/ci/load_flood.py` fails the job when no answer has the status `503`. These facts shape the decision:

- `Login` takes an Argon2 permit first. A request that gets no permit in `argon2.acquire_timeout` gets `503 E-WEB-009` (`login.rs` `execute`, `gate.rs` `acquire`).
- T1 of `Login` runs only while the request holds its permit. Thus at most `argon2.permits` T1 run at one time (`login.rs` `judge`).
- T1 counts the committed failures of the address. It inserts a failed attempt only when that count is less than `login.ip_budget` (`login_attempts.rs` `begin_attempt`, `throttle.rs` `budget_reached`).
- After the budget, a request gets `429 E-IDN-005` and drops its permit at once.
- The flood uses random logins, so no login exists. Each inserted attempt therefore gives one `401` answer.
- Item (t) makes sure that the table `login_attempt` holds no failed login before the flood.

On a fast runner, the app completes about 100 hashes in less than 2 s. The budget then fills before any permit wait reaches its timeout. The rest of the requests get `429`, and no request gets `503`.

- Run 47633204211 gave `401=101, 429=99, 503=0`. Run 46317382905 gave `401=100, 429=100, 503=0`. Its re-run passed. Run 47627442330 of the same tree as 47633204211 passed.
- 14 of 54 Load jobs from 2026-11-27 had `429` answers.
- Item (t) states that the `429` path of `login.ip_budget` cannot replace the path of the semaphore. On a fast runner, this statement does not hold.
- The Risks of ADR-0128 name a flood without a `503` answer on a fast runner. The mitigation of item (t) gives only a margin.

The owner decided on 2026-12-06 to change the check and not the server.

## Decision drivers

- A correct server never fails the job (R30).
- A server that inserts too many failed attempts still fails the job (R30).
- No change of the server, of a setting, or of the CPU limit of item (t).
- The check takes its bounds from the settings of `reliability.md` §7.11 and not from new numbers.

## Considered options

- Option 1: accept the budget path when the `401` count is in a known range. Pros: every outcome of a correct server passes. No change of the server. Cons: a run on the budget path does not show the `503` path from end to end.
- Option 2: give the app 0.5 CPU. Pros: more margin for the `503` path. Cons: no deterministic result. It changes item (t).
- Option 3: send logins with a correct password. Cons: it changes item (u) and creates sessions.
- Option 4: a smaller budget or a shorter timeout only in CI. Cons: the settings are defaults in the code (`plan.rs`). A CI value would test another configuration.

## Decision

The project uses **Option 1**. The owner selected it on 2026-12-06. The owner also decided item (c) and the amendment of item (t) and of the Risks of ADR-0128 on 2026-12-06.

- (a) Semaphore path. A flood with at least one `503` answer keeps the rules of item (w). Item (c) also applies to it. The count of the `E-WEB-009` lines with the cause "password hash permit" equals the count of `503` answers (ADR-0129).
- (b) Budget path. A flood without a `503` answer passes only when the `401` count is from `login.ip_budget` to `login.ip_budget` + `argon2.permits` - 1. With the defaults, the range is 100 to 103.
  - The other answers are `429`. The rules of item (w) for 200 answers, for 5 s, and for the error list of `oha` stay.
  - The permit log count is then 0, because it equals the count of `503` answers.
- (c) Upper bound. A `401` count above `login.ip_budget` + `argon2.permits` - 1 fails the job, also with `503` answers.
- (d) Bounds of the range. Each inserted attempt gives one `401` answer.
  - A `429` answer needs `login.ip_budget` committed failures, so the budget path has at least `login.ip_budget` answers `401`.
  - A T1 sees only committed rows. At most `argon2.permits` - 1 other T1 run at the same time.
  - Thus the flood inserts at most `login.ip_budget` + `argon2.permits` - 1 failed attempts. The bound holds on both paths.
- (e) Notice. A pass on the budget path writes the notice "budget filled before the permit timeout" into the step summary of the job. The JSON report names the path.
- (f) Settings. `load_flood.py` holds `login.ip_budget` and `argon2.permits` in two named constants with a comment that cites `reliability.md` §7.11.
  - A unit test of `deploy/ci/test_load_flood.py` compares each constant with its default in the code.
  - The defaults are `ADDRESS_BUDGET` of `crates/recipe-domain/src/identity/throttle.rs` and `DEFAULT_ARGON2_PERMITS` of `crates/recipe-app/src/identity/settings.rs`.
  - A changed default therefore fails the test of the constants.
- (g) No change of the server, of a setting, of the checks of item (t), or of the job steps.
- (h) Amendment of ADR-0128. The sentence of item (t) on the `429` path no longer holds. On a fast runner, the `429` path can replace the path of the semaphore. Item (b) then applies.
  - The risk of ADR-0128 "no `503` on a fast runner" is no failure of the job any more. Item (b) accepts that outcome, and the step summary names it.

## Consequences

### Positive

- The job `load` gives the same result for each run of a correct server.
- A `401` count above the range still fails the job.
- The step summary shows which path the flood took.

### Negative

- A run on the budget path does not show the `503` path from end to end.
- The CI check holds a copy of two defaults. The unit test of item (f) keeps the copy equal.

### Risks and mitigations

- Risk: a server without the semaphore still takes a slot of `identity.detached_tasks` before T1. It can then insert from 100 to 107 failed attempts, so it can pass on the budget path.
  - Mitigation: the unit tests `the_fifth_acquire_waits_for_the_timeout_and_gives_e_web_009` of `crates/recipe-app/src/identity/gate/tests.rs` and `no_free_permit_gives_e_web_009_before_any_transaction` of `crates/recipe-app/src/identity/login/tests.rs` check the permit.
  - A slower runner takes the semaphore path, and the step summary names the path of each run.
- Risk: a semaphore that never times out passes on a fast runner. Mitigation: the same unit tests check the timeout.

## Related

- ADR-0128 (s) to (x) (login flood), ADR-0129 (cause of each `503` answer)
- `reliability.md` §6 (Load row), §7.11 (`login.ip_budget`, `argon2.permits`, `argon2.acquire_timeout`, `identity.detached_tasks`)
- `overview.md` §7: R30, R31
- Change `openspec/changes/load-flood-check`
