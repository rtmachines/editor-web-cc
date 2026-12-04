## ADDED Requirements

### Requirement: Rollback from 0.10.1 to 0.10.0
The runbook SHALL hold a text for the rollback from 0.10.1 to 0.10.0. The text SHALL say that release 0.10.1 adds no migration. The rollback SHALL skip every count and every adapter step and SHALL need no restore. The operator SHALL start `app` of 0.10.0 with the steps of the runbook subsection "Start steps of both rollbacks". The text SHALL tell the operator that each person with an open connection form loads the connection page again (R31, R34, ADR-0238).

#### Scenario: Rollback with the start steps
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.1`
- **WHEN** the operator follows the runbook section "Rollback" for a rollback to 0.10.0
- **THEN** the runbook sends the operator to the subsection "Start steps of both rollbacks"
- **AND** `app` runs the image `recipe-server:0.10.0`, and `.env` keeps `RECIPE_VERSION=0.10.1`

#### Scenario: No count and no adapter step
- **GIVEN** a site with an adapter that reads the v2 connection route
- **AND** the data of the site hold exactly one PLC connection record of the platform `S7_1500` with the mode `OpcUa`
- **AND** the data hold no other record in `RestApi` or with an S7 mode
- **AND** the count `driver_records` of a rollback to 0.9.0 is therefore 1, but the operator runs no count query
- **WHEN** the operator follows the runbook for a rollback from 0.10.1 to 0.10.0
- **THEN** the runbook asks for no count and permits the image 0.10.0
- **AND** the adapter keeps the v2 connection route

#### Scenario: Runbook text test of the rollback text
- **GIVEN** a copy of the runbook without the rollback text to 0.10.0
- **AND** another copy whose rollback text to 0.10.0 holds a count, an adapter step, or an SQL fence
- **AND** another copy whose rollback text to 0.10.0 holds an adapter step as a sentence without a link
- **AND** another copy whose text from 0.10.0 to 0.9.0 says that it applies to a rollback from 0.10.1
- **AND** another copy whose rollback text to 0.10.0 restores the `_premigrate` set or names 0.9.0 as the previous release
- **AND** another copy whose rollback text to 0.10.0 names a count or an adapter step in prose
- **AND** another copy whose adapter guide names a step of the section "Roll back the code" for the rollback from 0.10.1
- **WHEN** the CI job runs `deploy/ci/test_rollback_0_10_1_text.py`
- **THEN** the test fails for each copy

### Requirement: Rollback path of a release without a migration
For a release without a migration, the path selector of the runbook section "Rollback" SHALL permit the previous `app` on the newer schema. The lead of the section "Roll back on the newer schema" SHALL permit it too. The `_premigrate` restore SHALL stay the path of a migration that does not follow the expand pattern. The counts of a rollback to 0.9.0 and of a rollback to 0.8.0 SHALL apply only to these two rollbacks. The start steps SHALL keep the new tag in `.env` (R31, ADR-0083, ADR-0238).

#### Scenario: Path selector of a rollback to 0.10.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1` after an upgrade without a migration
- **WHEN** the operator selects the path in the runbook section "Rollback"
- **THEN** the runbook sends the operator to the section "Roll back on the newer schema", not to the `_premigrate` restore
- **AND** the entry condition of the subsection "Start steps of both rollbacks" asks for no count

#### Scenario: Runbook text test of the rollback path
- **GIVEN** a copy of the runbook whose path selector sends "every other case" to the `_premigrate` restore
- **AND** another copy whose subsection "Start steps of both rollbacks" starts "when every count of your rollback is 0" for each rollback
- **AND** another copy whose subsection "Start steps of both rollbacks" sets the previous tag in `.env`
- **AND** another copy whose subsection "Start steps of both rollbacks" negates its entry sentence or says "Do not keep the new tag in `.env`"
- **AND** another copy whose bullet of the `_premigrate` restore also permits a release without a migration or the rollback from 0.10.1
- **AND** another copy whose start command gives the previous tag to a service other than `app`
- **WHEN** the CI job runs `deploy/ci/test_rollback_path_text.py`
- **THEN** the test fails for each copy

### Requirement: Start release of the upgrade to 0.10.1
The runbook SHALL permit the upgrade to 0.10.1 only from a running 0.10.0. Else the runbook SHALL stop the upgrade. After a rollback on the newer schema, the runbook SHALL say that `app` runs 0.10.0 and SHALL tell the operator to roll forward. An installation of 0.9.0 SHALL first upgrade to 0.10.0 with the directory `deploy/` and the runbook of tag `v0.10.0`. An installation of 0.8.0 SHALL first upgrade to 0.9.0 with the runbook of tag `v0.9.0` (R31, R34, ADR-0234, ADR-0238).

#### Scenario: Upgrade from 0.10.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.0`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.0`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook permits the upgrade to 0.10.1

#### Scenario: Upgrade from 0.9.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0`
- **AND** the host has a non-empty file `plc_credential_key`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook stops the upgrade to 0.10.1
- **AND** the runbook tells the operator to upgrade to 0.10.0 first with the runbook of tag `v0.10.0`

#### Scenario: Upgrade from 0.8.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.8.0`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook stops the upgrade to 0.10.1
- **AND** the runbook tells the operator to upgrade to 0.9.0 first with the runbook of tag `v0.9.0`

#### Scenario: Upgrade after a rollback on the newer schema
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.0` after a rollback on the newer schema
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.1`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook says that `app` runs 0.10.0 and stops the upgrade to 0.10.1
- **AND** the runbook tells the operator to roll forward with `docker compose up -d --no-deps app`

#### Scenario: Runbook text test of the start release
- **GIVEN** a copy of the runbook whose section "Upgrade" names 0.9.0 as the start release
- **WHEN** the CI job runs `deploy/ci/test_upgrade_path_text.py`
- **THEN** the test fails

#### Scenario: Runbook text test of the start release values
- **GIVEN** a copy of the runbook with one changed value of the start release in the section "Upgrade"
- **AND** the value is the target of the lead, the release of step 2, or the state of `app` after a rollback
- **AND** another copy has a changed value in a skip of the S7 record check, the probe image, or an image of step 12
- **AND** another copy says that `.env` holds the previous tag after a rollback, or negates the skip of the S7 record check
- **AND** another copy names the probe result `no-check` for `recipe-pgtools:0.10.0`
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py`
- **THEN** the test fails for each copy

### Requirement: Key check before the runbook of an older tag
Before an installation of 0.8.0 or 0.9.0 uses the runbook of tag `v0.9.0` or `v0.10.0`, the operator SHALL check the file `plc_credential_key`. The file SHALL be a regular file, not empty, and not a symbolic link. Each referral to these two tags SHALL hold this check. Then steps 1 to 3 of the block "Key file of step 6" SHALL print `valid` and `400 65532`. A failed check SHALL stop the operator and lead to step 1 of the new-key section (R31, R34, ADR-0236, ADR-0238).

#### Scenario: Upgrade from 0.9.0 without a key file
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0`
- **AND** the file `plc_credential_key` is missing or empty in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.1
- **THEN** the check of the PLC credential key stops the operator before the runbook of tag `v0.10.0`
- **AND** the runbook sends the operator to step 1 of the section "Create a new PLC credential key"
- **AND** that step restores and checks the key file of each copy
- **AND** `.env`, the images, the key file, and the database do not change

#### Scenario: Key file with CRLF line ends before the runbook of an older tag
- **GIVEN** an installation of 0.9.0 whose file `plc_credential_key` holds the key with CRLF line ends
- **WHEN** the operator runs the key check and steps 1 to 3 of the block "Key file of step 6"
- **AND** the next runbook is the runbook of tag `v0.10.0`
- **THEN** the key check prints `exit 0`, and the form check prints `invalid`
- **AND** the operator does not start the runbook of tag `v0.10.0` and goes to step 1 of the new-key section

#### Scenario: Symbolic link at the key name before the runbook of an older tag
- **GIVEN** an installation of 0.9.0 whose name `plc_credential_key` is a symbolic link to a file with a valid key
- **WHEN** the operator runs the key check
- **AND** the next runbook is the runbook of tag `v0.10.0`
- **THEN** the key check prints `exit 1`
- **AND** the operator runs no step of the block "Key file of step 6", so no `chown` or `chmod` changes the file of the link
- **AND** the operator does not start the runbook of tag `v0.10.0` and goes to step 1 of the new-key section
- **AND** step 1 of that section treats the file of the link as a copy of the key file

#### Scenario: Upgrade from 0.8.0 without a key file
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.8.0`
- **AND** the file `plc_credential_key` is missing in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator reads the runbook section "Upgrade" or the S7 record check section of 0.10.1
- **THEN** the check of the PLC credential key stops the operator before the runbook of tag `v0.9.0`
- **AND** no command writes a new key

#### Scenario: Upgrade from 0.7.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.7.1` and that has no file `plc_credential_key`
- **WHEN** the operator reads the S7 record check section of 0.10.1
- **THEN** the runbook sends the operator to the runbook of tag `v0.8.0` without a key check
- **AND** the key check applies before the later upgrades with the runbook of tag `v0.9.0` and `v0.10.0`

#### Scenario: Runbook text test of the key check of an older tag
- **GIVEN** a copy of the runbook without the key check sentence of the lead, or without the stop sentence after it
- **AND** another copy whose key check sentence lacks 0.8.0, says "skip the check", or whose stop sentence is negated
- **AND** another copy with a referral to the runbook of tag `v0.9.0` or `v0.10.0` in a paragraph without a key check
- **AND** another copy whose fence of the key check holds the command as a comment
- **AND** another copy with a key check sentence in the paragraph of the referral to tag `v0.8.0`
- **AND** another copy whose stop sentence names another check, or whose S7 key check applies only to a site with a key file
- **AND** another copy with one more sentence in the paragraph of the referral to tag `v0.8.0`, or with a changed probe sentence of 0.10.0
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py`
- **THEN** the test fails for each copy

### Requirement: Form check of the key file
The block "Key file of step 6" SHALL create no key and SHALL NOT expect a `SettingChanged` entry. It SHALL check the form with the parser rule of `app`. The form check SHALL print `valid` or `invalid`. On a read error, it SHALL print `unreadable` and exit with code 1. Step 4 of the section "Create a new PLC credential key" SHALL use the same form check (R31, R34, A47, ADR-0238).

#### Scenario: Valid key file
- **GIVEN** a host file `plc_credential_key` with 64 lower-case hex characters and a final line feed
- **WHEN** the operator follows the block "Key file of step 6"
- **THEN** the form check prints `valid`
- **AND** the block checks the owner and the mode of the file and changes no byte of it

#### Scenario: Key file with a line feed before the key
- **GIVEN** a host file `plc_credential_key` that holds a line feed and then 64 lower-case hex characters
- **WHEN** the operator runs the form check of the block "Key file of step 6"
- **THEN** the check prints `invalid`, and the operator stops the upgrade before `docker compose up`

#### Scenario: Key file that the shell cannot read
- **GIVEN** a directory with the name `plc_credential_key`
- **WHEN** the operator runs the form check of the block "Key file of step 6"
- **THEN** the check prints `unreadable` and exits with code 1
- **AND** the operator stops the upgrade and keeps `app` and every file

#### Scenario: Runbook text test of the form check
- **GIVEN** a copy of the block "Key file of step 6" whose form check differs from the command of ADR-0238 (p)
- **AND** another copy whose form check accepts a sample file that the parser of `app` refuses
- **AND** another copy with one more line in the block
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails for each copy
- **AND** the test compares the command with the approved text before it runs the command

#### Scenario: Runbook text test of the lead of the key block
- **GIVEN** a copy of the block "Key file of step 6" with one changed line before step 1
- **AND** another copy with one more line between the lead and step 1
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

### Requirement: Publication of a new PLC credential key
The section "Create a new PLC credential key" SHALL free the name `plc_credential_key` before it creates a key. It SHALL move an entry of that name into a new directory. It SHALL keep that entry and SHALL NOT overwrite it. It SHALL write the new key into a new private file and check its form. It SHALL set the owner `65532` and the mode `0400` and name the file with `ln -T`. Each command SHALL print a result word on success (R31, A47, ADR-0238).

#### Scenario: Free name
- **GIVEN** no file, directory, or link with the name `plc_credential_key` in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator runs steps 3 and 4 of the section "Create a new PLC credential key"
- **THEN** step 3 prints `free` and step 4 prints `created`
- **AND** the key file passes the form check and has the owner `65532` and the mode `0400`

#### Scenario: Key file with CRLF line ends
- **GIVEN** a file `plc_credential_key` with 64 lower-case hex characters and CRLF line ends
- **WHEN** the operator runs step 3
- **THEN** step 3 prints `moved` and the name of a new directory, and the file keeps its bytes in that directory
- **AND** the runbook tells the operator to keep that directory, to tell the owner its name, and to run step 3 again

#### Scenario: Name with an entry at step 4
- **GIVEN** a file, a directory, or a link with the name `plc_credential_key` before step 4
- **WHEN** the operator runs step 4
- **THEN** `ln` refuses the name, the command prints no word, and the entry does not change

#### Scenario: Shell without the variable
- **GIVEN** a shell without the variable `RECIPE_SECRETS_DIR`
- **WHEN** the operator runs step 3 or step 4
- **THEN** the shell prints an error, the command prints no word, and no file changes

#### Scenario: Runbook text test of the publication
- **GIVEN** a copy of the runbook whose step 3 or step 4 of the new-key section differs in one line from the design
- **AND** another copy with the heading "Recover the PLC credential key from the running app" or a file name `plc_credential_key.recovered.`
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

### Requirement: Failed migrate of a release without a migration
This rule applies to a failed `migrate` of a release without a migration. Part 4 of step 12 of "Upgrade" SHALL tell the operator to keep the running `app` and to restore no set. The operator SHALL then start again at step 1 in the directory of the running `app`. The schema of the database SHALL stay unchanged. Each runbook text that offers a `_premigrate` restore after a failed `migrate` SHALL limit it to a release with a migration (R31, ADR-0083, ADR-0238).

#### Scenario: Failed migrate of 0.10.1
- **GIVEN** an upgrade from 0.10.0 to 0.10.1 whose `migrate` fails
- **WHEN** the operator does the parts of step 12
- **THEN** `app` of 0.10.0 keeps running, and the operator restores no `_premigrate` set
- **AND** the operator changes into the directory `deploy/` that started the running `app`, loads its `.env`, and starts the upgrade again at step 1

#### Scenario: Runbook text test of the failed migrate
- **GIVEN** a copy of the runbook without that sentence of part 4 of step 12, or with a negated form of it
- **AND** another copy whose part 4 offers the restore without the condition of a release with a migration
- **AND** another copy whose case "Step 11 fails" or whose lead of "Roll back with the _premigrate set" lacks that condition
- **AND** another copy with one more line in the list item "Step 11 fails", also after a blank line and a tab
- **AND** another copy with a changed condition before "Choose one of two actions", or with a third item in the path list of "Rollback"
- **WHEN** the CI job runs `deploy/ci/test_rollback_path_text.py` and `deploy/ci/test_rollback_entry_text.py`
- **THEN** the test fails for each copy

## MODIFIED Requirements

### Requirement: Rollback on the newer schema after the upgrade
On a rollback to 0.8.0, the runbook SHALL permit the previous image on the newer schema only when three counts are 0. The counts are the `Utf8` machines, the audit entries `MachineStringEncodingSet`, and the audit entries of the seven load actions of ADR-0227. The runbook SHALL name the query of the first two counts. When a count is not 0, the operator SHALL roll forward or restore the `_premigrate` set. The restore loses each write since the dump (R31, ADR-0202, ADR-0227, ADR-0229, ADR-0238).

#### Scenario: Rollback with no change of an encoding
- **GIVEN** a database after the migrations of this release with no `Utf8` machine, no entry `MachineStringEncodingSet`, and no entry of the seven load actions
- **WHEN** the operator runs the query of the runbook section "Roll back on the newer schema"
- **AND** the operator runs the query of `docs/ops/adapter-account.md`, section "Roll back the code"
- **THEN** the queries give `utf8_machines` 0, `encoding_entries` 0, and `load_entries` 0
- **AND** the runbook permits the previous image on the newer schema

#### Scenario: Rollback with a Utf8 machine
- **GIVEN** a `CodesysIec` machine with the encoding `Utf8` and the stored `STRING` value `"é"`
- **WHEN** the operator runs the query of the runbook section "Roll back on the newer schema"
- **THEN** the query gives `utf8_machines` 1
- **AND** the runbook tells the operator to roll forward or to restore the `_premigrate` set

#### Scenario: Rollback after a change back to Latin1
- **GIVEN** a machine whose encoding changed from `Latin1` to `Utf8` and back to `Latin1`
- **WHEN** the operator runs the query of the runbook section "Roll back on the newer schema"
- **THEN** the query gives `utf8_machines` 0 and `encoding_entries` 2
- **AND** the runbook does not permit the previous image on the newer schema

### Requirement: Key file check of the upgrade
Before step 1, the upgrade section SHALL tell the operator to check `plc_credential_key` as `root`. The check SHALL print `exit 0` or `exit 1`, also with `set -e`. Only `exit 0` SHALL pass. A failed check SHALL stop the upgrade, keep `app` running, and lead to step 1 of the new-key section. Each path of the PLC key file in a command of the upgrade or the new-key section SHALL use `${RECIPE_SECRETS_DIR:?}` (R31, R34, A47, ADR-0238).

#### Scenario: Steps of the key block before step 1
- **GIVEN** a key file that passes the check before step 1
- **WHEN** the operator continues the upgrade section
- **THEN** the operator does steps 1 to 3 of the block "Key file of step 6" before step 1
- **AND** after another output of these steps, the operator corrects the cause and runs the check and the steps again
- **AND** when the operator cannot correct the cause, the check counts as failed

#### Scenario: Output of the check without an exit line
- **GIVEN** an output of the check before step 1 without `exit`
- **WHEN** the operator reads the output
- **THEN** the operator loads `.env` with `. ./.env` and runs the check again

#### Scenario: Missing key file
- **GIVEN** a host of the start release without the file `plc_credential_key` in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator starts the upgrade section
- **THEN** the check before step 1 prints `exit 1` and stops the upgrade
- **AND** `.env`, the images, and the database do not change, and no command writes a new key

#### Scenario: Existing key file
- **GIVEN** a host of the start release with a valid file `plc_credential_key`
- **WHEN** the operator follows the check before step 1 and the block "Key file of step 6"
- **THEN** the check prints `exit 0`
- **AND** the block checks the form, the owner, and the mode of the file and changes no byte of it

#### Scenario: Check in a shell without the variable
- **GIVEN** a shell without the variable `RECIPE_SECRETS_DIR`
- **WHEN** the operator runs the check before step 1
- **THEN** the shell prints an error and no line `exit`, and no file changes
- **AND** the runbook tells the operator to change into the directory `deploy/` that started the running `app`
- **AND** the runbook tells the operator to load `.env` with `. ./.env` and to run the check again

#### Scenario: Empty key file in a shell with errexit
- **GIVEN** a shell with `set -e` and an empty file `plc_credential_key`
- **WHEN** the operator runs the check before step 1
- **THEN** the check prints `exit 1`, and no file changes

#### Scenario: Symbolic link at the key name before step 1
- **GIVEN** a host of the start release whose name `plc_credential_key` is a symbolic link to a file with a valid key
- **WHEN** the operator runs the check before step 1, also in a shell with `set -e`
- **THEN** the check prints `exit 1`, and no file changes
- **AND** the operator runs no step of the block "Key file of step 6" and goes to step 1 of the new-key section

#### Scenario: Key file that the form check cannot read before step 1
- **GIVEN** a key file that passes the check before step 1
- **AND** the form check of step 2 of the block "Key file of step 6" prints `unreadable` on each try
- **WHEN** the operator cannot correct the cause
- **THEN** the operator does the steps of a failed check and keeps `app` running
- **AND** step 1 of the new-key section moves the file into a kept directory before a restore

#### Scenario: Runbook text test of the key check
- **GIVEN** a copy of the runbook with a changed check before step 1
- **AND** the check tests another file, has no stop, has no link to the secret copies, or prints no exit status
- **AND** another copy whose check has no test of a symbolic link
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails for each copy

#### Scenario: Runbook text test of the instruction before step 1
- **GIVEN** a copy of the runbook without the sentence "Before step 1, run the check of the PLC credential key"
- **AND** that sentence is the line before the fence of the check
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py`
- **THEN** the test fails

#### Scenario: Runbook text test of the key block
- **GIVEN** a copy of the block "Key file of step 6" with the command `openssl rand` or the text `SettingChanged`
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails

#### Scenario: Runbook text test of the commands that name the key
- **GIVEN** a copy of the runbook whose step 6 of "Upgrade" writes into `plc_credential_key` with `>`
- **AND** another copy with a fence line that reads the key file with `dd`
- **AND** another copy with `/proc/1/root`, `SYS_PTRACE`, or a link to the fragment of the withdrawn recovery
- **AND** another copy without the line of the new-key section in the table of contents
- **AND** another copy with a command that names `plc_credential_key` in an indented code block or in a fence inside a block quote
- **AND** another copy with a line that ends with `\` before a line of the allow-list
- **WHEN** the CI job runs `deploy/ci/test_plc_key_commands_text.py`
- **THEN** the test fails for each copy

### Requirement: New PLC credential key after a lost key
The runbook SHALL hold the section "Create a new PLC credential key". Its step 1 SHALL restore only the file `plc_credential_key` of each copy of the secret files, once, as a regular file. Steps 1 to 3 of the block "Key file of step 6" SHALL check it. It SHALL restore no other file of a copy. Only when no copy passes and the owner agrees SHALL the section create a new key. It SHALL list each live machine with a stored PLC password (R31, R34, A47, ADR-0238).

#### Scenario: Output moved in the section
- **GIVEN** a step of the section "Create a new PLC credential key" that prints `moved`
- **WHEN** the operator reads the output
- **THEN** the operator gives the owner the name of the kept directory

#### Scenario: Return points of the section
- **GIVEN** an operator who follows the section "Create a new PLC credential key"
- **WHEN** a step of the section sends the operator back to a return point
- **THEN** the return point names its directory `deploy/` and its `.env`
- **AND** after a stop in the block "Key file of step 6", the return point is step 1 of that block

#### Scenario: A copy holds the key
- **GIVEN** a host without the file `plc_credential_key` and a copy of the secret files that holds it
- **WHEN** the operator follows step 1 of the section "Create a new PLC credential key"
- **THEN** the operator restores only the file `plc_credential_key` of that copy
- **AND** the operator checks it with steps 1 to 3 of the block "Key file of step 6"
- **AND** no other file of `RECIPE_SECRETS_DIR` and no line of `deploy/.env` changes
- **AND** the operator gives the owner the name of each kept directory
- **AND** the operator creates no new key
- **AND** the operator goes back to the place that step 6 of the section names

#### Scenario: A copy that fails its check
- **GIVEN** a copy of the secret files whose file `plc_credential_key` fails step 2 of the block "Key file of step 6"
- **WHEN** the operator follows step 1 of the section "Create a new PLC credential key"
- **THEN** the operator tries the next copy and does not restore that copy again
- **AND** when no copy passes, step 4 runs only after the owner agrees to a new key

#### Scenario: A copy that the form check cannot read
- **GIVEN** a restored file `plc_credential_key` whose form check in step 1 of the section prints `unreadable`
- **WHEN** the operator follows step 1 of the section "Create a new PLC credential key"
- **THEN** the operator corrects the cause and checks the same file again, with no second restore of that copy
- **AND** the operator does not do step 4 of the block "Key file of step 6"
- **AND** when the operator cannot correct the cause, the copy fails
- **AND** when no copy passes, the owner gets the name and the output of each copy that failed before step 4

#### Scenario: A restore that gives an error
- **GIVEN** a copy of the secret files on a disk that is not mounted
- **WHEN** the restore of the key file of that copy in step 1 of the section gives an error
- **THEN** the operator corrects the cause, frees the name `plc_credential_key` again, and restores the same copy again
- **AND** that restore does not count as the one try of the copy
- **AND** when the operator cannot correct the cause, the copy fails, and the operator tries the next copy

#### Scenario: No copy holds the key
- **GIVEN** a host without the file `plc_credential_key` and no copy of the secret files that holds it
- **WHEN** the operator follows the section "Create a new PLC credential key"
- **THEN** the operator creates a new key and gets the list of live machines with a stored PLC password
- **AND** the operator runs the key check again at the place where it failed
- **AND** after the upgrade, a person with `MachineManage` enters the PLC password again for each listed machine

#### Scenario: Bad key file in the block of step 6
- **GIVEN** an upgrade after step 5 whose form check of the block "Key file of step 6" prints `invalid`
- **AND** no copy of the secret files holds the key
- **WHEN** the operator follows step 4 of that block to the section "Create a new PLC credential key"
- **THEN** step 3 of the section moves the bad file into a kept directory, and step 4 creates a new key
- **AND** step 6 of the section tells the operator to change into the directory `deploy/` of the new release and to load its `.env`
- **AND** step 6 of the section sends the operator back to step 1 of the block and not to step 1 of "Upgrade"
- **AND** no step of that path checks the tag in `.env`

#### Scenario: Runbook text test of the lost-key section
- **GIVEN** a copy of the section "Create a new PLC credential key" that differs in one line from the text of the design
- **AND** another copy whose step 6 goes back to the block without the change into the directory of the new release
- **AND** another copy whose step 1 restores the whole copy of the secret files, or runs step 4 of the block
- **AND** another copy without the notice to the owner after the output `moved`
- **AND** another copy whose step 1 restores a file not as a regular file, or has no route after an error of the restore
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

### Requirement: Failed rollback restore after a failed upgrade
The rollback step that sets the new tag again SHALL apply only to the rollback of §7.10 step 6. After a failed upgrade, a failed check or a failed restore of the `_premigrate` set SHALL keep the previous tag in `deploy/.env`. It SHALL keep `COMPOSE_FILE` there only when the probe found no tag check. The operator SHALL then start only `backup` again (R31, R34, ADR-0238).

#### Scenario: Failed check after a failed upgrade
- **GIVEN** `deploy/.env` with the previous tag after a failed command 1 or 2 of the upgrade, and `COMPOSE_FILE` when the probe found no tag check
- **WHEN** `restore-volume --check-only <stamp>` of the `_premigrate` restore exits with a code other than 0
- **THEN** `deploy/.env` keeps the previous tag and each line `COMPOSE_FILE` that it holds
- **AND** the operator starts only `backup` again with the previous image
- **AND** the running `app` of the previous image stays unchanged

#### Scenario: Failed full restore after a failed upgrade
- **GIVEN** `deploy/.env` with the previous tag after a failed command 1 or 2 of the upgrade, and `COMPOSE_FILE` when the probe found no tag check
- **AND** a pass of the check
- **WHEN** `restore-volume <stamp>` of the `_premigrate` set exits with a code other than 0
- **THEN** `deploy/.env` keeps the previous tag and each line `COMPOSE_FILE` that it holds
- **AND** the operator runs `docker compose rm -s -f app`
- **AND** the operator starts only `backup` again with the previous image
- **AND** `app` stays stopped

#### Scenario: Failed upgrade with the probe result check
- **GIVEN** a failed upgrade whose probe of the previous image printed `check`
- **WHEN** the operator reads the state of `deploy/.env` in the runbook or in `reliability.md` §7.10
- **THEN** `deploy/.env` holds the previous tag and no line `COMPOSE_FILE`

#### Scenario: Runbook text test of the state after a failed upgrade
- **GIVEN** a copy of the runbook or of `reliability.md` that drops the probe condition of `COMPOSE_FILE` from a pinned sentence
- **AND** another copy that changes one of the three sentences of `reliability.md` §7.10 step 6 on an image without the tag check
- **AND** another copy whose state sentence permits `COMPOSE_FILE` after either probe result, or whose item has a sentence that negates it
- **WHEN** the CI job runs `deploy/ci/test_failed_upgrade_state_text.py`
- **THEN** the test fails for each copy

## RENAMED Requirements

- FROM: `### Requirement: Key file check of the upgrade from 0.9.0`
- TO: `### Requirement: Key file check of the upgrade`

## REMOVED Requirements

### Requirement: Start release of the upgrade to 0.10.0
**Reason**: Release 0.10.1 has the start release 0.10.0 (ADR-0238 (a)). The runbook of tag `v0.10.0` keeps the upgrade from 0.9.0.
**Migration**: The requirement "Start release of the upgrade to 0.10.1" holds the rule. An installation of 0.9.0 uses the runbook of tag `v0.10.0` first.
