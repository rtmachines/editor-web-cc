# ADR-0242: Upgrade path from release 0.10.1 to release 0.10.2

Status: Accepted. Amends ADR-0238 (the runbook of tag `v0.10.1` holds the upgrade steps from 0.10.0. The runbook of 0.10.2 keeps the rollback text to 0.10.0 as a reference). Amends ADR-0238 (a). In item (a), one prepared shell of `root` loads the `.env` of the running `app` before each key check and each runbook of an older tag. Amends ADR-0238 (f) (item (f): part 4 of step 12 sends the operator to the index steps of step 11 before the new start). Amends ADR-0238 (r) (item (a): the entries of the new-key section prepare the shell and do not load `.env` with `. ./.env`). Item (j) only changes the examples of a release tag to 0.10.2 and changes no rule of ADR-0238. Amended on 2026-12-07 after plan review round 2: item (a) changes by owner decision. Items (f) and (k) change as design details. Amended on 2026-12-07 after plan review round 3: item (a) changes by owner decision. Items (d), (f), (k), and (l) change as design details. Amended by ADR-0246 (the runbook of tag `v0.10.2` holds the upgrade steps from 0.10.1. The runbook of 0.10.3 keeps the rollback text to 0.10.1 as a reference. Item (j): the examples name 0.10.3)
Date: 2026-12-07
Deciders: project owner

## Context

Release 0.10.2 holds ADR-0239, ADR-0240, and ADR-0241. These facts shape the upgrade from 0.10.1:

- `git diff v0.10.1` shows no change of `migrations/`. Releases 0.10.0, 0.10.1, and 0.10.2 hold the same migrations `0001` to `0023`.
- `git diff v0.10.1` shows no change of `deploy/compose*.yaml`, `deploy/db/`, `deploy/pgtools/`, `deploy/Caddyfile*`, and `deploy/Dockerfile`. The release changes only the value `RECIPE_VERSION` of `deploy/.env.example`.
- `crates/recipe-db/tests/grants.expected` and `deploy/pgtools/restore-code.expected` have no change. The guard step therefore expects the hash of 0.10.1.
- No SQL of `crates/recipe-db/src` changes, and ADR-0239 (h) adds no audit action. Release 0.10.1 reads each row that 0.10.2 writes.
- No route under `/adapter/v1/` and no export route changes. Release 0.10.1 has the same adapter routes.
- ADR-0239 adds the hidden field `machine_id` to the forms of four pages. These are the machine page, the unit page, the new unit form, and the type form.
- On the new recipe page, ADR-0239 renames the visible machine select from `machine_code` to `machine_id`.
- The links that open the new unit form, the type form, and the connection form also send `machine_id` as a query value.
- These links stand on the machine page, the unit tree page, the type list, and the type page.
- At `v0.10.1`, the request structs of these forms and the queries of the new unit form and the type form refuse an unknown field.
- Tests of tag `v0.10.1` show this refusal for each changed route of the plant pages. Section "Risks and mitigations" names the tests.
- No test of that tag sends an unknown field to `POST /recipes` as a role with the permission. No test of that tag sends `machine_id` itself.
- At `v0.10.1`, `GET /machines/{code}/connection/edit` ignores an unknown query value. The connection form of 0.10.2 is the same as the form of 0.10.1.
- The runbook section "Upgrade" names 0.10.0 as its start release (ADR-0238 (a)). Its step 2 stops the upgrade at each site of 0.10.1.
- The runbook section "Rollback" names the rollback from 0.10.1 to 0.10.0 only. It has no text for a rollback to 0.10.1.
- The runbook of tag `v0.10.1` checks the file `plc_credential_key` before its step 1 (ADR-0238 (a)). Its block "Key file of step 6" creates no key (ADR-0236 (b)).
- The runbooks of tag `v0.9.0` and `v0.10.0` create a new random key when the file is missing (ADR-0238, Context).
- The key check of the runbook of 0.10.1 reads `RECIPE_SECRETS_DIR` of the shell. The runbook loads `.env` only when the check prints no line `exit`.
- A stale value of `RECIPE_SECRETS_DIR` can name another directory with a valid key. Then the check passes, and a runbook of an older tag can create a new key.
- The runbooks of tag `v0.9.0` and `v0.10.0` load the copied `.env` in "Name check of step 2". Their block "Key file of step 6" then creates a key when the file is missing.
- A stale value can also name a directory without a key. Then the check of tag `v0.10.1` prints `exit 1`.
- The new-key section of tag `v0.10.1` loads `.env` first and moves an existing key file before a restore. So a false `exit 1` can move a valid key.
- A failed load of `.env` and a second shell of `root` keep the stale value.
- A partial load of `.env` keeps the values that it read before the error. `unset` cannot remove a read-only variable.
- The Compose file of each release from 0.7.1 on mounts `${RECIPE_SECRETS_DIR}/login_hmac_key` as `/run/secrets/login_hmac_key` in `app`.
- `docker inspect` shows the host path of each mount of a container. The runbook reads the volume of `db` with the same form.
- The lead of the section "Create a new PLC credential key" and both items of its step 6 load `.env` with `. ./.env` (ADR-0238 (r)).
- The installation of step 2 unpacks only the directory `deploy/` of the new release. The image of `migrate` holds the migrations.
  So the host has no file `migrations/0023_parameter_plc_symbol_unique.sql`.
- Before `sqlx` runs, `migrate` drops an INVALID index of its list (ADR-0233). A later failure of `migrate` leaves that index absent.
- A database of 0.10.0 and a database of 0.10.1 record version 23. No migration creates the dropped index `parameter_plc_symbol_ci_unique` again.
- After a failed `migrate`, the runbook of tag `v0.10.1` starts the upgrade again at step 1. It names no step for an absent index.
- No CI run upgraded a volume of the tag `v0.10.1` to the head commit of `main`. Each push to `main` tested one step only.
- The text tests in `deploy/ci/` pin 0.10.0 as the start release. They name the constants that the next release changes.

## Decision drivers

- The operator gets one supported start release of the upgrade to 0.10.2.
- The upgrade has no manual step beyond the standing steps of the runbook section "Upgrade".
- A rollback to 0.10.1 does not run a count or an adapter step.
- After a rollback, a person with an open page of 0.10.2 knows what to do when 0.10.1 refuses a form.
- A site of 0.8.0 or 0.9.0 does not lose its PLC credential key in an upgrade with the runbook of an older tag.
- A stale shell value of `RECIPE_SECRETS_DIR` cannot pass the key check or make it fail.
- A failed `migrate` does not leave the index `parameter_plc_symbol_ci_unique` absent.
- No production code or migration changes. The change `release-upgrade-path-0-10-2` edits the runbook, the adapter guide, and the text tests.

## Considered options

### Option A: Upgrade only from 0.10.1

- Pros: the runbook of 0.10.2 holds one upgrade path and one short rollback path. It copies the precedent of ADR-0234 and ADR-0238.
- Cons: an installation of 0.10.0 does two upgrades.

### Option B: Upgrade from 0.10.1 and also from 0.10.0

- Pros: an installation of 0.10.0 does one upgrade. The three releases share one schema.
- Cons: step 2 and the text tests then hold two start releases. The release needs two CI dispatches and the runbook needs two rollback targets.

### Option C: One general rule for each release without a migration

- Pros: a patch release then needs no own upgrade ADR.
- Cons: the rule and the rewrite of the text tests are larger than this release needs.

### Option D: No ADR, a runbook change only

- Pros: no new document.
- Cons: the runbook then cites ADR-0238 (a) for a start release that ADR-0238 does not name. A new decision is a new ADR.

## Decision

The project uses **Option A** and the version number 0.10.2. The items below are the rules.
The owner decided Option A, items (a), (f), (h), (i), (j), and (k), and the version number on 2026-12-07.
The owner also decided the key check of (a) and the open-page line of (k) on 2026-12-07.
After the plan review of 2026-12-07, the owner decided that each run of the key check first loads the `.env` of the running `app` (item (a)).
After plan review round 2, the owner decided the prepared shell of `root` of item (a) on 2026-12-07. It applies at each runbook of an older tag.
After plan review round 3, the owner decided two rules of item (a) on 2026-12-07.
The command of the shell compares its directory with the live secrets mount of `app`. The entries of the new-key section use the same preparation.
Items (b), (c), (d), (e), (g), (l), and (m) are design details. They follow from the owner decisions, from the cited ADRs, and from the facts of the diff.
The page list and the index steps of step 11 and of part 4 in (f) are design details too. So are the texts without a target release in (h).
Items (a) to (k) use the topics and the letters of ADR-0238 (a) to (k). They set the rules of the upgrade to 0.10.2.
Item (a) amends the key check rule of ADR-0238 (a). Item (f) amends the rule of ADR-0238 (f) for part 4 of step 12.
The other items change no rule of ADR-0238. The runbook of tag `v0.10.1` does not change.
Only the runbook of 0.10.2 changes: it moves the upgrade from 0.10.0 to the runbook of tag `v0.10.1`, and its examples name 0.10.2.

- (a) Release 0.10.1 is the only supported start release of the upgrade to 0.10.2. An older installation first upgrades to 0.10.1.
  - An installation of 0.10.0 upgrades to 0.10.1 under ADR-0238. It uses the directory `deploy/` and the runbook of tag `v0.10.1` for that upgrade.
  - An installation of 0.9.0 first upgrades to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).
  - An installation of 0.8.0 first upgrades to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0229 (a)).
  - An installation of 0.7.1 first upgrades to 0.8.0 with the runbook of tag `v0.8.0` (ADR-0197).
  - The key check of ADR-0238 (a) stays. Before an installation of 0.8.0 or 0.9.0 uses the runbook of tag `v0.9.0` or `v0.10.0`, the operator runs it.
  - A referral to the runbook of tag `v0.10.1` needs no key check of the runbook of 0.10.2 before it. That runbook runs the key check itself before its step 1.
  - The operator uses one prepared shell of `root` for each run of the key check. The operator also uses it for each upgrade with the runbook of an older tag.
  - Before each of them, one command prepares that shell. The command first unsets `RECIPE_SECRETS_DIR`.
  - It reads the directory `deploy/` of the running `app` from the label `com.docker.compose.project.working_dir` with `docker inspect`.
  - It changes into that directory and loads its `.env` with `. ./.env`.
  - It prints `loaded` and the directory only when each part passes and `RECIPE_SECRETS_DIR` is not empty.
  - It also needs `$RECIPE_SECRETS_DIR/login_hmac_key` to equal the host path of the mount `/run/secrets/login_hmac_key` of the running `app`. Else it prints `not loaded`.
  - So a `.env` that names another directory than the live mount gives `not loaded`. A valid key in that directory cannot pass the check.
  - After `not loaded` or no output, the operator runs no key check and no runbook of an older tag.
  - After `not loaded`, the shell can keep a value of `RECIPE_SECRETS_DIR`. The operator does not use that value.
  - That stop is not a failed key check. It does not lead to the new-key section.
  - Thus a stale value, a second shell, or a failed load of `.env` cannot pass the key check or make it fail. This rule amends the key check rule of ADR-0238 (a).
  - The rule applies to the check before step 1 and to the handoff to the runbook of tag `v0.9.0`, `v0.10.0`, or `v0.10.1`.
  - At the handoff of an installation of 0.10.0, the runbook of tag `v0.10.1` runs its own key check in the prepared shell.
  - The rule also applies to the handoff of an installation of 0.7.1 to the runbook of tag `v0.8.0`. Each `.env` from 0.7.1 on sets `RECIPE_SECRETS_DIR`.
  - The paragraph "When the output has no line `exit`" sends the operator back to the command that prepares the shell.
  - The section "Create a new PLC credential key" prepares its shell for the place where the check failed. This amends ADR-0238 (r).
  - Before step 1 of "Upgrade" or before the runbook of an older tag, its lead uses the command of the prepared shell.
  - After a stop in step 6 of "Upgrade", its lead uses a second command in the directory `deploy/` of the new release.
  - That command unsets `RECIPE_SECRETS_DIR`, loads that `.env`, and does the same two tests. The two items of its step 6 use the same commands.
  - At step 6 of "Upgrade", `app` is still the container of the running release, so the compare reads the live mount.
  - The lead of "Upgrade" names 0.10.0 in its referral to the runbook of tag `v0.10.1`.
  - Text tests pin the text of the prepared shell and the lead paragraphs of the handoffs by exact text. They also pin the chain of the S7 record check section.
  - The runbook of tag `v0.10.1` keeps its text. Its block "Key file of step 6" creates no key (ADR-0236 (b)).
  - After the check passes, the operator does steps 1 to 3 of the block "Key file of step 6", as in ADR-0238 (a).
  - A text test fails when a referral to the runbook of tag `v0.9.0` or `v0.10.0` has no key check. A referral to tag `v0.8.0` or `v0.10.1` is a named exception.
  - The S7 record check section names the chain of the four older runbooks. Its key check sentence names the runbooks of tag `v0.9.0` and `v0.10.0`.
  - The return point of the section "Create a new PLC credential key" names step 24 of the upgrade to 0.10.2. This applies to an installation before 0.10.1.
- (b) The runbook section "Upgrade" of 0.10.2 holds no steps for 0.10.0. Its step 2 checks that `app` runs 0.10.1 and that `.env` holds 0.10.1.
  - After a rollback on the newer schema, `app` runs 0.10.1 and `.env` holds the new tag. Then the operator rolls forward and does not start the upgrade.
  - The upgrade from 0.10.1 skips the runbook section "Check the live S7 machines for a PLC connection record".
- (c) Release 0.10.2 adds no migration. The service `migrate` runs in the upgrade and applies no file. The release notes say so.
- (d) The guard step of the runbook section "Upgrade", steps 13 to 17, is the only manual superuser step of every upgrade.
  - The guard function does not change, so its hash equals the value of 0.10.1.
  - The release notes name steps 13 to 17 as the "manual superuser step" (ADR-0097 (h3)).
  - The query of the index steps of step 11 runs as `postgres` in every upgrade. It only reads the catalog and changes nothing.
  - The create and the drop of the index steps change the schema as `postgres`. They run only after `absent` or `false`.
  - They restore the index after a failed `migrate` (ADR-0233). They are not a step of every upgrade.
  - The release notes name them as a manual superuser step that runs only after `absent` or `false`.
- (e) The upgrade adds no Compose variable, no secret file, no database role, no role attribute, and no port.
  - The check of the file `plc_credential_key` before step 1, the form check of ADR-0238 (p), and `perl -v` before step 1 stay.
  - The check of the file `backup_manifest_key` before step 1 stays. The probe of the previous image prints `check` for `recipe-pgtools:0.10.1`.
  - After a failed upgrade from 0.10.1, the image lines of step 12 show `recipe-server:0.10.1` and `recipe-pgtools:0.10.1`.
- (f) A rollback from 0.10.2 to 0.10.1 has no count, no adapter step, and no restore. Both releases have the same schema.
  - The path rules of ADR-0238 (f) for a release without a migration stay. They apply to this rollback.
  - The rollback skips every count and every adapter step. Then the operator does the steps of the runbook subsection "Start steps of both rollbacks".
  - The lead of that subsection names the rollback from 0.10.2 to 0.10.1 as its example of a rollback without a count. It cites ADR-0238 (f) and this item.
  - The rollback text says that 0.10.1 can refuse a save or a form link of 0.10.2 with the field or the query value `machine_id`.
  - It names eight pages: the machine page, the unit tree page, the unit page, and the new unit form. It also names the type list, the type page, the type form, and the new recipe page.
  - It tells the operator that each person with one of these pages open loads that page again.
  - When the address of the new unit form or of the type form holds `machine_id`, 0.10.1 can refuse a reload of that form.
  - A person with one of these two forms open loads the page with the form link again and opens the form from there.
  - The connection page is not in that list. Its form is the same in both releases, and 0.10.1 ignores the query value `machine_id`.
  - Part 4 of step 12 of ADR-0238 (f) applies to a failed `migrate` of 0.10.2. The operator keeps the running `app` of 0.10.1 and restores no set.
  - No migration changes the schema. But `migrate` can drop the INVALID index `parameter_plc_symbol_ci_unique` before it fails (ADR-0233).
  - Part 4 therefore says "No migration changes the schema" in place of "The schema stays unchanged". This amends ADR-0238 (f).
  - Its skip sentence for a release without a migration names only the restore of part 4. This amends ADR-0238 (f) too.
  - A new paragraph of part 4 sends the operator to the index steps of step 11. It stands before the sentence that starts the upgrade again at step 1.
  - The index steps of step 11 run in each upgrade after exit code 0 of `migrate`. A query prints `true`, `false`, or `absent` for the index.
  - After `absent`, the operator runs a `psql -c` command with the statement of `migrations/0023_parameter_plc_symbol_unique.sql`. Then the operator runs the query again.
  - Step 11 gives that statement inline, because the host has only the directory `deploy/`. A text test compares it with migration `0023`.
  - After `false`, the operator runs a `psql -c` command with `DROP INDEX CONCURRENTLY IF EXISTS` on the index (ADR-0233 (h)). Then the operator runs the query again.
  - The index steps end only after `true`. After an error, the operator fixes the cause and runs the query again.
  - When the operator cannot fix the cause, the operator keeps `app` running and tells the owner.
  - An error of an index command after exit code 0 of `migrate` is not a failure of `migrate`. The case "Step 11 fails" then sends the operator to these steps, not to step 12.
  - The lead of "Upgrade" names the same index steps for a failed `migrate` in the runbook of tag `v0.10.1`. They come before the new start of that runbook.
- (g) The rollback to 0.10.1 has no adapter step. Release 0.10.1 has the same adapter routes, so each adapter keeps its route.
  - The section "Roll back the code" of `docs/ops/adapter-account.md` gets one sentence: a rollback from 0.10.2 uses no step of that section.
- (h) The runbook keeps the rollback text from 0.10.1 to 0.10.0 as the reference of ADR-0238 (f) and (g).
  - A new paragraph before that text says that the text stays as a reference and does not apply to a rollback from 0.10.2.
  - The lead sentences of the rollback from 0.10.1 in the section "Roll back on the newer schema" stay.
  - The sentence of the rollback from 0.10.1 in the adapter guide stays.
  - The rollback texts from 0.10.0 to 0.9.0 and from 0.9.0 to 0.8.0 stay. Each of them says that it does not apply to a rollback from 0.10.2.
  - The new lead of the rollback from 0.10.2 in the section "Roll back on the newer schema" names no target release.
  - The new sentence of the adapter guide names no target release either.
  - The list of related ADRs of the adapter guide gets an entry for this ADR, item (g).
  - Thus the text test of the rollback from 0.10.1 finds exactly one sentence of 0.10.1 in each of these two places.
- (i) The release check of this ADR is one run of `.github/workflows/ci.yml` by `workflow_dispatch` with `upgrade_from=v0.10.1`.
  - It runs on the final head commit of the branch `release/0.10.2` before the merge and the tag `v0.10.2` (`CONTRIBUTING.md`, section "Release").
  - The archive of the change `release-upgrade-path-0-10-2` and every other commit of the release come before that run. A new commit needs a new run.
  - Its job "Upgrade an older volume" upgrades a volume of 0.10.1 to the release commit.
- (j) The examples of a release tag in the runbook name 0.10.2 as the new release. This item changes no rule of ADR-0238 (j).
- (k) The release notes copy the form of the lines of 0.10.1. They hold these lines:
  1. A line that starts with "**BREAKING**" and names 0.10.1 as the only start release. A site of 0.10.0 first upgrades with the runbook of tag `v0.10.1`.
  2. A line that says that release 0.10.2 adds no migration.
  3. A "manual superuser step" line for steps 13 to 17. It says that the hash equals the value of 0.10.1.
     It also names the create and the drop of the index steps of step 11 as a step after `absent` or `false` (item (d)).
  4. A line on the check of `plc_credential_key` before step 1 and before the runbook of tag `v0.9.0` or `v0.10.0` (item (a)).
     The line names no check before the runbook of tag `v0.8.0` or `v0.10.1`.
     It says that each run of the check and each runbook of an older tag runs in one prepared shell of `root`.
  5. A line that says that a rollback to 0.10.1 needs no count, no adapter step, and no restore.
  6. A line that says that each upgrade needs `perl` on the Docker host. The operator runs `perl -v` before step 1.
  7. A line for a page that stays open across the upgrade. A save or an HTMX form request of that page can get `422 E-WEB-008`, and the person loads the page again.
     A form request without HTMX gets the form of the live machine (ADR-0239), so the line does not name it.
- (l) These rules stay:
  - ADR-0238 (a) to (s) for the upgrade from 0.10.0 to 0.10.1 with the runbook of tag `v0.10.1`.
  - ADR-0238 (m) to (s) for the runbook of 0.10.2, except the load of `.env` at the entries of the new-key section (item (a)).
  - This change does not edit the steps of the key recovery or the form check.
  - This change edits the new-key section only in its return-point sentence and in the entries of its lead and its step 6 (item (a)).
  - ADR-0236 (a) to (f) with the amendments of ADR-0237 and ADR-0238.
- (m) ADR-0238 gets only a note "Amended by ADR-0242" on its Status line. The note names the amendments of items (a), (f), and (r).

## Consequences

### Positive

- The upgrade to 0.10.2 has one start release and one runbook path.
- The upgrade needs no new secret, no new variable, no migration, and no `compose.previous.yaml`.
- A rollback to 0.10.1 keeps every write and needs no count.
- No adapter changes its route in the upgrade or in the rollback.
- A site of 0.8.0 or 0.9.0 still stops before the runbook of tag `v0.9.0` or `v0.10.0` can write a new PLC credential key.
- The text tests change their release constants and few of their rules.

### Negative

- An installation of 0.10.0 does two upgrades, first to 0.10.1 and then to 0.10.2. An installation of 0.8.0 does four upgrades.
- The runbook of 0.10.2 holds the rollback text of four releases. The operator selects the text of the rollback that applies.
- A page that stays open across the upgrade or across the rollback can refuse its next save. The person loads the page again.
  - After the rollback, a person with an open new unit form or type form loads the page with the form link again. The person opens the form from that new page (item (f)).
- Each upgrade runs the query of the index steps of step 11 once more.

### Risks and mitigations

- Risk: a rollback to 0.10.1 opens the reuse gap that ADR-0239 closes. Mitigation: the operator rolls forward to 0.10.2 or a later release after the operator fixes the cause of the rollback.
- Risk: after a rollback, 0.10.1 refuses a save or a form link that 0.10.2 rendered.
  - Evidence: the request structs of these forms at `v0.10.1` refuse an unknown field. The extractor refuses the body before the use case runs, so the save writes nothing.
  - Tests of tag `v0.10.1` in `crates/recipe-web/src/pages/` assert `E-WEB-008` for an unknown field of a plant form. The archive tests also assert that nothing changes.
  - These tests are the rename and the archive tests of `machines/commands_tests.rs` and `units/commands_tests.rs`. Also `machines/data_block_commands_tests.rs` and `units/add_tests.rs`.
  - Also `types/define_error_tests.rs` and `types/form_tests.rs`. `crates/recipe-web/src/routes/plant_access_tests.rs` asserts `422 E-WEB-008` for the query `?extra=1` of the new unit form and the type form.
  - `deny_unknown_fields` does not depend on the name of the field, so these tests also cover `machine_id`.
  - The new recipe form has no such test. The struct `CreateFields` of `v0.10.1` has `deny_unknown_fields` and expects `machine_code` (`crates/recipe-web/src/pages/recipes/form.rs`).
  - Release 0.10.2 sends `machine_id` from the visible machine select of that form (`crates/recipe-web/templates/recipe-new.html`).
  - The recipe test of tag `v0.10.1` with `extra=1` sends it to the rename route as an Operator (`pages/recipes/page_tests.rs`). It asserts the refusal of the role, not of the field.
  - No test of that tag sends `machine_id` itself, so the rollback text says "can refuse".
  - Mitigation: the rollback text tells the operator that each person loads the page again. A person with an open form loads the page with the form link again and opens the form from there.
- Risk: a stale value of `RECIPE_SECRETS_DIR` in the shell names another directory. Mitigation: each key check and each runbook of an older tag runs in one prepared shell of `root` (item (a)).
- Risk: the `.env` of the running `app` names another directory than its secrets mount. Mitigation: the command of the shell compares the two and prints `not loaded` (item (a)).
- Risk: the operator enters the new-key section in a new shell with a stale value. Mitigation: its lead prepares the shell before step 1 of that section (item (a)).
- Risk: the host has no file of `migrations/`. Mitigation: step 11 gives the create statement inline, and a text test compares it with migration `0023` (item (f)).
- Risk: a failed `migrate` dropped an INVALID index. Mitigation: part 4 of step 12 and the lead send the operator to the index steps of step 11 before the new start (item (f)).
  - Step 11 also runs the index steps in each upgrade. So the operator also creates an index that a failed `migrate` of tag `v0.10.1` dropped.
- Risk: the operator of a rollback to 0.10.1 follows the text of the rollback to 0.10.0. Mitigation: that text says that it does not apply to a rollback from 0.10.2.
- Risk: no CI run upgraded a volume of the tag `v0.10.1` to the release commit. Mitigation: the release check of item (i) runs on the final head commit before the tag.
- Risk: the probe of `recipe-pgtools:0.10.1` prints `no-check`. Mitigation: `deploy/pgtools/` has no change since `v0.10.0`, and the probe of `recipe-pgtools:0.10.0` prints `check` (ADR-0238 (e)).

## Related

- ADR-0083 (forward fix or `_premigrate` restore), ADR-0097 (guard step), ADR-0174 (tag check of the previous image)
- ADR-0229 (upgrade path from 0.8.0), ADR-0234 (upgrade path from 0.9.0), ADR-0238 (upgrade path from 0.10.0)
- ADR-0236 (missing PLC credential key in an upgrade), ADR-0237 (live machines in the list of a new PLC key)
- ADR-0239 (machine identity of the forms that name a machine)
- ADR-0240 (budget path of the login flood check), ADR-0241 (numeric validity of the oha output)
- `docs/ops/runbook.md`, sections "Upgrade", "Rollback", "Check the live S7 machines for a PLC connection record", and "Create a new PLC credential key"
- `docs/ops/adapter-account.md`, section "Roll back the code"
- `CONTRIBUTING.md`, section "Release"
- Change `openspec/changes/release-upgrade-path-0-10-2`
- `overview.md` §7: R31, R34
