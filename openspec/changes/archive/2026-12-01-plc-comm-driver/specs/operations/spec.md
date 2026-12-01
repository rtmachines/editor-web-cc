## ADDED Requirements

### Requirement: Rollback counts of the modes and the PLC symbols
The image 0.9.0 SHALL run on the schema of this change only when the counts `driver_records` and `symbol_parameters` are 0. A rollback to 0.9.0 SHALL use only these two counts. The three counts of ADR-0229 SHALL apply only to a rollback to 0.8.0. Before the counts, the operator SHALL stop each adapter and delete the `app` container. When a count is not 0, the operator SHALL roll forward or restore the `_premigrate` set (R31, ADR-0229, A56).

#### Scenario: Rollback with no new mode and no symbol
- **GIVEN** a database after the migrations of this change with S7 records in `S7Comm` only, no record in `RestApi`, and no parameter with a symbol
- **WHEN** the operator runs the query of the runbook for the two counts
- **THEN** the query gives `driver_records` 0 and `symbol_parameters` 0
- **AND** the runbook permits the previous image on the newer schema

#### Scenario: Rollback with an S7 record in OPC UA
- **GIVEN** the record of `M5` with the platform `S7_1500` in the mode `OpcUa`
- **WHEN** the operator runs the query of the runbook for the two counts
- **THEN** the query gives `driver_records` 1
- **AND** the runbook tells the operator to roll forward or to restore the `_premigrate` set

#### Scenario: Rollback with a symbol in a draft
- **GIVEN** a draft with one parameter with the symbol `MAIN.Speed`, and no other symbol
- **WHEN** the operator runs the query of the runbook for the two counts
- **THEN** the query gives `symbol_parameters` 1
- **AND** the runbook does not permit the previous image on the newer schema

#### Scenario: Rollback to 0.9.0 with a Utf8 machine
- **GIVEN** a database after the migrations of this change with one `Utf8` machine, no record in a new mode, and no symbol
- **WHEN** the operator follows the runbook for a rollback to 0.9.0
- **THEN** the runbook asks only for the two counts of this change, and both are 0
- **AND** the runbook permits the image 0.9.0 on the newer schema

#### Scenario: Stop before the two counts
- **GIVEN** the runbook section "Roll back on the newer schema"
- **WHEN** the operator reads the steps before the two counts
- **THEN** one step tells the operator to stop each adapter
- **AND** one step runs `docker compose rm -s -f app`

#### Scenario: Previous image reads a record in a new mode
- **GIVEN** the record of `M8` in the mode `RestApi`
- **WHEN** the image 0.9.0 reads the record of `M8`
- **THEN** the image answers `500 E-DB-008`
- **AND** the image writes nothing

### Requirement: Migrations of the modes and the PLC symbols
The migrations of this change SHALL change no existing row and SHALL rewrite no table. They SHALL add each changed or new check as `NOT VALID` and make it valid in a later file. The unique index of the symbol SHALL use `CREATE UNIQUE INDEX CONCURRENTLY` in its own file (R31, A56).

#### Scenario: Upgrade of a volume of 0.9.0
- **GIVEN** a volume of 0.9.0 with S7 records, IEC records, and approved versions
- **WHEN** the operator runs the migrations of this change
- **THEN** each S7 record shows the mode `S7Comm`, and each IEC record keeps its mode
- **AND** each approved version exports with its stored `content_sha256`

#### Scenario: Migration check of CI
- **GIVEN** the migration files of this change
- **WHEN** the CI job runs `deploy/ci/migration_rewrite.py`
- **THEN** the check passes

### Requirement: Repair step of the symbol index
Before each attempt, the migrator SHALL run a repair step under the advisory lock of `sqlx`. The migrations of the attempt SHALL run under the same lock. The repair step SHALL drop the index `parameter_plc_symbol_ci_unique` when the index is INVALID. The repair step SHALL also drop that index when it is VALID and `_sqlx_migrations` has no row of its version with `success` true. The migration of the index then builds it again (R31, A56, ADR-0233).

#### Scenario: Retry after a lock timeout of the index build
- **GIVEN** an attempt of the migrator that failed in the build of the index, for example on `55P03`
- **AND** the INVALID index `parameter_plc_symbol_ci_unique` that the attempt left
- **WHEN** the cause of the failure ends and the migrator runs again
- **THEN** the migration passes and records the file of the index
- **AND** `pg_index.indisvalid` of `parameter_plc_symbol_ci_unique` is true

#### Scenario: Next run after a stop before the record of the index
- **GIVEN** an attempt of the migrator that stopped after the build of the index and before the insert into `_sqlx_migrations`
- **AND** the VALID index `parameter_plc_symbol_ci_unique` with no row of its version in `_sqlx_migrations`
- **WHEN** the migrator runs again
- **THEN** the repair step drops the index, and the migration builds it again
- **AND** the migration records the file of the index
- **AND** `pg_index.indisvalid` of `parameter_plc_symbol_ci_unique` is true
