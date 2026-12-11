# Changelog

This file records the notable changes of the recipe editor. The format follows [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/). The section `Known gaps` is an extension of this project.

## [Unreleased]

## [0.10.3] - 2026-12-11

### Fixed

- The adapter report reads the open load requests of a machine in one statement. This closes a race with the claim of a load request.
- The server draws the id of the next load form before the load command runs. A failed draw gives `E-WEB-011` and writes no load request.
- An adapter body refuses a number object of `serde_json` in `seq` or `version` of a report, or in `vendor_code` of a load result. The answer is `E-LNK-009` with the path of the field.
- A failed hash of the draft body at approval gives `E-EXP-004`.
- The `403` answer for the list of deleted recipes names the operation `List deleted recipes` and not `List recipes`.
- The `rebind-done` notice names the target type. When no source names the target, the page shows the saved notice (`ADR-0245`).
- `serve` refuses at startup a session timeout above the `bigint` microsecond bound. Above about `2.1e11` s, PostgreSQL refuses the timestamp that it computes from the absolute timeout.
- A failed answer after a committed definition save shows the saved notice. The log line holds `answer failed after a committed change` (`ADR-0245`).
- The preview checks the leaf path bytes of added array rows and shows `E-PLT-018` before a save (`ADR-0244`).

### Changed

- Each push to `main` gets its own concurrency group for the CI run and the browser run. A later push no longer replaces the run of an earlier push. A pull request still cancels its older run.
- **BREAKING** An upgrade to 0.10.3 starts only from 0.10.2. A site of 0.10.1 first upgrades to 0.10.2 with the directory `deploy/` and the runbook of the tag `v0.10.2`. A site of 0.10.0 first upgrades to 0.10.1 with the runbook of the tag `v0.10.1`. The older chain of `ADR-0242` (a) stays (`ADR-0246` (a)).
- Release 0.10.3 adds no migration. The service `migrate` runs in the upgrade and applies no file (`ADR-0246` (c)).
- Manual superuser step: steps 13 to 17 of the section "Upgrade" run in every upgrade. The audit guard function does not change, so the expected hash equals the value of 0.10.2. Step 11 queries the index as `postgres` in every upgrade. The create after `absent` and the drop after `false` are a manual superuser step. The release adds no secret file, no Compose variable, no role, no role attribute, and no port (`ADR-0246` (d), (e)).
- The key check of the file `plc_credential_key` runs before step 1 and before the runbook of the tag `v0.9.0` or `v0.10.0`. No check runs before the runbook of the tag `v0.8.0`. The runbooks of the tags `v0.10.1` and `v0.10.2` run their own key check before their step 1. Each run of the check and each runbook of an older tag runs in one prepared shell of `root`. The command before step 1 of the section "Upgrade" prepares that shell (`ADR-0246` (a), `ADR-0242` (a)).
- A rollback from 0.10.3 to 0.10.2 needs no count, no adapter step, and no restore. The runbook section "Rollback" gives the steps (`ADR-0246` (f), (g)).
- Each upgrade needs `perl` on the Docker host. The operator runs `perl -v` before step 1 (`ADR-0238` (p), `ADR-0242` (e)).

### Security

- `Cargo.lock` holds `serde` 1.0.230 in place of the yanked 1.0.229. The shipped binary also gets 1.0.230.

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- When a struct holds a `BOOL` array with three dimensions, the type page shows a guess for the offsets of the later members (ADR-0147, ADR-0187).
- A write or an approval refuses a parameter with an address on an S7 platform whose type holds a `BOOL` array with three dimensions. It gives `E-RCP-058` until a TIA Portal measurement decides the layout. A stored parameter of this kind stays and gives `loadable` false (ADR-0187).
- The row A03 of the S7 layout reference table stays `Unverified`. It is a `BOOL` array with three dimensions. Rule S-AR4 of the Siemens documentation has two readings, and only a TIA Portal measurement can decide (ADR-0017, ADR-0147, ADR-0187, Q10).
- The migration check passes some statements, for example `REINDEX`, `ALTER TABLE ... ATTACH PARTITION`, and `EXECUTE format(...)`. ADR-0136 lists these residual risks. The review of a migration checks them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- No test with a real adapter over HTTPS ran. The e2e client of the adapter routes uses plain HTTP.
- No test covers the v2 connection route over HTTPS. The HTTP test suite and the e2e suite cover it over plain HTTP (ADR-0232).
- A client that times out after the commit of a user creation or of a password reset gets no one-time password (ADR-0172 (a)). The Administrator runs `ResetPassword` for that user to get a new one (ADR-0172 (b)).
- The file `plc_credential_key` has no rotation (section "Create the secret files" of `docs/ops/runbook.md`). A lost key makes every stored PLC password unreadable, also the passwords of `RestApi` and of S7 `OpcUa` records. A user enters each password again (ADR-0154, ADR-0230 (f)).
- The tag of the backup manifest does not stop an online writer of the backup disk. The runbook section "Known gaps" lists this limit (ADR-0174 (b)).
- ADR-0195 leaves some sites with their old codes for a stored part that breaks the earlier rule set. `CreateVersion` and `ApproveVersion` keep `E-RCP-020`. Some commands and queries give `E-PLT-013` for two kept type rows with one identifier.
- The GitHub releases up to `v0.7.1` hold no SHA-256 and no image ID. The step "Load the images" in `docs/ops/runbook.md` therefore stops before `docker load` for their image files. This blocks a reload of the 0.7.1 images, for example on the path of an older installation through 0.7.1 or for a rollback image. A later change adds a source for these values.
- The `plant-model` requirement "Copy of the data block number in the connection record" keeps the scenario "The previous release saves a new data block number". No release shipped that client. A later OpenSpec change fixes it (ADR-0197).
- A machine with the string encoding `Utf8` gets no load. The load check refuses it with `E-LNK-015` until a later change adds a whole-version v2 path (ADR-0227, decision 12).
- Any `ExportClient` account can claim the load request of any machine. The owner put the binding of accounts to machines out of scope. A reused machine code can bind a late report to the new machine, because the new machine has no row yet. The configuration of each adapter binds each code to its PLC. A residual risk stays for a wrong adapter configuration (ADR-0227 Risks).
- A client that closes the connection before the commit can suppress one `forbidden` or one `csrf_rejected` event. No log shows it. A lost `forbidden` on a permission other than `UserManage` never reaches the alert `security_events` (ADR-0216 (a) to (e)).
- A render fault or a cookie fault after the commit of `ChangeOwnPassword` drops the new session cookie. The user gets `500 E-WEB-010` and logs in again with the new password (ADR-0216 (f) to (h)).
- A complete backup set with a manifest time ahead of the clock stays untrusted in `backup-health`. The set stays untrusted until the clock passes its manifest time minus `alerts.interval`. A fix of the clock does not clear it sooner (ADR-0216 (i) to (l)).
- The check of `pitr-volume` does not name a torn last record that crosses into an existing next segment. It refuses the end of the recovery with the `ERROR` line "the recovery ended before the end of the WAL archive". The operator cannot tell this refusal from a gap or a damaged record. The next step is a run with `--target-time` (ADR-0221 (d)).
- No soak run of `mimalloc` exists, so no run measured its memory on a host that runs 24/7. No run measured `vm.overcommit_memory` and the transparent huge pages of the plant host, so `memory.peak` there can differ from CI (ADR-0224).
- No CI job proves the unwind of the shipped binary of `recipe-server` with `mimalloc`. The tests of the unwind run in musl test binaries (ADR-0224).
- The parallel `GET` pages of a large grid have no bound. No run measures them (ADR-0225).
- The editor has no Generic platform yet. A later change can add it with its own driver choice (ADR-0230 (b)).
- The address grammar of the mode `RestApi` is narrower than RFC 3986. It refuses an IPv6 literal, an upper-case scheme, and sub-delimiters. A later ADR can widen it (ADR-0230 (ia), Risks).
- The editor accepts `RestApi` credentials with an `http://` address. The adapter decides the transport, so a password can travel in clear text (ADR-0230 (f), Risks).
- The uniqueness rule of the PLC symbol ignores case, while OPC UA node texts are case-sensitive. A symbol may be a prefix of another symbol, for example `MAIN.r` and `MAIN.r.speed`. The editor checks only equal symbols (ADR-0231 Risks).
- Release 0.10.3 cannot recover a lost PLC credential key from the running `app`. The design of that recovery is withdrawn (ADR-0238 (o)).
- After a lost PLC credential key, the operator follows the runbook section "Create a new PLC credential key". Its step 1 restores the key file from a copy of the secret files. Without a valid copy, the section creates a new key, and a user enters each stored PLC password again (ADR-0236, ADR-0238 (r)).
- `migrate` drops the index `parameter_plc_symbol_ci_unique` when `_sqlx_migrations` records version 23 and the index is INVALID. The drop writes no log line. Then `migrate` can end with exit code 0 or fail later. Without the index, the database does not enforce I29. Step 11 of the runbook section "Upgrade" gives the manual steps that create the index again (ADR-0233).
- The text test of "Installation of step 2" does not compare the text between the label and item 1.
- The compare of parts 2 and 3 of step 12 of "Upgrade" ends at a nested list item.
- The test of the table of contents counts its line in the whole runbook and not only in "Contents".
- The allow-list of the key commands looks for the name `plc_credential_key`. A glob or a copy of a directory into `RECIPE_SECRETS_DIR` passes it.
- In the section "Create a new PLC credential key", sub-step 3 of step 1 can give a command error and the outputs `valid` and `400 65532`. That result matches sub-steps 4 and 6.
- When `mv` of step 3 of the section "Create a new PLC credential key" succeeds and `printf` fails, the next run prints `free`. No line then gives the owner the name of the kept directory.
- Two scenarios of the requirement "New PLC credential key after a lost key" of the `operations` spec match the output `unreadable` of a restored copy. They give different next steps.
- The key name check of `test_plc_key_commands_text.py` ignores an allowed code span also inside an indented code block.
- Step 6 of the section "Create a new PLC credential key" starts its first item with a condition. That condition names only a failed check and not a failed step of the text block "Key file of step 6".
- ADR-0238 (r) says that step 6 of the section "Create a new PLC credential key" names three return points. Step 6 has two items for these three places.
- The two commands that prepare the shell of `root` can print `loaded` after an assignment of `.env` fails. These are the command before step 1 and the command of the section "Create a new PLC credential key". An example is a read-only variable of the shell with the same name. The shell then keeps the old value of that variable. The output `loaded` still proves the value of `RECIPE_SECRETS_DIR`. The runbook of the tag `v0.10.2` holds the same two commands with the same limit (ADR-0242 (a), ADR-0246 (a)).
- The runbooks of the tags `v0.10.1` and `v0.10.2` load `.env` again with `. ./.env` at several places. These loads have the same limit. The text of these tags does not change.
- On the way from 0.10.0, `migrate` of 0.10.1 can drop an INVALID index `parameter_plc_symbol_ci_unique` and end with exit code 0. Step 11 of the runbook of the tag `v0.10.1` names the statement of migration `0023`. The host holds only the directory `deploy/`. The operator does the index steps of step 11 of the runbook of 0.10.3 after exit code 0 of that `migrate`. The operator does them also after a failed `migrate`. While the index is absent, the database does not enforce I29. A duplicate that 0.10.1 stores in that time can make the create of step 11 fail. The operator then fixes the cause or stops the upgrade and tells the owner (ADR-0233, ADR-0242 (f), ADR-0246 (a)).
- The flood check of the job `load` can pass on the budget path (`path=budget`). Such a run does not show the `503` path from end to end. A server without the semaphore can pass on that path. Unit tests cover the permit (ADR-0240).
- A working server can fail the flood check on the budget path when `oha` picks one login line four times. ADR-0240 uses 0.75 % per run as the upper limit of this case. The maintainer then runs the job again (ADR-0240 Risks).
- `serve` refuses at startup a session timeout above 9 223 372 036 854 s. A `session.absolute_timeout` from about 2.1e11 s up to that bound passes the start check. PostgreSQL then refuses the timestamp of the check of an existing session. A `session.idle_timeout` from about 9.2225e12 s up to that bound also passes the start check. PostgreSQL then refuses the expiry time of a new or renewed session.
- The start steps of both rollbacks in the section "Rollback" check neither `/readyz` nor the image of `app`. A rollback can end with `app` in a restart loop. A restart loop of `app` ends the job `alerts`, so no alert comes (`docs/ops/runbook.md`, section "Restart loop").
- The index steps of step 11 of the section "Upgrade" read only `indisvalid`. A valid index named `parameter_plc_symbol_ci_unique` that a person creates by hand without `UNIQUE` passes the check. No text of the runbook creates such an index.
- The section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md) lists more operations gaps.

## [0.10.2] - 2026-12-07

### Changed

- The rename, archive, data block, STRING encoding, unit, and UDT forms without the field `machine_id` get `422 E-WEB-008`. The person reloads the page (`ADR-0239` (c)).
- An HTMX request for the form of a unit, a type, or a connection without `machine_id` gets `422 E-WEB-008`. The person reloads the page (`ADR-0239` (l)).
- `GET /machines/{code}/connection/edit` with an unknown query key gets `422 E-WEB-008`. Before this release, it showed the form.
- `POST /recipes` takes `machine_id` in place of `machine_code`. A body with `machine_code` gets `422 E-WEB-008` (`ADR-0239` (i), (j)).
- The text of `E-PLT-019` changes to "The selected machine does not exist. Reload the page and select a machine again." `POST /recipes` with the `machine_id` of an archived machine gets `409 E-PLT-010` (`ADR-0239` (k)).
- The flood check of the job `load` passes without a `503` answer when 100 to 103 logins get `401` and the other flood checks pass. It then writes a notice into the step summary. More than 103 answers `401` always fail the check (`ADR-0240`).
- The flood check of the job `load` fails when `docker logs` of the flood window fails. It then writes no notice (`ADR-0240` (i)).
- The flood check of the job `load` fails when `oha` exits with a status other than 0 (`ADR-0240` (k)).
- The JSON report and the `Flood:` line of the flood check name the path. The value is `path=semaphore` or `path=budget` (`ADR-0240` (e)).
- The flood check of the job `load` fails without a report when a time of the `oha` output has a negative sign, also `-0`. It also fails when the login rate is not finite or an object repeats a member name (`ADR-0241`).
- **BREAKING** An upgrade to 0.10.2 starts only from 0.10.1. A site of 0.10.0 first upgrades to 0.10.1 with the directory `deploy/` and the runbook of the tag `v0.10.1` (`ADR-0242` (a)).
- Release 0.10.2 adds no migration. The service `migrate` runs in the upgrade and applies no file (`ADR-0242` (c)).
- Manual superuser step: steps 13 to 17 of the section "Upgrade" run in every upgrade. The audit guard function does not change, so the expected hash equals the value of 0.10.1. Step 11 queries the index as `postgres` in every upgrade. The create after `absent` and the drop after `false` are a manual superuser step. The release adds no secret file, no Compose variable, no role, no role attribute, and no port (`ADR-0242` (d), (e)).
- The key check of the file `plc_credential_key` runs before step 1 and before the runbook of the tag `v0.9.0` or `v0.10.0`. Each run of the check and each runbook of an older tag runs in one prepared shell of `root`. The command before step 1 of the section "Upgrade" prepares that shell (`ADR-0242` (a)).
- A rollback from 0.10.2 to 0.10.1 needs no count, no adapter step, and no restore, because both releases have the same schema. The runbook section "Rollback" gives the steps (`ADR-0242` (f), (g)).
- Each upgrade needs `perl` on the Docker host. The operator runs `perl -v` before step 1 (`ADR-0238` (p), `ADR-0242` (e)).
- A save or an HTMX form request of a page that stays open across the upgrade can get `422 E-WEB-008`. The person loads the page again (`ADR-0242` (k), `ADR-0239`).
- The test dependency `jsonschema` changes from 0.60.0 to 0.65.0, because version 0.60.0 does not build with `serde_json` 1.0.157. With it, `Cargo.lock` changes `regex` from 1.13.1 to 1.13.2. `recipe-domain` uses `regex`, so the shipped binary also gets 1.13.2.

### Security

- A form under `/machines/{code}` gets `409 E-PLT-059` when its field `machine_id` names another machine (`ADR-0239`). This covers the rename, archive, data block, and STRING encoding forms, the unit forms, and the UDT form. The form for a new recipe names its machine by the machine id.
- A `GET` request for the form of a new unit, a new type, or the connection gets `409 E-PLT-059`. This happens when its query value `machine_id` names another machine (`ADR-0239` (l)).
- `Cargo.lock` holds `serde_json` 1.0.157 in place of 1.0.154. This version fixes RUSTSEC-2026-0649 and RUSTSEC-2026-0650, so `cargo deny` passes again. In 1.0.154, a crafted JSON input can overflow the stack of the parser. A `RawValue` that comes from a map can hold text that is not one valid JSON value.

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- When a struct holds a `BOOL` array with three dimensions, the type page shows a guess for the offsets of the later members (ADR-0147, ADR-0187).
- A write or an approval refuses a parameter with an address on an S7 platform whose type holds a `BOOL` array with three dimensions. It gives `E-RCP-058` until a TIA Portal measurement decides the layout. A stored parameter of this kind stays and gives `loadable` false (ADR-0187).
- The row A03 of the S7 layout reference table stays `Unverified`. It is a `BOOL` array with three dimensions. Rule S-AR4 of the Siemens documentation has two readings, and only a TIA Portal measurement can decide (ADR-0017, ADR-0147, ADR-0187, Q10).
- The migration check passes some statements, for example `REINDEX`, `ALTER TABLE ... ATTACH PARTITION`, and `EXECUTE format(...)`. ADR-0136 lists these residual risks. The review of a migration checks them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- No test with a real adapter over HTTPS ran. The e2e client of the adapter routes uses plain HTTP.
- No test covers the v2 connection route over HTTPS. The HTTP test suite and the e2e suite cover it over plain HTTP (ADR-0232).
- A client that times out after the commit of a user creation or of a password reset gets no one-time password (ADR-0172 (a)). The Administrator runs `ResetPassword` for that user to get a new one (ADR-0172 (b)).
- The file `plc_credential_key` has no rotation (section "Create the secret files" of `docs/ops/runbook.md`). A lost key makes every stored PLC password unreadable, also the passwords of `RestApi` and of S7 `OpcUa` records. A user enters each password again (ADR-0154, ADR-0230 (f)).
- The tag of the backup manifest does not stop an online writer of the backup disk. The runbook section "Known gaps" lists this limit (ADR-0174 (b)).
- ADR-0195 leaves some sites with their old codes for a stored part that breaks the earlier rule set. `CreateVersion` and `ApproveVersion` keep `E-RCP-020`. Some commands and queries give `E-PLT-013` for two kept type rows with one identifier.
- The GitHub releases up to `v0.7.1` hold no SHA-256 and no image ID. The step "Load the images" in `docs/ops/runbook.md` therefore stops before `docker load` for their image files. This blocks a reload of the 0.7.1 images, for example on the path of an older installation through 0.7.1 or for a rollback image. A later change adds a source for these values.
- The `plant-model` requirement "Copy of the data block number in the connection record" keeps the scenario "The previous release saves a new data block number". No release shipped that client. A later OpenSpec change fixes it (ADR-0197).
- A machine with the string encoding `Utf8` gets no load. The load check refuses it with `E-LNK-015` until a later change adds a whole-version v2 path (ADR-0227, decision 12).
- Any `ExportClient` account can claim the load request of any machine. The owner put the binding of accounts to machines out of scope. A reused machine code can bind a late report to the new machine, because the new machine has no row yet. The configuration of each adapter binds each code to its PLC. A residual risk stays for a wrong adapter configuration (ADR-0227 Risks).
- A client that closes the connection before the commit can suppress one `forbidden` or one `csrf_rejected` event. No log shows it. A lost `forbidden` on a permission other than `UserManage` never reaches the alert `security_events` (ADR-0216 (a) to (e)).
- A render fault or a cookie fault after the commit of `ChangeOwnPassword` drops the new session cookie. The user gets `500 E-WEB-010` and logs in again with the new password (ADR-0216 (f) to (h)).
- A complete backup set with a manifest time ahead of the clock stays untrusted in `backup-health`. The set stays untrusted until the clock passes its manifest time minus `alerts.interval`. A fix of the clock does not clear it sooner (ADR-0216 (i) to (l)).
- The check of `pitr-volume` does not name a torn last record that crosses into an existing next segment. It refuses the end of the recovery with the `ERROR` line "the recovery ended before the end of the WAL archive". The operator cannot tell this refusal from a gap or a damaged record. The next step is a run with `--target-time` (ADR-0221 (d)).
- No soak run of `mimalloc` exists, so no run measured its memory on a host that runs 24/7. No run measured `vm.overcommit_memory` and the transparent huge pages of the plant host, so `memory.peak` there can differ from CI (ADR-0224).
- No CI job proves the unwind of the shipped binary of `recipe-server` with `mimalloc`. The tests of the unwind run in musl test binaries (ADR-0224).
- The parallel `GET` pages of a large grid have no bound. No run measures them (ADR-0225).
- The editor has no Generic platform yet. A later change can add it with its own driver choice (ADR-0230 (b)).
- The address grammar of the mode `RestApi` is narrower than RFC 3986. It refuses an IPv6 literal, an upper-case scheme, and sub-delimiters. A later ADR can widen it (ADR-0230 (ia), Risks).
- The editor accepts `RestApi` credentials with an `http://` address. The adapter decides the transport, so a password can travel in clear text (ADR-0230 (f), Risks).
- The uniqueness rule of the PLC symbol ignores case, while OPC UA node texts are case-sensitive. A symbol may be a prefix of another symbol, for example `MAIN.r` and `MAIN.r.speed`. The editor checks only equal symbols (ADR-0231 Risks).
- Release 0.10.2 cannot recover a lost PLC credential key from the running `app`. The design of that recovery is withdrawn (ADR-0238 (o)).
- After a lost PLC credential key, the operator follows the runbook section "Create a new PLC credential key". Its step 1 restores the key file from a copy of the secret files. Without a valid copy, the section creates a new key, and a user enters each stored PLC password again (ADR-0236, ADR-0238 (r)).
- `migrate` drops the index `parameter_plc_symbol_ci_unique` when `_sqlx_migrations` records version 23 and the index is INVALID. The drop writes no log line. Then `migrate` can end with exit code 0 or fail later. Without the index, the database does not enforce I29. Step 11 of the runbook section "Upgrade" gives the manual steps that create the index again (ADR-0233).
- The text test of "Installation of step 2" does not compare the text between the label and item 1.
- The section "Rollback" has a paragraph that sends the operator to step 12 of "Upgrade". The rollback test does not compare the text between it and the first paragraph of release 0.10.2.
- The compare of parts 2 and 3 of step 12 of "Upgrade" ends at a nested list item.
- The test of the table of contents counts its line in the whole runbook and not only in "Contents".
- The allow-list of the key commands looks for the name `plc_credential_key`. A glob or a copy of a directory into `RECIPE_SECRETS_DIR` passes it.
- In the section "Create a new PLC credential key", sub-step 3 of step 1 can give a command error and the outputs `valid` and `400 65532`. That result matches sub-steps 4 and 6.
- When `mv` of step 3 of the section "Create a new PLC credential key" succeeds and `printf` fails, the next run prints `free`. No line then gives the owner the name of the kept directory.
- Two scenarios of the requirement "New PLC credential key after a lost key" of the `operations` spec match the output `unreadable` of a restored copy. They give different next steps.
- The key name check of `test_plc_key_commands_text.py` ignores an allowed code span also inside an indented code block.
- Step 6 of the section "Create a new PLC credential key" starts its first item with a condition. That condition names only a failed check and not a failed step of the text block "Key file of step 6".
- ADR-0238 (r) says that step 6 of the section "Create a new PLC credential key" names three return points. Step 6 has two items for these three places.
- The two commands that prepare the shell of `root` can print `loaded` after an assignment of `.env` fails. These are the command before step 1 and the command of the section "Create a new PLC credential key". An example is a read-only variable of the shell with the same name. The shell then keeps the old value of that variable. The output `loaded` still proves the value of `RECIPE_SECRETS_DIR` (ADR-0242 (a)).
- The runbook of the tag `v0.10.1` loads `.env` again with `. ./.env` at several places. These loads have the same limit. The text of that tag does not change.
- On the way from 0.10.0, `migrate` of 0.10.1 can drop an INVALID index `parameter_plc_symbol_ci_unique` and end with exit code 0. Step 11 of the runbook of the tag `v0.10.1` names the statement of migration `0023`. The host holds only the directory `deploy/`. The index can then stay absent until step 11 of the upgrade to 0.10.2 creates it again. After a failed `migrate` of that runbook, the lead of "Upgrade" sends the operator to the index steps of step 11. This happens before the new start. Without the index, the database does not enforce I29. A duplicate that 0.10.1 stores in that time can make the create of step 11 fail. The operator then fixes the cause or stops the upgrade and tells the owner (ADR-0233, ADR-0242 (f)).
- The flood check of the job `load` can pass on the budget path (`path=budget`). Such a run does not show the `503` path from end to end. A server without the semaphore can pass on that path. Unit tests cover the permit (ADR-0240).
- A working server can fail the flood check on the budget path when `oha` picks one login line four times. ADR-0240 uses 0.75 % per run as the upper limit of this case. The maintainer then runs the job again (ADR-0240 Risks).
- The section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md) lists more operations gaps.

## [0.10.1] - 2026-12-04

### Changed

- A connection form that a person opened before the upgrade has no field `machine_id`. A save of that form gets `422 E-WEB-008` on the field `machine_id`. The person opens the form again (`ADR-0235` (c)).
- The save of a connection record compares the `row_version` that it locks with the value of its first read. A difference gives `409 E-WEB-013` (`ADR-0235` (h)).
- The hint of the field `password` says that the stored password stays only on the same mode, host, port, and address (`ADR-0235`).
- `Cargo.lock` holds `pin-project-lite` 0.2.19 in place of the yanked version 0.2.17, so `cargo deny` passes again.
- The release steps of `CONTRIBUTING.md` dispatch the upgrade check of `ci.yml` on the release branch before the merge, with `upgrade_from` set to the previous tag (`ADR-0234` (i)).
- The midway-failure test of the machine link lease store asserts the injected fault `P0099` first, and then checks that no state changed.
- **BREAKING** An upgrade to 0.10.1 starts only from 0.10.0. A site of 0.9.0 first upgrades to 0.10.0 with the directory `deploy/` and the runbook of the tag `v0.10.0`. A site of 0.8.0 first upgrades to 0.9.0 with the runbook of the tag `v0.9.0` (`ADR-0238` (a)).
- Release 0.10.1 adds no migration. The service `migrate` runs in the upgrade and applies no file (`ADR-0238` (c)).
- Manual superuser step: steps 13 to 17 of the section "Upgrade" run in every upgrade. The audit guard function does not change, so the expected hash equals the value of 0.10.0. The release adds no secret file, no Compose variable, no role, no role attribute, and no port (`reliability.md` 7.10, `ADR-0238` (d), (e)).
- A rollback from 0.10.1 to 0.10.0 needs no count, no adapter step, and no restore, because both releases have the same schema. The runbook section "Rollback" gives the steps (`ADR-0238` (f), (g)).
- Each upgrade needs `perl` on the Docker host for the form check of the text block "Key file of step 6". The operator runs `perl -v` before step 1 (`ADR-0238` (p)).

### Fixed

- At a site with an adapter, the sections "Restore into production" and "Recover from the WAL archive" send the operator first to `docs/ops/adapter-account.md`. The operator follows the section "Restore the database" there (`ADR-0227`).
- The upgrade stops before step 1 when the file `plc_credential_key` is missing, is empty, or is a symbolic link. The same check runs before the runbook of the tag `v0.9.0` or `v0.10.0` (`ADR-0238` (a)). The runbook of the tag `v0.8.0` needs no check, because release 0.7.1 has no key file. Step 6 creates no key. The new runbook section "Create a new PLC credential key" covers a lost key (`ADR-0236`, `ADR-0237`). The list in that section holds only live machines (`ADR-0237`).

### Security

- A save whose field `machine_id` names another machine than the live machine of the code in the path cannot change the connection. That save gets `409 E-PLT-057` (`ADR-0235`).
- A stored PLC password stays with the connection target that a person entered it for. A changed target of a mode with credentials needs the password again (`422 E-PLT-058`, `ADR-0235`).

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- When a struct holds a `BOOL` array with three dimensions, the type page shows a guess for the offsets of the later members (ADR-0147, ADR-0187).
- A write or an approval refuses a parameter with an address on an S7 platform whose type holds a `BOOL` array with three dimensions. It gives `E-RCP-058` until a TIA Portal measurement decides the layout. A stored parameter of this kind stays and gives `loadable` false (ADR-0187).
- The row A03 of the S7 layout reference table stays `Unverified`. It is a `BOOL` array with three dimensions. Rule S-AR4 of the Siemens documentation has two readings, and only a TIA Portal measurement can decide (ADR-0017, ADR-0147, ADR-0187, Q10).
- The migration check passes some statements, for example `REINDEX`, `ALTER TABLE ... ATTACH PARTITION`, and `EXECUTE format(...)`. ADR-0136 lists these residual risks. The review of a migration checks them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- No test with a real adapter over HTTPS ran. The e2e client of the adapter routes uses plain HTTP.
- No test covers the v2 connection route over HTTPS. The HTTP test suite and the e2e suite cover it over plain HTTP (ADR-0232).
- A client that times out after the commit of a user creation or of a password reset gets no one-time password (ADR-0172 (a)). The Administrator runs `ResetPassword` for that user to get a new one (ADR-0172 (b)).
- The file `plc_credential_key` has no rotation (section "Create the secret files" of `docs/ops/runbook.md`). A lost key makes every stored PLC password unreadable, also the passwords of `RestApi` and of S7 `OpcUa` records. A user enters each password again (ADR-0154, ADR-0230 (f)).
- The tag of the backup manifest does not stop an online writer of the backup disk. The runbook section "Known gaps" lists this limit (ADR-0174 (b)).
- ADR-0195 leaves some sites with their old codes for a stored part that breaks the earlier rule set. `CreateVersion` and `ApproveVersion` keep `E-RCP-020`. Some commands and queries give `E-PLT-013` for two kept type rows with one identifier.
- The GitHub releases up to `v0.7.1` hold no SHA-256 and no image ID. The step "Load the images" in `docs/ops/runbook.md` therefore stops before `docker load` for their image files. This blocks a reload of the 0.7.1 images, for example on the path of an older installation through 0.7.1 or for a rollback image. A later change adds a source for these values.
- The `plant-model` requirement "Copy of the data block number in the connection record" keeps the scenario "The previous release saves a new data block number". No release shipped that client. A later OpenSpec change fixes it (ADR-0197).
- A machine with the string encoding `Utf8` gets no load. The load check refuses it with `E-LNK-015` until a later change adds a whole-version v2 path (ADR-0227, decision 12).
- Any `ExportClient` account can claim the load request of any machine. The owner put the binding of accounts to machines out of scope. A reused machine code can bind a late report to the new machine, because the new machine has no row yet. The configuration of each adapter binds each code to its PLC. A residual risk stays for a wrong adapter configuration (ADR-0227 Risks).
- A client that closes the connection before the commit can suppress one `forbidden` or one `csrf_rejected` event. No log shows it. A lost `forbidden` on a permission other than `UserManage` never reaches the alert `security_events` (ADR-0216 (a) to (e)).
- A render fault or a cookie fault after the commit of `ChangeOwnPassword` drops the new session cookie. The user gets `500 E-WEB-010` and logs in again with the new password (ADR-0216 (f) to (h)).
- A complete backup set with a manifest time ahead of the clock stays untrusted in `backup-health`. The set stays untrusted until the clock passes its manifest time minus `alerts.interval`. A fix of the clock does not clear it sooner (ADR-0216 (i) to (l)).
- The check of `pitr-volume` does not name a torn last record that crosses into an existing next segment. It refuses the end of the recovery with the `ERROR` line "the recovery ended before the end of the WAL archive". The operator cannot tell this refusal from a gap or a damaged record. The next step is a run with `--target-time` (ADR-0221 (d)).
- No soak run of `mimalloc` exists, so no run measured its memory on a host that runs 24/7. No run measured `vm.overcommit_memory` and the transparent huge pages of the plant host, so `memory.peak` there can differ from CI (ADR-0224).
- No CI job proves the unwind of the shipped binary of `recipe-server` with `mimalloc`. The tests of the unwind run in musl test binaries (ADR-0224).
- The parallel `GET` pages of a large grid have no bound. No run measures them (ADR-0225).
- The editor has no Generic platform yet. A later change can add it with its own driver choice (ADR-0230 (b)).
- The address grammar of the mode `RestApi` is narrower than RFC 3986. It refuses an IPv6 literal, an upper-case scheme, and sub-delimiters. A later ADR can widen it (ADR-0230 (ia), Risks).
- The editor accepts `RestApi` credentials with an `http://` address. The adapter decides the transport, so a password can travel in clear text (ADR-0230 (f), Risks).
- The uniqueness rule of the PLC symbol ignores case, while OPC UA node texts are case-sensitive. A symbol may be a prefix of another symbol, for example `MAIN.r` and `MAIN.r.speed`. The editor checks only equal symbols (ADR-0231 Risks).
- Release 0.10.1 cannot recover a lost PLC credential key from the running `app`. The design of that recovery is withdrawn (ADR-0238 (o)).
- After a lost PLC credential key, the operator follows the runbook section "Create a new PLC credential key". Its step 1 restores the key file from a copy of the secret files. Without a valid copy, the section creates a new key, and a user enters each stored PLC password again (ADR-0236, ADR-0238 (r)).
- The rename form, the data block form, and the STRING encoding form of a machine still identify the machine by its code only. A form in an old tab can change a new machine with the same code. A later change covers these forms (ADR-0235).
- `migrate` drops the index `parameter_plc_symbol_ci_unique` when `_sqlx_migrations` records version 23 and the index is INVALID. It writes no log line and ends with exit code 0. Without the index, the database does not enforce I29. Step 11 of the runbook section "Upgrade" gives the manual steps that create the index again (ADR-0233).
- The text test of "Installation of step 2" does not compare the text between the label and item 1.
- The section "Rollback" has a paragraph that sends the operator to step 12 of "Upgrade". The rollback test does not compare the text between it and the paragraph of release 0.10.1.
- The compare of parts 2 and 3 of step 12 of "Upgrade" ends at a nested list item.
- The test of the table of contents counts its line in the whole runbook and not only in "Contents".
- The allow-list of the key commands looks for the name `plc_credential_key`. A glob or a copy of a directory into `RECIPE_SECRETS_DIR` passes it.
- In the section "Create a new PLC credential key", sub-step 3 of step 1 can give a command error and the outputs `valid` and `400 65532`. That result matches sub-steps 4 and 6.
- When `mv` of step 3 of the section "Create a new PLC credential key" succeeds and `printf` fails, the next run prints `free`. No line then gives the owner the name of the kept directory.
- Two scenarios of the requirement "New PLC credential key after a lost key" of the `operations` spec match the output `unreadable` of a restored copy. They give different next steps.
- The key name check of `test_plc_key_commands_text.py` ignores an allowed code span also inside an indented code block.
- Step 6 of the section "Create a new PLC credential key" starts its first item with a condition. That condition names only a failed check and not a failed step of the text block "Key file of step 6".
- ADR-0238 (r) says that step 6 of the section "Create a new PLC credential key" names three return points. Step 6 has two items for these three places.
- The section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md) has the full list of the operations gaps.

## [0.10.0] - 2026-12-02

### Added

- The platforms `S7_300`, `S7_1200`, and `S7_1500` accept the mode `OpcUa` next to `S7Comm` (`ADR-0230` (b)).
- `CodesysIec` accepts the modes `OpcUa`, `CodesysV3`, `ModbusTcp`, and `RestApi`. `TwinCat3` accepts `Ads`, `OpcUa`, `ModbusTcp`, and `RestApi` (`ADR-0230` (b)).
- The address of the mode `RestApi` is a base URL. It has the scheme `http` or `https`, a host, an optional port, and an optional path (`ADR-0230` (i)).
- The address of `RestApi` holds no userinfo, no query, and no fragment. The grammar refuses `@`, `?`, and `#`.
- A `RestApi` address outside the grammar gives `422 E-PLT-055`.
- Every refused form in the mode `RestApi` clears the field `address`, so the answer never shows a sent address (`ADR-0230` (k)).
- A parameter of a draft has an optional PLC symbol, `plc_symbol`. A symbol has 1 to 255 printable ASCII characters (`ADR-0231` (a), (b)).
- Two parameters of one version cannot have the same symbol when case does not count. The command refuses the duplicate with `409 E-RCP-059` (`ADR-0231` (d)).
- The audit, the diff, the version copy, and the approval cover the PLC symbol (`ADR-0231` (l) to (o)).
- The export documents v1 and v2 hold `parameters[].plc_symbol` only when a parameter has a symbol. A version without a symbol keeps its `content_sha256` (`ADR-0231` (q), (r)).
- Both export schema files accept the optional property `plc_symbol` with a maximum length of 255 (`ADR-0231` (s)).
- The route `GET /export/v2/machines/{code}/connection?recipe={ref}` gives the connection document v2 for every mode. Its `schema_version` is `"2"` (`ADR-0232` (f)).
- The document v2 holds `connection.comm_mode` for every record. It holds `connection.db_number` for every S7 machine (`ADR-0232` (h), (i)).
- The v1 connection route refuses a record in a new mode with `409 E-PLT-056`. The answer names the mode and no other field of the record (`ADR-0232` (b)).
- Migration `0021_plc_comm_driver.sql` adds the column `parameter.plc_symbol`. It adds the new checks and replaces three connection checks as `NOT VALID`.
- Migration `0022_plc_comm_driver_validate.sql` makes the five new and replaced checks valid.
- Migration `0023_parameter_plc_symbol_unique.sql` builds the unique index `parameter_plc_symbol_ci_unique` with `CREATE UNIQUE INDEX CONCURRENTLY`. It is the first `-- no-transaction` file of `migrations/` (`ADR-0231` (e), (f)).
- The migrator runs a preparation step before each attempt. The step drops an INVALID leftover index of `0023`, or a valid one that `_sqlx_migrations` does not record. It runs under the `sqlx` advisory lock (`ADR-0233`).
- The connection form of an S7 machine gets the field for the communication mode. An S7 machine shows the fields of both modes, and the answer lists each field that the selected mode does not use (`ADR-0230` (b), (e)).
- The parameter forms have a field for the PLC symbol. An empty field deletes the symbol of a draft parameter (`ADR-0231` (l)).
- The version table, the version summary, the diff of two versions, and the approval preview show the PLC symbol. The diff and the preview show the old text and the new text (`ADR-0231` (o)).
- The mode `RestApi` needs both the login and the password, or neither, like `Ads`. The editor accepts credentials with an `http://` address, and the adapter decides the transport (`ADR-0230` (f)).
- The rows `ParameterAdded` and `ParameterRemoved` of the audit log hold `plc_symbol`, with `null` for a parameter without a symbol (`ADR-0231` (n)).
- Assumption A56 says that a parameter may hold one PLC symbol. The adapter uses it with the modes that address a variable by name (`ADR-0231` (k)).
- Invariant I29 says that two parameters of one version never have the same PLC symbol when case does not count. The unique index `parameter_plc_symbol_ci_unique` enforces it (`ADR-0231` (d), (e)).
- When `_sqlx_migrations` records version 23 and the index `parameter_plc_symbol_ci_unique` is INVALID after a manual catalog change or an interrupted manual drop, `migrate` drops it. The operator then creates the index by hand (runbook "Upgrade" step 11) (`ADR-0233`).

### Changed

- An existing S7 record shows the mode `S7Comm`. The database stores `S7Comm` as `comm_mode` `NULL`, so no row changes (`ADR-0230` (c)).
- A change of an S7 record from `OpcUa` to `S7Comm` deletes the stored password (`ADR-0230` (f)).
- On an S7 platform, the rack and the slot give `E-PLT-028` with the mode `OpcUa` (`ADR-0230` (e)).
- On an S7 platform, the port, the address, the login, and the password give `E-PLT-028` with the mode `S7Comm` (`ADR-0230` (e)).
- The v1 export document gets the optional field `parameters[].plc_symbol`. An adapter that checks the schema must update before the first symbol (`ADR-0231` (u)).
- An operator updates each adapter to the v2 connection route before the first record in a new mode (`ADR-0232` (b)).
- The runbook section "Roll back on the newer schema" gets a list for a rollback to 0.9.0. The rollback needs two counts of 0: `driver_records` and `symbol_parameters` (`ADR-0230` (m), `ADR-0231` (x)).
- The runbook counts of a rollback to 0.9.0 sit under the heading "Counts of a rollback to 0.9.0". A count above 0 leaves two paths. The operator rolls forward or restores the `_premigrate` set.
- The three counts of `ADR-0229` (g) apply only to a rollback to 0.8.0 (`ADR-0230` (m)).
- On an S7 platform, an empty `comm_mode` means `S7Comm`, so a form of release 0.9.0 still works (`ADR-0230` (c)).
- The mode `OpcUa` on an S7 platform no longer gives `E-PLT-025`. That code stays for `S7Comm` on an IEC platform (`ADR-0230` (e)).
- Assumption A31 says that the PLC symbol is optional on every platform and is not an address. Assumption A53 says that the adapter writes each leaf below the symbol of a parameter on `CodesysIec` and `TwinCat3` (`ADR-0231` (k)).
- **BREAKING** An upgrade to 0.10.0 starts only from 0.9.0. A site of 0.8.0 first upgrades to 0.9.0 with the runbook of the tag `v0.9.0` (`ADR-0234` (a)).
- The migrations `0021` to `0023` follow the expand pattern as one release (`ADR-0234` (c)).
- A rollback to 0.9.0 starts the previous `app` on the newer schema only when two counts are 0: `driver_records` and `symbol_parameters`. The runbook section "Roll back on the newer schema" gives the query. A count above 0 leaves two paths. The operator rolls forward or restores the `_premigrate` set (`ADR-0234` (f), `ADR-0229` (j)).
- Before an adapter starts again on 0.9.0 after a rollback, the operator sets it back to the v1 connection route. Else the adapter stays stopped (`ADR-0234` (g)).
- Manual superuser step: steps 13 to 17 of the section "Upgrade" run in every upgrade. The audit guard function does not change, so the expected hash equals the value of 0.9.0. The release adds no secret file, no Compose variable, no role, and no port (`reliability.md` 7.10, `ADR-0234` (d), (e)).
- An adapter that reads connection records uses the route `GET /export/v2/machines/{code}/connection` before the first record in a new mode. An adapter that checks the export schema accepts the field `parameters[].plc_symbol` before the first symbol (`ADR-0232`, `ADR-0231`).

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- When a struct holds a `BOOL` array with three dimensions, the type page shows a guess for the offsets of the later members (ADR-0147, ADR-0187).
- A write or an approval refuses a parameter with an address on an S7 platform whose type holds a `BOOL` array with three dimensions. It gives `E-RCP-058` until a TIA Portal measurement decides the layout. A stored parameter of this kind stays and gives `loadable` false (ADR-0187).
- The row A03 of the S7 layout reference table stays `Unverified`. It is a `BOOL` array with three dimensions. Rule S-AR4 of the Siemens documentation has two readings, and only a TIA Portal measurement can decide (ADR-0017, ADR-0147, ADR-0187, Q10).
- The migration check passes some statements, for example `REINDEX`, `ALTER TABLE ... ATTACH PARTITION`, and `EXECUTE format(...)`. ADR-0136 lists these residual risks. The review of a migration checks them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- No test with a real adapter over HTTPS ran. The e2e client of the adapter routes uses plain HTTP.
- No test covers the v2 connection route over HTTPS. The HTTP test suite and the e2e suite cover it over plain HTTP (ADR-0232).
- A client that times out after the commit of a user creation or of a password reset gets no one-time password (ADR-0172 (a)). The Administrator runs `ResetPassword` for that user to get a new one (ADR-0172 (b)).
- The file `plc_credential_key` has no rotation (section "Create the secret files" of `docs/ops/runbook.md`). A lost key makes every stored PLC password unreadable, also the passwords of `RestApi` and of S7 `OpcUa` records. A user enters each password again (ADR-0154, ADR-0230 (f)).
- The tag of the backup manifest does not stop an online writer of the backup disk. The runbook section "Known gaps" lists this limit (ADR-0174 (b)).
- ADR-0195 leaves some sites with their old codes for a stored part that breaks the earlier rule set. `CreateVersion` and `ApproveVersion` keep `E-RCP-020`. Some commands and queries give `E-PLT-013` for two kept type rows with one identifier.
- The GitHub releases up to `v0.7.1` hold no SHA-256 and no image ID. The step "Load the images" in `docs/ops/runbook.md` therefore stops before `docker load` for their image files. This blocks a reload of the 0.7.1 images, for example on the path of an older installation through 0.7.1 or for a rollback image. A later change adds a source for these values.
- The `plant-model` requirement "Copy of the data block number in the connection record" keeps the scenario "The previous release saves a new data block number". No release shipped that client. A later OpenSpec change fixes it (ADR-0197).
- A machine with the string encoding `Utf8` gets no load. The load check refuses it with `E-LNK-015` until a later change adds a whole-version v2 path (ADR-0227, decision 12).
- Any `ExportClient` account can claim the load request of any machine. The owner put the binding of accounts to machines out of scope. A reused machine code can bind a late report to the new machine, because the new machine has no row yet. The configuration of each adapter binds each code to its PLC. A residual risk stays for a wrong adapter configuration (ADR-0227 Risks).
- A client that closes the connection before the commit can suppress one `forbidden` or one `csrf_rejected` event. No log shows it. A lost `forbidden` on a permission other than `UserManage` never reaches the alert `security_events` (ADR-0216 (a) to (e)).
- A render fault or a cookie fault after the commit of `ChangeOwnPassword` drops the new session cookie. The user gets `500 E-WEB-010` and logs in again with the new password (ADR-0216 (f) to (h)).
- A complete backup set with a manifest time ahead of the clock stays untrusted in `backup-health`. The set stays untrusted until the clock passes its manifest time minus `alerts.interval`. A fix of the clock does not clear it sooner (ADR-0216 (i) to (l)).
- The check of `pitr-volume` does not name a torn last record that crosses into an existing next segment. It refuses the end of the recovery with the `ERROR` line "the recovery ended before the end of the WAL archive". The operator cannot tell this refusal from a gap or a damaged record. The next step is a run with `--target-time` (ADR-0221 (d)).
- No soak run of `mimalloc` exists, so no run measured its memory on a host that runs 24/7. No run measured `vm.overcommit_memory` and the transparent huge pages of the plant host, so `memory.peak` there can differ from CI (ADR-0224).
- No CI job proves the unwind of the shipped binary of `recipe-server` with `mimalloc`. The tests of the unwind run in musl test binaries (ADR-0224).
- The parallel `GET` pages of a large grid have no bound. No run measures them (ADR-0225).
- The section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md) has the full list of the operations gaps.
- The editor has no Generic platform yet. A later change can add it with its own driver choice (ADR-0230 (b)).
- The address grammar of the mode `RestApi` is narrower than RFC 3986. It refuses an IPv6 literal, an upper-case scheme, and sub-delimiters. A later ADR can widen it (ADR-0230 (ia), Risks).
- The editor accepts `RestApi` credentials with an `http://` address. The adapter decides the transport, so a password can travel in clear text (ADR-0230 (f), Risks).
- The uniqueness rule of the PLC symbol ignores case, while OPC UA node texts are case-sensitive. A symbol may be a prefix of another symbol, for example `MAIN.r` and `MAIN.r.speed`. The editor checks only equal symbols (ADR-0231 Risks).

## [0.9.0] - 2026-11-30

### Added

- ADR-0198 defines the place of the release notes. The release notes are the body of the GitHub release of the tag.
- A test of `deploy/ci/test_upgrade_runbook.py` checks that each CI job that runs `deploy/ci/prepare.sh` gives that step a limit of 10 minutes.
  The test also checks that five CI jobs run that script.
- A second test checks that the budget comment of the CI job `upgrade` equals the sum of its step limits.
- The runbook checks of `deploy/ci/test_upgrade_runbook.py` read code blocks inside list items and nested list items.
  A test checks that the section "Upgrade" has 18 Bash blocks.
- The CI job `pitr-recovery` adds a fourth recovery run in its `refusals` step.
  The run checks for an early end to WAL replay on a copy of the archive with one damaged record.
- The load job adds a value leg of two rounds of four concurrent value saves (ADR-0222).
  The job checks the memory ceiling of 384 MiB on round 2 of the musl leg and only reports round 1 and the `cc-debian13` leg.
- ADR-0227 defines the adapter link of the machines. Assumption A55 is the new reading of R03. The editor still holds no PLC protocol client.
- The capability `machine-link` is the eighth capability of `openspec/specs/`.
- Three routes under `/adapter/v1/` give an external adapter a JSON contract. `POST /adapter/v1/reports` takes a status report. `POST /adapter/v1/load-requests/{request_id}/claim` claims a load request. `POST /adapter/v1/load-requests/{request_id}/result` sends its result.
- The adapter routes use HTTP Basic on each request. They have their own permit pool `adapter.basic_permits` and need no CSRF token. They return the JSON error body of `api.md` §10.
- The machine page of a live machine shows a link panel. The panel shows the link state of the machine and its load request. A passive poll renews the status part every 5 seconds.
- A person with the permission `RecipeLoadRequest` asks for a load of an approved version. The version page shows the load form. The machine page shows the cancel form and the release form.
- A load request covers the whole version. A machine has at most one active request. A request that ends with an unknown result blocks the machine until a person releases it.
- Migration `0020_machine_link.sql` adds the tables `machine_link_state` and `load_request`. It also adds the triggers `load_request_insert` and `load_request_transition`.
- The permission `MachineLinkReport` belongs to the role `ExportClient`. Every person role gets the permission `RecipeLoadRequest`. This amends ADR-0013.
- The error codes `E-LNK-001` to `E-LNK-018` and `E-LNK-030` to `E-LNK-037` name the link errors. `reliability.md` §1.2 gives each code.
- The audit log records the entity type `load_request` and seven actions. The actions run from `RecipeLoadRequested` to `RecipeLoadReleased`.
- `reliability.md` §7.11 gets the settings `adapter.basic_permits`, `machine_link.report_interval`, `machine_link.stale_after`, `machine_link.claim_timeout`, `machine_link.result_timeout`, `machine_link.report_max_machines`, `ui.link_poll_interval`, and `http.body_limit.adapter`.
- The guide `docs/ops/adapter-account.md` gives the steps to create, restore, and roll back the account of an adapter.
- A machine has a `STRING` encoding, `Latin1` or `Utf8`, and every stored machine is `Latin1`. Only a `CodesysIec` or `TwinCat3` machine can have `Utf8`, and an S7 machine gives `E-PLT-053` (ADR-0202).
- `POST /machines/{code}/string-encoding` changes the encoding with the permission `MachineManage`. It gives `E-PLT-054` when the machine has any recipe version, and the audit log records `MachineStringEncodingSet` (ADR-0202).
- Migrations `0017_machine_string_encoding.sql` and `0018_machine_string_encoding_validate.sql` add the column `machine.string_encoding` and its two checks. The line about the rollback to 0.8.0 gives the rule of the image (ADR-0202, ADR-0229).
- The export v2 holds `machine.string_encoding` for a `Utf8` machine only, and its scope hashed body holds it too. A v1 document of a `Utf8` machine has `loadable` `false` (ADR-0202).
- A literal accepts the long prefixes `TIME#`, `LTIME#`, `DATE#`, `LDATE#`, `TIME_OF_DAY#`, `LTIME_OF_DAY#`, `DATE_AND_TIME#`, and `LDATE_AND_TIME#`. A page shows the short prefix after a save (ADR-0205).
- A type text accepts the aliases `TOD`, `DT`, `LTIME_OF_DAY`, and `LDATE_AND_TIME`. The system stores and exports the catalog names `TIME_OF_DAY`, `DATE_AND_TIME`, `LTOD`, and `LDT` (ADR-0206).
- Assumption A51 says that every `CodesysIec` machine compiles `LREAL` as an eight-byte binary64 number. The runbook names the check before a plant adds such a machine (ADR-0199).
- Assumption A52 says that every `CodesysIec` machine runs CODESYS V3.5 SP16 or later. The runbook names the check of the version before a plant adds such a machine (ADR-0200).
- Assumption A53 says that the transfer system writes each leaf of a `CodesysIec` or `TwinCat3` machine through its symbol. The editor models no layout, no `pack_mode`, and no `EXTENDS` there (ADR-0207).

### Changed

- The build of a parameter grid holds fewer copies of its inputs (ADR-0226).
  The render peak of the largest edit page (`largest_page_en`) is 36 498 403 B.
  The render peak of the refused round 1 page (`largest_refused_page_en`) is 55 420 092 B.
  The HTML stays the same.
- The musl build of `recipe-server` uses `mimalloc` as its global allocator (ADR-0224).
  The change addresses slow concurrent saves on the musl build.
- The runbook section "Keep the images for a rollback" skips the image ID comparison for releases up to 0.7.1 (ADR-0198 (d)).
  Their release notes hold no image ID. The operator records the skip in the change log of the site.
- Step 5 of that section says that "Load the images" loads no image of a release up to 0.7.1. The operator then stops and records the missing image.
  The section "Keep the images for a rollback" also tells the operator to keep the images of such a release on the host.
- The runbook rule that `plc_credential_key` has no rotation cites `reliability.md` §7.1.
- Step 4 of the runbook section "Check the stored type rows against the identifier rules" uses only the verb "Sign off".
- Step 2 of the runbook section "Upgrade" names both actions of the owner in the platform-ranges check.
  The owner accepts the rows of its step 3 and signs off the rows of its step 7.
- Step 3 of the runbook section "Restore into production" creates the new volume only when `docker volume ls` succeeds and does not list the name.
  Otherwise the command prints an `ERROR` line and ends with exit code 1. The name check reads the volume list without a pipe.
- The runbook section "Restore into production" says that only one operator runs it at a time.
- The runbook section "Copy the backups off site" keeps `backup_manifest_key` out of the off-site copy (ADR-0174 (r)).
- Step 7 of the subsection "Routine rotation" of the runbook section "Rotate the manifest key" keeps the key file out of the off-site copy.
  Step 6 of its subsection "Compromise rotation" does the same.
- The runbook section "Load the images" uses the term "release notes" and cites ADR-0198.
- Step 7 of the section "Release" of `CONTRIBUTING.md` puts the `CHANGELOG.md` section of the release into the body of the GitHub release. The step adds the SHA-256 values and the image IDs.
- The CI step "Prepare the disks and secrets" has a limit of 10 minutes in five jobs. The budget comment of the job `upgrade` gives 83 minutes.
- The job limits of `restore-switch` and `pitr-recovery` rise to 130 and 160 minutes.
- Step 6 of "Recover from the WAL archive" explains the end check when `db` does not run and the operator gives no target time.
  The end check follows the tail rule of ADR-0217 (b).
  The step tells the operator to compare the newest audit entry with the expected entry.
- A command refuses LF and CR in a `CHAR`, `WCHAR`, `STRING`, or `WSTRING` value with `E-RCP-005` (V-01, ADR-0210). Stored values stay unchanged and readable. The query `deploy/db/check-platform-ranges.sql` lists stored values with LF or CR in its new `line_break` output.
- `pitr-volume` refuses a recovery that ends before the end of the WAL archive (V-02, ADR-0217). It writes the ERROR line "the recovery ended before the end of the WAL archive". A torn last record with only zero bytes after it passes with one WARN line.
- After a record length of 0, the check also requires only zero bytes to the end of the newest file. The check refuses a newest file that is shorter than the segment size. A torn last record that crosses into an existing next segment is a known limit. The operator runs the recovery with `--target-time` before the newest commit (V-02, ADR-0221).
- The body limit of the four value routes is 16 MiB (`http.body_limit.value`). A leaf path has at most 128 bytes (`budget.leaf_path_bytes`, `E-PLT-018`) (V-04, ADR-0211). At most 4 requests wait for, read, or hold a value body at once (`http.value_body_permits`). A fifth request waits at most `http.body_read_timeout`, then gets `503 E-WEB-009`.
- The form reader refuses a `min`, `max`, or `max_length` text of a limit row above 256 decoded bytes with one `422 E-WEB-008` line (ADR-0225).
  - Each numeric text above 256 bytes. Examples are `1.` with 300 zeros after it and `0e` with 300 digits after it.
  - Each text that has spaces so that the text has more than 256 bytes, also a text with no other character.
  - Each text with bytes that are not UTF-8, when the decoded text has more than 256 bytes. The decoder replaces each invalid sequence with U+FFFD, which has 3 bytes.
  - Each `max_length` text of 257 digits or more in the answers of `fields=1` and `limit_mode`. Before this change, these answers showed such a text again, because only a save checks the 5 digits of `max_length`.
- A command refuses a `WSTRING` character outside `U+0001` to `U+D7FF` and `U+E000` to `U+FFFF` on `CodesysIec` and `TwinCat3` with `E-RCP-005`. A stored value stays readable, but an approved version with it exports with `loadable` `false` (ADR-0201).
- On a `Utf8` machine, a `STRING` character is any Unicode scalar except `U+0000`. The length of `STRING(n)` and `max_length` count UTF-8 bytes, and a longer value gives `E-RCP-005` (ADR-0202).
- On `CodesysIec` and `TwinCat3`, `DefineUdt` refuses 15 more struct names, such as `UNION`, `BIT`, and `PVOID`. It also refuses a member name that is one of 184 keywords, with `E-PLT-013`. A stored struct with such a name stays readable (ADR-0203).
- A struct on a `CodesysIec` machine has at least 2 members, and one member gives `E-PLT-013` with the reason "too few members". A stored struct with one member stays readable (ADR-0204).
- The queries `deploy/db/check-platform-ranges.sql` and `deploy/db/check-identifier-rules.sql` list the stored rows that these rules affect. The new parts are `iec_wide_text`, `iec_reserved_struct_name`, `iec_keyword_member_name`, and `codesys_one_member_struct` (ADR-0201, ADR-0203, ADR-0204).
- The v2 schema file refuses a primitive that the platform lacks, a wrong `string_length`, and more than 1024 members. It also refuses a wrong JSON kind of a value, and no hash changes (ADR-0208).
- The note of `data-model.md` §7 lists the CODESYS and TwinCAT type families that are not in scope. `api.md` §6.1 states the nesting order of an array value and the UTF-16 code units of a `WSTRING` value (ADR-0209).
- The leaf grid shows one mode row for each type level and not for each array level. A `limit_mode` with an index segment, such as `[1][*]`, gives one `E-WEB-008` line (ADR-0223).
- A type level that mixes a `[*]` limit and an index limit shows a limit per element. The edit form copies each `[*]` limit to its element rows, and a save above `budget.limit_rows_per_version` gives `E-RCP-021` (ADR-0223).
- **BREAKING** An upgrade to 0.9.0 starts only from 0.8.0. A site of 0.7.1 first upgrades to 0.8.0 with the runbook of the tag `v0.8.0` (ADR-0229 (a)).
- The migrations `0017` to `0020` follow the expand pattern as one release (ADR-0229 (c)).
- A rollback to 0.8.0 starts the previous `app` on the newer schema only when three counts are 0. The runbook section "Roll back on the newer schema" gives the query. The counts are the `Utf8` machines, the `MachineStringEncodingSet` entries, and the entries of the seven load actions of ADR-0227. A count above 0 leaves two paths. The operator rolls forward or restores the `_premigrate` set (ADR-0229 (g), (j)).
- Manual superuser step: steps 13 to 17 of the section "Upgrade" run in every upgrade. The audit guard function does not change, so the expected hash equals the value of 0.8.0 (`reliability.md` 7.10, ADR-0229 (d)).

### Fixed

- The runbook section "Upgrade" renders as one ordered list of 24 steps. Each step shows its number.
- The runbook section "Check the live S7 machines for a PLC connection record" deletes its old steps 1 to 5.
  These steps needed an earlier release to save a PLC connection record.
- That section gives the real condition of the stop of migration `0013`. It says that the advice of the message does not apply to 0.7.1.
- Step 2 of the runbook section "Upgrade" names its three text blocks below step 24. The operator does them before the three checks.
- Part 4 of step 12 of the section "Upgrade" names the case "Step 8 or 9 fails" by its text block.
  That text block is "Recovery after a failure between two steps".
- `POST .../definition` for an unchanged type without value fields and without limit fields keeps the stored value and limits. It no longer gives `422 E-RCP-005` (V-05).
- `ListParameters` ends its read transaction before it resolves the type trees of a page (V-09).
- A PLC connection lists each missing login (`E-PLT-023`) at step 2 of the check order (V-12).
- Both storage adapters build stored PLC connections through `PlcConnection::for_platform`, the one constructor (V-13).
- A trusted-proxy entry in IPv4-mapped IPv6 form with a prefix of 96 or more matches the canonical peer address (V-14).
- A forbidden result without a client address gives `E-DB-008` and writes no security event (V-21).
- A failed `POST /login` no longer shows the language switch (V-29).
- On Unix, the server opens a result file without following links and reads only regular files (V-36).
- The trigger of a struct member compares the transaction (`xmin`) and `created_at` of the struct row (V-03, ADR-0212). Migration `0019_struct_member_transaction.sql` adds this rule. A missing struct row gives `E-PLT-035`.
- The definition form sends value fields and limit fields only as a pair (V-05, ADR-0213 (i)). One part alone gives `422 E-WEB-008`.
- `restore-test` and `pitr-check` keep the scratch directory and write one ERROR line when the stop of the scratch server fails (V-06, ADR-0218).
- `backup-health` refuses a backup set whose manifest time is more than `alerts.interval` ahead of the clock (V-07, ADR-0219).
- With `session.secure=false` in a `dev` build, the Origin check accepts `http://` followed by the `Host` header (V-15, ADR-0220).
- `ThrottlePolicy::parse` refuses a bad field with `E-IDN-012`, and no setting builds the policy yet (V-18, ADR-0215).
- `Cargo.lock` holds `url` 2.5.9 in place of 2.5.8 (RUSTSEC-2026-0592) and `form_urlencoded` 1.2.3 in place of 1.2.2.
- A poll of the link panel from a session with `must_change_password` gets `HX-Redirect: /me/password`. Before, the panel stopped its updates and showed no reason (ADR-0228).
- An out-of-limit message for an `LDATE` leaf shows the last whole day, `LD#2262-04-11`, as the missing upper bound. Before, it showed a raw count.
- A refused `DefineUdt` that names a stored struct of a member type links the error to the type input of that member row. Before, the error named no input when it held only the bare struct name (ADR-0041 (e), ADR-0203).

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- When a struct holds a `BOOL` array with three dimensions, the type page shows a guess for the offsets of the later members (ADR-0147, ADR-0187).
- A write or an approval refuses a parameter with an address on an S7 platform whose type holds a `BOOL` array with three dimensions. It gives `E-RCP-058` until a TIA Portal measurement decides the layout. A stored parameter of this kind stays and gives `loadable` false (ADR-0187).
- The row A03 of the S7 layout reference table stays `Unverified`. It is a `BOOL` array with three dimensions. Rule S-AR4 of the Siemens documentation has two readings, and only a TIA Portal measurement can decide (ADR-0017, ADR-0147, ADR-0187, Q10).
- The migration check passes some statements, for example `REINDEX`, `ALTER TABLE ... ATTACH PARTITION`, and `EXECUTE format(...)`. ADR-0136 lists these residual risks. The review of a migration checks them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- No test with a real adapter over HTTPS ran. The e2e client of the adapter routes uses plain HTTP.
- A client that times out after the commit of a user creation or of a password reset gets no one-time password (ADR-0172 (a)). The Administrator runs `ResetPassword` for that user to get a new one (ADR-0172 (b)).
- The file `plc_credential_key` has no rotation (section "Create the secret files" of `docs/ops/runbook.md`). A lost key makes every stored PLC password unreadable. A user enters each password again (ADR-0154).
- The tag of the backup manifest does not stop an online writer of the backup disk. The runbook section "Known gaps" lists this limit (ADR-0174 (b)).
- ADR-0195 leaves some sites with their old codes for a stored part that breaks the earlier rule set. `CreateVersion` and `ApproveVersion` keep `E-RCP-020`. Some commands and queries give `E-PLT-013` for two kept type rows with one identifier.
- The GitHub releases up to `v0.7.1` hold no SHA-256 and no image ID. The step "Load the images" in `docs/ops/runbook.md` therefore stops before `docker load` for their image files. This blocks a reload of the 0.7.1 images, for example on the path of an older installation through 0.7.1 or for a rollback image. A later change adds a source for these values.
- The `plant-model` requirement "Copy of the data block number in the connection record" keeps the scenario "The previous release saves a new data block number". No release shipped that client. A later OpenSpec change fixes it (ADR-0197).
- A machine with the string encoding `Utf8` gets no load. The load check refuses it with `E-LNK-015` until a later change adds a whole-version v2 path (ADR-0227, decision 12).
- Any `ExportClient` account can claim the load request of any machine. The owner put the binding of accounts to machines out of scope. A reused machine code can bind a late report to the new machine, because the new machine has no row yet. The configuration of each adapter binds each code to its PLC. A residual risk stays for a wrong adapter configuration (ADR-0227 Risks).
- A client that closes the connection before the commit can suppress one `forbidden` or one `csrf_rejected` event. No log shows it. A lost `forbidden` on a permission other than `UserManage` never reaches the alert `security_events` (ADR-0216 (a) to (e)).
- A render fault or a cookie fault after the commit of `ChangeOwnPassword` drops the new session cookie. The user gets `500 E-WEB-010` and logs in again with the new password (ADR-0216 (f) to (h)).
- A complete backup set with a manifest time ahead of the clock stays untrusted in `backup-health`. The set stays untrusted until the clock passes its manifest time minus `alerts.interval`. A fix of the clock does not clear it sooner (ADR-0216 (i) to (l)).
- The check of `pitr-volume` does not name a torn last record that crosses into an existing next segment. It refuses the end of the recovery with the `ERROR` line "the recovery ended before the end of the WAL archive". The operator cannot tell this refusal from a gap or a damaged record. The next step is a run with `--target-time` (ADR-0221 (d)).
- No soak run of `mimalloc` exists, so no run measured its memory on a host that runs 24/7. No run measured `vm.overcommit_memory` and the transparent huge pages of the plant host, so `memory.peak` there can differ from CI (ADR-0224).
- No CI job proves the unwind of the shipped binary of `recipe-server` with `mimalloc`. The tests of the unwind run in musl test binaries (ADR-0224).
- The parallel `GET` pages of a large grid have no bound. No run measures them (ADR-0225).
- The section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md) has the full list of the operations gaps.

## [0.8.0] - 2026-11-19

### Added

- Assumption A46: every `TwinCat3` machine runs TwinCAT 3.1.4026.0 or later. The editor does not check the version. The runbook names the check before a plant adds a `TwinCat3` machine (ADR-0142).
- Assumption A49: `S7_1200` is the classic S7-1200 family with firmware 4.1 or later. The S7-1200 G2 is not in scope. The editor does not check the firmware (ADR-0182).
- Assumption A50: the editor models the standard program of an S7 CPU only. A recipe parameter never targets an F-DB. The note of `data-model.md` §7 names the excluded families (ADR-0185).
- Migration `0011_plc_type_rules.sql` adds two unique indexes. They refuse two struct names of one machine and revision, or two member names of one struct, that differ only in case (ADR-0143).
- Migration `0011_plc_type_rules.sql` also replaces the function `dims_valid`. The PostgreSQL arrays `dim_lower` and `dim_upper` must start at the subscript 1. An IEC bound such as `ARRAY[0..9]` stays valid (ADR-0145).
- Migration `0011_plc_type_rules.sql` stops when a stored row breaks a new rule. It checks every machine, also an archived one. The rows are two struct names or two member names that differ only in case. They also include an array row whose `dim_lower` or `dim_upper` starts at another subscript. The whole file then rolls back, so the database keeps no index and no history row. A forward correction of such a row needs a new decision (ADR-0143, ADR-0145).
- Migration `0011_plc_type_rules.sql` takes a `SHARE` lock on `plc_type` and `plc_type_member`. Writes to both tables wait until the file ends (ADR-0143).
- **BREAKING** On a database of 0.7.1, first run the query of the live S7 machines, before the secret files and the other checks (ADR-0197). The text before step 1 of the section "Upgrade" in `docs/ops/runbook.md` gives this order. Then run the four checks of step 2 of that section, in this order. Each check has a required result:
  - The platform-ranges check is the query `deploy/db/check-platform-ranges.sql`. It lists the stored values, limits, and S7 addresses that the new ranges of `LDATE`, `LDT`, and the data block number refuse (ADR-0139, ADR-0140). Its part `wide_text` lists the `WCHAR` and `WSTRING` values that the new S7 character range refuses (ADR-0180). The end criterion of the runbook section "Check the stored data against the platform ranges" must hold before step 3. That section gives the fix rule, which defines a version to fix, and the rows that the owner accepts or signs off. If a fix is not possible, stop the upgrade.
  - The identifier check is the query `deploy/db/check-identifier-rules.sql`. The parts `struct_name_case`, `member_name_case`, and `array_subscript` must give 0 rows. The owner signs off each row of `reserved_struct_name` and `s7_reserved_struct_name` (ADR-0143, ADR-0145 (c), ADR-0186).
  - The S7 layout check is the query `deploy/db/check-s7-layout-rules.sql`. It lists the stored arrays of an array on `S7_300`, `S7_1200`, and `S7_1500`, and the S7 addresses whose layout changes (ADR-0147, ADR-0148, ADR-0177). The same fix rule applies to the parts `array_bound` and `bool_array_3d` (ADR-0178, ADR-0187). The owner signs off each other row of these parts and each row of the other parts, for example `nesting` (ADR-0179). The end criterion holds when no `array_bound` or `bool_array_3d` row names a version to fix.
  - The check of the live S7 machines runs the query again before step 3. It must return 0 rows (ADR-0197).
- Tests pin the answer of the form readers to a changed form body: one line `E-WEB-008` (ADR-0138).
- Tests pin two rules. `STRING[n]` gives `E-PLT-013`. A based literal, a typed literal, or the separator `_` in a `Numeric` leaf gives `E-RCP-005` (ADR-0183).
- The job `alerts` gets two conditions, `restore_test` and `base_backup`, after `backup_age` (ADR-0151).
- `restore-test` writes the result file `/backups/restore-test.result` (ADR-0151).
- `basebackup-once` writes the result file `/wal/base-backup.result` (ADR-0151).
- The migration check `deploy/ci/migration_rewrite.py` rejects the form `add column of a constrained domain`. The check reports a domain with a volatile `DEFAULT` as the form `volatile default` (ADR-0153 amends ADR-0136 and ADR-0127 (p)).
- The XSS corpus tests send each payload through the password fields of `POST /login` and `POST /me/password`. A guard test requires a corpus test or a stated reason for each field of each form struct in `recipe-web`.
- The Compose smoke suite checks the exported content after the hash check. The check uses `exportContentFaults`. It covers the machine, reference, version, unit, and parameter values.
- Each machine can have one PLC connection record for an external adapter. The editor never opens a connection to a PLC. Assumption A47 records this reading of R03 (ADR-0154).
- Migration `0012_plc_connection.sql` adds the table `plc_connection`. The table holds at most one row for each machine and only the fields of the platform of that machine (ADR-0154).
- `GET /machines/{code}/connection/edit` only shows the form. `POST /machines/{code}/connection` runs the command `SetPlcConnection`. Both routes need `MachineManage`. The command compares a `row_version` and writes the audit action `PlcConnectionSet` (ADR-0154).
- `SetPlcConnection` takes no `db_number`. The data block number of the record comes from the machine. A form post with the field `db_number` gives `422 E-WEB-008` with one line (ADR-0156, ADR-0138).
- AES-256-GCM encrypts the PLC password. The password never appears in HTML, a form value, an audit entry, a log line, an error, or `Debug` output (ADR-0154).
- The route `GET /export/v1/machines/{code}/connection?recipe={ref}` gives the record and the password as JSON. It needs `VersionExport` and the HTTP Basic login of an `ExportClient` account (ADR-0154).
- The connection route commits the audit action `PlcConnectionExported` before it builds the answer. It also runs in read-only mode (ADR-0154).
- A recipe of another machine gives `404 E-PLT-029` on the connection route, and an archived machine gives `409 E-PLT-010`. A reused machine code never gives the controller of a new machine (ADR-0154).
- The connection record is not part of the export documents or of `content_sha256` (ADR-0154).
- Each live S7 machine has a data block number (`machine.db_number`). `CreateMachine` takes `db_number`. A new command `SetMachineDataBlock` and a new route `POST /machines/{code}/data-block` change it. The command needs `MachineManage` (ADR-0156).
- Migrations `0013` to `0015` add and fill the data block number of a machine. Migration `0013` stops when a live S7 machine has no PLC connection record. On a database of 0.7.1, the file stops on each live S7 machine, because the database holds no PLC connection record. The runbook section "Check the live S7 machines for a PLC connection record" names the check for 0.7.1 (ADR-0156, ADR-0197).
- Migration `0013` takes an `ACCESS EXCLUSIVE` lock on `machine` as its first statement. The lock stays until the file ends. A waiting statement can fail with `E-DB-001` after `db.lock_timeout` (ADR-0157 (i), ADR-0197 (h)).
- Migration `0014` adds the trigger `plc_connection_sync_db_number`. It copies a changed `plc_connection.db_number` into `machine.db_number` (ADR-0157).
- The CI job `release-toolchain` runs `cargo check --release` of `recipe-server` on each pull request. It uses the toolchain of `deploy/Dockerfile`.
- The compile step of `deploy/ci/check.sh` runs with `-W error` for every `deploy/ci/*.py`.
- The coverage gate builds its source inventory from the tracked files under `crates/*/src/`. A required production file without a report entry fails the gate (ADR-0162).
- Migration `0016_recipe_version_insert.sql` adds the trigger `recipe_version_insert_draft`. The database refuses a new version row that is not a live draft with `E-RCP-037` (ADR-0169).
- `backup-once` writes a tag file `recipe_<stamp>.dump.sha256.hmac` for each backup set. The tag is an HMAC-SHA-256 of the manifest (ADR-0174).
- `backup-once` computes the tag with the key `backup_manifest_key`. `restore-test` and `restore-volume` check the tag before a PostgreSQL tool reads the set. A missing or bad tag stops the run.
- **BREAKING** Before the upgrade, create the secret file `backup_manifest_key`. Step 2 of "Create the secret files" in `docs/ops/runbook.md` gives the command. The text block "Manifest key file before step 1" in the section "Upgrade" names the steps for this key only. Run the "Probe of the previous image" before step 3 (ADR-0174).
- **BREAKING** The project supports the upgrade from 0.7.1 only when the database holds no live S7 machine. A live S7 machine is a machine on `S7_300`, `S7_1200`, or `S7_1500` that is not archived. Otherwise stop the upgrade and change nothing on the host of 0.7.1. Make a new installation of 0.8.0 on another host. The runbook section "Check the live S7 machines for a PLC connection record" gives this rule in step 4 of its steps for 0.7.1 (ADR-0197).
- Release 0.7.1 is the only supported start release of the upgrade to 0.8.0. An older installation first upgrades to 0.7.1 (ADR-0197).
- **BREAKING** The migrations `0011` to `0016` do not follow the expand pattern as one release. A rollback to 0.7.1 restores the `_premigrate` dump into a new volume (section "Rollback", subsection "Roll back with the _premigrate set"). The restore loses every write after the dump. When `0013` stops on a database of 0.7.1, `0011` and `0012` stay committed. Then do all four parts of step 12 of the section "Upgrade". Part 4 restores the `_premigrate` set of step 8 of the same upgrade (ADR-0197 (g1)).
- The limit "0.7.1 cannot create an S7 machine" applies only when 0.7.1 runs on the schema of 0.8.0. After a rollback, the project does not support that case (ADR-0197 (g)).
- Manual superuser step: steps 13 to 17 of the section "Upgrade" run in every upgrade. The audit guard function does not change, so the expected hash equals the value of 0.7.1 (`reliability.md` 7.10).
- **BREAKING** Before the upgrade, create the secret file `plc_credential_key`. The new `app` refuses to start without it. The text block "Key file of step 6" in the section "Upgrade" of `docs/ops/runbook.md` gives the steps (ADR-0154).
- The first start of the new `app` writes one `SettingChanged` entry for the new key `security.plc_credential_key_file`. The old value is `null`. The setting holds the path of the file and never the key. The entry also occurs in read-only mode (ADR-0155).
- The new script `static/request-state.js` locks a form while its request runs. The form gets `aria-busy="true"`, and its text inputs become `readonly` (ADR-0158).
- The HTMX configuration gets `timeout` of 45 s (`htmx.request_timeout`). The value is above `http.request_timeout`, so `503 E-WEB-009` arrives first (ADR-0158).
- The edit form and the new form of a parameter and the form of a translation row show the indicator `form-in-progress` (ADR-0158).

### Changed

- The XSS coverage guard test is a module directory of four files. No test changed.
- The export flag `loadable` is `true` only when the version is `Approved` at export time and no value, limit, or address breaks a rule (ADR-0119). The flag is now also `false` in these cases. The hashed body and `content_sha256` do not change.
  - A stored `LDATE` or `LDT` count is above the new end (ADR-0139).
  - A stored data block number is above 59 999 (ADR-0140).
  - A stored S7 address can end after byte 65535 under the new S7 layout, for example in a struct with a `SINT` member (ADR-0147).
  - Two parameters overlap, and `E-RCP-022` names the fault (ADR-0149).
  - A parameter with an S7 address has an array bound outside -32768 to 32767 (ADR-0178).
  - The type of a parameter with an S7 address holds a `BOOL` array with three dimensions (ADR-0187).
  - A stored `WCHAR` or `WSTRING` value on S7 breaks the new character range (ADR-0180).
- The export check and the version page of an `Approved` version also check the overlap of S7 addresses. The check covers every parameter of the version. The notice of the version page names `E-RCP-022` (ADR-0149).
- A command that writes parameters reports an overlap only for a pair with at least one written parameter. `ApproveVersion` checks every pair and refuses a stored overlap with `E-RCP-022` (ADR-0149).
- On `CodesysIec` and `TwinCat3`, an `LDATE` or `LDT` count is `0` to `2^63-1` ns. The last `LDT` is 2262-04-11-23:47:16.854775807. A value above the end gives `E-RCP-005`, and a limit gives `E-RCP-006`. The editor refuses the dates before 1970, as before (ADR-0139).
- A stored `LDATE` or `LDT` count above the new end shows a field line. `ApproveVersion` refuses it with an item of `E-RCP-020` (ADR-0139).
- On `S7_1200` and `S7_1500`, the data block number is at most 59 999. A higher number gives `E-RCP-057`. `S7_300` keeps the limit 16 000 (ADR-0140).
- `ApproveVersion` and `RebindTypeRevision` refuse a stored address with a data block above 59 999. Change the address with `UpdateParameterDefinition` first (ADR-0140).
- The message of `E-RCP-057` names the highest data block number of the platform and no platform name (ADR-0140).
- A struct name compares without case on one machine, and a member name compares without case in one struct. `st_zone` next to `ST_Zone` gives `E-PLT-015`. The members `speed` and `Speed` give `E-PLT-021` (ADR-0143).
- A new struct name cannot be a reserved word. The list has 211 words: the keywords of IEC 61131-3 and TwinCAT 3 and the 29 primitive names. The struct form gives `E-WEB-008` with the field `type_name`. A type text with such a struct gives `E-PLT-013` with the reserved-name reason (ADR-0143).
- A stored struct with a reserved name keeps working but gets no new revision. Define a struct with a new name, then move each parameter with `UpdateParameterDefinition` (ADR-0143).
- On `S7_300`, `S7_1200`, and `S7_1500`, an array cannot have an array as element. A type text with two `ARRAY[...] OF` prefixes in a row gives `E-PLT-013`. A member of `DefineUdt` gives `E-PLT-006`. A stored type of this kind stays readable (ADR-0148, ADR-0177).
- `RebindTypeRevision` keeps a member with its value and limits. Both revisions must have a member of that name, and the two member types must have one shape. Two revisions of one struct are two shapes (ADR-0146).
- The S7 layout of a struct puts a `SINT` or `USINT` member at the next even byte. In a `BOOL` array with two dimensions, each line of the last index starts at the next byte (ADR-0147).
- The type page uses an interim size for a `BOOL` array with three dimensions until a TIA Portal measurement decides (ADR-0147, ADR-0187).
- On `S7_300`, `S7_1200`, and `S7_1500`, a parameter with an address has every array bound in `-32768` to `32767`. A break gives the new code `E-RCP-058`. `ApproveVersion` checks every parameter (ADR-0178).
- The code `E-RCP-058` also refuses a parameter with an address whose type holds a `BOOL` array with three dimensions. A parameter without an address keeps such a type (ADR-0187).
- On `S7_300`, `S7_1200`, and `S7_1500`, a type has at most 8 levels in the Siemens count. A struct counts 1 level, and an array of a struct counts 3 levels. A break gives `E-PLT-018` (ADR-0179).
- `RebindTypeRevision` counts the resulting type of each parameter that it moves on these platforms. A type over 8 levels gives `E-PLT-018`, and the command changes nothing (ADR-0179).
- On `S7_1200` and `S7_1500`, a `WCHAR` value is one character in `U+0001` to `U+D7FF`. Each UTF-16 code unit of a `WSTRING` value is in `0x0001` to `0xCFFF`. A refused value gives `E-RCP-005` (ADR-0180).
- On the S7 platforms, a new struct name cannot be a Siemens reserved name. The list has 269 names and the family `PD_TEL<n>`. `DefineUdt` gives `E-PLT-013` with the reserved-name reason (ADR-0186).
- Each composite row of the S7 layout reference table now has a source mark. The mark `Documented` names the Siemens rules that the row follows. 21 of the 22 rows have it, and the row A03 keeps `Unverified` (ADR-0147).
- The type proposals of the parameter form and the struct form leave out a stored struct with a reserved name (ADR-0143, ADR-0186).
- `DefineUdt` in the mode `Revision` refuses members that equal the latest revision with `409 E-PLT-052`. The command writes nothing (ADR-0159).
- The schema `export-v2.schema.json` gets a `pattern` for the string form of `parameters[].s7_address`. The writer, the hashed body, and `content_sha256` do not change (ADR-0189).
- A draft command gives `500 E-DB-008` when a stored part that it reads and does not write breaks the earlier rule set. The part of the request keeps the code of its rule (ADR-0195).
- A stored type that the platform does not hold keeps `422 E-PLT-013`. `UpdateParameterDefinition` can replace a parameter type that does not resolve (ADR-0195).
- `ListParameters` and `GetParameter` return a view without a tree for a type that does not resolve. The parameter page shows the definition without the value grid (ADR-0195).
- The expected form of a text fault changed in the `en` and `pl` bundles. The text for a `CHAR` or `WCHAR` names `U+0001`. The text for a `STRING` or `WSTRING` says "without `U+0000`" (ADR-0137).
- A form body that the editor HTML cannot send gives `422 E-WEB-008` with one line. Such a body has an unknown key, a repeated key, a malformed key, or a `[*]` segment. The answer lists no other bad field. The code does not change (ADR-0138).
- The documents give one unit for a string length. A `STRING(n)` counts characters, and a `WSTRING(n)` counts UTF-16 code units. The code already used these units (ADR-0137).
- The documents record that `STRING(n)` and `WSTRING(n)` on `CodesysIec` and `TwinCat3` stay at the length 1 to 255. They also give `LTOD` the range `0` to `86_399_999_999_999` ns and every `STRING` and `WSTRING` the width `B`. The code does not change (ADR-0141, ADR-0139).
- The documents record that the login throttle has no per-login limit over all addresses. The alert `failed_logins` is the control (ADR-0150). The behavior does not change.
- The top directory of `/wal` gets the mode `0711` (ADR-0151).
- **BREAKING** Step 5 of the upgrade procedure in `reliability.md` §7.10 gets command 4: `docker compose exec walarchive basebackup-once`. The operator reads `/wal/base-backup.result` after command 4 of step 23 in the section "Upgrade" of `docs/ops/runbook.md` and continues only on `passed` (ADR-0151). In the first upgrade, the alerts `restore_test` and `base_backup` can be active from step 18 until step 23 of that runbook section ends. These steps are steps 4 and 5 of `reliability.md` §7.10. The alerts are transient (ADR-0151 (n)).
- The scan of the backup directory has a time limit. A scan that waits longer than `health.disk_check_interval` is a read fault (ADR-0151).
- The CI job `test` runs the step "Check the production refusal of insecure cookies" (`bash deploy/ci/rust-tests.sh secure`) after "Run tests". The job `compose` no longer runs this step (ADR-0062 (b), ADR-0127).
- ADR-0161 states the bound of the stalled reads of a path. A path holds at most one stalled call for each pair of a job and an adapter. The behavior does not change.
- `PlantErrors` and `CheckResultFault` have a `code()` method. The two variants of `CheckResultFault` have the codes `E-WEB-016` and `E-WEB-017` (ADR-0165).
- The `WARN` line of the job `alerts` for a result-file fault has the field `error_code` (ADR-0165).
- `reliability.md` names `from_stored` as the second constructor of the stored parsers (ADR-0166).
- The audit guard function keeps `search_path = pg_catalog, pg_temp`, a named exception to ADR-0098 (ADR-0167).
- `data-model.md` names the read before the command transaction of `CreateUser`, `ResetPassword`, and `CreateRecipe` (ADR-0168).
- The exception table of `data-model.md` §1.1 lists `plc_type_member` and `draft_editor` (ADR-0168).
- `data-model.md` §1.3 says that `TypedLogin` refuses a control character and that the database checks only the length (ADR-0168).
- The service `db` keeps its four secret mounts. ADR-0170 records the accepted risk of clear-text secrets in `db`.
- With `session.secure=false` in a `dev` build, no cookie has `Secure`. The session and pre-session cookies also drop the `__Host-` prefix (ADR-0171).
- The stall mark of `read_with_limit` covers a call whose caller waits to the limit. The operator needs no step for a dropped call (ADR-0172).
- The guard tests of `deploy/ci/` read more shell forms and lossless argument records of the Docker stubs. They keep `app` and `backup` without a container in the restore windows (ADR-0175).
- The guard tests of `deploy/ci/` keep `app`, `backup`, and `walarchive` without a container in the windows of ADR-0176.
- The CI job `Coverage` installs `cargo-llvm-cov@0.9.1` in place of 0.6.24. This version reads the test binaries of Rust 1.100.0 (ADR-0196).
- The documents record that `DATE` on the S7 platforms keeps its end although TIA V21 allows dates up to 2169-06-06 (ADR-0184). The code does not change.
- The documents record that the `DTL` range equals the Siemens range (ADR-0188). They also record that the transfer client writes each `STRING` or `CHAR` character as one byte of ISO 8859-1 (ADR-0181). The code does not change.
- ADR-0190 records the scope of ADR-0172 (q). After a failed write of `login_failed`, `login_rejected_inactive`, or `login_throttled`, the request still gives its refusal or its throttle answer. The event `csrf_rejected` keeps ADR-0035 (t).
- The operation rows of `domain-model.md` and `data-model.md` follow the shipped code. ADR-0192 states that input parsing runs before the transaction and the checks of the locked state run under the lock (ADR-0191 to ADR-0194). The code does not change.

### Fixed

- A value with `U+0000` in a `CHAR`, `WCHAR`, `STRING`, or `WSTRING` leaf gives `422 E-RCP-005` with a field line. Before, the write failed in PostgreSQL and the user got a storage error (ADR-0137).
- The JSON number parser reads a number as its exact decimal value. It now accepts a wider set of texts, for example `150e-29`, which it refused before. It refuses a value outside the range or the scale of its type (ADR-0120).
- A stored `S5TIME` or `LDATE` limit bound follows the count rules of a stored value. A message always shows a time bound as an IEC literal (ADR-0120).
- Two commands that need several derived types take their class-2 locks in the ascending order of the key values. This order closes a path to the deadlock `40P01` (ADR-0144).
- A database CHECK refuses an array row whose `dim_lower` or `dim_upper` starts at another subscript than 1. This is the PostgreSQL subscript, not the IEC bound. The application never writes such a row. Before, `dims_valid` passed such a row, and one shape could get two rows (ADR-0145).
- `UpdateParameterDefinition` checks a changed type before the unit lock and the first `plc_type` insert.
- `restore-test` and `basebackup-once` ignore `TERM`, `INT`, and `HUP` after the result decision. A late signal no longer gives a `passed` file with a failed exit code (ADR-0151).
- The added and the old-only parameters of the diff and the approval preview show the shown name (ADR-0152). The parameter form tags its English inputs with `lang="en"`. The submit buttons of the password form and the new user form get a fixed `id`. Then the focus stays on the button after an out-of-band swap (ADR-0041 (e)).
- The plant and recipe commands create identifiers with `random_uuid`. A missing source of random bytes gives `E-WEB-011` and no panic.
- The user list uses the shared pager links. A page number that is not canonical, such as `01` or `+2`, gives `422 E-WEB-008`.
- The UDT form checks both inputs of a member row. It shows one line for each input that is empty or bad.
- The accept loop writes no `ERROR` line for a panic of a connection task. The panic hook logs and counts the panic (ADR-0058 (f)).
- `create-admin` checks the byte limit before it decodes UTF-8. An input over the limit that ends inside a UTF-8 character gives "too long".
- A redirect refuses a site path that holds an ASCII control character, such as a tab. It answers `E-WEB-010`.
- `deploy/db/initdb/01-roles.sh` refuses a secret file that holds a NUL byte.
- `recipe-server` refuses a secret file that holds a NUL byte, as `01-roles.sh` does (ADR-0031).
- An HTMX request whose read fails after a committed change gets `200` and a notice to reload the page (ADR-0163). A request without HTMX gets `303` to the page of the changed object (ADR-0163).
- The route `/approved` picks the approved version again when a concurrent approval retires the first pick. A second pick without an approved version gives `404 E-EXP-001` (ADR-0164).
- The create form of a user drops a second submit while the first one runs. A repeated click no longer gives a duplicate-login refusal (ADR-0172).
- A login, password change, user unlock, or Basic check writes its security event even when the client closes the connection (ADR-0172). At a stop, the server drains these tasks before it closes the pools (ADR-0172).
- When T2 of a login or of a Basic check refuses, the detached task writes the security event. A dropped request no longer loses that event (ADR-0173).
- An error of a detached task that no request receives gives one `WARN` line with `error_code`, `chain`, and `request_id` (ADR-0173).
- After the drain at a stop, a new login, password change, user unlock, or Basic check gets `E-WEB-009` at once (ADR-0173).
- The `rust-cache` steps of CI save the cache only on `main`.
- A restore into production and a recovery from the WAL archive now delete the containers of `app` and `backup`. A restart of Docker or of the host then cannot start them on the old volume (ADR-0175).
- The second pick of `/approved` on a route with `{code}` applies the machine filter (ADR-0109 (h), (j)). When a new machine reuses the code, a recipe of the archived machine gives `404 E-WEB-005`. Before, the second pick could export the recipe of an archived machine.
- The major upgrade deletes the container of `app`. The recovery from the WAL archive deletes the container of `walarchive`. The rollback deletes the container of `backup`. A reboot of the host in these windows cannot restart an old container (ADR-0176).
- On a version page after the last page, the save of the opened page form sent no request. The link "Add a parameter" now opens the page form in `#content`, and a save gives `303` to the version page (ADR-0160).
- Enter in the UDT form no longer adds a member row. The button "Create type" is now the first submit button (ADR-0037 (h)).
- The unit form has no parent select. It keeps the parent of its link in a hidden field and shows it as text. Before, a changed parent kept the first heading, and the save gave `E-PLT-004`.
- The answer of a save no longer deletes text that the user typed after the send. The form stays read-only while its request runs (ADR-0158).
- A network error or a timeout shows `E-WEB-015` in `#error-panel`. The text says that the result is not known. Before, the page showed nothing (ADR-0158).

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- When a struct holds a `BOOL` array with three dimensions, the type page shows a guess for the offsets of the later members (ADR-0147, ADR-0187).
- A write or an approval refuses a parameter with an address on an S7 platform whose type holds a `BOOL` array with three dimensions. It gives `E-RCP-058` until a TIA Portal measurement decides the layout. A stored parameter of this kind stays and gives `loadable` false (ADR-0187).
- The row A03 of the S7 layout reference table stays `Unverified`. It is a `BOOL` array with three dimensions. Rule S-AR4 of the Siemens documentation has two readings, and only a TIA Portal measurement can decide (ADR-0017, ADR-0147, ADR-0187, Q10).
- The migration check passes some statements, for example `REINDEX`, `ALTER TABLE ... ATTACH PARTITION`, and `EXECUTE format(...)`. ADR-0136 lists these residual risks. The review of a migration checks them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- A client that times out after the commit of a user creation or of a password reset gets no one-time password (ADR-0172 (a)). The Administrator runs `ResetPassword` for that user to get a new one (ADR-0172 (b)).
- The file `plc_credential_key` has no rotation (section "Create the secret files" of `docs/ops/runbook.md`). A lost key makes every stored PLC password unreadable. A user enters each password again (ADR-0154).
- The tag of the backup manifest does not stop an online writer of the backup disk. The previous image of the first release with the tag ignores the tag file. The runbook section "Known gaps" lists both limits (ADR-0174 (b), (aj)).
- ADR-0195 leaves some sites with their old codes for a stored part that breaks the earlier rule set. `CreateVersion` and `ApproveVersion` keep `E-RCP-020`. Some commands and queries give `E-PLT-013` for two kept type rows with one identifier.
- No CI job ran the in-place upgrade from 0.7.1 (ADR-0197).
- The GitHub releases up to `v0.7.1` hold no SHA-256 and no image ID. The step "Load the images" in `docs/ops/runbook.md` therefore stops before `docker load` for their image files. This blocks a reload of the 0.7.1 images, for example on the path of an older installation through 0.7.1 or for a rollback image. A later change adds a source for these values.
- The `plant-model` requirement "Copy of the data block number in the connection record" keeps the scenario "The previous release saves a new data block number". No release shipped that client. A later OpenSpec change fixes it (ADR-0197).
- The section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md) has the full list of the operations gaps.

## [0.7.1] - 2026-11-06

### Added

- A test checks that the login routes stay outside the password gate of `must_change_password` (ADR-0134).

### Changed

- CI checks the OpenSpec specs with the STE lint (job `ste-lint`, ADR-0135).
- The documents record that `GET /login` and `POST /login` do not authenticate the session and stay outside the password gate (ADR-0134). The behavior does not change.
- The CI check of the migrations rejects 14 more forms that rewrite, scan, or lock an existing table (ADR-0136).

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- The tests with `#[cfg(unix)]` and the shell-based tests of `deploy/ci` ran only in CI on Linux, not on the Windows development host.
- The composite rows of the S7 layout reference table stay unverified until a TIA Portal export is available (ADR-0017, Q10).
- The migration check passes some statements, for example `REINDEX`, `ALTER TABLE ... ATTACH PARTITION`, and `EXECUTE format(...)`. ADR-0136 lists these residual risks. The review of a migration checks them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- The operations gaps are in the section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md). This file does not repeat them.

## [0.7.0] - 2026-11-06

### Added

- `DATE` on `S7_1200` and `S7_1500` ends at 2168-12-31 (ADR-0114).
- A parameter range can be narrower than the vendor range (ADR-0115).
- An S7 address has an end byte, and an S7-300 has a limit for the data block number (ADR-0116).
- `REAL` allows at most 7 significant digits, and `LREAL` allows at most 15 (ADR-0117).
- A stored value that breaks a newer rule shows a field line (ADR-0118).
- The `loadable` flag is `false` when a value, a limit, or an S7 address breaks a current rule (ADR-0119).
- The snapshot check of `CreateVersion` uses the earlier rule set for stored data that a command does not write (ADR-0120).
- The parameter table reads the value of each row, also of an array row and a struct row, and shows its field lines (ADR-0121).
- `E-RCP-055` reports a number with too many significant digits for its type.
- `E-RCP-056` reports an S7 address whose data ends after byte 65535 of the data block.
- `E-RCP-057` reports a data block above 16000, which an S7-300 controller does not have.
- Tests compare `S7Layout` with a reference table. The composite rows of the table stay unverified until a TIA Portal export is available (ADR-0017, Q10).
- More layout tests cover `WSTRING(n)`, an `ARRAY OF BOOL` with more than one dimension, an array of an array, and an odd `STRING(n)` before a `BYTE`.
- Golden export tests cover each primitive type and its limit on `S7_300`, `S7_1200`, and `S7_1500`.
- Storage tests write the 64-bit extremes and read them back through both value decoders and the limit columns.
- CI rejects a migration that rewrites a table or scans it under an exclusive lock (ADR-0127).
- The grant test compares the rights of `PUBLIC` with `grants.expected` (ADR-0127).
- CI adds the job `load`, the pull-request job `ci-scripts`, and a smoke suite on the Compose stack (ADR-0128).
- CI checks the OpenSpec specs with `openspec validate --all --strict` in the job `openspec`.
- CI fails on a dependency that the column "Forbidden" of `overview.md` section 5 names. The job `deny` runs `deploy/ci/dependency_rule.py`.

### Changed

- The read check of the parameter table runs under `timeout.validation` and can give `503 E-WEB-009` (ADR-0122).
- The check of an `Approved` version on the version page shares `export.permits` with the export and runs under `timeout.export` (ADR-0122).
- The coverage gate counts production lines only. It fails on an inline test module in `src/` (ADR-0127).
- The route matrix tests assert the common headers of each cell (ADR-0127).
- The log line of `E-WEB-009` has the field `stage`, for example `validation` or `export` (ADR-0129).
- The workspace lint `unsafe_code = "forbid"` also covers the build script of `recipe-db`.

### Fixed

- The init script does not log a statement that carries a role password (ADR-0123). A data volume created before this release can hold a role password in the log of db: run the check in `docs/ops/runbook.md` once after the upgrade.
- A connection returns to the pool with no open transaction (ADR-0124).
- An accept loop that ends early stops the server with exit code 70 (ADR-0125).
- The parameter table and the row of a new parameter show the translation for the UI language (ADR-0012). Without it, they show the English name with the marker `(en)` and `lang="en"` (ADR-0126).
- A committed unlock stays a success when the write of the security event `unlock` fails. The handler writes one `WARN` line (ADR-0130).
- The own password form (`/me/password`) shows a line under each bad field. The login form keeps one line per answer (ADR-0132).
- One disk measurement waits at most `health.disk_check_interval`. A stalled path gives `Unreadable` and starts no second reader (ADR-0133).
- The deletes of many rows lock their rows in `id` order. These deletes cover expired sessions, old login attempts, the attempts of one login, and all sessions of one user.
- `POST /logout` reads its form before it ends the session. A JSON body gives `422 E-WEB-008`.
- The `pl` and `en` bundles hold the text of `E-AUD-003`.
- `compose.build.yaml` gives the service `pitr-volume` its build section.
- The migration check accepts `ON CONFLICT ... DO NOTHING` and `DO UPDATE` in a function body.

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- The tests with `#[cfg(unix)]` and the shell-based tests of `deploy/ci` ran only in CI on Linux, not on the Windows development host.
- The composite rows of the S7 layout reference table stay unverified until a TIA Portal export is available (ADR-0017, Q10).
- The migration check passes some rewrite forms, for example `ADD COLUMN ... GENERATED ALWAYS AS ... STORED` and `ADD CONSTRAINT` without `NOT VALID` (ADR-0127).
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- The operations gaps are in the section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md). This file does not repeat them.

## [0.6.0] - 2026-11-03

### Added

- The user page updates its facts and its actions after each command. The password reset sits in a danger disclosure with a warning (ADR-0110).
- A page header repeats the link to its parent page. The heading of a parameter page names the version and the recipe.
- The type usage page links each row to the recipe, the version, and the parameter.
- A live machine page links to the recipes of the machine.
- A link after the leaf grid goes to the save button or the add button.
- The user list has a pager with the previous page, the next page, and the page number.
- A filtered recipe list without a match shows a link that clears the filter.
- A translated text carries its `lang` attribute.
- The login page puts the focus on the login field.
- Long text fields use a multi-line text field (ADR-0112).
- In read-only mode, a form page shows a notice that names the blocked change (ADR-0113).

### Changed

- Each danger notice on one page has its own id (ADR-0110).
- The Polish UI uses "Wersja robocza" for a draft and "Tag" for a tag.
- The parameter table names its unit column "Machine unit". An empty text value shows "Empty text".
- The type list shows "Superseded" for an older revision.
- The user forms use the shared select field for the role.
- The project deletes unused CSS rules.
- Deleting one translation keeps the other translation rows (ADR-0111).
- Read-only pages hide the controls of blocked changes (ADR-0113).

### Fixed

- Saving the definition shows the new English base text above the translations (ADR-0111).

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- Seven tests with `#[cfg(unix)]` passed only in CI on Linux, not on the Windows development host. The section "Known gaps" of release 0.3.0 names them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- The operations gaps are in the section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md). This file does not repeat them.

## [0.5.0] - 2026-11-02

### Added

- The role `ExportClient` is a technical account. It holds `VersionExport` only and cannot log in to the UI (ADR-0109).
- The new export routes accept only HTTP Basic authentication of an active `ExportClient` account (ADR-0109).
- The route `GET /export/v1/machines/{code}/recipes` lists the recipes of a machine with an Approved version and their `content_sha256` (ADR-0109).
- The route `GET /export/v1/machines/{code}/recipes/{ref}/approved` returns the v1 export document (ADR-0109).
- The route `GET /export/v2/machines/{code}/recipes/{ref}/approved/units/{path}` returns the v2 export document of one unit and its descendants, with `scope_sha256` (ADR-0109).
- An archived machine stays exportable on the new export routes (ADR-0109).
- The error codes `E-EXP-005`, `E-IDN-011`, and `E-WEB-012` are new (ADR-0109).

### Changed

- **BREAKING** for a v2 consumer only: the export document v2 adds `scope` and `scope_sha256`. The v1 document and the v1 routes do not change (ADR-0109).

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- Seven tests with `#[cfg(unix)]` passed only in CI on Linux, not on the Windows development host. The section "Known gaps" of release 0.3.0 names them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- No test with a real transfer client over HTTPS ran. The tests of the export routes use the HTTP test suite and the Compose stack of CI.
- The operations gaps are in the section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md). This file does not repeat them.

## [0.4.0] - 2026-11-02

### Added

- The parameter table of the version page gets the column Value. An elementary parameter shows its value, and a composite parameter shows a word from the bundles. A long text ends after a fixed count of characters (ADR-0108 (a)).
- The header of an Approved or a Retired version shows `content_sha256` (ADR-0108 (c)).
- The version page gets a compare form with two lists of version numbers. The form leads to the diff of the two versions. The new route `GET /recipes/{ref}/compare` answers `303` to the diff route of ADR-0050 (ADR-0108 (d), (e)).
- The success toast of each command that keeps the draft live names the new `row_version`. `SetParameterValue` and `ReplaceLimits` get a success toast (ADR-0108 (f)).
- The type page of a machine on an S7 platform shows the S7 layout of the type. The layout lists the offset of each member and the size of the type (ADR-0108 (g), (h)).

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- Seven tests with `#[cfg(unix)]` passed only in CI on Linux, not on the Windows development host. The section "Known gaps" of release 0.3.0 names them.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The English success toasts use the passive voice, for example "Parameter SPEED is saved." The project owner keeps this one style for all toasts.
- The operations gaps are in the section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md). This file does not repeat them.

## [0.3.0] - 2026-10-31

### Added

- The one-shot service `pitr-volume` fills a new volume from a base backup and `/wal`. It mounts `/wal` read-only and no secret (ADR-0106 (e), (f)).
- The default target is the end of the archive with the `.partial` file. An optional `--target-time` undoes a logical fault (ADR-0106 (a), (b)).
- A gate checks the end of the replay, the audit chain, a marker entry, the configuration files, and the roles (ADR-0106 (g)).
- New rows `pitr_volume.start_timeout` and `pitr_volume.stop_timeout` (ADR-0106 (n)).
- A CI job `pitr-recovery` proves the recovery point, the target time, and the recovery time (ADR-0106 (p)).
- The runbook sections for the recovery and the drill (ADR-0106 (o)). The section "Known gaps" loses two bullets.

### Changed

- `basebackup-once` writes `backup_end_time`. A target time never selects a base backup that ended after it (ADR-0106 (c)).
- The switch refuses a drill volume with the file `pitr-drill` (ADR-0106 (j), (o)).
- `pitr-check` and `pitr-volume` share one library (ADR-0106 (h)).
- The switch of a recovery compares the timeline too. The change log holds the timeline (ADR-0106 (j), (l)).
- The move of a new WAL line also takes the history files (ADR-0106 (k)).
- **BREAKING** The guard refuses a segment of another timeline in `/wal` (ADR-0106 (m)).
- The WAL check of ADR-0099 (a3) ignores the file `backup_end_time` of a base backup (ADR-0107).
- After this release, run `basebackup-once` once.

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- Seven tests with `#[cfg(unix)]` passed only in CI on Linux, not on the Windows development host. Two of them are in `crates/recipe-server/tests`: `sigterm_stops_a_started_server_with_code_0_and_the_stopped_line` and `temporary_directories_and_files_are_private_to_the_owner`.
- The other five are in `crates/recipe-server/src`: `a_link_with_the_name_of_a_manifest_is_not_a_set`, `a_directory_without_the_read_right_is_a_fault`, `free_space_of_the_temporary_directory_is_consistent`, `a_missing_path_is_unreadable`, and `the_text_of_an_unreadable_fault_names_no_path`.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The project owner accepted the other low-severity items as they are.
- The save toast of a parameter does not show the new row version. The new row version appears only in the hidden field `row_version` of the form.
- The version page has no picker for two free version numbers. It links only to the diff with the approved version and with the base version. Another pair needs a typed address of the diff route.
- The version page does not show the content hash. The export file holds the hash as `content_sha256`. The audit entry of an approval shows it in the state after.
- The type page does not show the S7 layout of a type.
- The operations gaps are in the section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md). This file does not repeat them.

## [0.2.0] - 2026-10-30

### Added

- The pgtools command `restore-volume` (ADR-0103). It restores a dump set into a new volume.
- The runbook sections "Restore into production" and "Switch back" (ADR-0103).
- The CI job `restore-switch`, which tests the volume switch (ADR-0103).

### Changed

- Upgrade notes for an existing installation of 0.1.0 (ADR-0103, ADR-0105). The section "Upgrade" of `docs/ops/runbook.md` gives the steps. The release holds no migration file, so the schema of `db` does not change.
  - Installation: unpack the directory `deploy/` of this release next to the old directory, and copy `.env` into it. Keep the old directory (ADR-0105 (e), (i)).
  - Name check: set `RECIPE_PGDATA_VOLUME` in `deploy/.env` to the volume of the running `db`, normally `recipe-editor_pgdata`. The check stops the upgrade in three cases (step 2 of the section "Upgrade", ADR-0105 (j)):
    1. `docker compose config` shows no `external: true` for `pgdata`.
    2. The name of `pgdata` differs from `RECIPE_PGDATA_VOLUME`.
    3. The name of `pgdata` differs from the output of `docker inspect` of `db`.
  - Restore test before the upgrade: run `docker compose run --rm --no-deps backup restore-test` with the previous tag. A `backup` container of 0.1.0 can restart in a loop (ADR-0105 (g)).
  - Step of the segment check: the new `walarchive` refuses to start when `/wal` holds segments and no file `/wal/.system-identifier`. Run the step in step 2 of the section "Upgrade", before `backup-premigrate` replaces `db` (ADR-0104). Run it in a new container of the previous image with `docker compose run --rm --no-deps -T --entrypoint sh walarchive`. Never use `docker compose exec` into the old `walarchive`. The step compares the identifier of `db` with the newest complete segment and writes the file once. Without a complete segment, it reads the newest `.partial` file (ADR-0105 (h)).
  - One replacement of `db`: `docker compose up -d backup-premigrate` replaces `db` once on the same volume. `app` loses its connections for the start time of `db` (ADR-0105 (k)).
  - Never run `docker compose down -v`.
  - Rule of the 0.1.0 `compose.yaml`: a rollback to 0.1.0 is safe only while `RECIPE_PGDATA_VOLUME` is `recipe-editor_pgdata` and no switch ran. The file `/wal/.system-identifier` stays, and the old scripts ignore it.
  - After a switch, never use the 0.1.0 `compose.yaml`. It starts `db` on the old cluster and serves old data without an error. After the delete of the old volume, it makes an empty cluster. The 0.1.0 `walarchive` has no guard and streams another system into `/wal`.
- The runbook sections "Rollback" and "Major upgrade" use the volume switch of ADR-0103 instead of a restore into `db`.
- The delete rule of ADR-0103 (t) replaces the rule to never delete `pgdata`.
- Each start of `db` or `app` on a data volume uses the `compose.yaml` and the tag that fit that volume (ADR-0105 (a)). The change log of the site keeps the tag of each volume that a switch leaves. The runbook sections "Restore into production", "Rollback", "Switch back", and "Major upgrade" follow this rule.

### Fixed

- The image `recipe-pgtools` creates the mount point `/run/pgpass` with the mode 1777 (ADR-0104). In 0.1.0, `walarchive` and `backup` can restart in a loop after a restart of the container. Each start then writes `mktemp: failed to create directory via template '/run/pgpass/run.XXXXXX': Permission denied`.
- `restore-volume` keeps the baselines of its checks in shell variables and not in `/run/pgpass`. It refuses a user other than uid 999 with the name `postgres` (ADR-0105 (q), (r)).
- The guard of the WAL archive keeps the error of libpq in the field `detail`. It runs `sync` before and after it publishes `/wal/.system-identifier` (ADR-0105 (s), (t)).
- `write_hba_conf` publishes `pg_hba.conf` only after a complete write (ADR-0105 (u)).

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- Seven tests with `#[cfg(unix)]` passed only in CI on Linux, not on the Windows development host. Two of them are in `crates/recipe-server/tests`: `sigterm_stops_a_started_server_with_code_0_and_the_stopped_line` and `temporary_directories_and_files_are_private_to_the_owner`.
- The other five are in `crates/recipe-server/src`: `a_link_with_the_name_of_a_manifest_is_not_a_set`, `a_directory_without_the_read_right_is_a_fault`, `free_space_of_the_temporary_directory_is_consistent`, `a_missing_path_is_unreadable`, and `the_text_of_an_unreadable_fault_names_no_path`.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The project owner accepted the other low-severity items as they are.
- The save toast of a parameter does not show the new row version. The new row version appears only in the hidden field `row_version` of the form.
- The version page has no picker for two free version numbers. It links only to the diff with the approved version and with the base version. Another pair needs a typed address of the diff route.
- The version page does not show the content hash. The export file holds the hash as `content_sha256`. The audit entry of an approval shows it in the state after.
- The type page does not show the S7 layout of a type.
- The operations gaps are in the section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md). This file does not repeat them.

## [0.1.0] - 2026-10-26

### Added

- Cargo workspace with the six crates of `overview.md` section 5. Each crate began as a skeleton without application code.
- Workspace lints of `reliability.md` section 2.1 and the release profile of section 2.4.
- `deny.toml` with six bans from the dependency rule of `overview.md` section 5, a license allow list, and advisory checks.
- CI workflow for format, clippy, tests, documentation, `cargo deny`, coverage, and the STE lint.
- `tools/coverage-gate.py`, which applies the coverage target of 80 % lines to each crate.
- A test in `recipe-server` that ran the skeleton `main`.
- Nightly `cargo audit` workflow.
- ADR-0023 for the scope and the location of the STE lint.
- `tools/ste-lint/`, a copy of the script `ste-lint.py` under the MIT license.
- The file `LICENSE` with the MIT license for the project.
- ADR-0024 with the codes `E-PLT-021 DuplicateMemberName` and `E-RCP-054 S7AddressWidthMismatch`.
- ADR-0025 for the parse reasons of value objects without an own error code.
- ADR-0026 with the platform ranges of `DATE` and `DATE_AND_TIME`.
- The Plant Model types of `recipe-domain`: value objects, `Machine`, `PlcType`, `TypeTree`, `S7Layout`, `IecLiteral`, `PlantError`, and the error code registry.
- ADR-0027 for the error lists `RecipeErrors` and the error `DraftError` of a draft command.
- ADR-0028 for the version header, the approval token, the load of a draft, and the value and text clarifications.
- The Recipe Management types of `recipe-domain`: `Recipe`, the version state machine, `Draft`, `ParameterValue`, and `ProcessLimit`. Also the S7 checks, the snapshot check, the rebind mapping, and `RecipeError`.
- ADR-0029 for the ownership of the approval token, the audit row images, the scope of the export timeout, and clarifications of the application layer.
- The application layer of `recipe-app`: the ports, the permission check, the audit entries, and the in-memory adapters. Also the Plant Model commands, the Recipe Management commands, `EnsureDerivedType`, and `ExportVersion`.
- The modules `audit` and `export` of `recipe-domain`, and `Permission` and `Role`.
- ADR-0030 for the guard of a version status write.
- ADR-0031 for the configuration of the migrator and the secret files of the roles.
- ADR-0032, which closes the databases `postgres` and `template1` to `PUBLIC`.
- ADR-0033 for the options of the globals dump of the backup.
- ADR-0034, which hardens the audit objects with an event trigger and a qualified operator.
- The migrations `0001_schema.sql` to `0004_seed_plc_types.sql` and the script `deploy/db/initdb/01-roles.sh`.
- The `sqlx` adapters of `recipe-db`, the map of database errors, the connection pool, and the migrator.
- The subcommand `recipe-server migrate`.
- ADR-0035 for the identity commands, the sessions, the login throttle, and the guard of security events.
- The Identity and Access commands and queries of `recipe-app`, the Argon2id hasher behind a semaphore, and their `sqlx` adapters.
- The migration `0005_security_event_guard.sql`, which narrows the insert grant of `security_event` and adds a guard trigger.
- The request pipeline of `recipe-web` with the security headers, the CSRF checks, and the session reload. Also unstyled pages for the routes of `api.md` sections 2.1 and 2.8 in `pl` and `en`.
- The local breached-password list from SecLists and the script `tools/breached-passwords/filter.py`.
- The subcommand `recipe-server create-admin`.
- ADR-0036 and `docs/architecture/design-system.md` for the design system, the typefaces, the icons, and the page layout. `overview.md` sections 7 and 9 and `api.md` sections 2.1, 4, 5.3, and 9 hold the decisions and the new Assumption A44. `docs/plan/ux-brief.md` is the non-normative input of step P3.1.
- The style sheet `static/app.css` with every token of `design-system.md`. Tests compare the tokens with the document and compute the contrast ratio of each pair.
- The typefaces Atkinson Hyperlegible Next and Mono as 8 WOFF2 files under `/static/fonts/`, with a SHA-256 test for each file. The OFL-1.1 license texts are in the same directory.
- The scripts `static/row-version.js` and `static/tree.js`, and one static route for the style sheet, each script, and each font file.
- One layout for every full page. It has a skip link, a top bar with the navigation, the language switch, and the logout button, and `main` with `#error-panel` and `#toast`.
- The askama components for icons, status badges, alerts, notices, form fields, tables, trees, toasts, and the empty state.
- The query `ListRecipes` of `recipe-app` and the skeleton page `GET /recipes` with the empty state.
- The type `FieldReason` of `recipe-web`. Field reasons, missing entities, password reasons, task stages, and operation names in error messages come from the bundles.
- ADR-0037 for the pages of machines, units, and UDT types. It records the whole unit tree, the forms with `hx-boost`, and the member rows of the UDT form. It also records the form of a new revision and the second style sheet.
- The machine queries `ListMachines`, `GetMachine`, and `GetMachineForm` of `recipe-app`. Each query checks the permission in its first statement.
- The unit queries `GetUnitTree`, `GetUnitForm`, and `GetUnit` of `recipe-app`.
- The Plant Model queries `ListTypes`, `GetTypeTree`, `GetUdtForm`, and `GetTypeUsage` of `recipe-app`.
- The port reads `list_machines` and `type_usage` with an in-memory adapter and a `sqlx` adapter. The settings `page.machines` and `page.type_usage` set the page sizes.
- The pages of `api.md` section 2.2 in `pl` and `en`. They show the machine list, the machine form, and the machine page. They also show the unit tree, the unit form, and the unit page.
- The pages of `api.md` section 2.3 in `pl` and `en`: the type list, the UDT form with member rows, the type tree, and the usage page.
- The style sheet `static/components.css`. It holds the rules of the select, the checkbox, the datalist, the member row, and the pager. It also holds the rules of the tree rows, the archived badge, and the danger disclosure.
- The example `examples/dev_server.rs` of `recipe-web`. It serves the pages on `127.0.0.1` with the in-memory adapters for a test in a browser.
- ADR-0038 for a struct cycle across revisions. `DefineUdt` refuses a struct whose type tree holds a struct with the same name.
- The messages of the Plant Model error codes in `pl` and `en`.
- ADR-0039 for the form of a parameter value and the leaf grid. ADR-0040 for the POST routes of translations and removals. ADR-0041 for the error lists of a form.
- ADR-0042 for the snapshot reads of draft queries. ADR-0043 for the pages of the recipe editor.
- The read port `RecipeReads` with an in-memory adapter and a `sqlx` adapter. `Isolation::RepeatableRead` opens a `REPEATABLE READ READ ONLY` transaction.
- The recipe queries `ListRecipes`, `ListDeletedRecipes`, `GetRecipe`, `GetRecipeForm`, `ListVersions`, `GetVersionForm`, and `GetVersion` of `recipe-app`.
- The parameter queries `ListParameters`, `GetParameter`, `GetLimits`, `GetTranslations`, and `GetParameterForm`. `GetParameterForm` shows the tree of a type without a write.
- The settings `page.recipes`, `page.versions`, `page.parameters`, `form.array_chunk`, and `i18n.translation_langs`.
- `LeafTexts`, `ParameterValue::from_texts`, and `ParameterValue::texts` in `recipe-domain`. A value travels as one text per leaf.
- The type `Expected` for the expected form of a value, and `MemberValue` for the new members of a rebind.
- `rebind_new_leaves` in `recipe-domain`. The rebind form and the command use the same rule for the new member leaves.
- The pages of `api.md` section 2.4 in `pl` and `en`: the recipe list with search and filters, the recipe form, the recipe page, and the rename.
- The pages of `api.md` section 2.5: the version list, the version form, and the version page with the parameter table and the unit links.
- The pages of `api.md` section 2.6: the parameter form with the leaf grid, the parameter page, the value, the limits, the translations, and the removals.
- The list of outdated parameters and the rebind form on the version page.
- The error list of a form. `#error-panel` shows at most 20 lines, and the form comes back with a line under each bad input.
- The conflict answer shows the `row_version` of the server, the login of the last editor, and the time of the last change.
- A body limit for each route group. A parameter value can have 4 MiB, and a translation 64 KiB.
- ADR-0048 for a browser regression suite with Playwright Test in `e2e/`. The regression suite runs on the dev server in CI, and the smoke suite runs on the Compose stack.
- ADR-0049 for the approval preview and the lifecycle actions. ADR-0050 for the diff of two versions. ADR-0051 for the audit, history, and security event views.
- `breaks_separation_of_duties` and `Draft::check_approver` in `recipe-domain`. The approval preview and `Recipe::approve` use one rule for the separation of duties (I16).
- The module `recipe/diff` of `recipe-domain` with the pure function `diff_pairs`. It compares the definition, the value per leaf, the limit rows, and the translations of each parameter by `ParameterKey`.
- The read port `DiffReads` with an in-memory adapter and a `sqlx` adapter. It gives the change flags, the counts, and the pairs of the parameters of one page.
- The query `GetApprovalPreview` of `recipe-app`. It runs the checks of the approval without a write. Its blockers equal the errors of `ApproveVersion` on the same state.
- The query `DiffVersions` of `recipe-app`. One page holds at most `page.diff` parameters over all its sections.
- `GetApprovalPreview` and `DiffVersions` read in one `Isolation::RepeatableRead` transaction. Each query takes a `diff.permits` permit before the transaction and holds it to the end of the render.
- `TimeoutStage::Diff` and `TaskStage::Diff` in `recipe-app`. A diff that exceeds `timeout.validation` gives `503 E-WEB-009`.
- The read port `AuditReads` with an in-memory adapter and a `sqlx` adapter. Each list has the cursor `before`, the filters, and the scope of A20.
- The audit queries `ListAuditEntries`, `GetAuditEntry`, `GetRecipeHistory`, and `ListSecurityEvents` of `recipe-app`. Each query checks the permission in its first statement.
- The day type `UtcDay` of `recipe-app` for the filters `from` and `to`. Both days are inside the range.
- The settings `page.audit`, `page.history`, `page.security_events`, `page.diff`, `diff.leaf_rows`, and `diff.permits`.
- The resource files `i18n/en-approval.ftl` and `i18n/pl-approval.ftl` with the texts of the new pages. Each bundle loads two resource files.
- The askama macros `danger_versioned` and `cursor_pager`, and the icons `diff-limit`, `diff-changed`, `diff-added`, and `diff-removed`.
- The rules of the diff tables, the limits frame, and `pre.json` in `static/components.css` (`design-system.md` sections 10.13 and 10.14).
- The approval preview of `api.md` section 2.5 in `pl` and `en`. It shows the diff to the current Approved version with the limits first, the outdated parameters, and the blockers.
- The approve, retire, and discard actions on the version page. The retire and the discard forms stand in danger disclosures. A success of the approval or the retirement sets `HX-Push-Url`.
- The delete form of the recipe page in a danger disclosure, and a restore form in each deleted row of `/recipes?show_deleted=1`.
- The diff page `GET /recipes/{ref}/versions/{n}/diff/{m}` in `pl` and `en`. It groups the changes by kind, with the limits first, and has pages for each section.
- The pages of `api.md` section 2.9 in `pl` and `en`. They show the recipe history, the audit list with filters, the audit entry with formatted JSON, and the security events.
- A scenario test of `recipe-db` on PostgreSQL: create, edit, approve, version 2, approve, retire. It checks one transaction per command, `content_sha256`, and the hash chain.
- ADR-0052 for the export link on the version page. It has the rules for the link, the notice of a `Retired` version, and the roles that see them.
- ADR-0053 for the error answers of the export routes. Each error answer is a JSON object with its `message` in the UI language. `E-WEB-004` and `E-IDN-007` keep their redirects.
- ADR-0054, which allows only `GET` on the export routes.
- ADR-0055 for the navigation guard of the export routes.
- The schema file `crates/recipe-export/schema/export-v1.schema.json` (draft 2020-12, closed on each object with fixed fields). Its tests use the dev-dependency `jsonschema` 0.60.0.
- `write_document`, `file_name`, and `error_body` of `recipe-export`. Golden documents hold the example of `api.md` section 6.2 and a `Retired` version.
- `DocumentFacts`, `ExportStatus`, `SCHEMA_VERSION`, `utc_text`, `OrderedValue`, and the read-only accessors of `HashedBody` and its entries in `recipe-domain`. A type reference in these entries is a domain type, not text.
- ADR-0056 and the setting `export.permits` (2), which bounds the exports that run at the same time. A wait past `timeout.export` gives `503 E-WEB-009`.
- The port `DocumentWriter` of `recipe-app` and its in-memory double `BodyWriter`.
- The messages of `E-EXP-001` to `E-EXP-003` in `pl` and `en`.
- The routes `GET /export/v1/recipes/{ref}/approved` and `GET /export/v1/recipes/{ref}/versions/{n}` of `api.md` section 2.7. Each success sets the file headers. Each error with a code gives the answer of ADR-0053.
- The navigation guard of ADR-0055 on both export routes. It refuses a `Sec-Fetch-Site` other than `same-origin` or `none`, and `HX-Request: true`. The answer is `403 E-WEB-007` as JSON, with one `csrf_rejected` event.
- The export link and the notice of a `Retired` version on the version page (ADR-0052), with the texts in `pl` and `en`.
- The how-to guide `docs/user/check-export-document.md`.
- The PostgreSQL tests of the export: a changed value under the stored hash, a retirement, and a writer error.
- ADR-0057 for the two panic containment layers. ADR-0058 for the serving loop and the request timeouts. ADR-0059 for the health probe, the readiness rule, and the health router.
- ADR-0060 for the supervised jobs, their ports, and the library target of `recipe-server`. ADR-0061 for the start order of `serve`. ADR-0062 for the 18 configuration keys of `serve` and the secret files.
- ADR-0063 for the webhook of the alerts. ADR-0064 for the images. ADR-0065 for the TLS of the proxy, the networks `edge` and `egress`, and the default trusted proxy.
- ADR-0066 for the backup disks, the file sets, and the schedule. ADR-0067 for the restore test. ADR-0068 for the WAL archive and the base backups. ADR-0069 for the hardening of the database access.
- ADR-0070 for the container limits, the networks, the healthchecks, and the stack test. ADR-0071 for the read-only banner. ADR-0072, which keeps the export routes outside the request timeout.
- ADR-0073 for the read faults of the jobs and the audit chain alert. ADR-0074 for the names of the files on the backup disks. ADR-0075 for the names of the alert conditions.
- ADR-0076 for the name list of the restore test. ADR-0077 for the marker entry of the recovery check, the WAL cutoff, and the scratch constants. ADR-0078 for the trigger state and the refused kinds of the restore test.
- ADR-0079 for the row of the startup settings comparison. ADR-0080 for a blank `RUST_LOG` and the exit text of `main`. ADR-0081 for the CPU limit of the recovery check.
- ADR-0082 for the upgrade and the rollback of `app` without its dependencies. ADR-0083 for the image of `backup` and `walarchive` in the upgrade and the rollback. ADR-0084 for the code of a generated column in the restore of `pre-data`.
- ADR-0085 for the pause after an accept fault. ADR-0086 for the bounds and the anchor of the audit chain check. ADR-0087 for the drain of the internal listener.
- ADR-0088 for the run interface of the jobs and the cut count. ADR-0089 for the errors of the jobs, the first run of `disk_check`, and the stop line. ADR-0090 for a `NULL` `sent_lsn` and a pool close that reaches its limit.
- ADR-0091 for the readiness cache of the health router. ADR-0092 for the panic isolation of one webhook call. ADR-0093 for the stored times and the counter totals of the job `alerts`. ADR-0094 for the trigger of the CI stack test.
- The subcommand `recipe-server healthcheck` (ADR-0059). It sends `GET /readyz` to the internal listener with `std` only. It exits with code 0 only for the status 200.
- The subcommand `recipe-server serve` (ADR-0061). It checks the configuration and both key files before it opens a listener. It also measures the free space on `pgdata` and compares the settings.
- `serve` opens the internal listener before the public listener. A watchdog thread probes `/healthz` and ends the process with exit code 70 after `watchdog.failures` failed probes in `watchdog.window`.
- On `SIGTERM`, `serve` drains the connections and the jobs, closes the pools, stops the internal listener, and stops the runtime. During the drain, `/healthz` returns `ok` and `/readyz` returns `not ready`.
- The stop of `serve` writes one `WARN` line with the counts of the cut connections and jobs only when a count is above 0. A pool close that reaches its limit writes one `WARN` line, and the exit code stays 0 (ADR-0087 to ADR-0090).
- The accept loop of `recipe-server` on `hyper`. It closes a connection that sends no request headers within `http.body_read_timeout`. It pauses for `http.accept_error_pause` after an accept fault (ADR-0058, ADR-0085).
- The request timeout of 30 s. A slow request gives `503 E-WEB-009`, and a body that stops gives the same code. The export routes under `/export/v1/` keep their own limits (ADR-0072).
- The health router in `recipe-web` with `/healthz` and `/readyz` on the internal port. `/readyz` caches its result for 5 s and stays ready on a database with a newer migration (ADR-0059, ADR-0091).
- The adapters `ReadinessProbe` and `Database::close` in `recipe-db`. The readiness rule refuses a missing migration, a changed checksum, and a failed migration row.
- `init_logging` in `recipe-server` with `EnvFilter` and the span list. It writes one JSON object per line. A `RUST_LOG` without a directive gives the default filter. A bad `RUST_LOG` stops the start with one `ERROR` line (ADR-0080).
- The panic hook of `recipe-server`. It writes one JSON `ERROR` line with the `request_id` and the field `job`, and it counts the panic.
- The inner and the backstop `CatchPanicLayer` of `recipe-web`. A panic in a request gives `E-WEB-010`. The backstop answers with a plain text `500` and the header `X-Request-Id` (ADR-0057).
- The ports `MaintenanceStore`, `AuditChainReads`, `OperationsReads`, `ReadinessProbe`, `DiskSpace`, `BackupDirectory`, `AlertWebhook`, and `ReadOnlySwitch` in `recipe-app`, with in-memory adapters. `SettingRepository` joins `Transaction`.
- The six supervised jobs `cleanup`, `disk_check`, `audit_chain_check`, `heartbeat`, `clock_check`, and `alerts`. Each job has the method `run_once(request_id, kind)`.
- The supervisor, the schedules, and the span `job` in `recipe-server`. The supervisor aborts the open job iterations after the drain deadline.
- The job `audit_chain_check`. A break writes the security event `audit_chain_broken` and gives `E-AUD-002` as `AppError::Audit`. `AuditError` joins `AppError` (ADR-0086, ADR-0089).
- The job `alerts`. It writes one `WARN` line with the field `alert` for each active condition, with the names of ADR-0075. The condition `low_disk` has the field `volume`.
- The webhook adapter of `recipe-server`. It sends one HTTPS `POST` for each active condition, and it reads the URL only from the secret file `alerts_webhook_url`. A failed call writes one `WARN` line without the URL (ADR-0063, ADR-0092).
- `AppContext::with_counters` and the counter of `E-EXP-002` in the export flow. The job `alerts` raises one alert when an export returned `E-EXP-002` since its last run.
- The module `setting` of `recipe-domain` with `SettingKey`, `SettingValue`, and `SettingId`. It also holds the fingerprint of the webhook URL. The change also adds `AuditTarget::app_setting` and the constructor `SecurityEvent::audit_chain_broken`.
- The internal operation `CompareSettings`. At the start, it compares each configuration key with `app_setting` in one transaction. It writes one `SettingChanged` entry with `actor = None` for each changed value, also in read-only mode (ADR-0079).
- The adapters of `SettingRepository` and `MaintenanceStore` in `recipe-db`, and the adapter of `AuditChainReads` with the SQL of `data-model.md` section 4.9.
- The 18 operator keys of `serve`, the check of the key files, and the webhook file. A refusal names the key and never its value (ADR-0062, ADR-0063).
- The adapters `DiskSpace` (with `rustix`), `BackupDirectory`, and the clock in `recipe-server`. The job `disk_check` turns read-only mode on below 5 % free space and on a failed measurement (ADR-0073).
- The read-only banner in the layout, with the key `readonly-banner` in `pl` and `en`. It stands directly after `<main id="content">` and before `#error-panel` (ADR-0071).
- The migration `0006_operations.sql` with the index `security_event_occurred_at_idx` and the function `replication_state()`. `recipe_app` reads the replication state through that function and holds no `pg_read_all_stats`.
- `01-roles.sh` writes the whole `pg_hba.conf` of `data-model.md` section 5.1. `data-model.md` section 5.5 describes the operations objects.
- `recipe-server serve`, `migrate`, and `create-admin` refuse to start when a variable `PG*` exists. The connect options of `recipe-db` use no pgpass file and the TLS mode `disable`. `migrate` stops after 10 s without a connection (ADR-0069).
- The Compose stack in `deploy/compose.yaml` with seven services and the profile `pitr`. It has the networks `edge`, `egress`, and `backend`, and the last has `internal: true`. Each service drops every Linux capability.
- The files `deploy/compose.build.yaml`, `deploy/compose.dev.yaml`, and `deploy/.env.example`. The limits of each service come from the keys `container.*` of `reliability.md` section 7.11 (ADR-0070).
- `deploy/Dockerfile` and `.dockerignore` for the image of `recipe-server` on `distroless/static-debian13:nonroot` with the user 65532. Line-ending rules for the container files are in `.gitattributes` (ADR-0064).
- `deploy/Caddyfile` and `deploy/Caddyfile.dev` for the edge. Caddy handles TLS, redirects HTTP to HTTPS, and returns `404` for `/healthz*` and `/readyz*`. A `502` for an HTMX request carries `HX-Retarget` and `HX-Push-Url: false` (ADR-0065).
- The secret files of `deploy/compose.yaml`: the passwords of the database roles, `login_hmac_key`, `csrf_signing_key`, `alerts_webhook_url`, `tls_cert`, and `tls_key`. A key file holds one key per line, the newest key first.
- The key rotation procedure in the runbook. The server accepts both keys during `security.key_rotation_overlap`.
- The image `recipe-pgtools` in `deploy/pgtools/` with the scripts `backup-entry`, `backup-once`, `backup-now`, `backup-health`, and `restore-test`. A nightly dump at 02:00 UTC writes the dump, the globals, the counts, and the manifest (ADR-0066).
- The restore test of `deploy/pgtools/bin/restore-test` with `restore-code.sql` and `restore-code.expected`. It restores the newest set into a private scratch cluster. It compares the code of the dump with the list of the release (ADR-0067, ADR-0076, ADR-0078).
- The scripts `walarchive-entry`, `walarchive-health`, `basebackup-once`, and `pitr-check` with `crontab.walarchive`. `pg_receivewal` streams the WAL, and `pitr-check` recovers a scratch cluster from the newest base backup (ADR-0068, ADR-0077).
- The marker files `.backup-marker` and `.walarchive-marker`. The scripts of `backup` and `walarchive` refuse to start without the marker of their disk (ADR-0074).
- The test scripts `backup-test`, `restore-test-test`, and `walarchive-test` in `deploy/pgtools/tests/`.
- The CI job `compose` in `.github/workflows/ci.yml`. It builds both images, starts the stack from zero, and runs the login, isolation, recovery, pgtools, stop, and same-filesystem checks. It runs on `workflow_dispatch` and on a push to `main` (ADR-0094).
- The CI job `musl-unwind` for the panic tests on musl. The scripts of both jobs are in `deploy/ci/`.
- The runbook `docs/ops/runbook.md`. It covers the host preparation, the first start, the backup and restore, the upgrade and rollback, the rotations, the alarms, and read-only mode.
- The test `deploy_values` in `recipe-server`. It compares the values in the files of `deploy/` with `reliability.md` section 7.11 and has mutation tests for the comparison.
- The integration tests of `serve` in `crates/recipe-server/tests/serve.rs` with a PostgreSQL container. They run the built binary and check `/healthz`, `/readyz`, the first settings entries, a key file fault, and `SIGTERM`.
- The tests `healthcheck`, `panic_hook`, `supervisor_panic_hook`, `watchdog_exit`, `pg_env`, `logging_start`, and `serve_env` of `recipe-server`.
- The PostgreSQL tests of `recipe-db` for the settings, the maintenance store, the audit chain reads, the operations reads, `restore-code.expected`, and the new grants.
- The workspace dependencies `hyper`, `hyper-util`, `hyper-rustls`, `rustls`, `http-body-util`, `tokio-util`, and `rustix`. `Cargo.lock` holds the new crate `matchers`.
- ADR-0095 for the role grammar of the globals file. ADR-0096 for the guard lock of the last Administrator. ADR-0097 for the names without schema in the drop guard.
- ADR-0098 for the insert columns of `audit_log` and the qualified operators. ADR-0099 for the start of the WAL stream before the replacement base backup.
- ADR-0100 for the wait for the scheduled audit chain check after a restore. ADR-0101 for the PostgreSQL container of the storage tests. ADR-0102 for the end of the restore procedure after the result of the audit chain check.
- The migrations `0007_audit_definer_operators.sql` and `0008_audit_log_insert_columns.sql`.
- The CI job `upgrade`. It upgrades an older volume with the new release and runs the checks of the upgrade.
- The section "Known gaps" in `docs/ops/runbook.md`. It lists the operations gaps that the documents do not yet close.

### Changed

- `reliability.md` section 8 and the R40 row of `overview.md` section 7 refer to the lint scope of ADR-0023.
- `reliability.md`, `domain-model.md`, `data-model.md`, and `api.md` list the codes of ADR-0024. `reliability.md` sections 1.1 and 4.3 hold the rule of ADR-0025. The base-unit table of `domain-model.md` section 2.1 holds the ranges of ADR-0026.
- `reliability.md` sections 1.1, 4.3, 4.4, and 6 and `domain-model.md` sections 2.2, 3, 4, 5.2, and 6 hold the decisions of ADR-0027 and ADR-0028. ADR-0008 and ADR-0016 have an "Amended by" note.
- `overview.md` section 5, `domain-model.md` sections 2.4, 5.1, 5.2, and 6, and `data-model.md` sections 6 and 10 hold the decisions of ADR-0029. `api.md` sections 2.2, 2.5, 2.6, and 3.2 and `reliability.md` sections 2.2, 2.4, and 7.4 hold them too. ADR-0005, ADR-0013, ADR-0022, and ADR-0028 have an "Amended by" note.
- `data-model.md` sections 4.9, 5.1, 5.3, and 6 and `reliability.md` sections 7.7 and 7.11 hold the decisions of ADR-0030 to ADR-0034. ADR-0020 has an "Amended by" note.
- `overview.md` section 5, `domain-model.md` section 5.3, and `api.md` sections 2.8, 7.1, 7.3, 7.4, and 8 hold the decisions of ADR-0035.
- `data-model.md` sections 1.1, 1.3, 3.6 to 3.8, 4.11, 5.1, 5.3, 5.4, 6, 8, and 10 and `reliability.md` sections 1.1, 1.2, 7.1, and 7.11 hold them too. ADR-0014, ADR-0022, ADR-0029, and ADR-0034 have an "Amended by" note.
- The pages of `api.md` sections 2.1 and 2.8 use the layout and the components. The logout form is in the top bar.
- An HTMX error answer sets `HX-Reswap: innerHTML show:#error-panel:top` (ADR-0036).
- A field error line shows the label of the field from the bundles. In an HTMX fragment and on the login page, the line links to its input.
- The success message of a user command goes into `#toast`. The same answer clears `#error-panel`.
- `design-system.md` sections 1, 6, 8, 9, 10.1, 10.2, 10.5, 10.8, 11, and 12 hold the decisions of ADR-0037. `api.md` sections 1, 2.1, 2.2, and 2.3 and `reliability.md` section 7.11 hold them too. ADR-0036 has an "Amended by" note.
- The navigation shows the link to the machines after the link to the recipes. A boosted form or link of a page replaces the content of `main` and the page title.
- An HTMX error answer sets `HX-Push-Url: false`, so a refused form keeps the URL of its page. `api.md` sections 1 and 5.3 and I8 of `domain-model.md` hold the decisions of ADR-0037 (z) and ADR-0038.
- `api.md` sections 1, 2.4 to 2.6, 4, 7.6, and 9 and `reliability.md` sections 4.2, 4.4, and 7.11 hold the decisions of ADR-0039 to ADR-0043. `domain-model.md` sections 2.1 and 5.2, `data-model.md` section 6, and `design-system.md` sections 8, 9, 10.4, 10.5, and 10.8 hold them too.
- ADR-0001, ADR-0027, ADR-0029, and ADR-0036 have an "Amended by" note. `http.body_limit.value` is 4 MiB.
- The draft functions of `recipe-domain` return every fault of one parameter in one `RecipeErrors`. The field `expected` of `ValueShapeMismatch` is an `Expected`.
- `AddParameter`, `UpdateParameterDefinition`, and `SetParameterValue` take a `ValueInput`. `RebindTypeRevision` takes a `MemberValue` for each new member leaf.
- The forms of machines, units, and UDT types answer every bad field at once (ADR-0041).
- The recipe list page of step P3.1 shows the table, the pages, and the search form.
- `design-system.md` sections 9, 10.4, and 10.6 and `api.md` sections 2.5 and 2.6 hold decisions of the implementation. ADR-0036 has a second "Amended by" note.
- ADR-0044 limits the rebind forms of one version page to `form.rebind_leaves` new member fields. Only a user with `ParameterEdit` on a live draft gets them. ADR-0043 has an "Amended by" note.
- ADR-0045 keeps an array inside a group of the leaf grid in that group, with no toggle of its own. `design-system.md` section 10.8 holds the rule. ADR-0039 has an "Amended by" note.
- ADR-0046 runs the form query of a route before the route reads its fields. The form query checks the permission of its purpose. `api.md` section 3 and `domain-model.md` section 5.5 hold the rule. ADR-0041 has an "Amended by" note.
- ADR-0047 shows a refused form without HTMX on a page of the session with the sent texts. Every HTMX error answer empties `#toast`, and `#toast` sticks at the top of the view. The removal of a parameter shows a toast. `design-system.md` section 10 holds the rules. ADR-0036 has an "Amended by" note.
- `api.md` sections 1, 2.4, 2.5, 2.9, 3.2, and 4 and `reliability.md` sections 1.1, 7.4, and 7.11 hold the decisions of ADR-0049 to ADR-0051.
- `design-system.md` sections 8, 9, 10.2, 10.12, 10.13, and 10.14 and `domain-model.md` sections 6 and 7 hold them too. ADR-0036, ADR-0037, ADR-0041, ADR-0042, ADR-0046, and ADR-0047 have an "Amended by" note.
- Below 48rem, the scroll padding of `html` covers a toast of four lines, so a focused element does not hide under the toast (ADR-0049 (m)).
- `WebError::BadQuery` gives `422 E-WEB-008` for a bad query value of a page without an input of that name. Its error line has no link (ADR-0050 (e)).
- `FieldReason` has seven reasons of the filter inputs: `Date`, `DateOrder`, `Choice`, `Uuid`, `EntityWithoutType`, `Address`, and `Cursor`.
- The security event page states next to the filter `login` that an aggregated row matches by its first event only (ADR-0051 (h)).
- `.claude/rules/web.md` and `.claude/rules/sql.md` hold the rules of ADR-0049 and ADR-0050 for the action forms and for the isolation of the preview and the diff.
- The navigation shows the link "Audit" after the link to the users. The link shows when the matrix row of `ListAuditEntries` allows the role.
- `ApproveVersion` returns `ApproveVersionOutput` with the outcome and the number of the retired version.
- The version page shows a row of links after its header: the approve link, the compare links, and the history link. The actions stand at the end of `main`.
- `VersionDetail` has the field `based_on`, the number of the base version.
- In a `RepeatableRead` transaction, the in-memory adapter reads the draft from the state at the start of the transaction (ADR-0050 (f)).
- `api.md` sections 2.7, 5.1, 5.3, and 7.3 and `.claude/rules/web.md` hold the decisions of ADR-0052 to ADR-0055. ADR-0049 has an "Amended by" note.
- `ExportApprovedVersion::new` and `ExportVersionByNumber::new` take the writer of the document. `ExportedVersion` holds the document bytes, the reference number, the version number, the status, and `content_sha256`.
- The export flow writes the document in its blocking task after the hash check and before the commit of `VersionExported`. A writer error gives `E-EXP-004` and no audit entry.
- The value of a struct parameter in the export keeps the member order of its type. `content_sha256` does not change.
- A `HEAD` request on an export route gets the answer of an unlisted method, and the use case does not run (ADR-0054).
- `reliability.md` sections 1.1, 1.2, 2.1, 2.3, 2.4, 3.1 to 3.5, 3.7, 5, 6, 7.1 to 7.4, 7.6 to 7.12, and 8 hold these decisions. Section 7.11 holds the new settings, and section 7.12 lists the 18 keys of `serve`.
- `overview.md` sections 3, 5, 7, and 9 and `domain-model.md` sections 2.4, 5, and 8 hold them too. `overview.md` section 9 changes the Assumptions A18 and A24, and `domain-model.md` section 8 keeps its copy of A24 equal.
- `data-model.md` sections 3.8, 3.17, 4.9, 5.1, 5.3, 5.5, 6, and 8 hold them too. Section 5.5 is new and describes the operations objects of `0006_operations.sql`.
- `api.md` sections 2.10, 3.2, 5.1, 5.2, 5.3, 7.1, and 9 and `design-system.md` sections 6, 10.1, and 10.7 hold them too.
- ADR-0020 has an "Amended by" note for ADR-0057, ADR-0059, ADR-0061, ADR-0065, ADR-0066, ADR-0069, ADR-0073, ADR-0082, and ADR-0083. ADR-0022 has one for ADR-0062, ADR-0063, and ADR-0086.
- ADR-0031 has a note for ADR-0062, and ADR-0034 has one for ADR-0069. ADR-0036 has one for ADR-0057 and ADR-0071.
- ADR-0037, ADR-0047, ADR-0049, and ADR-0053 have an "Amended by" note for ADR-0057. The ADRs 0057 to 0094 also amend each other, for example ADR-0058 by ADR-0072, ADR-0085, and ADR-0087 to ADR-0089.
- `docs/adr/README.md` has the new rows of the index and the decision map. The topic "Deployment, migrations, backup, panic policy, health" lists the ADRs 0057 to 0094.
- `recipe-server` is a binary with a library target. `main` stays thin, and the tests import the modules from the library (ADR-0060). `CLAUDE.md` lists the subcommand `healthcheck`.
- A background job logs a handled fault once at `WARN`. The backstop panic layer and the supervisor of the jobs log an error. `CLAUDE.md`, `.claude/rules/rust.md`, and `overview.md` section 7 (R35) state the rule.
- `.claude/rules/rust.md` names the six places that catch a panic. `.claude/rules/web.md` states the answer of the backstop `CatchPanicLayer` as an exception. `.claude/rules/sql.md` states the rule for a generated column and the routine grants in `grants.expected`.
- `AGENTS.md` names `target/p41-brief.md` and the design of this change, and it states the rule of ADR-0084 (d) for a migration.
- The default of `http.trusted_proxies` is `172.28.0.2/32`, the fixed address of `proxy` (ADR-0065).
- Assumption A18 states that Caddy handles every TLS connection of a client. Assumption A24 states that a failed measurement of the free space also turns read-only mode on.
- `recipe_app` no longer holds `pg_read_all_stats`. The function `replication_state()` of `audit_owner` reads the replication state, and `public.replication_state()` is in the guard list of ADR-0034.
- The service `backup` runs `supercronic` and has the limit `container.backup_memory` of 512 MiB in place of 128 MiB (ADR-0067).
- `Cargo.lock` holds `tokio` 1.54.1 in place of 1.53.2.
- Release note, manual superuser step: on an older volume, the superuser replaces the guard function during the upgrade (ADR-0097 (h3)). The section "An older volume" of `docs/ops/runbook.md` describes this step.
- The CI jobs `compose` and `upgrade` give their stack checks, upgrade checks, failure diagnostics, and cleanup a step time limit. They name the reason of each skipped check and fail on an OOM kill.
- The shell tracing scan of CI covers every script of `deploy/` and of the workflows.
- The test helpers of `recipe-server` bound the time of each child process that they run, and the helper `run_bounded` also bounds the output. The helpers run each Docker call. The serve tests hold their ports.
- `Schedule` has no public `Default`, and `ScheduleFault` has no `Error` implementation.

### Fixed

- After a gap in the WAL stream, the runbook starts the stream before the replacement base backup. This order keeps the recovery point (ADR-0099).
- The job `disk_check` starts its log interval when the measurement ends.
- The span of a request has the level `ERROR`, so `request_id` stays in the log under a `warn` filter.
- The English definition texts in the parameter summary and the translations page carry the attribute `lang="en"` (WCAG 3.1.2).

### Security

- `Cargo.lock` holds `rustls` 0.23.46 in place of 0.23.45 (RUSTSEC-2026-0346 to RUSTSEC-2026-0349).
- `Cargo.lock` holds `rustls-webpki` 0.103.16 in place of 0.103.15 (RUSTSEC-2026-0382) and `webpki-roots` 1.0.10 in place of 1.0.9 (RUSTSEC-2026-0381).
- (F1) The restore test refuses each statement of the globals file that is outside a closed role grammar (ADR-0095). This change narrows finding F1 and does not close it. A crafted entry of the dump file can still run SQL (ADR-0095 (h)).
- (F2) `SetUserRole` and `DeactivateUser` take the guard lock of the last Administrator first (ADR-0096). The lock is advisory class 4 with key 0. Both commands run in one `READ COMMITTED` transaction with no retry.
- (F3) The drop guard of the audit objects compares the object type and the bare name, without the schema (ADR-0097). A renamed schema `public` no longer lets a drop pass the guard.
- (F4) Every use case checks the permission first. `Logout` and `ChangeOwnPassword` now check it as their first statement.
- (F5) `ChangeOwnPassword` uses two transactions, T1 and T2 (ADR-0035 (b), amended).
- (F6) The role `recipe_app` gets `INSERT` on eleven columns of `audit_log` in place of the whole table (migration `0008`, ADR-0098). The database sets `id`, `occurred_at`, and the three chain columns. An insert that names another column fails with `42501`.
- (F7) The `SECURITY DEFINER` functions `audit_hash_chain()` and `security_event_purge()` schema-qualify their operators (migration `0007`, ADR-0098). The trigger function `security_event_guard()` does the same and replaces `IS DISTINCT FROM` with qualified operators. The operator scan finds `IS [NOT] DISTINCT FROM`, `NULLIF`, and `CASE x WHEN`.
- `SetUserRole` and `DeactivateUser` read the actor again after they take the guard lock. They refuse with `E-WEB-002` when the actor lost the permission or the active flag (ADR-0096).
- The restore test runs `psql` on a private copy of the checked globals file.

### Known gaps

- The soak test of `reliability.md` section 6 is not implemented. No soak script and no nightly CI job exist. The 2 h local soak run with an RSS chart did not run, so no `docs/ops/soak-<date>.md` exists.
- Seven tests with `#[cfg(unix)]` passed only in CI on Linux, not on the Windows development host. Two of them are in `crates/recipe-server/tests`: `sigterm_stops_a_started_server_with_code_0_and_the_stopped_line` and `temporary_directories_and_files_are_private_to_the_owner`.
- The other five are in `crates/recipe-server/src`: `a_link_with_the_name_of_a_manifest_is_not_a_set`, `a_directory_without_the_read_right_is_a_fault`, `free_space_of_the_temporary_directory_is_consistent`, `a_missing_path_is_unreadable`, and `the_text_of_an_unreadable_fault_names_no_path`.
- Some low-severity review items stay open by decision. The project owner did not rename `parse_text` of `TimeStateKey`. Several files of `recipe-app` keep their own copies of the helpers `NEVER` and `epoch_seconds`.
- The project owner accepted the other low-severity items as they are.
- The save toast of a parameter does not show the new row version. The new row version appears only in the hidden field `row_version` of the form.
- The version page has no picker for two free version numbers. It links only to the diff with the approved version and with the base version. Another pair needs a typed address of the diff route.
- The version page does not show the content hash. The export file holds the hash as `content_sha256`. The audit entry of an approval shows it in the state after.
- The type page does not show the S7 layout of a type.
- The operations gaps are in the section "Known gaps" of [docs/ops/runbook.md](docs/ops/runbook.md). This file does not repeat them.

[Unreleased]: https://github.com/rtmachines/editor-web-cc/compare/v0.10.3...HEAD
[0.10.3]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.10.3
[0.10.2]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.10.2
[0.10.1]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.10.1
[0.10.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.10.0
[0.9.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.9.0
[0.8.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.8.0
[0.7.1]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.7.1
[0.7.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.7.0
[0.6.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.6.0
[0.5.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.5.0
[0.4.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.4.0
[0.3.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.3.0
[0.2.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.2.0
[0.1.0]: https://github.com/rtmachines/editor-web-cc/releases/tag/v0.1.0
