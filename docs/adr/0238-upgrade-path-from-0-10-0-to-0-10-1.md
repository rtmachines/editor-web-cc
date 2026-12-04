# ADR-0238: Upgrade path from release 0.10.0 to release 0.10.1

Status: Accepted. Amends ADR-0234 (the runbook of tag `v0.10.0` holds the upgrade steps from 0.9.0. The runbook of 0.10.1 keeps the rollback text to 0.9.0 as a reference. Item (j): the examples name 0.10.1). Amends ADR-0236 (a), (c) (item (o): after a failed key check, the operator first recovers the key from the running `app`). Amended on 2026-12-04 after review round 3 (owner decisions): items (a), (o), (p), and (q).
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
- The runbook of tag `v0.9.0` has the same block "Key file of step 6" as tag `v0.10.0`. It creates a new random key when the file is missing.
- Release 0.8.0 already mounts the file `plc_credential_key` in `app` and stores sealed PLC passwords (migration `0012`).
- Release 0.7.1 has no file `plc_credential_key`. The runbook of tag `v0.8.0` creates the first key of a site.
- The code review of this change and a Docker probe found these facts about the key file of a running `app`:
  - Compose mounts the host file into `app` as a bind mount at the start of the container.
  - After a removal of the host file, the running `app` still reads the original key. A new file with the same name does not change that.
  - After a truncation of the host file to 0 bytes, the running `app` reads 0 bytes. The key file is then lost.
  - After a removal of the host file, a restart of `app` fails. A stop, a restart, or a recreate of `app` loses the original key file.
  - The image `recipe-server` has no `cat` and no shell. `docker cp` cannot read the secret mount.
  - A helper container of the image `recipe-pgtools` in the PID namespace of `app`, with `--cap-add SYS_PTRACE` and `--user 0`, reads the file through `/proc/1/root`.
- The key file holds one line of 64 lower-case hex characters, so its size is 64 or 65 bytes (`reliability.md` §7.1, ADR-0035, ADR-0154 (g)).
- The re-review of the fixes found these facts on 2026-12-04:
  - The parser of `app` accepts only 64 lower-case hex characters and one optional final line feed (`crates/recipe-server/src/config/plc_key_file.rs`).
  - A file with a line feed before the key has 65 bytes and one line of 64 hex characters. The size check and the line count accept it, but the parser refuses it.
  - The Docker daemon sends the standard output of each container to its log driver. With the driver `none`, Docker keeps no log of the container.
  - The copy of item (o) wrote into one fixed file name. A second try truncated that file before the copy started.
  - A failed copy command left an empty file or no file. The section then said that the key is lost, also when `app` still held the key.
  - `RECIPE_SECRETS_DIR` belongs to `root` with the mode `0700`. An operator without `root` cannot read or write a file in it.
  - `reliability.md` §7.8 and §7.10 said that `deploy/.env` keeps `COMPOSE_FILE` after each failed upgrade. Step 12 of the runbook adds `COMPOSE_FILE` only for the probe result `no-check`.
- Review round 3 of the fixes found these facts on 2026-12-04:
  - The recovery let a new shell skip step 1. With `RECIPE_SECRETS_DIR` unset, the move wrote the key to `/plc_credential_key` and printed `moved`.
  - The command `test -s` prints nothing. On the terminal, a passed check and a failed check look the same.
  - The form check printed `invalid` with exit code 0 when it could not read its input, for example a directory.
  - The check of the earlier files read only the file in `recovered`. After a lost key, the section deleted every file of a try.
  - `test -s` and `mv -f` are two operations. A file that appears between them is replaced.
  - `ln` without `-f` gives a file a second name only when no file has that name. `test A -ef B` shows whether two names name one file.
  - The images of tag `v0.9.0` and tag `v0.10.0` hold `manifest-tag.pl`, and their `restore-volume` has the mode `--check-only`.

## Decision drivers

- The operator gets one supported start release of the upgrade to 0.10.1.
- The upgrade has no manual step beyond the standing steps of the runbook section "Upgrade".
- A rollback to 0.10.0 does not run a count or an adapter step that applies only to 0.9.0.
- A site of 0.8.0 or 0.9.0 does not lose its PLC credential key in an upgrade with the runbook of an older tag.
- A key that the running `app` still holds comes back before the operator creates a new key (R31, A47).
- No step of the recovery shows the key on a terminal or writes it into a log. A failed command never leads to a new key.
- A check of the key file accepts exactly the files that the parser of `app` accepts.
- No production code or migration changes. The change `release-upgrade-path-0-10-1` edits the runbook, two operator guides, `reliability.md` §7.8 and §7.10, `CHANGELOG.md`, and the text tests.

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
After the code review, the owner decided the key check of each referral in (a) and item (o) on 2026-12-03.
After the re-review, the owner decided the new form of item (o), item (p), and item (q) on 2026-12-04.
After review round 3, the owner decided the current form of item (o) and item (p) on 2026-12-04. The fourth sub-item of (a) and the last sub-item of (q) follow from them.
Items (b), (d), (e), (g), (h), (l), (m), and (n) are design details. They follow from the owner decisions, from the cited ADRs, and from the facts of the diff.

- (a) Release 0.10.0 is the only supported start release of the upgrade to 0.10.1. An older installation first upgrades to 0.10.0.
  - An installation of 0.9.0 upgrades to 0.10.0 under ADR-0234. It uses the directory `deploy/` and the runbook of tag `v0.10.0` for that upgrade.
  - An installation of 0.8.0 first upgrades to 0.9.0 under ADR-0229 with the runbook of tag `v0.9.0` (ADR-0234 (a)).
  - Before an installation uses the runbook of tag `v0.9.0` or `v0.10.0`, the operator checks that `plc_credential_key` is a regular file that is not empty.
  - The check prints `exit` and its exit code: `test -f "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -s "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; printf 'exit %s\n' "$?"`. Only the output `exit 0` passes.
  - This rule applies to each referral to these two tags, in the runbook section "Upgrade" and in the S7 record check section.
  - Thus an installation of 0.8.0 runs the check before each of its two upgrades. An installation of 0.9.0 runs it before its upgrade to 0.10.0.
  - An installation of 0.7.1 has no key file. It upgrades to 0.8.0 with the runbook of tag `v0.8.0`, which creates its first key. Its check starts at 0.8.0.
  - A missing or empty file stops the operator. The operator keeps `app` running and first recovers the key under item (o).
  - The runbook then names the copies of the secret files and the section "Create a new PLC credential key" (ADR-0236 (c), ADR-0237).
  - The operator runs the check as `root`, because only `root` can read `RECIPE_SECRETS_DIR`.
  - A text test fails when a referral to the runbook of tag `v0.9.0` or `v0.10.0` has no key check. A referral to tag `v0.8.0` is the named exception.
  - A text test also fails when the paragraph of the referral to tag `v0.8.0` holds a key check.
- (b) The runbook section "Upgrade" of 0.10.1 holds no steps for 0.9.0. Its step 2 checks that `app` runs 0.10.0 and that `.env` holds 0.10.0.
  - After a rollback on the newer schema, `app` runs 0.10.0 and `.env` holds the new tag. Then the operator rolls forward and does not start the upgrade.
  - The upgrade from 0.10.0 skips the runbook section "Check the live S7 machines for a PLC connection record" (ADR-0234 (b)).
- (c) Release 0.10.1 adds no migration. The service `migrate` runs in the upgrade and applies no file. The release notes say so.
- (d) The upgrade has no manual superuser step beyond the guard step of the runbook section "Upgrade", steps 13 to 17. That step runs in every upgrade.
  - The guard function does not change, so its hash equals the value of 0.10.0.
  - The release notes name steps 13 to 17 as the "manual superuser step" (ADR-0097 (h3)).
- (e) The upgrade adds no Compose variable, no secret file, no database role, no role attribute, and no port.
  - The check of the file `plc_credential_key` before step 1 stays (ADR-0236 (a)). The text before its fence tells each operator to run it before step 1.
  - The block "Key file of step 6" creates no key (ADR-0236 (b)).
  - The check of the file `backup_manifest_key` before step 1 stays. The probe of the previous image prints `check` for `recipe-pgtools:0.10.0`.
- (f) A rollback from 0.10.1 to 0.10.0 has no count, no adapter step, and no restore. Both releases have the same schema.
  - The path selector of the runbook section "Rollback" permits the previous `app` on the newer schema for a release without a migration.
  - The lead of the runbook section "Roll back on the newer schema" permits it too. The `_premigrate` restore stays the path of a migration that does not follow the expand pattern.
  - The rollback skips every count and every adapter step. Then the operator does the steps of the runbook subsection "Start steps of both rollbacks". Only `app` gets the image of 0.10.0 (ADR-0083 (c)).
  - The check of the previous images and the runbook section "Start app after a rollback" apply as in each rollback.
  - The subsection "Start steps of both rollbacks" keeps its heading and its anchor. Its entry condition and its sentence on the schema also hold for a rollback without a count.
  - The two counts of a rollback to 0.9.0 and the three counts of a rollback to 0.8.0 apply only to these two rollbacks.
  - The rollback text tells the operator that each person with an open connection form loads the connection page again.
  - After a failed `backup-premigrate` or `migrate`, step 12 of the runbook section "Upgrade" applies.
  - Part 4 of step 12 gets a rule for a failed `migrate` of a release without a migration. The operator keeps the running `app` and restores no set.
  - Each runbook text that offers a `_premigrate` restore after a failed `migrate` limits that restore to a release with a migration.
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
  4. A line on the check of `plc_credential_key` before step 1 and before the runbook of tag `v0.9.0` or `v0.10.0` (ADR-0236 (a), item (a)). It also names the recovery of item (o).
     The line names no check before the runbook of tag `v0.8.0`, because release 0.7.1 has no key file.
  5. A line that says that a rollback to 0.10.0 needs no count and no restore.
  6. A line that says that each upgrade needs `perl` on the Docker host for the form check of item (p). The operator runs `perl -v` before step 1.
- (l) These rules stay:
  - ADR-0234 (a) to (h) for the upgrade from 0.9.0 to 0.10.0 with the runbook of tag `v0.10.0`.
  - ADR-0236 (a) to (f) with the amendments of ADR-0237 and of item (o).
- (m) `reliability.md` §7.10 checks the existing key file of `backup_manifest_key` before step 1. It does not tell the operator to create that file.
  - A missing or empty file stops the upgrade. A new key makes a restore refuse each set of the old key (ADR-0174 (x)).
  - Only the upgrade from a release before 0.8.0 creates the file. The runbook of tag `v0.8.0` gives those steps.
- (n) ADR-0234 gets only a note "Amended by ADR-0238" on its Status line. ADR-0236 gets a note for item (o) on its Status line.
- (o) Recovery of the PLC credential key from the running `app`. It amends ADR-0236 (a) and (c).
  - After a failed key check, the operator does not stop, restart, recreate, or upgrade `app` before a recovery attempt.
  - The new runbook section "Recover the PLC credential key from the running app" holds the attempt. The failed check and the section "Create a new PLC credential key" link it first.
  - The operator does each step of that section as `root`, in one shell, in the directory `deploy/` that started the running `app`.
  - The first step loads `.env` and checks the user `root` and the directory `RECIPE_SECRETS_DIR`. A shell without these values stops the section before a copy.
  - Then the operator runs the key check again in that shell. When it passes, the operator goes to the last step of the section. That step returns to the place where the check failed.
  - A new shell starts the section again at step 1. No text lets the operator skip step 1.
  - Each path of a secret file in a command of this change uses `${RECIPE_SECRETS_DIR:?}`. With the variable unset, the shell stops that command before it opens a file.
  - Before a new copy, the operator checks the file of each earlier try by its own path. A file with the output `valid` goes on to the owner step.
  - Each try writes into a new private file. `mktemp` creates it in `RECIPE_SECRETS_DIR` with the mode `0600`. No try truncates or overwrites the file of an earlier try.
  - The copy no longer runs under `umask 077`, because `mktemp` creates the file with the mode `0600`. The copy uses the command of the probe with four more options: `--rm --log-driver none --network none --security-opt no-new-privileges:true`. The other parts of the command do not change.
  - The full command is `docker run --rm --log-driver none --network none --security-opt no-new-privileges:true --pid=container:<app container id> --cap-add SYS_PTRACE --user 0 --entrypoint cat recipe-pgtools:<running tag> /proc/1/root/run/secrets/plc_credential_key`.
  - The shell writes the standard output of that command into the new file. The command prints its exit code. No command of the section prints the key, and Docker keeps no log of the helper container.
  - A failed command, for example a wrong tag, a missing access right, or a missing tool, keeps `app` running. The operator fixes the cause and does the step again. A failed command never means a lost key.
  - Only the form check of item (p) on the new file decides the result of a copy with exit code 0. The output `valid` permits the next step.
  - The output `invalid` after a copy with exit code 0 means that `app` holds an empty or a bad key file. Only then does the runbook say that the key is lost.
  - The output `unreadable` or no word means that the check could not read the file. The operator keeps `app` and every file and does the check again.
  - When no container of `app` runs, the section cannot recover the key. The operator then continues with the copies of the secret files.
  - Then the file gets the owner `65532` and the mode `0400`. The operator reads both values before the link.
  - The section never replaces a file `plc_credential_key`. One step moves an empty file of that name to a new name `plc_credential_key.empty.XXXXXX`. It moves no file with content.
  - Then `ln` gives the checked file the second name `plc_credential_key`. The command proves the result with `test -ef` and not with the exit status of `mv`.
  - A file with content, a directory, or a link with the name `plc_credential_key` stops the section. The operator keeps `app` and every file and asks the owner.
  - The answer of the owner leads back to the step that moves an empty file, or to the return step.
  - The section deletes no file. A lost key leads to no delete.
  - After a recovery, the key check passes at the place where it failed. Then the operator runs the cleanup command after the fence of the key check.
  - That command deletes each file `plc_credential_key.recovered.*` and each empty file `plc_credential_key.empty.*`. It deletes only when the form check of the key file prints `valid`.
  - Otherwise it prints `skipped`. Then the operator stops the upgrade, keeps every file, and asks the owner.
  - A recovered key is the old key. It needs no new key and no new password entry.
  - After the recovery or a new key, the operator runs the key check again at the place where it failed. On an installation of 0.8.0 or 0.9.0, that place is before the runbook of the older tag.
  - Limits: the copy works only while the old container of `app` runs. A truncated host file is lost. A stop, a restart, or a recreate of `app` loses the key.
  - The new-key section creates a key only when the recovery and the copies of the secret files give no key.
  - A text test compares the whole section with the text of the design. It does the same for the section "Create a new PLC credential key". It also fails when the recovery comes after the key creation.
- (p) Form check of the key file. It applies the parser rule of `app` to the file and amends no ADR.
  - One command checks the form: `perl -e 'my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; defined $n or do { print "unreadable\n"; exit 1 }; $n or last } print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < <file>`.
  - The command accepts only 64 lower-case hex characters and one optional final line feed. It prints `valid`, `invalid`, or `unreadable` and never a byte of the file.
  - `sysread` returns no value on a read error. The command then prints `unreadable` and ends with exit code 1. A read error never gives `invalid`.
  - The block "Key file of step 6" (ADR-0236 (b)) and step 6 of the recovery of item (o) use this command. It replaces the size check and the line count of that block.
  - Only the output `valid` passes. When the shell cannot open the file, the command prints no word. The operator fixes the cause, for example a missing `perl` or a missing file.
  - The command runs `perl` on the Docker host. The runbook tells the operator to run `perl -v` before step 1.
  - A text test first compares the command of each place with the text of the design. Then it runs the program of the design with an argument vector on sample files and compares the result with the parser rule.
- (q) State of `deploy/.env` after a failed upgrade in `reliability.md`. It amends no ADR.
  - `reliability.md` §7.8 and §7.10 say that `deploy/.env` keeps the previous tag after a failed upgrade. They say that it keeps `COMPOSE_FILE` only when the probe finds no tag check.
  - This agrees with the runbook, with step 12, and with ADR-0174 (aj). The requirement "Failed rollback restore after a failed upgrade" of the main spec gets the same condition.
  - §7.10 step 6 limits three statements to a previous image without the tag check. They are: no tag check of the set, the stop with `usage: restore-volume <stamp>`, and no mode `--check-only`.

## Consequences

### Positive

- The upgrade to 0.10.1 has one start release and one runbook path.
- The upgrade needs no new secret, no new variable, no migration, and no `compose.previous.yaml`.
- A rollback to 0.10.0 keeps every write and needs no count.
- No adapter changes its route in the upgrade or in the rollback.
- A site of 0.8.0 or 0.9.0 stops before the runbook of tag `v0.9.0` or `v0.10.0` can write a new PLC credential key.
- A key that the running `app` still holds comes back without a new key and without a new password entry.

### Negative

- An installation of 0.9.0 does two upgrades, first to 0.10.0 and then to 0.10.1. An installation of 0.8.0 does three upgrades.
- The runbook of 0.10.1 holds the rollback text of three releases. The operator selects the text of the rollback that applies.
- The recovery needs `root` and a helper container with `CAP_SYS_PTRACE` in the PID namespace of `app`.
- The form check of item (p) needs `perl` on the Docker host in each upgrade.
- Each try of the recovery leaves a file in `RECIPE_SECRETS_DIR` until the key check passes.
- The recovery needs the GNU forms `ln -T`, `mv -T`, and `find -delete` on the Docker host. The runbook already uses `stat -c` of GNU.

### Risks and mitigations

- Risk: a rollback to 0.10.0 brings back the faults that ADR-0235 fixes. Mitigation: the operator rolls forward to 0.10.1 or a later release after the operator fixes the cause of the rollback.
- Risk: a connection form that 0.10.1 rendered holds the field `machine_id`. After a rollback, 0.10.0 refuses that form with `422 E-WEB-008`.
  - Evidence: the test `an_unknown_or_repeated_key_gives_one_line_and_no_out_of_band_form` of tag `v0.10.0` posts an unknown key and gets `422 E-WEB-008`.
  - The extractor refuses the body before the use case runs, so the save writes nothing.
  - Mitigation: the rollback text tells the operator that each person loads the connection page again.
- Risk: the operator of a rollback to 0.10.0 does the counts of a rollback to 0.9.0. Mitigation: the runbook tells that operator to skip them.
- Risk: no CI run upgraded a volume of the tag `v0.10.0` to the release commit. Mitigation: the release check of item (i) runs on the final head commit before the tag.
- Risk: an operator stops `app` before the recovery and loses the key. Mitigation: the text of the failed key check tells the operator to keep `app` running.
- Risk: the helper container of item (o) can read each file of `app`. Mitigation: it runs `cat` on one path with `--rm`, `--log-driver none`, `--network none`, and `no-new-privileges`. It writes the key only into a new private file.
- Risk: the full command of item (o) ran only in probe P1, on one host with Docker 29.10.1 and the default log driver `json-file`.
  - Evidence: on 2026-12-04, P1 gave a byte-identical copy. Docker kept no log of the helper container, and `no-new-privileges` did not block the read.
  - Mitigation: the option `--log-driver none` of the command replaces the default log driver of each daemon. A change of the copy command needs a new probe.
- Risk: a host without `perl` cannot run the form check. Mitigation: the check then prints no word and fails, and the runbook tells the operator to run `perl -v` before step 1.
- Risk: a read error looks like a bad key, and the operator creates a new key. Mitigation: the form check prints `unreadable` on a read error, and the operator keeps every file.
- Risk: a person writes a file `plc_credential_key` during the recovery. Mitigation: `ln` never replaces a file, and the section stops and asks the owner.
- Risk: until the cleanup, the key file and the file of a try are one file with two names. A write to one name changes both. Mitigation: no step writes to either name. The cleanup deletes only the name of the try.
- Risk: the operator copies a file of an earlier try over the key file by hand. Mitigation: the section links only the file that passed the form check, the owner check, and the mode check.
- Risk: a host file with another key than the running `app` passes the key check. Mitigation: the check of item (a) runs before each runbook that can write such a file. A later release can add a compare step (owner decision of 2026-12-03).

## Related

- ADR-0059 (readiness on a newer schema), ADR-0083 (forward fix or `_premigrate` restore), ADR-0097 (guard step)
- ADR-0174 (tag check of the previous image), ADR-0229 (upgrade path from 0.8.0), ADR-0234 (upgrade path from 0.9.0)
- ADR-0232 (connection document v2), ADR-0235 (machine identity of a connection save)
- ADR-0236 (missing PLC credential key in an upgrade), ADR-0237 (live machines in the list of a new PLC key)
- `reliability.md` §7.8, §7.10
- `crates/recipe-server/src/config/plc_key_file.rs` (parser of the key file)
- `docs/ops/runbook.md`, sections "Upgrade", "Rollback", "Recover the PLC credential key from the running app", and "Create a new PLC credential key"
- `docs/ops/adapter-account.md`, section "Roll back the code"
- `CONTRIBUTING.md`, section "Release"
- Change `openspec/changes/release-upgrade-path-0-10-1`
- `overview.md` §7: R31, R34
