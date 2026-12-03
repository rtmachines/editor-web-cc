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
Before an installation of 0.8.0 or 0.9.0 uses the runbook of tag `v0.9.0` or `v0.10.0`, the operator SHALL check the file `plc_credential_key` with `test -s`. Each referral to these two tags SHALL hold this check. A missing or empty file SHALL stop the operator. The runbook SHALL then name the key recovery, the copies of the secret files, and the new-key section (R31, R34, ADR-0236, ADR-0238).

#### Scenario: Upgrade from 0.9.0 without a key file
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0`
- **AND** the file `plc_credential_key` is missing or empty in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.1
- **THEN** the check of the PLC credential key stops the operator before the runbook of tag `v0.10.0`
- **AND** the runbook sends the operator to the section "Recover the PLC credential key from the running app" first
- **AND** `.env`, the images, the key file, and the database do not change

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
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py`
- **THEN** the test fails for each copy

### Requirement: Recovery of the PLC credential key from the running app
After a failed key check, the runbook SHALL tell the operator to keep `app` running and to copy the key from the running `app` first. The copy SHALL use a helper container of `recipe-pgtools` in the PID namespace of `app` and write a new file. The operator SHALL check its size and its form and set the owner `65532` and the mode `0400`. A recovered key SHALL need no new key and no new password entry (R31, R34, A47, ADR-0238).

#### Scenario: Removed key file and a running app
- **GIVEN** a running `app` that started with the file `plc_credential_key`
- **AND** the host file is removed
- **WHEN** the operator follows the section "Recover the PLC credential key from the running app"
- **THEN** the new file holds one line of 64 lower-case hex characters, with the owner `65532` and the mode `0400`
- **AND** the operator starts the upgrade again at the check before step 1 and creates no new key

#### Scenario: Truncated key file
- **GIVEN** a running `app` whose host file `plc_credential_key` is truncated to 0 bytes
- **WHEN** the operator follows the section "Recover the PLC credential key from the running app"
- **THEN** the check of the new file fails, and the operator removes the new file
- **AND** the operator continues with the copies of the secret files

#### Scenario: Runbook text test of the recovery
- **GIVEN** a copy of the runbook whose recovery command lacks `--cap-add SYS_PTRACE`, `--user 0`, or the path `/proc/1/root/run/secrets/plc_credential_key`
- **AND** another copy without the size check, the form check, or `umask 077`
- **AND** another copy whose failed key check does not tell the operator to keep `app` running
- **AND** another copy whose section "Create a new PLC credential key" creates a key before the link to the recovery
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

### Requirement: Failed migrate of a release without a migration
This rule applies to a failed `migrate` of a release without a migration. Part 4 of step 12 of "Upgrade" SHALL tell the operator to keep the running `app` and to restore no set. The schema of the database SHALL stay unchanged (R31, ADR-0083, ADR-0238).

#### Scenario: Failed migrate of 0.10.1
- **GIVEN** an upgrade from 0.10.0 to 0.10.1 whose `migrate` fails
- **WHEN** the operator does the parts of step 12
- **THEN** `app` of 0.10.0 keeps running, and the operator restores no `_premigrate` set

#### Scenario: Runbook text test of the failed migrate
- **GIVEN** a copy of the runbook without that sentence of part 4 of step 12, or with a negated form of it
- **WHEN** the CI job runs `deploy/ci/test_rollback_path_text.py`
- **THEN** the test fails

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
The upgrade section of the runbook SHALL tell the operator to check the file `plc_credential_key` with `test -s` before step 1. A failed check SHALL stop the upgrade before step 1 and keep `app` running. The runbook SHALL then name the key recovery and the copies of the secret files. The block "Key file of step 6" SHALL create no key and SHALL NOT expect a `SettingChanged` entry for this key (R31, R34, A47).

#### Scenario: Missing key file
- **GIVEN** a host of the start release without the file `plc_credential_key` in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator starts the upgrade section
- **THEN** the check before step 1 stops the upgrade
- **AND** `.env`, the images, and the database do not change, and no command writes a new key

#### Scenario: Existing key file
- **GIVEN** a host of the start release with a valid file `plc_credential_key`
- **WHEN** the operator follows the check before step 1 and the block "Key file of step 6"
- **THEN** the block checks the size, the form, the owner, and the mode of the file and changes no byte of it

#### Scenario: Runbook text test of the key check
- **GIVEN** a copy of the runbook with a changed check before step 1
- **AND** the check tests another file, has no stop, or has no link to the secret copies
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails

#### Scenario: Runbook text test of the instruction before step 1
- **GIVEN** a copy of the runbook without the sentence "Before step 1, run the check of the PLC credential key"
- **AND** that sentence is the line before the fence of the check
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py`
- **THEN** the test fails

#### Scenario: Runbook text test of the key block
- **GIVEN** a copy of the block "Key file of step 6" with the command `openssl rand` or the text `SettingChanged`
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails

### Requirement: New PLC credential key after a lost key
The runbook SHALL hold the section "Create a new PLC credential key". It SHALL apply only when the recovery from the running `app` fails and no copy of the secret files holds the key. It SHALL create a new key on purpose and list each live machine with a stored PLC password. Each listed machine SHALL get a new password entry (R31, R34, A47, ADR-0238).

#### Scenario: No copy holds the key
- **GIVEN** a host without the file `plc_credential_key` and no copy of the secret files that holds it
- **AND** the recovery from the running `app` gives no valid key
- **WHEN** the operator follows the section "Create a new PLC credential key"
- **THEN** the operator creates a new key and gets the list of live machines with a stored PLC password
- **AND** the operator starts the upgrade again at the check before step 1
- **AND** after the upgrade, a person with `MachineManage` enters the PLC password again for each listed machine

#### Scenario: Runbook text test of the lost-key section
- **GIVEN** a copy of the section without the search of the secret copies, the list query, or the new password entry
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails

## RENAMED Requirements

- FROM: `### Requirement: Key file check of the upgrade from 0.9.0`
- TO: `### Requirement: Key file check of the upgrade`

## REMOVED Requirements

### Requirement: Start release of the upgrade to 0.10.0
**Reason**: Release 0.10.1 has the start release 0.10.0 (ADR-0238 (a)). The runbook of tag `v0.10.0` keeps the upgrade from 0.9.0.
**Migration**: The requirement "Start release of the upgrade to 0.10.1" holds the rule. An installation of 0.9.0 uses the runbook of tag `v0.10.0` first.
