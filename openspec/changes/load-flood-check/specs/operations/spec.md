## MODIFIED Requirements

### Requirement: Load test in CI
CI SHALL run the Load level of `reliability.md` §6 against the Compose stack on `workflow_dispatch` and on a push to `main`. A login flood SHALL send 200 concurrent `POST /login` requests with random logins. The result SHALL hold exactly 200 answers with finite times, and no request SHALL wait more than 5 seconds. At least one request SHALL get `503 E-WEB-009` from the Argon2 semaphore, or the count of `401` answers SHALL be from `login.ip_budget` to `login.ip_budget` + `argon2.permits` - 1. A `401` count above that range SHALL fail the check, also with `503` answers. A failed read of the app log SHALL fail the check. The step summary SHALL name the path of the flood, and only a passed check without a `503` answer SHALL write a notice. A failed bound SHALL fail the check on both images. Only the leg `musl` SHALL fail its job and block a release, and the leg `cc-debian13` SHALL only report (R30, R31).

#### Scenario: Trigger of the load test
- **GIVEN** the workflow `ci.yml` and a pull request
- **WHEN** CI runs for the pull request
- **THEN** the job `load` does not start
- **AND** the job `load` starts on a push to `main` and on `workflow_dispatch`

#### Scenario: Login flood within its bounds
- **GIVEN** the Compose stack of the job `load` with the Argon2 semaphore of 4 permits
- **AND** a new container `app` with 1 CPU and no failed login in `login_attempt`
- **WHEN** the job sends 200 concurrent `POST /login` requests with random logins through Caddy
- **THEN** the result holds 200 answers, and no request waits more than 5 seconds
- **AND** at most 103 requests get `401`
- **AND** at least one request gets `503 E-WEB-009`, or from 100 to 103 requests get `401` and the others get `429`

#### Scenario: Slow request in the flood
- **GIVEN** a flood result in which one request waits 6 seconds
- **WHEN** the job checks the result
- **THEN** the job fails and names the bound of 5 seconds

#### Scenario: Budget filled before the permit timeout
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with 101 answers `401`, 99 answers `429`, no `503` answer, and no permit log line
- **WHEN** the job checks the result
- **THEN** the check passes
- **AND** the step summary names the path `budget` and holds the notice "budget filled before the permit timeout"

#### Scenario: Flood without a semaphore answer
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with 99 answers `401`, 101 answers `429`, and no `503` answer
- **WHEN** the job checks the result
- **THEN** the job fails and names the missing `503` and the range from 100 to 103

#### Scenario: Flood without a semaphore answer above the budget range
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with 104 answers `401`, 96 answers `429`, and no `503` answer
- **WHEN** the job checks the result
- **THEN** the job fails and names the upper bound of 103

#### Scenario: Too many failed logins with a semaphore answer
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with 104 answers `401`, 96 answers `503`, and 96 permit log lines
- **WHEN** the job checks the result
- **THEN** the job fails and names the upper bound of 103

#### Scenario: Unread app log on the budget path
- **GIVEN** a flood result with 101 answers `401`, 99 answers `429`, and no `503` answer
- **AND** the job cannot read the log of `app` for the time window of the flood
- **WHEN** the job checks the result
- **THEN** the check fails and names the unread log
- **AND** the step summary holds no notice

#### Scenario: Failed check on the leg cc-debian13
- **GIVEN** a flood result of the leg `cc-debian13` with 104 answers `401` and 96 answers `429`
- **WHEN** the job checks the result
- **THEN** the step of the flood fails and names the upper bound of 103
- **AND** the job of the leg `cc-debian13` does not block a release

#### Scenario: Incomplete flood result
- **GIVEN** a flood result with 199 answers
- **WHEN** the job checks the result
- **THEN** the job fails and names the count of 200 answers
