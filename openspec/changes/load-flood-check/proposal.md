# Proposal: budget path of the login flood check

## Why

The flood check of the job `load` fails a correct server on a fast runner (R30, R31).

- The app completes about 100 hashes before the first permit wait reaches its timeout of 2 s.
- `login.ip_budget` then fills first, the rest of the requests get `429`, and no request gets `503`.
- Runs 47633204211 (`401=101, 429=99, 503=0`) and 46317382905 (`401=100, 429=100, 503=0`) failed for this reason.
- 14 of 54 Load jobs from 2026-11-27 had `429` answers. The result therefore depends on the speed of the runner.

ADR-0128 (w) requires a `503` answer, and the Risks of ADR-0128 name this case. The owner decided to change the check and not the server.

## What Changes

- A flood with a `503` answer keeps every rule of ADR-0128 (w) (ADR-0240 (a)).
- A flood without a `503` answer passes only when the `401` count is from `login.ip_budget` to `login.ip_budget` + `argon2.permits` - 1. With the defaults, that is 100 to 103 (ADR-0240 (b), (d)).
- A `401` count above that range fails the job, also with `503` answers (ADR-0240 (c)).
- A pass without a `503` answer writes the notice "budget filled before the permit timeout" into the step summary (ADR-0240 (e)).
- `deploy/ci/load_flood.py` gets two named constants for the two settings. A unit test compares them with the defaults in the code (ADR-0240 (f)).
- ADR-0240 also amends ADR-0128 (t) and its Risks. The `429` path can replace the semaphore path on a fast runner.
- `CHANGELOG.md` gets an entry under `[Unreleased]`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `operations`: the requirement "Load test in CI" accepts the budget path of the flood and fails a `401` count above the range.

## Out of scope

- A change of the server, of a setting, or of the CPU limit of the container `app` (ADR-0128 (t)).
- A change of the job steps in `deploy/ci/load.sh` and `.github/workflows/ci.yml`.
- The requirement "Cause of each 503 answer of the flood". Its rule stays.
- A lower bound of the `401` count for a flood with `503` answers.

## Impact

- Code: `deploy/ci/load_flood.py` and `deploy/ci/test_load_flood.py`. No crate changes.
- Docs: ADR-0240, the Status of ADR-0128 ((t), (w), Risks), `docs/adr/README.md`, `reliability.md` §6 (Load row), and `CHANGELOG.md`.
