# Proposal

## Why

ADR-0246 makes 0.10.2 the only start release of the upgrade to 0.10.3. It applies the rules of ADR-0242 with one release more.
The runbook section "Upgrade" names 0.10.1 as its start release, so its step 2 stops the upgrade at each site of 0.10.2.
The runbook has no text for a rollback from 0.10.3 to 0.10.2.
The main spec and the text tests in `deploy/ci/` pin 0.10.1 as the start release.

The change satisfies R31 (data safety over performance) and R34 (long-term operation, easy maintenance) of `overview.md` §7.

## What Changes

- The requirement "Start release of the upgrade to 0.10.2" becomes "Start release of the upgrade to 0.10.3". A site of 0.10.1 first upgrades with the runbook of tag `v0.10.2`.
- The new requirement "Rollback from 0.10.3 to 0.10.2": no count, no adapter step, no restore, and no page list.
- The requirement "Rollback from 0.10.2 to 0.10.1" keeps that text as a reference that does not apply to a rollback from 0.10.3.
- The requirement "Index steps of the upgrade to 0.10.2" becomes "Index steps of each upgrade". Its rule does not change.
- Seven more requirements get the values of 0.10.3 in their text or their scenarios. A referral to tag `v0.10.2` needs no key check.
- The new requirement "Index steps after a successful migrate of tag v0.10.1". Step 11 of that tag uses the file of migration `0023`, which the host lacks.
  Both handoffs to that tag send the operator to the index steps of step 11 after exit code 0 of `migrate`.
- A text test pins the first paragraph of step 2 by exact text. Another rule refuses `.env.example` anywhere in step 2.
- The examples of a release tag in the runbook name 0.10.3.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `operations`: the delta adds two requirements, modifies nine requirements, and renames two of them.

## Impact

- `docs/ops/runbook.md` and `docs/ops/adapter-account.md` (design D1 to D5).
- Ten text tests in `deploy/ci/` get new constants and fixed texts (design D6). No new test file.
- ADR-0246, the Status line of ADR-0242, and `docs/adr/README.md`.
- No change of production code, migrations, grants, Compose files, or Rust tests.

## Out of scope

- The key check, the prepared shell, the index steps of step 11, and part 4 of step 12 (ADR-0246 (l)).
- The new-key section, except its return point (ADR-0246 (l)).
- The runbook of each tag.
- `CHANGELOG.md`, `README.md`, `Cargo.toml`, `Cargo.lock`, and `deploy/.env.example`. Other edits of the release write them, with the release notes of ADR-0246 (k) and the known gaps.
- The release check with `upgrade_from=v0.10.2` (ADR-0246 (i)). The maintainer runs it on the final head commit.
- The requirement "Rollback path of a release without a migration". Its rule is general and applies to 0.10.3 unchanged.
