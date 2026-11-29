## MODIFIED Requirements

### Requirement: Password change gate
A user with `must_change_password` set to true SHALL reach only `GET /me/password`, `POST /me/password`, `POST /logout`, and `POST /lang`. Every other route SHALL redirect with `303` to `/me/password` with the code `E-IDN-007`. A passive request SHALL get the answer of the requirement "Failed poll of the link panel" in `web-ui` instead. The routes `GET /static/*`, `GET /login`, and `POST /login` SHALL stay outside this gate, because they do not authenticate the session (R21, R39, ADR-0134).

#### Scenario: Recipe list before password change
- **GIVEN** the Operator `mhoffman` with `must_change_password` set to true
- **WHEN** an Operator runs `ListRecipes`
- **THEN** the system redirects with `303` to `/me/password`

#### Scenario: Passive request before password change
- **GIVEN** the Operator `mhoffman` with `must_change_password` set to true and an open session
- **WHEN** the machine page sends a passive request
- **THEN** the system gives the answer of the requirement "Failed poll of the link panel" in `web-ui`
- **AND** the session of `mhoffman` stays valid
