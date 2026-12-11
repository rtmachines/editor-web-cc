# ADR-0246: Upgrade path from release 0.10.2 to release 0.10.3

Status: Accepted. Amends ADR-0242 (the runbook of tag `v0.10.2` holds the upgrade steps from 0.10.1. The runbook of 0.10.3 keeps the rollback text to 0.10.1 as a reference). Item (j) only changes the examples of a release tag to 0.10.3 and changes no rule of ADR-0242.
Date: 2026-12-10
Deciders: project owner

## Context

Release 0.10.3 holds ADR-0243, ADR-0244, and ADR-0245. These facts shape the upgrade from 0.10.2:

- `git diff v0.10.2` shows no change of `migrations/`. Releases 0.10.0 to 0.10.3 hold the same migrations `0001` to `0023`.
- `git diff v0.10.2` shows no change of `deploy/` outside `deploy/ci/`. The release changes only the value `RECIPE_VERSION` of `deploy/.env.example`.
- `crates/recipe-db/tests/grants.expected` and `deploy/pgtools/` have no change. The guard step therefore expects the hash of 0.10.2.
- No `INSERT` or `UPDATE` of `crates/recipe-db/src` changes, and no audit action is new. Release 0.10.2 reads each row that 0.10.3 writes.
- No route, template, fluent text, or form field changes. Release 0.10.2 accepts each form that 0.10.3 renders.
- The runbook section "Upgrade" names 0.10.1 as its start release (ADR-0242 (a)). Its step 2 stops the upgrade at each site of 0.10.2.
- The runbook section "Rollback" has no text for a rollback to 0.10.2.
- The runbooks of tag `v0.10.1` and `v0.10.2` both run the key check before their step 1 (ADR-0238 (a), ADR-0242 (a)).
- No CI run upgraded a volume of the tag `v0.10.2` by `workflow_dispatch` to the head commit of the release.
- This is the third release in a row without a migration. ADR-0242 holds every rule that such an upgrade needs.

## Decision drivers

- The operator gets one supported start release of the upgrade to 0.10.3.
- The rules of ADR-0242 apply without a new copy of their text.
- A rollback to 0.10.2 needs no count, no adapter step, no restore, and no reload of an open page.
- No production code or migration changes. The change `release-upgrade-path-0-10-3` edits the runbook, the adapter guide, and the text tests.

## Considered options

### Option A: A full new ADR for the upgrade from 0.10.2

- Pros: one ADR holds all rules of the release, as ADR-0238 and ADR-0242 do.
- Cons: the ADR copies most of ADR-0242 without a new rule.

### Option A2: A short ADR that applies ADR-0242 with one release more

- Pros: the ADR holds only the values that change. The runbook and test work is the same as with Option A.
- Cons: the reader of an item also reads the item of ADR-0242 with the same letter.

### Option B: Upgrade from 0.10.2 and also from 0.10.1

- Pros: an installation of 0.10.1 does one upgrade.
- Cons: step 2 and the text tests then hold two start releases. The release needs two CI dispatches and two rollback targets.

### Option C: One general rule for each release without a migration

- Pros: a patch release then needs no own upgrade ADR.
- Cons: ADR-0242 rejected this option as larger than a patch release needs.

## Decision

The project uses **Option A2** and the version number 0.10.3. The owner decided Option A2, items (a), (f), (h), (i), (j), and (k), and the version number on 2026-12-10.
Items (a) to (m) of ADR-0242 apply to the upgrade to 0.10.3. Each item below states the values of 0.10.3 and each difference from ADR-0242.
A sentence of ADR-0242 about an older hop stays unchanged, except where item (a) says otherwise. Item (a) also adds the index steps after exit code 0 of `migrate` of tag `v0.10.1`.
The items below use the letters of ADR-0242. The other items are design details that follow from ADR-0242 and from the diff.

- (a) Release 0.10.2 is the only supported start release of the upgrade to 0.10.3.
  - An installation of 0.10.1 first upgrades to 0.10.2 with the directory `deploy/` and the runbook of tag `v0.10.2`.
  - An installation of 0.10.0 first upgrades to 0.10.1 with the runbook of tag `v0.10.1`. The older chain of ADR-0242 (a) stays.
  - A referral to the runbook of tag `v0.10.1` or `v0.10.2` needs no key check before it. Each of these runbooks runs the key check before its step 1.
  - The key check before the runbook of tag `v0.9.0` or `v0.10.0` and the prepared shell of `root` of ADR-0242 (a) stay.
  - The shift by one release does not apply to the hop from 0.10.0. That referral keeps tag `v0.10.1`, and the lead keeps the name 0.10.0 in it.
  - The new referral of the lead names 0.10.1 and tag `v0.10.2`. It names no index steps, because the runbook of that tag holds them.
  - The last sentence of ADR-0242 (f) applies only to the referral to tag `v0.10.1`. It does not shift to tag `v0.10.2`.
  - Step 11 of the runbook of tag `v0.10.1` creates the index by hand only after `migrate` drops the INVALID index and exits with code 0.
  - That step uses the file of migration `0023`, and the host holds only `deploy/`.
  - So the lead of "Upgrade" names the index steps of step 11 also after exit code 0 of `migrate` of tag `v0.10.1`. The operator does them in place of the index steps of that runbook.
  - The paragraph after the chain of the S7 record check section names them in the same way.
  - After `migrate` drops the INVALID index, the index steps of step 11 create the index with an inline statement.
  - An index that is still valid needs only the query of these index steps.
  - After the index steps, the operator continues the runbook of tag `v0.10.1` after its step 11.
  - The query of the next upgrade also finds the absent index. But the operator can stop at step 11 of the runbook of tag `v0.10.1`, and the index stays absent until then.
  - The key check sentence of the S7 record check section is a standing rule. It keeps its citation of ADR-0242 (a).
  - The chain sentence of that section with tags `v0.10.1` and `v0.10.2` cites ADR-0242 (a) and ADR-0246 (a).
  - The return point of the section "Create a new PLC credential key" names step 24 of the upgrade to 0.10.3. This applies to an installation before 0.10.2.
- (b) Step 2 checks that `app` runs 0.10.2 and that `.env` holds 0.10.2. The upgrade from 0.10.2 skips the S7 record check section.
- (c) Release 0.10.3 adds no migration. The service `migrate` runs in the upgrade and applies no file.
- (d) The guard step, steps 13 to 17, stays the only manual superuser step of every upgrade. Its hash equals the value of 0.10.2.
  - The index steps of step 11 of ADR-0242 (d) and (f) stay unchanged.
- (e) The upgrade adds no Compose variable, no secret file, no database role, no role attribute, and no port.
  - The expected result of the probe of the previous image is `check` for `recipe-pgtools:0.10.2`. After a failed upgrade, step 12 shows the images of 0.10.2.
- (f) A rollback from 0.10.3 to 0.10.2 has no count, no adapter step, and no restore. It uses the subsection "Start steps of both rollbacks".
  - The lead of that subsection names this rollback as its example of a rollback without a count.
  - The rollback text has no list of pages. Release 0.10.3 changes no template, no fluent text, and no form field.
  - Part 4 of step 12 and its index steps stay as ADR-0242 (f) sets them.
- (g) The rollback to 0.10.2 has no adapter step. The section "Roll back the code" of the adapter guide gets one sentence and one related-ADR item for this rollback.
- (h) The runbook keeps the rollback text from 0.10.2 to 0.10.1, with its page list, as the reference of ADR-0242 (f).
  - A new paragraph before that text says that it does not apply to a rollback from 0.10.3.
  - The reference texts of the rollbacks to 0.10.0, 0.9.0, and 0.8.0 also say that they do not apply to a rollback from 0.10.3.
  - The new lead of the rollback from 0.10.3 in the section "Roll back on the newer schema" names no target release. The new sentence of the adapter guide names none either.
- (i) The release check is one run of `.github/workflows/ci.yml` by `workflow_dispatch` with `upgrade_from=v0.10.2`.
  - It runs on the final head commit of the branch `release/0.10.3` before the merge and the tag `v0.10.3`. A new commit needs a new run.
  - The maintainer records the line `CI: previous manifest probe: check.` of that run as the evidence of item (e).
- (j) The examples of a release tag in the runbook name 0.10.3 as the new release.
- (k) The release notes hold lines 1 to 6 of ADR-0242 (k) with 0.10.2 as the start release and 0.10.3 as the new release.
  - Line 1 sends a site of 0.10.1 to the runbook of tag `v0.10.2` first. Line 4 names no key check before the runbook of tag `v0.10.2`.
  - The release notes have no line 7, because no form changes.
- (l) These rules stay:
  - ADR-0242 (a) to (m) for the upgrade from 0.10.1 to 0.10.2 with the runbook of tag `v0.10.2`.
  - ADR-0242 (a) for the prepared shell and the new-key entries, in the runbook of 0.10.3.
  - ADR-0242 (d) and (f) for the index steps of step 11 and for part 4 of step 12.
  - ADR-0242 (f) for the index sentence after a failed `migrate` of tag `v0.10.1`.
  - ADR-0238 (m) to (s) as ADR-0242 (l) keeps them.
- (m) ADR-0242 gets only a note "Amended by ADR-0246" on its Status line.

## Consequences

### Positive

- The upgrade to 0.10.3 has one start release and one runbook path.
- The upgrade needs no new secret, no new variable, no migration, and no `compose.previous.yaml`.
- A rollback to 0.10.2 keeps every write, needs no count, and needs no reload of an open page.
- The text tests change their release constants and few of their rules.

### Negative

- An installation of 0.10.1 does two upgrades. An installation of 0.8.0 does five upgrades.
- The runbook of 0.10.3 holds the rollback text of five releases. The operator selects the text of the rollback that applies.
- A reader of ADR-0246 also reads ADR-0242 for the full text of each rule.

### Risks and mitigations

- Risk: a rollback to 0.10.2 removes the fixes of ADR-0244 and ADR-0245 and the other fixes of 0.10.3. Mitigation: the operator rolls forward after the operator fixes the cause of the rollback.
- Risk: no CI run upgraded a volume of the tag `v0.10.2` to the release commit. Mitigation: the release check of item (i) runs on the final head commit before the tag.
- Risk: the probe of `recipe-pgtools:0.10.2` prints `no-check`. Mitigation: `deploy/pgtools/` has no change since `v0.10.0`, and ADR-0238 (e) found `check` for the image of that code. The release check of item (i) prints the probe result, and the maintainer records it.
- Risk: the `migrate` of tag `v0.10.1` drops an INVALID index and exits with code 0. Mitigation: the lead sends the operator to the index steps of step 11, so the host needs no file of `migrations/` (item (a)).
- Risk: the operator of a rollback to 0.10.2 follows the text of the rollback to 0.10.1. Mitigation: that text says that it does not apply to a rollback from 0.10.3.

## Related

- ADR-0242 (upgrade path from 0.10.1), ADR-0238 (upgrade path from 0.10.0)
- ADR-0243 (documents follow the code 3), ADR-0244 (leaf path check of the preview), ADR-0245 (saved notice after a render fault or a missing name)
- `docs/ops/runbook.md`, sections "Upgrade", "Rollback", "Check the live S7 machines for a PLC connection record", and "Create a new PLC credential key"
- `docs/ops/adapter-account.md`, section "Roll back the code"
- `CONTRIBUTING.md`, section "Release"
- Change `openspec/changes/release-upgrade-path-0-10-3`
- `overview.md` §7: R31, R34
