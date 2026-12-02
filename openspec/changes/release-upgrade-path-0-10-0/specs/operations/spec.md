## ADDED Requirements

### Requirement: Start release of the upgrade to 0.10.0
The runbook SHALL permit the upgrade to 0.10.0 only from a running 0.9.0. When the running release is not 0.9.0, the runbook SHALL stop the upgrade. After a rollback on the newer schema, the runbook SHALL tell the operator to roll forward. An installation of 0.8.0 SHALL first upgrade to 0.9.0 with the directory `deploy/` and the runbook of tag `v0.9.0`. An installation of 0.7.1 SHALL first upgrade to 0.8.0 (R31, R34, ADR-0229, ADR-0234).

#### Scenario: Upgrade from 0.9.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0`
- **AND** the file `.env` holds `RECIPE_VERSION=0.9.0`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook permits the upgrade to 0.10.0

#### Scenario: Upgrade from 0.8.0
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.8.0`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook stops the upgrade to 0.10.0
- **AND** the runbook tells the operator to upgrade to 0.9.0 first with the runbook of tag `v0.9.0`

#### Scenario: Upgrade from 0.7.1
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.7.1`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook stops the upgrade to 0.10.0
- **AND** the runbook tells the operator to upgrade to 0.8.0 first with the runbook of tag `v0.8.0`

#### Scenario: Upgrade after a rollback on the newer schema
- **GIVEN** an installation whose `app` runs the image `recipe-server:0.9.0` after a rollback on the newer schema
- **AND** the file `.env` holds `RECIPE_VERSION=0.10.0`
- **WHEN** the operator does the start release check of the runbook section "Upgrade"
- **THEN** the runbook stops the upgrade to 0.10.0
- **AND** the runbook tells the operator to roll forward with `docker compose up -d --no-deps app`

### Requirement: Adapter step of a rollback to 0.9.0
On each rollback to 0.9.0, the operator SHALL keep each adapter stopped until `app` of 0.9.0 runs. Before an adapter starts again, the operator SHALL set it back to the v1 connection route. Else the adapter SHALL stay stopped until a release with the v2 connection route runs. This step SHALL apply after both counts at 0 and after each `_premigrate` restore to 0.9.0. It SHALL be no condition of the rollback (R31, A55, ADR-0232, ADR-0234).

#### Scenario: Rollback to 0.9.0 with both counts at 0
- **GIVEN** an adapter that reads the v2 connection route
- **AND** the counts `driver_records` 0 and `symbol_parameters` 0
- **WHEN** the operator starts the image 0.9.0 on the newer schema
- **THEN** the runbook keeps the adapter stopped until `app` of 0.9.0 runs
- **AND** the runbook tells the operator to set the adapter back to the v1 connection route before it starts again

#### Scenario: Rollback to 0.9.0 with the _premigrate set after a count that is not 0
- **GIVEN** an adapter that reads the v2 connection route
- **AND** the count `driver_records` 1
- **WHEN** the operator restores the `_premigrate` set and starts `app` of 0.9.0
- **THEN** the runbook tells the operator to set the adapter back to the v1 connection route before it starts again

#### Scenario: Rollback to 0.9.0 with the _premigrate set after a failed upgrade step
- **GIVEN** an adapter that reads the v2 connection route
- **AND** a failed step of the upgrade to 0.10.0
- **WHEN** the operator restores the `_premigrate` set with the runbook section "Roll back with the _premigrate set" and starts `app` of 0.9.0
- **THEN** the runbook keeps each adapter stopped
- **AND** the runbook tells the operator to set the adapter back to the v1 connection route before it starts again

#### Scenario: Adapter step is no condition of the rollback
- **GIVEN** an adapter that the operator cannot set back to the v1 connection route
- **AND** the counts `driver_records` 0 and `symbol_parameters` 0
- **WHEN** the operator follows the runbook for a rollback to 0.9.0
- **THEN** the runbook permits the image 0.9.0 on the newer schema
- **AND** the adapter stays stopped until a release with the v2 connection route runs
