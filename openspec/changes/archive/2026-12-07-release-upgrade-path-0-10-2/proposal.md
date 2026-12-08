# Proposal

## Why

ADR-0242 (a) makes 0.10.1 the only start release of the upgrade to 0.10.2.
The runbook section "Upgrade" names 0.10.0 as its start release, so its step 2 stops the upgrade at each site of 0.10.1.
The runbook has no text for a rollback from 0.10.2 to 0.10.1. After that rollback, 0.10.1 can refuse a form that 0.10.2 rendered (ADR-0239).
The main spec and the text tests in `deploy/ci/` pin 0.10.0 as the start release.

The change satisfies R31 (data safety over performance) and R34 (long-term operation, easy maintenance) of `overview.md` §7.

## What Changes

- The new requirement "Start release of the upgrade to 0.10.2" replaces the requirement "Start release of the upgrade to 0.10.1".
- An installation of 0.10.0 upgrades with the runbook of tag `v0.10.1` and needs no key check of 0.10.2 before it. The key check before the runbook of tag `v0.9.0` or `v0.10.0` stays.
- The new requirement "Prepared shell of the key check": each key check and each older runbook runs in one shell of `root`.
  One command prepares that shell from the `.env` of the running `app` and fails closed (ADR-0242 (a) amends ADR-0238 (a)).
- The new requirement "Secrets mount check of the prepared shell": the command prints `loaded` only when `.env` names the secrets directory that `app` mounts.
- The new requirement "Prepared shell at the entries of the new-key section": its lead and its step 6 prepare the shell.
  They do not load `.env` with `. ./.env`.
  ADR-0242 (a) amends ADR-0238 (r). The requirement "New PLC credential key after a lost key" names that command at its return points.
- The requirement "Key file check of the upgrade" uses that shell before step 1.
- The new requirement "Rollback from 0.10.2 to 0.10.1" names the eight pages whose save or form link 0.10.1 can refuse.
- The requirement "Rollback from 0.10.1 to 0.10.0" keeps that text as a reference that does not apply to a rollback from 0.10.2.
- The requirements "Key check before the runbook of an older tag" and "Failed migrate of a release without a migration" get scenarios of 0.10.2.
- The new requirement "Index steps of the upgrade to 0.10.2": step 11 checks the index `parameter_plc_symbol_ci_unique` in each upgrade and repairs it.
- The new requirement "Commands of the index steps": step 11 gives the create and the drop as `psql` commands. An error of an index command does not lead to step 12.
- The new requirement "Index steps after a failed migrate": part 4 of step 12 and the lead name these steps before the new start.
  ADR-0242 (f) amends ADR-0238 (f).
- The restore guard of the `_premigrate` set also refuses 0.10.2.
- The examples of a release tag in the runbook name 0.10.2.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `operations`: the delta adds eight requirements, modifies five requirements, and removes one requirement.

## Impact

- `docs/ops/runbook.md` and `docs/ops/adapter-account.md` (design D1 to D4b).
- Seven text tests in `deploy/ci/` get new constants. `test_start_release_text.py`, `test_plc_key_recovery_text.py`, `test_upgrade_path_text.py`, and `test_rollback_path_text.py` get a few changed rules.
- The new file `test_rollback_0_10_2_text.py` pins the rollback texts of 0.10.2.
- No test file passes 800 lines. The new sibling files `test_upgrade_handoff_text.py`, `test_index_steps_text.py`, and `test_premigrate_lead_text.py` hold the new checks of three full files (design D5).
- ADR-0242, the Status line of ADR-0238, and `docs/adr/README.md`.
- No change of production code, migrations, grants, Compose files, or Rust tests.

## Out of scope

- The steps of the key recovery and the form check of the key file (ADR-0238 (m) to (s)).
- The new-key section, except its return-point sentence and the entries of its lead and its step 6 (ADR-0242 (a)).
- The runbook of each tag. The runbook of tag `v0.10.1` keeps its own load of `.env`.
- Step 11 of "Upgrade", except its index steps (ADR-0242 (f)).
- `CHANGELOG.md`, `README.md`, `Cargo.toml`, `Cargo.lock`, and `deploy/.env.example`. Other edits of the release write them.
- The release check with `upgrade_from=v0.10.1` (ADR-0242 (i)). The maintainer runs it on the final head commit.
- The requirement "Rollback path of a release without a migration". Its rule is general and applies to 0.10.2 unchanged.
