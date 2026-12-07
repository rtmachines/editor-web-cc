## ADDED Requirements

### Requirement: Start release of the upgrade to 0.10.2
The runbook SHALL permit the upgrade to 0.10.2 only from a running 0.10.1. Else it SHALL stop the upgrade. After a rollback on the newer schema, it SHALL say that `app` runs 0.10.1 and SHALL tell the operator to roll forward. An installation of 0.10.0 SHALL first upgrade with the directory `deploy/` and the runbook of tag `v0.10.1`. Before that, an installation of 0.9.0 SHALL use the runbook of tag `v0.10.0`. An installation of 0.8.0 SHALL first use that of tag `v0.9.0` (R31, R34, ADR-0242).

#### Scenario: Upgrade from 0.10.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1`
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.1`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook permits the upgrade to 0.10.2

#### Scenario: Upgrade from 0.10.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.0`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook stops the upgrade to 0.10.2
- **AND** the runbook tells the operator to upgrade to 0.10.1 first with the directory `deploy/` and the runbook of tag `v0.10.1`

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

#### Scenario: Upgrade after a rollback on the newer schema
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.1` after a rollback on the newer schema
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.2`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook says that `app` runs 0.10.1 and stops the upgrade to 0.10.2
- **AND** the runbook tells the operator to roll forward with `docker compose up -d --no-deps app`

#### Scenario: Runbook text test of the start release
- **GIVEN** a copy of the runbook whose section "Upgrade" names 0.10.0 as the start release
- **AND** another copy whose lead lacks the upgrade from 0.9.0 to 0.10.0 with the runbook of tag `v0.10.0`
- **WHEN** the CI job runs `deploy/ci/test_upgrade_path_text.py`
- **THEN** the test fails for each copy

#### Scenario: Runbook text test of the start release values
- **GIVEN** a copy of the runbook with one changed value of the start release in the section "Upgrade"
- **AND** the value is the target of the lead, the release of step 2, or the state of `app` after a rollback
- **AND** another copy has a changed value in a skip of the S7 record check, the probe image, or an image of step 12
- **AND** another copy names the probe result `no-check` for `recipe-pgtools:0.10.1`
- **AND** another copy without the sentence "That runbook checks the file `plc_credential_key` itself before its step 1."
- **AND** another copy whose lead or S7 chain names a wrong tag for one upgrade, such as tag `v0.10.0` for the upgrade from 0.8.0
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py`
- **THEN** the test fails for each copy

### Requirement: Rollback from 0.10.2 to 0.10.1
The runbook SHALL hold a text for the rollback from 0.10.2 to 0.10.1. The text SHALL say that release 0.10.2 adds no migration. The rollback SHALL skip every count and every adapter step and SHALL need no restore. The operator SHALL start `app` of 0.10.1 with the subsection "Start steps of both rollbacks". The text SHALL name each page whose save or form link 0.10.1 can refuse. It SHALL tell each person with such a page open how to load it again (R31, R34, ADR-0242).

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

## MODIFIED Requirements

### Requirement: Rollback from 0.10.1 to 0.10.0
The runbook SHALL keep the text of the rollback from 0.10.1 to 0.10.0 as a reference. The text SHALL say that release 0.10.1 adds no migration. This rollback SHALL skip every count and every adapter step, SHALL need no restore, and SHALL use the "Start steps of both rollbacks". The text SHALL tell each person with an open connection form to load the connection page again. A paragraph directly before it SHALL say that it does not apply to a rollback from 0.10.2 (R31, R34, ADR-0238, ADR-0242).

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

#### Scenario: Runbook text test of the rollback text
- **GIVEN** a copy of the runbook without the rollback text to 0.10.0
- **AND** another copy whose rollback text to 0.10.0 holds a count, an adapter step, or an SQL fence
- **AND** another copy whose rollback text to 0.10.0 holds an adapter step as a sentence without a link
- **AND** another copy whose text from 0.10.0 to 0.9.0 says that it applies to a rollback from 0.10.1
- **AND** another copy whose text from 0.10.0 to 0.9.0 or from 0.9.0 to 0.8.0 does not name 0.10.2
- **AND** another copy whose rollback text to 0.10.0 restores the `_premigrate` set or names 0.9.0 as the previous release
- **AND** another copy whose rollback text to 0.10.0 names a count or an adapter step in prose
- **AND** another copy whose adapter guide names a step of the section "Roll back the code" for the rollback from 0.10.1
- **WHEN** the CI job runs `deploy/ci/test_rollback_0_10_1_text.py`
- **THEN** the test fails for each copy

### Requirement: Key check before the runbook of an older tag
Before the runbook of tag `v0.9.0` or `v0.10.0`, the operator SHALL load the `.env` of the running `app` and check the file `plc_credential_key`. It SHALL be a non-empty regular file, not a link. Each referral to these tags SHALL hold this check. A referral to `v0.10.1` SHALL need none. Then steps 1 to 3 of the block "Key file of step 6" SHALL print `valid` and `400 65532`. A failed check SHALL stop the operator and lead to step 1 of the new-key section (R31, R34, ADR-0236, ADR-0238, ADR-0242).

#### Scenario: Upgrade from 0.9.0 without a key file
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0`
- **AND** the file `plc_credential_key` is missing or empty in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.2
- **THEN** the check of the PLC credential key stops the operator before the runbook of tag `v0.10.0`
- **AND** the key check and the stop write no key and change no `.env`, no image, and no database
- **AND** the runbook sends the operator to step 1 of the section "Create a new PLC credential key"
- **AND** that step restores the saved bytes of a copy of the key file and checks them

#### Scenario: Stale RECIPE_SECRETS_DIR in the shell before the runbook of an older tag
- **GIVEN** an installation of 0.9.0 whose `.env` names a `RECIPE_SECRETS_DIR` without the file `plc_credential_key`
- **AND** the shell of the operator holds an older `RECIPE_SECRETS_DIR` that names another directory with a valid key file
- **WHEN** the operator follows the key check of the runbook section "Upgrade" of 0.10.2
- **THEN** the operator loads the `.env` of the running `app` before the check
- **AND** the check prints `exit 1` and stops the operator before the runbook of tag `v0.10.0`

#### Scenario: Runbook text test of the load of .env before the key check
- **GIVEN** a copy of the runbook without the two sentences that load the `.env` of the running `app` before the key check
- **AND** another copy whose two sentences stand after the fence of the key check
- **AND** another copy whose sentences load the `.env` of the directory `deploy/` of the new release
- **WHEN** the CI job runs `deploy/ci/test_plc_key_recovery_text.py`
- **THEN** the test fails for each copy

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
- **WHEN** the operator reads the runbook section "Upgrade" or the S7 record check section of 0.10.2
- **THEN** the check of the PLC credential key stops the operator before the runbook of tag `v0.9.0`
- **AND** no command writes a new key

#### Scenario: Upgrade from 0.10.0 with the runbook of tag v0.10.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.10.0`
- **WHEN** the operator reads the runbook section "Upgrade" of 0.10.2
- **THEN** the runbook sends the operator to the runbook of tag `v0.10.1` without a key check before it
- **AND** the runbook says that the runbook of tag `v0.10.1` checks the file `plc_credential_key` itself

#### Scenario: Upgrade from 0.7.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.7.1` and that has no file `plc_credential_key`
- **WHEN** the operator reads the S7 record check section of 0.10.2
- **THEN** the runbook sends the operator to the runbook of tag `v0.8.0` without a key check
- **AND** the key check applies before the later upgrades with the runbook of tag `v0.9.0` and `v0.10.0`
- **AND** the chain of that section ends with the runbook of tag `v0.10.1`

#### Scenario: Runbook text test of the key check of an older tag
- **GIVEN** a copy of the runbook without the key check sentence of the lead, or without the stop sentence after it
- **AND** another copy whose key check sentence lacks 0.8.0, says "skip the check", or whose stop sentence holds a negation
- **AND** another copy with a referral to the runbook of tag `v0.9.0` or `v0.10.0` in a paragraph without a key check
- **AND** another copy whose fence of the key check holds the command as a comment
- **AND** another copy with a key check sentence in the paragraph of the referral to tag `v0.8.0`
- **AND** another copy whose stop sentence names another check, or whose S7 key check applies only to a site with a key file
- **AND** another copy with one more sentence in the paragraph of the referral to tag `v0.8.0`, or with a changed probe sentence of 0.10.1
- **WHEN** the CI job runs `deploy/ci/test_start_release_text.py`
- **THEN** the test fails for each copy
- **AND** a referral to the runbook of tag `v0.10.1` without a key check passes the test

### Requirement: Failed migrate of a release without a migration
This rule applies to a failed `migrate` of a release without a migration. Part 4 of step 12 SHALL tell the operator to keep the running `app` and to restore no set. The operator SHALL then start again at step 1. No migration SHALL change the schema. Part 4 SHALL also name the steps that create a missing index of step 11. A runbook text that offers a `_premigrate` restore after a failed `migrate` SHALL limit it to a release with a migration (R31, ADR-0083, ADR-0233, ADR-0238, ADR-0242).

#### Scenario: Failed migrate of 0.10.1
- **GIVEN** an upgrade from 0.10.0 to 0.10.1 with the runbook of tag `v0.10.1` whose `migrate` fails
- **WHEN** the operator does the parts of step 12 of that runbook
- **THEN** `app` of 0.10.0 keeps running, and the operator restores no `_premigrate` set
- **AND** the operator changes into the directory `deploy/` that started the running `app`, loads its `.env`, and starts the upgrade again at step 1

#### Scenario: Failed migrate of 0.10.2
- **GIVEN** an upgrade from 0.10.1 to 0.10.2 whose `migrate` fails
- **WHEN** the operator does the parts of step 12
- **THEN** `app` of 0.10.1 keeps running, and the operator restores no `_premigrate` set
- **AND** the operator changes into the directory `deploy/` that started the running `app`, loads its `.env`, and starts the upgrade again at step 1

#### Scenario: Failed migrate of 0.10.2 after a drop of the INVALID index
- **GIVEN** an upgrade from 0.10.1 to 0.10.2 whose `migrate` drops the INVALID index `parameter_plc_symbol_ci_unique` and then fails
- **WHEN** the operator does part 4 of step 12
- **THEN** the runbook says that no migration changes the schema
- **AND** the runbook tells the operator to create the missing index with steps 2 and 3 of step 11 before step 1

#### Scenario: Runbook text test of the failed migrate
- **GIVEN** a copy of the runbook without that sentence of part 4 of step 12, or with a negated form of it
- **AND** another copy whose part 4 offers the restore without the condition of a release with a migration
- **AND** another copy whose case "Step 11 fails" or whose lead of "Roll back with the _premigrate set" lacks that condition
- **AND** another copy with one more line in the list item "Step 11 fails", also after a blank line and a tab
- **AND** another copy with a changed condition before "Choose one of two actions", or with a third item in the path list of "Rollback"
- **AND** another copy whose part 4 says "The schema stays unchanged", or lacks the paragraph on the index steps of step 11
- **AND** another copy whose lead of "Roll back with the _premigrate set" holds "Use this restore for 0.10.2 as well."
- **AND** another copy whose first paragraph of "Roll back with the _premigrate set" holds a fourth restore condition
- **WHEN** the CI job runs `deploy/ci/test_rollback_path_text.py` and `deploy/ci/test_rollback_entry_text.py`
- **THEN** the test fails for each copy

## REMOVED Requirements

### Requirement: Start release of the upgrade to 0.10.1
**Reason**: Release 0.10.2 has the start release 0.10.1 (ADR-0242 (a)). The runbook of tag `v0.10.1` keeps the upgrade from 0.10.0.
**Migration**: The requirement "Start release of the upgrade to 0.10.2" holds the rule. An installation of 0.10.0 uses the runbook of tag `v0.10.1` first.
