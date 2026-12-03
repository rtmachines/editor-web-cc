# ADR-0238: Upgrade path from release 0.10.0 to release 0.10.1

Status: Accepted. Amends ADR-0234 (the runbook of tag `v0.10.0` holds the upgrade steps from 0.9.0. The runbook of 0.10.1 keeps the rollback text to 0.9.0 as a reference. Item (j): the examples name 0.10.1).
Date: 2026-12-03
Deciders: project owner

## Context

Release 0.10.1 holds the fixes of the full repository review of 2026-12-02 (ADR-0235, ADR-0236, ADR-0237). These facts shape the upgrade from 0.10.0:

- Tag `v0.10.0` holds the migrations `0001` to `0023`. Release 0.10.1 adds no migration and changes no migration file.
- `git diff v0.10.0` shows no change of `deploy/compose*.yaml`, `deploy/db/`, `deploy/pgtools/`, `deploy/Caddyfile*`, and `deploy/Dockerfile`.
- `crates/recipe-db/tests/grants.expected` and `deploy/pgtools/restore-code.expected` have no change. The guard step therefore expects the hash of 0.10.0.
- ADR-0235 (j) says that the connection save adds no migration, no new column, and no new audit action. Release 0.10.0 reads each row that 0.10.1 writes.
- Release 0.10.0 has the routes under `/adapter/v1/`, the v1 connection route, and the v2 connection route (ADR-0232).
- At `v0.10.0`, `deploy/pgtools/Dockerfile` line 25 copies `lib/manifest-tag.pl` to `/etc/pgtools/`. The probe of the previous image then prints `check` (ADR-0174 (aa)).
- A running `app` of 0.10.0 reads the file `plc_credential_key` at its start. The check of ADR-0236 (a) stops the upgrade only when the file is missing or empty.
- The runbook of tag `v0.10.0` is older than ADR-0236. Its block "Key file of step 6" creates a new random key when the file `plc_credential_key` is missing.
- The runbook section "Upgrade" names 0.9.0 as its start release (ADR-0234 (a)). Its step 2 stops the upgrade at each site of 0.10.0.
- The runbook section "Rollback" names only the rollbacks from 0.10.0 to 0.9.0 and from 0.9.0 to 0.8.0. It has no text for a rollback to 0.10.0.
- Its path selector permits the previous `app` on the newer schema only after a migration of the expand pattern. It sends "every other case" to the `_premigrate` restore.
- The subsection "Start steps of both rollbacks" starts "when every count of your rollback is 0" and says "The schema stays newer".
- Without a new text, an operator of 0.10.1 can follow the counts and the adapter step of a rollback to 0.9.0. These steps do not apply.
- `reliability.md` §7.10 tells the operator to create the key file of `backup_manifest_key` before step 1. The runbook checks the existing file, and a new key makes a restore refuse each set of the old key (ADR-0174 (x)).
- No CI run upgraded a volume of the tag `v0.10.0` to commit `1947b61a` in one run. Each push to `main` tested one step only.
- `deploy/ci/test_upgrade_path_text.py` and the requirement "Start release of the upgrade to 0.10.0" pin 0.9.0 as the start release.

## Decision drivers

- The operator gets one supported start release of the upgrade to 0.10.1.
- The upgrade has no manual step beyond the standing steps of the runbook section "Upgrade".
- A rollback to 0.10.0 does not run a count or an adapter step that applies only to 0.9.0.
- A site of 0.9.0 does not lose its PLC credential key in the first of its two upgrades.
- No production code or migration changes. The change `release-upgrade-path-0-10-1` edits the runbook, two operator guides, `reliability.md` §7.10, and the text tests.

## Considered options

### Option A: Upgrade only from 0.10.0

- Pros: the runbook of 0.10.1 holds one upgrade path and one short rollback path. It copies the precedent of ADR-0229 and ADR-0234.
- Cons: an installation of 0.9.0 does two upgrades.

### Option B: Upgrade from 0.10.0 and also from 0.9.0

- Pros: an installation of 0.9.0 does one upgrade.
- Cons: the release needs two CI dispatches. The runbook then holds the rollback text of two previous releases with different conditions.

### Option C: No ADR, a runbook change only

- Pros: no new document.
- Cons: the runbook then cites ADR-0234 (a) for a start release that ADR-0234 does not name. An accepted ADR changes only by its Status line.

## Decision

The project uses **Option A** and the version number 0.10.1. The items below are the rules.
The owner decided items (a), (c), (f), (i), (j), and (k) and the version number on 2026-12-03. The owner also decided the key check of (a), the start steps of (f), and the fifth line of (k).
Items (b), (d), (e), (g), (h), (l), (m), and (n) are design details. They follow from the owner decisions, from the cited ADRs, and from the facts of the diff.

- (a) Release 0.10.0 is the only supported start release of the upgrade to 0.10.1. An older installation first upgrades to 0.10.0.
  - An installation of 0.9.0 upgrades to 0.10.0 under ADR-0234. It uses the directory `deploy/` and the runbook of tag `v0.10.0` for that upgrade.
  - Before an installation of 0.9.0 uses the runbook of tag `v0.10.0`, the operator checks the file `plc_credential_key` with `test -s`.
  - A missing or empty file stops the operator. The runbook then sends the operator to the copies of the secret files.
  - It also sends the operator to the section "Create a new PLC credential key" (ADR-0236 (c), ADR-0237).
  - An installation of 0.8.0 first upgrades to 0.9.0 under ADR-0229 with the runbook of tag `v0.9.0` (ADR-0234 (a)).
- (b) The runbook section "Upgrade" of 0.10.1 holds no steps for 0.9.0. Its step 2 checks that `app` runs 0.10.0 and that `.env` holds 0.10.0.
  - After a rollback on the newer schema, `app` runs 0.10.0 and `.env` holds the new tag. Then the operator rolls forward and does not start the upgrade.
  - The upgrade from 0.10.0 skips the runbook section "Check the live S7 machines for a PLC connection record" (ADR-0234 (b)).
- (c) Release 0.10.1 adds no migration. The service `migrate` runs in the upgrade and applies no file. The release notes say so.
- (d) The upgrade has no manual superuser step beyond the guard step of the runbook section "Upgrade", steps 13 to 17. That step runs in every upgrade.
  - The guard function does not change, so its hash equals the value of 0.10.0.
  - The release notes name steps 13 to 17 as the "manual superuser step" (ADR-0097 (h3)).
- (e) The upgrade adds no Compose variable, no secret file, no database role, no role attribute, and no port.
  - The check of the file `plc_credential_key` before step 1 stays (ADR-0236 (a)). The block "Key file of step 6" creates no key (ADR-0236 (b)).
  - The check of the file `backup_manifest_key` before step 1 stays. The probe of the previous image prints `check` for `recipe-pgtools:0.10.0`.
- (f) A rollback from 0.10.1 to 0.10.0 has no count, no adapter step, and no restore. Both releases have the same schema.
  - The path selector of the runbook section "Rollback" permits the previous `app` on the newer schema for a release without a migration.
  - The lead of the runbook section "Roll back on the newer schema" permits it too. The `_premigrate` restore stays the path of a migration that does not follow the expand pattern.
  - The rollback skips every count and every adapter step. Then the operator does the steps of the runbook subsection "Start steps of both rollbacks". Only `app` gets the image of 0.10.0 (ADR-0083 (c)).
  - The check of the previous images and the runbook section "Start app after a rollback" apply as in each rollback.
  - The subsection "Start steps of both rollbacks" keeps its heading and its anchor. Its entry condition and its sentence on the schema also hold for a rollback without a count.
  - The two counts of a rollback to 0.9.0 and the three counts of a rollback to 0.8.0 apply only to these two rollbacks.
  - The rollback text tells the operator that each person with an open connection form loads the connection page again.
  - After a failed `backup-premigrate` or `migrate`, step 12 of the runbook section "Upgrade" applies without a change.
- (g) The rollback to 0.10.0 has no adapter step. Release 0.10.0 has the v2 connection route, so each adapter keeps its route.
  - The section "Roll back the code" of `docs/ops/adapter-account.md` gets one sentence: a rollback from 0.10.1 to 0.10.0 uses no step of that section.
- (h) The runbook keeps the rollback text from 0.10.0 to 0.9.0 as the reference of ADR-0234 (f) and (g). It keeps the rollback text from 0.9.0 to 0.8.0 as the reference of ADR-0229.
  - Each of these two texts says that it does not apply to a rollback from 0.10.1. The tests read these texts.
- (i) The release check of this ADR is one run of `.github/workflows/ci.yml` by `workflow_dispatch` with `upgrade_from=v0.10.0`.
  - It runs on the final head commit of the branch `release/0.10.1` before the merge and the tag `v0.10.1` (`CONTRIBUTING.md`, section "Release").
  - The archive of the change `release-upgrade-path-0-10-1` and every other commit of the release come before that run. A new commit needs a new run.
  - Its job "Upgrade an older volume" upgrades a volume of 0.10.0 to the release commit.
- (j) The examples of a release tag in the runbook name 0.10.1 as the new release.
  - Step 1 of the section "Release" of `CONTRIBUTING.md` lists these examples, so each release sets them.
- (k) The release notes copy the form of the lines of 0.10.0. They hold these lines:
  1. A line that starts with "**BREAKING**" and names 0.10.0 as the only start release.
  2. A line that says that release 0.10.1 adds no migration.
  3. A "manual superuser step" line for steps 13 to 17. It says that the hash equals the value of 0.10.0.
  4. A line on the check of `plc_credential_key` before step 1 (ADR-0236 (a)).
  5. A line that says that a rollback to 0.10.0 needs no count and no restore.
- (l) These rules stay:
  - ADR-0234 (a) to (h) for the upgrade from 0.9.0 to 0.10.0 with the runbook of tag `v0.10.0`.
  - ADR-0236 (a) to (f) with the amendment of ADR-0237.
- (m) `reliability.md` §7.10 checks the existing key file of `backup_manifest_key` before step 1. It does not tell the operator to create that file.
  - A missing or empty file stops the upgrade. A new key makes a restore refuse each set of the old key (ADR-0174 (x)).
  - Only the upgrade from a release before 0.8.0 creates the file. The runbook of tag `v0.8.0` gives those steps.
- (n) ADR-0234 gets only a note "Amended by ADR-0238" on its Status line.

## Consequences

### Positive

- The upgrade to 0.10.1 has one start release and one runbook path.
- The upgrade needs no new secret, no new variable, no migration, and no `compose.previous.yaml`.
- A rollback to 0.10.0 keeps every write and needs no count.
- No adapter changes its route in the upgrade or in the rollback.
- A site of 0.9.0 stops before the runbook of tag `v0.10.0` can write a new PLC credential key.

### Negative

- An installation of 0.9.0 does two upgrades, first to 0.10.0 and then to 0.10.1.
- The runbook of 0.10.1 holds the rollback text of three releases. The operator selects the text of the rollback that applies.

### Risks and mitigations

- Risk: a rollback to 0.10.0 brings back the faults that ADR-0235 fixes. Mitigation: the operator rolls forward to 0.10.1 or a later release after the operator fixes the cause of the rollback.
- Risk: a connection form that 0.10.1 rendered holds the field `machine_id`. After a rollback, 0.10.0 refuses that form with `422 E-WEB-008`.
  - Evidence: the test `an_unknown_or_repeated_key_gives_one_line_and_no_out_of_band_form` of tag `v0.10.0` posts an unknown key and gets `422 E-WEB-008`.
  - The extractor refuses the body before the use case runs, so the save writes nothing.
  - Mitigation: the rollback text tells the operator that each person loads the connection page again.
- Risk: the operator of a rollback to 0.10.0 does the counts of a rollback to 0.9.0. Mitigation: the runbook tells that operator to skip them.
- Risk: no CI run upgraded a volume of the tag `v0.10.0` to the release commit. Mitigation: the release check of item (i) runs on the final head commit before the tag.

## Related

- ADR-0059 (readiness on a newer schema), ADR-0083 (forward fix or `_premigrate` restore), ADR-0097 (guard step)
- ADR-0174 (tag check of the previous image), ADR-0229 (upgrade path from 0.8.0), ADR-0234 (upgrade path from 0.9.0)
- ADR-0232 (connection document v2), ADR-0235 (machine identity of a connection save)
- ADR-0236 (missing PLC credential key in an upgrade), ADR-0237 (live machines in the list of a new PLC key)
- `reliability.md` §7.10
- `docs/ops/runbook.md`, sections "Upgrade" and "Rollback"
- `docs/ops/adapter-account.md`, section "Roll back the code"
- `CONTRIBUTING.md`, section "Release"
- Change `openspec/changes/release-upgrade-path-0-10-1`
- `overview.md` §7: R31, R34
