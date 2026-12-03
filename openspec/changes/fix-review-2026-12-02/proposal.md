# Proposal: fix the HIGH and MEDIUM findings of the review of 2026-12-02

## Why

The review of 2026-12-02 (`docs/plan/review/2026-12-02-full-repo-review.md` §4) found one HIGH and five open MEDIUM findings. The owner decided on 2026-12-03 to fix them in one change.

- W-01: an old connection form can change the record of a new machine with the same code (R29, R31, A32, A47).
- W-02: a new host, port, address, or mode with an empty password field keeps the stored PLC password (R31, R38, A47).
- W-03, W-04: two runbook texts can lose a load state or hide a lost key (R31, R34, A55).
- W-08: the release steps omit the upgrade check from the previous tag (R34).
- W-10: a midway-failure test passes when its fault never fires (R29, R31).

## What Changes

- The connection form sends the hidden field `machine_id`. Another machine gets the new code `409 E-PLT-057` (W-01).
- An empty password field keeps the stored password only on the same connection target. A changed target gets the new code `422 E-PLT-058` (W-02, option A of the owner).
- The save compares the `row_version` of its unlocked read under the lock, so a race gives `409 E-WEB-013`.
- ADR-0235 records W-01 and W-02. It amends ADR-0154 (h), (i) and ADR-0230 (c), (f).
- Two runbook recovery sections send the operator at an adapter site to the adapter how-to first (W-03).
- The upgrade stops before step 1 on a missing key file. The block "Key file of step 6" creates no key (W-04).
- ADR-0236 records W-04 and a separate runbook path for a lost key.
- `CONTRIBUTING.md` gets the dispatch of `ci.yml` with `upgrade_from=v<previous>` on the release branch before the merge (W-08).
- A `recipe-db` test asserts its injected fault and its position (W-10).

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `plant-model`: machine identity of a connection save, the password rule on a new connection target, and the `row_version` of the unlocked read.
- `web-ui`: hidden field `machine_id` of the connection form and the password hint.
- `operations`: adapter entry of the recovery sections, the key file check, the lost-key path, and the release upgrade check.

## Impact

- Code: `recipe-domain`, `recipe-app`, `recipe-web`, and tests in `recipe-db`, `recipe-server`, and `e2e/`.
- Docs: ADR-0235, ADR-0236, ADR-0237, `docs/adr/README.md`, the Status lines of ADR-0154, ADR-0230, and ADR-0236, `api.md`, `domain-model.md`, `data-model.md`.
- Docs of the implementation tasks: the two rows of `reliability.md` §1.2, the runbook, `CONTRIBUTING.md`, `CHANGELOG.md`.
- Tests: `deploy/ci/test_runbook_text.py` and a test of the release steps. No migration and no new route.
- The plan merges as its own docs pull request before the implementation. It adds no row of `reliability.md` §1.2, because the registry tests read each row.

## Non-goals

- The LOW findings, W-12 (owner decision DB-07), and W-13 (PR #126).
- The rename form, the data block form, and the STRING encoding form of a machine. They also identify the machine by its code only. A follow-up change closes this gap.
- A change of the adapter or of the connection documents.
