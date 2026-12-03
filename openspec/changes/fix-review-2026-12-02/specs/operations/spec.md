## ADDED Requirements

### Requirement: Adapter entry of the production recovery sections
The runbook sections "Restore into production" and "Recover from the WAL archive" SHALL hold a text before step 1. At a site with an adapter, the text SHALL send the operator to the section "Restore the database" of `docs/ops/adapter-account.md` first. It SHALL say where the operator continues in each document. The step numbers SHALL NOT change (R31, A55).

#### Scenario: Operator starts from the runbook
- **GIVEN** a site with an adapter that runs a load request
- **WHEN** the operator opens the runbook section "Restore into production" to restore the database
- **THEN** a text before step 1 sends the operator to `adapter-account.md#restore-the-database` first
- **AND** the operator stops every adapter and every load in steps 1 to 3 of that section before step 1 of the restore

#### Scenario: Operator comes from the adapter how-to
- **GIVEN** an operator at step 4 of the section "Restore the database" of `adapter-account.md`
- **WHEN** the operator opens the runbook section "Recover from the WAL archive"
- **THEN** the text before step 1 tells the operator to continue at step 1
- **AND** the text tells the operator to go back to step 5 of the adapter section after the last step

#### Scenario: Runbook text test
- **GIVEN** a copy of the runbook with one recovery section that lacks one of three texts
- **AND** the three texts are the link, "come from step 4", and "step 5 of that section"
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails and names the section

### Requirement: Key file check of the upgrade from 0.9.0
The upgrade section of the runbook SHALL check the file `plc_credential_key` with `test -s` before step 1. A failed check SHALL stop the upgrade before step 1 and send the operator to the copies of the secret files. The block "Key file of step 6" SHALL create no key and SHALL NOT expect a `SettingChanged` entry for this key (R31, R34, A47).

#### Scenario: Missing key file
- **GIVEN** a host of 0.9.0 without the file `plc_credential_key` in `$RECIPE_SECRETS_DIR`
- **WHEN** the operator starts the upgrade section
- **THEN** the check before step 1 stops the upgrade
- **AND** `.env`, the images, and the database do not change, and no command writes a new key

#### Scenario: Existing key file
- **GIVEN** a host of 0.9.0 with a valid file `plc_credential_key`
- **WHEN** the operator follows the check before step 1 and the block "Key file of step 6"
- **THEN** the block checks the size, the form, the owner, and the mode of the file and changes no byte of it

#### Scenario: Runbook text test of the key check
- **GIVEN** a copy of the runbook with a changed check before step 1
- **AND** the check tests another file, has no stop, or has no link to the secret copies
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails

#### Scenario: Runbook text test of the key block
- **GIVEN** a copy of the block "Key file of step 6" with the command `openssl rand` or the text `SettingChanged`
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails

### Requirement: New PLC credential key after a lost key
The runbook SHALL hold the section "Create a new PLC credential key". It SHALL apply only when no copy of the secret files holds the key. It SHALL create a new key on purpose and list each live machine with a stored PLC password. Each listed machine SHALL get a new password entry (R31, R34, A47).

#### Scenario: No copy holds the key
- **GIVEN** a host without the file `plc_credential_key` and no copy of the secret files that holds it
- **WHEN** the operator follows the section "Create a new PLC credential key"
- **THEN** the operator creates a new key and gets the list of live machines with a stored PLC password
- **AND** the operator starts the upgrade again at the check before step 1
- **AND** after the upgrade, a person with `MachineManage` enters the PLC password again for each listed machine

#### Scenario: Runbook text test of the lost-key section
- **GIVEN** a copy of the section without the search of the secret copies, the list query, or the new password entry
- **WHEN** the CI job runs `deploy/ci/test_runbook_text.py`
- **THEN** the test fails

### Requirement: Upgrade check before the merge of a release
The release steps of `CONTRIBUTING.md` SHALL hold one run of `.github/workflows/ci.yml` by `workflow_dispatch` with `upgrade_from=v<previous>` on the head commit of the release branch. The maintainer SHALL merge and tag only after the job "Upgrade an older volume" of that run passes. A new commit SHALL need a new dispatch (R34).

#### Scenario: Release of a new version
- **GIVEN** the maintainer of release `X.Y.Z` with the previous release tag `v<previous>`
- **WHEN** the maintainer follows the section "Release" of `CONTRIBUTING.md`
- **THEN** a step before the merge dispatches `ci.yml` on the head commit of the release branch with `upgrade_from=v<previous>`
- **AND** the step requires a green job "Upgrade an older volume" of that run before the merge and the tag

#### Scenario: New commit on the release branch
- **GIVEN** a green dispatch run on the release branch
- **WHEN** the release branch gets a new commit
- **THEN** the maintainer dispatches `ci.yml` again before the merge

#### Scenario: Failed upgrade check
- **GIVEN** a dispatch run with `upgrade_from=v<previous>` with a red job "Upgrade an older volume"
- **WHEN** the maintainer reads the next release step
- **THEN** the maintainer does not merge and does not tag the release

#### Scenario: Release step text test
- **GIVEN** a copy of the section "Release" with the dispatch after the merge or without the text "new dispatch"
- **WHEN** the CI job runs `deploy/ci/test_upgrade_path_text.py`
- **THEN** the test fails
