# Proposal

## Why

Release 0.10.1 adds ADR-0238. Item (a) makes 0.10.0 the only start release of the upgrade to 0.10.1.
The runbook section "Upgrade" names 0.9.0 as its start release (ADR-0234 (a)). Its step 2 stops the upgrade at each site of 0.10.0.
The runbook section "Rollback" has no text for a rollback from 0.10.1 to 0.10.0. Its path selector sends a release without a migration to the `_premigrate` restore.
An operator can also do the counts and the adapter step of a rollback to 0.9.0.
The runbook of tag `v0.10.0` creates a new PLC credential key when the file is missing. A site of 0.9.0 uses that runbook first.
The requirement "Start release of the upgrade to 0.10.0" and `deploy/ci/test_upgrade_path_text.py` pin 0.9.0 as the start release.

The change satisfies R31 (data safety over performance) and R34 (long-term operation, easy maintenance) of `overview.md` §7.

## What Changes

- The new requirement "Start release of the upgrade to 0.10.1" states ADR-0238 (a) and (b). It replaces the requirement "Start release of the upgrade to 0.10.0".
- The runbook stops the upgrade when the running release is not 0.10.0. After a rollback on the newer schema, the runbook tells the operator to roll forward.
- An installation of 0.9.0 upgrades to 0.10.0 with the runbook of tag `v0.10.0`. The new requirement "Key check before the upgrade from 0.9.0 to 0.10.0" checks its file `plc_credential_key` first.
- An installation of 0.8.0 first upgrades to 0.9.0 with the runbook of tag `v0.9.0`.
- The new requirement "Rollback from 0.10.1 to 0.10.0" states ADR-0238 (f) and (g). The rollback has no count, no adapter step, and no restore.
- The new requirement "Rollback path of a release without a migration" states the path selector, the section leads, and the start steps (ADR-0238 (f)).
- The requirement "Rollback on the newer schema after the upgrade" limits its three counts to a rollback to 0.8.0.
- The requirement "Key file check of the upgrade from 0.9.0" gets the new name "Key file check of the upgrade". Its scenarios name the start release, not 0.9.0.
- The examples of a release tag in the runbook name 0.10.1 (ADR-0238 (j)). `CONTRIBUTING.md` lists these examples in its release steps.
- `reliability.md` §7.10 checks the existing key file of `backup_manifest_key` and does not create it (ADR-0238 (m)).
- Text tests in `deploy/ci/` pin the start release 0.10.0, the key check of 0.9.0, the rollback text, the rollback path, and the example tags.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `operations`: the delta adds four requirements, modifies one requirement, renames and modifies one requirement, and removes one requirement.

## Impact

- `openspec/specs/operations/spec.md`: the archive adds four requirements, modifies two requirements, renames one of them, and removes one requirement.
- `deploy/ci/test_upgrade_path_text.py`: new values of the start release constants and names without a release. The adapter step checks keep the release 0.9.0.
- New files in `deploy/ci/`: `test_start_release_text.py`, `test_rollback_0_10_1_text.py`, `test_rollback_path_text.py`, and `test_release_examples_text.py`.
- `docs/ops/runbook.md`: the sections "Upgrade", "Rollback", "Roll back on the newer schema", "Roll back with the _premigrate set", and "Start app after a rollback".
  - Also the subsection "Start steps of both rollbacks", the example tags, and the lead of the S7 check section.
- `docs/ops/adapter-account.md`: one sentence in the section "Roll back the code".
- `CONTRIBUTING.md`: one item in step 1 of the section "Release".
- `docs/architecture/reliability.md` §7.10: the key file sentence before step 1.
- No change of production code, migrations, grants, or Rust tests.
- ADR-0238, the Status line of ADR-0234, and `docs/adr/README.md` are part of this change.

## Out of scope

- A change of the requirement "Adapter step of a rollback to 0.9.0". The runbook keeps that text as the reference of ADR-0234 (g) (ADR-0238 (h)).
- The edits of `CHANGELOG.md`, `README.md`, `Cargo.toml`, `Cargo.lock`, and `deploy/.env.example` for release 0.10.1. Other edits of the release write them.
- The release check of ADR-0238 (i) with `upgrade_from=v0.10.0`. The maintainer runs it on the final head commit of the release branch.
- A rename of the runbook subsection "Start steps of both rollbacks". Its heading and its anchor stay.
