## ADDED Requirements

### Requirement: Upper bound of the session timeouts at startup
`serve` SHALL refuse at startup a value of `session.idle_timeout` or `session.absolute_timeout` whose count of microseconds does not fit in a `bigint`. It SHALL write one `ERROR` line that names the key, and it SHALL exit with code 1 before it opens a listener (R30, R35).

#### Scenario: Absolute timeout above the bigint limit
- **GIVEN** the environment variable `RECIPE_SESSION__ABSOLUTE_TIMEOUT` with the value `10000000000000`
- **WHEN** the operator starts `serve`
- **THEN** the server writes one `ERROR` line that names `session.absolute_timeout`
- **AND** the server exits with code 1 and opens no listener

#### Scenario: Accepted idle timeout
- **GIVEN** the environment variable `RECIPE_SESSION__IDLE_TIMEOUT` with the value `604800`
- **WHEN** the operator starts `serve`
- **THEN** the settings check accepts `session.idle_timeout`

### Requirement: CI run of each push to main
Each push of a new commit to `main` SHALL get its own run of the workflows `ci.yml` and `playwright.yml`. A later push SHALL not cancel or replace that run, also when the run waits in the queue. All commits of one pull request SHALL share one concurrency group, and a new commit SHALL cancel the older run. A manual run SHALL not cancel a run that is in progress (R34).

#### Scenario: Three merges in a short time
- **GIVEN** a running CI run of the merge commit `A` on `main`
- **WHEN** the merge commits `B` and `C` reach `main` before that run ends
- **THEN** `B` and `C` each get a complete CI run and a complete browser run

#### Scenario: New commit on a pull request
- **GIVEN** a running CI run of a pull request
- **WHEN** a new commit reaches that pull request
- **THEN** the new run has the concurrency group of the older run
- **AND** GitHub cancels the older run of that pull request

#### Scenario: Two manual runs on one branch
- **GIVEN** a running manual CI run of the branch `release/x`
- **WHEN** a person starts a second manual run of `release/x`
- **THEN** the first run continues to its end
