## MODIFIED Requirements

### Requirement: Load test in CI
CI SHALL run the Load level of `reliability.md` §6 against the Compose stack on `workflow_dispatch` and on a push to `main`. A login flood SHALL send 200 concurrent `POST /login` requests with random logins. The result SHALL hold exactly 200 answers with finite times, and no request SHALL wait more than 5 seconds. A failed bound SHALL fail the check on both images. The check SHALL write no report for an output of `oha` that is not valid by ADR-0240 (k). A missing measurement SHALL fail the job of either leg (R30, R31).

#### Scenario: Trigger of the load test
- **GIVEN** the workflow `ci.yml` and a pull request
- **WHEN** CI runs for the pull request
- **THEN** the job `load` does not start
- **AND** the job `load` starts on a push to `main` and on `workflow_dispatch`

#### Scenario: Slow request in the flood
- **GIVEN** a flood result in which one request waits 6 seconds
- **AND** the output of `oha` is valid by ADR-0240 (k)
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the bound of 5 seconds
- **AND** only the job of the leg `musl` fails

#### Scenario: Missing measurement on the leg cc-debian13
- **GIVEN** the leg `cc-debian13` without the flood report `load-flood.json`
- **WHEN** the job requires the values of each leg
- **THEN** the job of the leg `cc-debian13` fails

#### Scenario: Incomplete flood result
- **GIVEN** a flood result with 199 answers
- **WHEN** the job checks the result
- **THEN** the check fails on both images and names the count of 200 answers
- **AND** only the job of the leg `musl` fails

#### Scenario: Time with a negative sign in the flood result
- **GIVEN** an output of `oha` with the integer token `-0` as the time `latencyPercentiles.p99`
- **WHEN** the job checks the result
- **THEN** the check fails on both images, names the negative time, and writes no report
- **AND** the job of either leg fails

#### Scenario: Login rate that is not finite
- **GIVEN** an output of `oha` with a total time of `1e-307` seconds and 200 answers
- **WHEN** the job checks the result
- **THEN** the check fails on both images, names the login rate, and writes no report
- **AND** the job of either leg fails
