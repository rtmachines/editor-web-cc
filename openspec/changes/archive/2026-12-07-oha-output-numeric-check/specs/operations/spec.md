## MODIFIED Requirements

### Requirement: Load test in CI
CI SHALL run the Load level of `reliability.md` §6 against the Compose stack on `workflow_dispatch` and on a push to `main`. A login flood SHALL send 200 concurrent `POST /login` requests with random logins. The result SHALL hold exactly 200 answers with finite times, and no request SHALL wait more than 5 seconds. A failed bound SHALL fail the check on both images. A missing measurement SHALL fail the job of either leg (R30, R31).

#### Scenario: Trigger of the load test
- **GIVEN** the workflow `ci.yml` and a pull request
- **WHEN** CI runs for the pull request
- **THEN** the job `load` does not start
- **AND** the job `load` starts on a push to `main` and on `workflow_dispatch`

#### Scenario: Slow request in the flood
- **GIVEN** a flood result in which one request waits 6 seconds
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the bound of 5 seconds
- **AND** only the job of the leg `musl` fails

#### Scenario: Missing measurement on the leg cc-debian13
- **GIVEN** the leg `cc-debian13` without the flood report `load-flood.json`
- **WHEN** the job requires the values of each leg
- **THEN** the job of the leg `cc-debian13` fails

#### Scenario: Incomplete flood result
- **GIVEN** a flood result with 199 answers
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the count of 200 answers
- **AND** only the job of the leg `musl` fails

### Requirement: Pass rule of the login flood
At least one request SHALL get `503 E-WEB-009` from the Argon2 semaphore, or the `401` count SHALL be in the budget range. This range is from `login.ip_budget` to `login.ip_budget` + `argon2.permits` - 1. A `401` count above that range SHALL fail the check, also with `503` answers. For a failed check with a report, only the leg `musl` SHALL fail its job and block a release. A failed check without a report SHALL fail the job of either leg (ADR-0128 (i), ADR-0240 (j), ADR-0241 (d), R30, R31).

#### Scenario: Login flood within its bounds
- **GIVEN** the Compose stack of the job `load` with the Argon2 semaphore of 4 permits
- **AND** a new container `app` with 1 CPU and no failed login in `login_attempt`
- **WHEN** the job sends 200 concurrent `POST /login` requests with random logins through Caddy
- **THEN** the result holds 200 answers, and no request waits more than 5 seconds
- **AND** at most 103 requests get `401`
- **AND** at least one request gets `503 E-WEB-009`, or from 100 to 103 requests get `401` and the others get `429`

#### Scenario: Flood without a semaphore answer
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with 99 answers `401`, 101 answers `429`, and no `503` answer
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the missing `503` and the range from 100 to 103
- **AND** only the job of the leg `musl` fails

#### Scenario: Flood without a semaphore answer above the budget range
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result of the leg `musl` with 104 answers `401`, 96 answers `429`, and no `503` answer
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails and names the upper bound of 103
- **AND** the job of the leg `musl` fails

#### Scenario: Too many failed logins with a semaphore answer
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with 104 answers `401`, 96 answers `503`, and 96 permit log lines
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the upper bound of 103
- **AND** only the job of the leg `musl` fails

#### Scenario: Failed check on the leg cc-debian13
- **GIVEN** a flood result of the leg `cc-debian13` with 104 answers `401` and 96 answers `429`
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the step of the flood fails and names the upper bound of 103
- **AND** the job of the leg `cc-debian13` does not block a release

### Requirement: Report and notice of the login flood
A failed read of the app log or an exit status of `oha` other than 0 SHALL fail the check. When the check writes a report, the report and the step summary SHALL name the path of the flood. Only a passed check without a `503` answer SHALL write a notice (ADR-0240, R30, R31).

#### Scenario: Budget filled before the permit timeout
- **GIVEN** `login.ip_budget` of 100 and `argon2.permits` of 4
- **AND** a flood result with exactly 200 answers: 101 answers `401` and 99 answers `429`
- **AND** no permit log line
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** no request waits more than 5 seconds, and `oha` reports no error and exits with the status 0
- **AND** the job reads the log of `app` for the time window of the flood
- **WHEN** the job checks the result
- **THEN** the check passes
- **AND** the step summary names the path `budget` and holds the notice "budget filled before the permit timeout"

#### Scenario: Unread app log on the budget path
- **GIVEN** a flood result with 101 answers `401`, 99 answers `429`, and no `503` answer
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** the job cannot read the log of `app` for the time window of the flood
- **WHEN** the job checks the result
- **THEN** the check fails and names the unread log
- **AND** the report holds `"permit_log_count": null` and no mismatch of that count
- **AND** the step summary holds no notice

#### Scenario: Failed oha run with budget counts
- **GIVEN** a flood result with 101 answers `401`, 99 answers `429`, and no `503` answer
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** `oha` exits with the status 7
- **WHEN** the job checks the result
- **THEN** the check fails, and the report keeps the metrics and the path `budget`
- **AND** the step summary holds no notice

### Requirement: Cause of each 503 answer of the flood
The count of `503` answers of the flood SHALL equal the count of `E-WEB-009` log lines with the cause "password hash permit". The job SHALL read only the log lines of `app` in the time window of the flood. A different count SHALL fail the check on both images. For a failed check with a report, only the leg `musl` SHALL fail its job. A failed check without a report SHALL fail the job of either leg (ADR-0241 (d), R30).

#### Scenario: Each 503 answer comes from the semaphore
- **GIVEN** a flood result with three `503` answers
- **AND** three log lines of `E-WEB-009` with the cause "password hash permit" in the time window of the flood
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** each other bound of the check passes
- **WHEN** the job checks the result
- **THEN** the check of the cause passes, and the check passes

#### Scenario: Matching cause with a slow request
- **GIVEN** a flood result with three `503` answers and one request that waits 6 seconds
- **AND** three log lines of `E-WEB-009` with the cause "password hash permit" in the time window of the flood
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** each bound other than the bound of 5 seconds and the bound of the cause passes
- **WHEN** the job checks the result
- **THEN** the check of the cause passes
- **AND** the check fails on both images and names only the bound of 5 seconds
- **AND** only the job of the leg `musl` fails

#### Scenario: Cause mismatch with a slow request
- **GIVEN** a flood result with three `503` answers and one request that waits 6 seconds
- **AND** two log lines of `E-WEB-009` with the cause "password hash permit" in the time window of the flood
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **AND** each bound other than the bound of 5 seconds and the bound of the cause passes
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the bound of 5 seconds and both counts
- **AND** only the job of the leg `musl` fails

#### Scenario: A 503 answer without the semaphore cause
- **GIVEN** a flood result with three `503` answers and two log lines of `E-WEB-009` with the cause "password hash permit"
- **AND** the output of `oha` is valid by ADR-0241 (d)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names both counts
- **AND** only the job of the leg `musl` fails

## ADDED Requirements

### Requirement: Numeric validity of the flood result

The check SHALL write no report for an output of `oha` that is not valid by ADR-0241 (d) (R30, R31).

#### Scenario: Time with a negative sign in the flood result
- **GIVEN** an output of `oha` that the decoder of ADR-0241 (b) accepts
- **AND** the output passes the schema and has a total time above 0
- **AND** the output has the integer token `-0` as the time `latencyPercentiles.p99`
- **WHEN** the job checks the result
- **THEN** the check fails on both images, names the negative time, and writes no report
- **AND** the job of either leg fails

#### Scenario: Login rate that is not finite
- **GIVEN** an output of `oha` that the decoder of ADR-0241 (b) accepts
- **AND** the output passes the schema and has no time with a negative sign
- **AND** the output has a total time of `1e-307` seconds, 80 answers `401`, 20 answers `429`, and 100 answers `503`
- **WHEN** the job checks the result
- **THEN** the check fails on both images, names the login rate, and writes no report
- **AND** the job of either leg fails

#### Scenario: Duplicate member name in the flood result
- **GIVEN** an output of `oha` that `json.loads` decodes
- **AND** one object of the output holds the member name `p99` two times
- **WHEN** the job checks the result
- **THEN** the check fails on both images, names the duplicate field names, and writes no report
- **AND** the job of either leg fails
