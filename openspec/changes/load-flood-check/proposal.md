# Proposal: budget path of the login flood check

## Why

The flood check of the job `load` fails a correct server on a fast runner (R30, R31).

- The app completes about 100 hashes before the first permit wait reaches its timeout of 2 s.
- `login.ip_budget` then fills first, the rest of the requests get `429`, and no request gets `503`.
- Runs 47633204211 (`401=101, 429=99, 503=0`) and 46317382905 (`401=100, 429=100, 503=0`) failed for this reason.
- 14 of 54 Load jobs from 2026-11-27 had `429` answers.

The owner decided on 2026-12-06 to change the check and not the server.

## What Changes

- A flood with a `503` answer keeps every rule of ADR-0128 (w) (ADR-0240 (a)).
- A flood without a `503` answer passes only when the `401` count is from `login.ip_budget` to `login.ip_budget` + `argon2.permits` - 1. With the defaults, that is 100 to 103 (ADR-0240 (b), (d)).
- A `401` count above that range fails the check, also with `503` answers (ADR-0240 (c)). The check fails on both images, but only the leg `musl` blocks a release (ADR-0240 (j)).
- The metrics line names `path=semaphore` or `path=budget`. Only a passed budget path writes the notice "budget filled before the permit timeout" (ADR-0240 (e)).
- A failed read of the app log fails the check, so the budget path cannot pass on an unread log (ADR-0240 (i)).
- `deploy/ci/load_flood.py` gets two named constants for the two settings. A unit test compares them with the defaults in the code (ADR-0240 (f)).
- ADR-0240 also amends ADR-0128 (t) and its Risks.
- `CHANGELOG.md` gets an entry under `[Unreleased]`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `operations`: the requirement "Load test in CI" accepts the budget path of the flood and fails a `401` count above the range.

## Out of scope

- A change of the server, of a setting, or of the CPU limit of the container `app` (ADR-0128 (t)).
- A change of the steps of `.github/workflows/ci.yml` or of the 2 000 body lines of ADR-0128 (u).
- The requirement "Cause of each 503 answer of the flood".
- A lower bound of the `401` count for a flood with `503` answers.

## Impact

- Code: `deploy/ci/load_flood.py`, `deploy/ci/load.sh`, `deploy/ci/test_load_flood.py`, and `deploy/ci/test_load_sh.py`. No crate changes.
- Docs: ADR-0240, the Status of ADR-0128 ((t), (w), Risks), `docs/adr/README.md`, `reliability.md` §6 (Load row), and `CHANGELOG.md`.
