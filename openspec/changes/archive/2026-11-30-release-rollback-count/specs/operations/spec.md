## MODIFIED Requirements

### Requirement: Rollback on the newer schema after the upgrade
The runbook SHALL permit the previous image on the newer schema only when three counts are 0. The counts are the `Utf8` machines, the audit entries `MachineStringEncodingSet`, and the audit entries of the seven load actions of ADR-0227. The runbook SHALL name the query that counts the first two. When a count is not 0, the operator SHALL roll forward or restore the `_premigrate` set. That restore loses every write since the dump (R31, ADR-0202, ADR-0227, ADR-0229).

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

## ADDED Requirements

### Requirement: Third rollback count at each site
The third rollback count is the count of the audit entries of the seven load actions of ADR-0227. The runbook SHALL link to the query of `docs/ops/adapter-account.md`, section "Roll back the code", for the third count. The operator SHALL run the third count at each site, also at a site without an adapter (R31, ADR-0227, ADR-0229).

#### Scenario: Link from the runbook to the third count
- **GIVEN** the runbook section "Roll back on the newer schema"
- **WHEN** the operator reads the steps before the start of the previous `app`
- **THEN** the steps name the three counts
- **AND** the step that names the seven load actions links to `docs/ops/adapter-account.md`, section "Roll back the code"

#### Scenario: Rollback with a load entry of an earlier adapter run
- **GIVEN** a site with no adapter now, no `Utf8` machine, and no entry `MachineStringEncodingSet`
- **AND** one entry `RecipeLoadRequested` from an earlier or a test adapter run
- **WHEN** the operator runs the query of `docs/ops/adapter-account.md`, section "Roll back the code"
- **THEN** the query gives `load_entries` 1
- **AND** the runbook does not permit the previous image on the newer schema
- **AND** the runbook tells the operator to roll forward or to restore the `_premigrate` set

### Requirement: Stop of the adapters and the app before the rollback counts
Before the three counts of the requirement "Rollback on the newer schema after the upgrade", the operator SHALL stop each adapter of the site. Before these counts, the operator SHALL also stop and delete the `app` container at each site (R31, ADR-0229).

#### Scenario: Stop before the counts
- **GIVEN** the runbook section "Roll back on the newer schema"
- **WHEN** the operator reads the steps before the counts
- **THEN** one step tells the operator to stop each adapter at a site with an adapter
- **AND** one step runs `docker compose rm -s -f app` with no condition on an adapter
