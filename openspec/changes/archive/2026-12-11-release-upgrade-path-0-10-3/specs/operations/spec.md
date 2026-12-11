## ADDED Requirements

### Requirement: Rollback from 0.10.3 to 0.10.2
The runbook SHALL hold a text for the rollback from 0.10.3 to 0.10.2. The text SHALL say that release 0.10.3 adds no migration. The rollback SHALL skip every count and every adapter step and SHALL need no restore. The operator SHALL start `app` of 0.10.2 with the subsection "Start steps of both rollbacks". The text SHALL name no page, because 0.10.3 changes no form (R31, R34, ADR-0246).

#### Scenario: Rollback with the start steps
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.3`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.3`
- **WHEN** the operator follows the runbook section "Rollback" for a rollback to 0.10.2
- **THEN** the runbook asks for no count and sends the operator to the subsection "Start steps of both rollbacks"
- **AND** `app` runs the image `recipe-server:0.10.2`, and `.env` keeps `RECIPE_VERSION=0.10.3`

#### Scenario: Open page after the rollback
- **GIVEN** a person with a page that 0.10.3 rendered
- **WHEN** the operator follows the runbook for a rollback from 0.10.3 to 0.10.2
- **THEN** the rollback text of 0.10.3 names no page and tells no person to load a page again

#### Scenario: No adapter step
- **GIVEN** a site with an adapter that reads the v2 connection route
- **WHEN** the operator follows the runbook and the adapter guide for a rollback from 0.10.3 to 0.10.2
- **THEN** the section "Roll back the code" of the adapter guide says that this rollback uses no step of that section
- **AND** the adapter keeps its route

#### Scenario: Runbook text test of the rollback text of 0.10.3
- **GIVEN** a copy of the runbook without the rollback text from 0.10.3 to 0.10.2
- **AND** another copy whose rollback text of 0.10.3 holds a count, an SQL fence, or one more sentence
- **AND** another copy without the paragraph that keeps the text of 0.10.2 as a reference
- **AND** another copy with one more paragraph between that reference paragraph and the text of 0.10.2
- **AND** another copy whose lead of the section "Roll back on the newer schema" lacks the rollback from 0.10.3
- **AND** another copy whose adapter guide lacks the sentence of the rollback from 0.10.3
- **AND** another copy whose adapter guide lacks the related-ADR item of ADR-0246, or names another link in it
- **WHEN** the CI job runs `deploy/ci/test_rollback_0_10_2_text.py`
- **THEN** the test fails for each copy

### Requirement: Index steps after a successful migrate of tag v0.10.1
The lead of "Upgrade" and the S7 record check section SHALL name the index steps of step 11 for an installation of 0.10.0. The operator SHALL do them after exit code 0 of `migrate` of the runbook of tag `v0.10.1`. They SHALL replace the index steps of that runbook. Then the operator SHALL continue that runbook after its step 11. The host SHALL need no file of `migrations/` (R31, ADR-0233, ADR-0242, ADR-0246).

#### Scenario: Exit code 0 of the upgrade to 0.10.1 after a drop of the INVALID index
- **GIVEN** an installation of 0.10.0 that follows the lead of 0.10.3 to the runbook of tag `v0.10.1`
- **AND** a host that holds only the directory `deploy/`
- **AND** the `migrate` of that runbook drops the INVALID index `parameter_plc_symbol_ci_unique` and exits with code 0
- **WHEN** the operator reaches step 11 of that runbook
- **THEN** the lead of 0.10.3 sends the operator to the index steps of its step 11
- **AND** the operator does not use the index steps of that runbook
- **AND** the operator runs the create command of step 11 of 0.10.3 and needs no file of `migrations/`
- **AND** the query prints `true` before the operator continues that runbook after its step 11

#### Scenario: Valid index after exit code 0 of the upgrade to 0.10.1
- **GIVEN** an upgrade with the runbook of tag `v0.10.1` whose `migrate` exits with code 0 and whose index is valid
- **WHEN** the operator does the index steps of step 11 of 0.10.3
- **THEN** the query prints `true`, and the operator runs no statement on the index

#### Scenario: Runbook text test of the index steps after exit code 0 of tag v0.10.1
- **GIVEN** a copy of the runbook whose lead paragraph of tag `v0.10.1` lacks the sentence of the index steps after exit code 0
- **AND** another copy whose paragraph after the S7 chain lacks that sentence
- **AND** another copy without the sentence "Then continue that runbook after its step 11." in one of these two paragraphs
- **WHEN** the CI job runs `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy

## MODIFIED Requirements

### Requirement: Start release of the upgrade to 0.10.3
The runbook SHALL permit the upgrade to 0.10.3 only from a running 0.10.2. Else it SHALL stop the upgrade. After a rollback on the newer schema, it SHALL say that `app` runs 0.10.2 and SHALL tell the operator to roll forward. An installation of 0.10.1 SHALL first upgrade with the directory `deploy/` and the runbook of tag `v0.10.2`. An installation of 0.10.0 SHALL first use the runbook of tag `v0.10.1`. The older chain of ADR-0242 SHALL stay (R31, R34, ADR-0246).

#### Scenario: Upgrade from 0.10.2
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.2`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.2`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook permits the upgrade to 0.10.3

#### Scenario: Upgrade from 0.10.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook stops the upgrade to 0.10.3
- **AND** the runbook tells the operator to upgrade to 0.10.2 first with the directory `deploy/` and the runbook of tag `v0.10.2`
- **AND** the referral to the runbook of tag `v0.10.2` names 0.10.1 as the start release of that upgrade
- **AND** the runbook tells the operator to prepare the shell of `root` before that runbook

#### Scenario: Upgrade from 0.10.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.0`
- **WHEN** the operator reads the lead of the runbook section "Upgrade"
- **THEN** the runbook tells the operator to upgrade to 0.10.1 first with the directory `deploy/` and the runbook of tag `v0.10.1`
- **AND** the runbook tells the operator to prepare the shell of `root` before that runbook
- **AND** the runbook names the index steps of step 11 for a failed `migrate` of that runbook
- **AND** the runbook names the same index steps after exit code 0 of `migrate` of that runbook

#### Scenario: Upgrade from 0.9.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0`
- **WHEN** the operator reads the lead of the runbook section "Upgrade"
- **THEN** the runbook tells the operator to upgrade to 0.10.0 first with the runbook of tag `v0.10.0`
- **AND** the runbook tells the operator to run the check of the PLC credential key before that upgrade

#### Scenario: Upgrade from 0.8.0 with a valid key file
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.8.0`
- **AND** its file `plc_credential_key` passes the key check and steps 1 to 3 of the block "Key file of step 6"
- **WHEN** the operator reads the lead of the runbook section "Upgrade"
- **THEN** the runbook tells the operator to upgrade to 0.9.0 first with the runbook of tag `v0.9.0`
- **AND** then to 0.10.0 with the runbook of tag `v0.10.0`, and then to 0.10.1 with the runbook of tag `v0.10.1`
- **AND** then to 0.10.2 with the runbook of tag `v0.10.2`

#### Scenario: Upgrade after a rollback on the newer schema
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.2` after a rollback on the newer schema
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.3`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook says that `app` runs 0.10.2 and stops the upgrade to 0.10.3
- **AND** the runbook tells the operator to roll forward with `docker compose up -d --no-deps app`

#### Scenario: Runbook text test of the start release
- **GIVEN** a copy of the runbook whose section "Upgrade" names 0.10.1 as the start release
- **AND** another copy whose lead lacks the upgrade from 0.10.0 to 0.10.1 with the runbook of tag `v0.10.1`
- **AND** another copy whose start sentence lacks `ADR-0246 (a)`
- **WHEN** the CI job runs `deploy/ci/test_upgrade_path_text.py` and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy

#### Scenario: Runbook text test of the start release values
- **GIVEN** a copy of the runbook with one changed value of the start release in the section "Upgrade"
- **AND** the value is the target of the lead, the release of step 2, or the state of `app` after a rollback
- **AND** another copy has a changed value in a skip of the S7 record check, the probe image, or an image of step 12
- **AND** another copy names the probe result `no-check` for `recipe-pgtools:0.10.2`
- **AND** another copy without the sentence "That runbook checks the file `plc_credential_key` itself before its step 1." after the referral to tag `v0.10.2`
- **AND** another copy with that sentence in the paragraph of tag `v0.9.0` and not after the referral to tag `v0.10.1`
- **AND** another copy whose lead or S7 chain names a wrong tag for one upgrade, such as tag `v0.10.0` for the upgrade from 0.8.0
- **AND** another copy whose lead swaps the tags `v0.9.0` and `v0.10.0`, or whose S7 chain swaps the upgrades to 0.9.0 and to 0.10.0
- **AND** another copy whose lead swaps the tags `v0.10.1` and `v0.10.2`
- **AND** another copy whose referral to the runbook of tag `v0.10.1` does not name 0.10.0
- **AND** another copy whose referral to the runbook of tag `v0.10.2` does not name 0.10.1
- **AND** another copy whose step 2 reads `.env.example`, or names `RECIPE_VERSION=0.10.20` or `recipe-server:0.10.20` as the output
- **AND** another copy whose step 2 runs its commands in the directory `deploy/` of the new release
- **AND** another copy with a fourth line in the first paragraph of step 2 that reads `.env.example`
- **AND** another copy with a separate paragraph of step 2 after the roll-forward line that reads `.env.example`
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py` and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy

### Requirement: Rollback from 0.10.1 to 0.10.0
The runbook SHALL keep the text of the rollback from 0.10.1 to 0.10.0 as a reference. It SHALL say that 0.10.1 adds no migration. This rollback SHALL skip every count and every adapter step, SHALL need no restore, and SHALL use the "Start steps of both rollbacks". It SHALL tell each person with an open connection form to load the connection page again. A paragraph directly before it SHALL say that it does not apply to a rollback from 0.10.2 or 0.10.3 (R31, R34, ADR-0238, ADR-0242, ADR-0246).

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

#### Scenario: Rollback from 0.10.2
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.2`
- **WHEN** the operator reads the rollback text from 0.10.1 to 0.10.0
- **THEN** the paragraph directly before that text says that it does not apply to a rollback from 0.10.2
- **AND** the texts of the rollbacks to 0.9.0 and to 0.8.0 also say that they do not apply to a rollback from 0.10.2

#### Scenario: Rollback from 0.10.3
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.3`
- **WHEN** the operator reads the rollback text from 0.10.1 to 0.10.0
- **THEN** the paragraph directly before that text says that it does not apply to a rollback from 0.10.2 or 0.10.3
- **AND** the texts of the rollbacks to 0.9.0 and to 0.8.0 also say that they do not apply to a rollback from 0.10.3

#### Scenario: Runbook text test of the rollback text
- **GIVEN** a copy of the runbook without the rollback text to 0.10.0
- **AND** another copy whose rollback text to 0.10.0 holds a count, an adapter step, or an SQL fence
- **AND** another copy whose rollback text to 0.10.0 holds an adapter step as a sentence without a link
- **AND** another copy whose text from 0.10.0 to 0.9.0 says that it applies to a rollback from 0.10.1
- **AND** another copy whose text from 0.10.0 to 0.9.0 or from 0.9.0 to 0.8.0 does not name 0.10.2, or does not name 0.10.3
- **AND** another copy whose rollback text to 0.10.0 restores the `_premigrate` set or names 0.9.0 as the previous release
- **AND** another copy whose rollback text to 0.10.0 names a count or an adapter step in prose
- **AND** another copy whose adapter guide names a step of the section "Roll back the code" for the rollback from 0.10.1
- **WHEN** the CI job runs `deploy/ci/test_rollback_0_10_1_text.py`
- **THEN** the test fails for each copy

### Requirement: Key check before the runbook of an older tag
Before the runbook of `v0.9.0` or `v0.10.0`, the operator SHALL check `plc_credential_key` in the prepared shell of `root`. It SHALL be a non-empty regular file, not a link. Each referral to these tags SHALL hold this check. A referral to `v0.10.1` or `v0.10.2` SHALL need none. Then steps 1 to 3 of the block "Key file of step 6" SHALL print `valid` and `400 65532`. A failed check SHALL stop the operator and lead to step 1 of the new-key section (R31, R34, ADR-0236, ADR-0238, ADR-0242, ADR-0246).

#### Scenario: Upgrade from 0.9.0 without a key file
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0`
- **AND** the file `plc_credential_key` is missing or empty in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.3
- **THEN** the check of the PLC credential key stops the operator before the runbook of tag `v0.10.0`
- **AND** the key check and the stop write no key and change no `.env`, no image, and no database
- **AND** the runbook sends the operator to step 1 of the section "Create a new PLC credential key"
- **AND** when a copy of the key file exists, that step restores and checks one copy at a time
- **AND** that step stops at the first copy that passes, or after each copy fails
- **AND** when no copy exists or each copy fails, a new key of that section needs the agreement of the owner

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
- **WHEN** the operator reads the runbook section "Upgrade" or the S7 record check section of 0.10.3
- **THEN** the check of the PLC credential key stops the operator before the runbook of tag `v0.9.0`
- **AND** no command writes a new key

#### Scenario: Upgrade from 0.10.0 with the runbook of tag v0.10.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.0`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.3
- **THEN** the runbook sends the operator to the runbook of tag `v0.10.1` without a key check of 0.10.3 before it
- **AND** the runbook says that the runbook of tag `v0.10.1` checks the file `plc_credential_key` itself
- **AND** the runbook tells the operator to prepare the shell of `root` before that runbook

#### Scenario: Upgrade from 0.10.1 with the runbook of tag v0.10.2
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.3
- **THEN** the runbook sends the operator to the runbook of tag `v0.10.2` without a key check of 0.10.3 before it
- **AND** the runbook says that the runbook of tag `v0.10.2` checks the file `plc_credential_key` itself
- **AND** the runbook tells the operator to prepare the shell of `root` before that runbook

#### Scenario: Upgrade from 0.7.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.7.1` and that has no file `plc_credential_key`
- **WHEN** the operator reads the S7 record check section of 0.10.3
- **THEN** the runbook sends the operator to the runbook of tag `v0.8.0` without a key check
- **AND** the key check applies before the later upgrades with the runbook of tag `v0.9.0` and `v0.10.0`
- **AND** the chain of that section ends with the runbook of tag `v0.10.2`

#### Scenario: Runbook text test of the key check of an older tag
- **GIVEN** a copy of the runbook without the key check sentence of the lead, or without the stop sentence after it
- **AND** another copy whose key check sentence lacks 0.8.0, says "skip the check", or whose stop sentence holds a negation
- **AND** another copy with a referral to the runbook of tag `v0.9.0` or `v0.10.0` in a paragraph without a key check
- **AND** another copy whose fence of the key check holds the command as a comment
- **AND** another copy with a key check sentence in the paragraph of the referral to tag `v0.8.0`
- **AND** another copy whose stop sentence names another check, or whose S7 key check applies only to a site with a key file
- **AND** another copy with one more sentence in the paragraph of the referral to tag `v0.8.0`, or with a changed probe sentence of `recipe-pgtools:0.10.2`
- **AND** another copy whose S7 key check sentence cites `ADR-0246 (a)` in place of `ADR-0242 (a)`
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py` and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy
- **AND** a referral to the runbook of tag `v0.10.1` or `v0.10.2` without a key check passes the test

### Requirement: Failed migrate of a release without a migration
This rule applies to a failed `migrate` of a release without a migration. Part 4 of step 12 SHALL tell the operator to keep the running `app` and to restore no set. The operator SHALL then start again at step 1 in the directory of the running `app`. Each runbook text that offers a `_premigrate` restore after a failed `migrate` SHALL limit it to a release with a migration (R31, ADR-0083, ADR-0238, ADR-0242, ADR-0246).

#### Scenario: Failed migrate of 0.10.1
- **GIVEN** an upgrade from 0.10.0 to 0.10.1 with the runbook of tag `v0.10.1` whose `migrate` fails
- **WHEN** the operator does the parts of step 12 of that runbook
- **THEN** `app` of 0.10.0 keeps running, and the operator restores no `_premigrate` set
- **AND** the operator changes into the directory `deploy/` that started the running `app`, loads its `.env`, and starts the upgrade again at step 1

#### Scenario: Failed migrate of 0.10.2
- **GIVEN** an upgrade from 0.10.1 to 0.10.2 with the runbook of tag `v0.10.2` whose `migrate` fails
- **WHEN** the operator does the parts of step 12 of that runbook
- **THEN** `app` of 0.10.1 keeps running, and the operator restores no `_premigrate` set
- **AND** the operator prepares the shell of `root`, does the index steps of step 11, and starts the upgrade again at step 1

#### Scenario: Failed migrate of 0.10.3
- **GIVEN** an upgrade from 0.10.2 to 0.10.3 whose `migrate` fails
- **WHEN** the operator does the parts of step 12
- **THEN** `app` of 0.10.2 keeps running, and the operator restores no `_premigrate` set
- **AND** the operator prepares the shell of `root`, does the index steps of step 11, and starts the upgrade again at step 1

#### Scenario: Runbook text test of the failed migrate
- **GIVEN** a copy of the runbook without that sentence of part 4 of step 12, or with a negated form of it
- **AND** another copy whose part 4 offers the restore without the condition of a release with a migration
- **AND** another copy whose case "Step 11 fails" or whose lead of "Roll back with the _premigrate set" lacks that condition
- **AND** another copy with one more line in the list item "Step 11 fails", also after a blank line and a tab
- **AND** another copy with a changed condition before "Choose one of two actions", or with a third item in the path list of "Rollback"
- **AND** another copy whose lead of "Roll back with the _premigrate set" holds "Use this restore for 0.10.2 as well."
- **AND** another copy whose lead of "Roll back with the _premigrate set" holds "Use this restore for 0.10.3 as well."
- **AND** another copy whose first paragraph of "Roll back with the _premigrate set" holds a fourth restore condition
- **AND** another copy with a new paragraph "Use this restore after every failed upgrade." in that lead before "Use these placeholders"
- **AND** another copy with that paragraph after the last placeholder, directly before step 1
- **WHEN** the CI job runs `deploy/ci/test_rollback_path_text.py`, `deploy/ci/test_rollback_entry_text.py`, and `deploy/ci/test_premigrate_lead_text.py`
- **THEN** the test fails for each copy

### Requirement: Rollback from 0.10.2 to 0.10.1
The runbook SHALL keep the text of the rollback from 0.10.2 to 0.10.1 as a reference. It SHALL say that 0.10.2 adds no migration. This rollback SHALL skip every count and every adapter step and SHALL need no restore. It SHALL name each page whose save or form link 0.10.1 can refuse and tell how to load it again. A paragraph directly before it SHALL say that it does not apply to a rollback from 0.10.3 (R31, R34, ADR-0242, ADR-0246).

#### Scenario: Rollback with the start steps
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.2`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.2`
- **WHEN** the operator follows the runbook section "Rollback" for a rollback to 0.10.1
- **THEN** the runbook asks for no count and sends the operator to the subsection "Start steps of both rollbacks"
- **AND** `app` runs the image `recipe-server:0.10.1`, and `.env` keeps `RECIPE_VERSION=0.10.2`

#### Scenario: Open page after the rollback
- **GIVEN** a person with a machine page that 0.10.2 rendered with the field `machine_id`
- **WHEN** the operator follows the runbook for a rollback from 0.10.2 to 0.10.1
- **THEN** the rollback text names the machine page, the unit tree page, the unit page, and the new unit form
- **AND** it names the type list, the type page, the type form, and the new recipe page
- **AND** the rollback text tells the operator that each person with one of these pages open loads that page again

#### Scenario: Open form with machine_id in its address after the rollback
- **GIVEN** a person with the type form that a link of 0.10.2 opened with the query value `machine_id` in its address
- **WHEN** the operator follows the runbook for a rollback from 0.10.2 to 0.10.1
- **THEN** the rollback text says that 0.10.1 can refuse a reload of that form
- **AND** the rollback text tells the person to load the page with the form link again and to open the form from there

#### Scenario: No adapter step
- **GIVEN** a site with an adapter that reads the v2 connection route
- **WHEN** the operator follows the runbook and the adapter guide for a rollback from 0.10.2 to 0.10.1
- **THEN** the section "Roll back the code" of the adapter guide says that this rollback uses no step of that section
- **AND** the adapter keeps its route

#### Scenario: Rollback from 0.10.3
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.3`
- **WHEN** the operator reads the rollback text from 0.10.2 to 0.10.1
- **THEN** the paragraph directly before that text says that it does not apply to a rollback from 0.10.3

#### Scenario: Runbook text test of the rollback text of 0.10.2
- **GIVEN** a copy of the runbook without the rollback text from 0.10.2 to 0.10.1
- **AND** another copy whose rollback text of 0.10.2 holds a count, an SQL fence, or one more sentence
- **AND** another copy whose list of open pages lacks one page, or whose text lacks the sentence on a reload of a form
- **AND** another copy without the paragraph that keeps the text of 0.10.1 as a reference
- **AND** another copy with one more paragraph between that reference paragraph and the text of 0.10.1
- **AND** another copy whose lead of the section "Roll back on the newer schema" lacks the rollback from 0.10.2
- **AND** another copy whose adapter guide lacks the sentence of the rollback from 0.10.2
- **AND** another copy whose adapter paragraph of 0.10.2 says "Switch each adapter to v1" in place of "Each adapter keeps its route."
- **AND** another copy whose adapter guide lacks the related-ADR item of ADR-0242, or names another link in it
- **WHEN** the CI job runs `deploy/ci/test_rollback_0_10_2_text.py`
- **THEN** the test fails for each copy

### Requirement: Prepared shell of the key check
Before each key check and each upgrade with an older runbook, the operator SHALL prepare one shell of `root` with one command and use it. That command SHALL unset `RECIPE_SECRETS_DIR`, change into the directory `deploy/` of the label `com.docker.compose.project.working_dir` of the running `app`, and load its `.env`. It SHALL print `loaded` only when each part passes and the variable is not empty. Else the operator SHALL run no key check and no older runbook (R31, R34, ADR-0242).

#### Scenario: Stale RECIPE_SECRETS_DIR before the runbook of tag v0.10.0
- **GIVEN** an installation of 0.9.0 whose `.env` names a `RECIPE_SECRETS_DIR` without the file `plc_credential_key`
- **AND** the shell of the operator holds an older `RECIPE_SECRETS_DIR` that names another directory with a valid key file
- **WHEN** the operator follows the lead of the runbook section "Upgrade" of 0.10.3
- **THEN** the command of the shell prints `loaded` and the directory of the running `app`
- **AND** the key check in that shell prints `exit 1` and stops the operator before the runbook of tag `v0.10.0`

#### Scenario: Stale RECIPE_SECRETS_DIR before the runbook of tag v0.10.1
- **GIVEN** an installation of 0.10.0 whose `.env` names a `RECIPE_SECRETS_DIR` with a valid file `plc_credential_key`
- **AND** the shell of the operator holds an older `RECIPE_SECRETS_DIR` that names another directory without that file
- **WHEN** the operator follows the lead of the runbook section "Upgrade" of 0.10.3 to the runbook of tag `v0.10.1`
- **THEN** the operator prepares the shell of `root` before that runbook and does that runbook in that shell
- **AND** the key check of that runbook prints `exit 0`, and no step of its new-key section moves the key file

#### Scenario: Failed load of .env
- **GIVEN** a shell whose `RECIPE_SECRETS_DIR` names a directory with a valid key file
- **AND** the directory `deploy/` of the running `app` has no `.env` that the shell can load
- **WHEN** the operator runs the command of the shell
- **THEN** the command prints `not loaded`
- **AND** the operator does not use a value of `RECIPE_SECRETS_DIR` that the shell keeps
- **AND** the operator runs no key check and no runbook of an older tag
- **AND** the operator does not go to the new-key section, because the stop is not a failed key check

#### Scenario: Empty setting in .env
- **GIVEN** an empty shell, and a `.env` of the running `app` without a value of `RECIPE_SECRETS_DIR`
- **WHEN** the operator runs the command of the shell
- **THEN** the command prints `not loaded`
- **AND** the operator runs no key check, corrects the cause, and runs the command again

#### Scenario: No single container of app
- **GIVEN** a host with no running container of `app`, or with two containers of `app` in the project `recipe-editor`
- **WHEN** the operator runs the command of the shell
- **THEN** the command prints `not loaded` and changes no directory

#### Scenario: Second shell of root
- **GIVEN** an operator who prepared one shell of `root` and then opens a second shell for the key check
- **WHEN** the operator follows the runbook section "Upgrade" of 0.10.3
- **THEN** the runbook tells the operator to prepare that second shell with the command before the check

#### Scenario: Runbook text test of the prepared shell
- **GIVEN** a copy of the runbook without the text of the shell before the line of the key check
- **AND** another copy whose text of the shell stands after the fence of the key check
- **AND** another copy whose command lacks `unset RECIPE_SECRETS_DIR`, the label `com.docker.compose.project.working_dir`, or the test of an empty value
- **AND** another copy whose command loads the `.env` of the directory `deploy/` of the new release
- **AND** another copy whose first sentence lacks "each upgrade with the runbook of an older tag"
- **AND** another copy whose paragraph "When the output has no line `exit`" sends the operator to `. ./.env` in place of the command
- **AND** another copy whose command lacks the compare with the mount `/run/secrets/login_hmac_key`
- **AND** another copy whose text after the fence lacks the sentence on a value that the shell keeps
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

#### Scenario: Runbook text test of the shell at each handoff
- **GIVEN** a copy of the runbook whose lead paragraph of tag `v0.10.1` or of tag `v0.10.2` lacks the sentence of the shell
- **AND** another copy whose lead of the S7 record check section lacks the paragraph of the shell after the chain
- **AND** another copy whose fence of the key check holds the command as a comment while the fence of the shell comes first
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py` and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy
- **AND** a copy with the correct fence of the shell before the correct fence of the key check passes the test

### Requirement: Index steps of each upgrade
Step 11 of the runbook section "Upgrade" SHALL hold index steps for `parameter_plc_symbol_ci_unique`. A query SHALL print `true`, `false`, or `absent`. After `absent`, the operator SHALL create the index. After `false`, the operator SHALL drop it. After each statement, the operator SHALL run the query again. The index steps SHALL end only after `true`. Each upgrade SHALL do them after exit code 0 of `migrate` (R31, ADR-0233, ADR-0242, ADR-0246).

#### Scenario: Valid index
- **GIVEN** an upgrade from 0.10.2 whose `migrate` exits with code 0 and whose index is valid
- **WHEN** the operator does the index steps of step 11
- **THEN** the query prints `true`, and the operator runs no statement on the index

#### Scenario: Absent index after exit code 0
- **GIVEN** a database of 0.10.2 without the index `parameter_plc_symbol_ci_unique`, for example after a failed `migrate` that dropped an INVALID index
- **WHEN** `migrate` of 0.10.3 exits with code 0 and the operator does the index steps of step 11
- **THEN** the query prints `absent`, and the operator runs the create command of step 11
- **AND** the next query prints `true`

#### Scenario: INVALID index after a failed create
- **GIVEN** a create of the index that failed and left it INVALID
- **WHEN** the operator runs the query again
- **THEN** the query prints `false`, and the operator runs `DROP INDEX CONCURRENTLY IF EXISTS` on the index
- **AND** the next query prints `absent`, and the operator creates the index again

### Requirement: Commands of the index steps
Step 11 SHALL give the create and the drop of the index steps as `psql` commands, because the host holds only `deploy/`. The SQL of the create command SHALL equal the statement of migration `0023`. The case "Step 11 fails" SHALL send an index error after exit code 0 of `migrate` to sub-step 5 of the index steps. It SHALL NOT send it to step 12 (R31, ADR-0233, ADR-0242).

#### Scenario: Absent index on a host with only the directory deploy/
- **GIVEN** a host that holds only the directory `deploy/` of the new release
- **AND** the query of the index steps prints `absent`
- **WHEN** the operator does sub-step 3 of the index steps
- **THEN** the operator runs the create command of step 11 and needs no file of `migrations/`
- **AND** the next query prints `true`

#### Scenario: Error of an index command after exit code 0 of migrate
- **GIVEN** an upgrade from 0.10.2 whose `migrate` exits with code 0
- **AND** a command of the index steps gives an error
- **WHEN** the operator reads the case "Step 11 fails"
- **THEN** the runbook sends the operator to sub-step 5 of the index steps and not to step 12
- **AND** the operator corrects the cause and runs the query again, or keeps `app` running and tells the owner

#### Scenario: Runbook text test of the commands of the index steps
- **GIVEN** a copy of the runbook whose create command differs from the statement of migration `0023`
- **AND** the copy names another column, lacks `WHERE` or `UNIQUE`, or names `public.parameter`
- **AND** another copy whose step 11 lacks the drop command
- **AND** another copy whose case "Step 11 fails" lacks the sentence of the index steps
- **WHEN** the CI job runs `deploy/ci/test_index_steps_text.py`
- **THEN** the test fails for each copy

### Requirement: Index steps after a failed migrate
After a failed `migrate` of 0.10.3, part 4 of step 12 SHALL say that no migration changes the schema. Its skip sentence SHALL name only the restore of part 4. It SHALL send the operator to the index steps of step 11 before the sentence of the new start at step 1. The leads of "Upgrade" and of the S7 record check section SHALL name them for a failed `migrate` of tag `v0.10.1` (R31, ADR-0233, ADR-0238, ADR-0242, ADR-0246).

#### Scenario: Failed migrate of 0.10.2 after a drop of the INVALID index
- **GIVEN** an upgrade from 0.10.1 to 0.10.2 with the runbook of tag `v0.10.2` whose `migrate` drops the INVALID index `parameter_plc_symbol_ci_unique` and then fails
- **WHEN** the operator does part 4 of step 12 of that runbook
- **THEN** the runbook says that no migration changes the schema
- **AND** the runbook tells the operator to prepare the shell of `root` and to do the index steps of step 11
- **AND** the runbook tells the operator to start the upgrade again at step 1 only after these steps

#### Scenario: Failed migrate of 0.10.3 after a drop of the INVALID index
- **GIVEN** an upgrade from 0.10.2 to 0.10.3 whose `migrate` drops the INVALID index `parameter_plc_symbol_ci_unique` and then fails
- **WHEN** the operator does part 4 of step 12
- **THEN** the runbook says that no migration changes the schema
- **AND** the runbook tells the operator to prepare the shell of `root` and to do the index steps of step 11
- **AND** the runbook tells the operator to start the upgrade again at step 1 only after these steps

#### Scenario: Failed migrate of the upgrade to 0.10.1 after a drop of the INVALID index
- **GIVEN** an installation of 0.10.0 that follows the lead of 0.10.3 to the runbook of tag `v0.10.1`
- **AND** the `migrate` of that runbook drops the INVALID index `parameter_plc_symbol_ci_unique` and then fails
- **WHEN** the operator does part 4 of step 12 of that runbook
- **THEN** the lead of 0.10.3 names the index steps of its step 11 for the time before the new start of that runbook
- **AND** the index is valid before that runbook starts again at step 1

#### Scenario: Runbook text test of the index steps
- **GIVEN** a copy of the runbook whose step 11 lacks the query, the value `absent`, or the step after `false`
- **AND** another copy whose part 4 says "The schema stays unchanged" or "skip this part too"
- **AND** another copy whose part 4 starts the upgrade again at step 1 before the index steps, or lacks the index steps
- **AND** another copy whose lead paragraph of tag `v0.10.1` or whose paragraph after the S7 chain lacks the sentence of the index steps
- **WHEN** the CI job runs `deploy/ci/test_rollback_path_text.py`, `deploy/ci/test_index_steps_text.py`, and `deploy/ci/test_upgrade_handoff_text.py`
- **THEN** the test fails for each copy

## RENAMED Requirements

- FROM: `### Requirement: Start release of the upgrade to 0.10.2`
- TO: `### Requirement: Start release of the upgrade to 0.10.3`

- FROM: `### Requirement: Index steps of the upgrade to 0.10.2`
- TO: `### Requirement: Index steps of each upgrade`
