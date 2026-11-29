## MODIFIED Requirements

### Requirement: Session end response
The server SHALL return `401 E-WEB-004` when a session expires or does not exist. For an HTMX request, the response SHALL set `HX-Redirect` to `/login`. For another request, the server SHALL return `303` to `/login`. Only `E-WEB-004` and the answer of `E-IDN-007` to a passive request SHALL use `HX-Redirect` (R21, R39).

#### Scenario: Ended session in an HTMX request
- **GIVEN** a session that expires
- **WHEN** a ProcessEngineer sends an HTMX request for `GET /recipes`
- **THEN** the server returns `401 E-WEB-004`
- **AND** the response sets `HX-Redirect` to `/login`

### Requirement: Failed poll of the link panel
A failed passive request SHALL get `204` with no body and no `HX-*` header, except for `E-WEB-004` and `E-IDN-007`. `E-WEB-004` keeps its answer with `HX-Redirect: /login`. `E-IDN-007` gets `204` with `HX-Redirect: /me/password`, no body, no `Set-Cookie` header, and no other `HX-*` header. The page SHALL drop the swap of an error answer to a passive request. The status part SHALL then keep its content (R21, R31, R39, A55).

#### Scenario: Failed poll
- **GIVEN** the machine page of `M12` with a status part rendered at 10:00:05
- **WHEN** a poll of the status part gets a database outage
- **THEN** the server returns `204`
- **AND** the status part keeps its content and the render time 10:00:05

#### Scenario: Proxy answer during a restart
- **GIVEN** the machine page of `M12` and the service `app` that does not answer
- **WHEN** a poll of the status part gets the `502` answer of the proxy with `HX-Retarget: #error-panel`
- **THEN** the status part keeps its content
- **AND** `#error-panel` and `#toast` do not change

#### Scenario: Poll of a session with a password change
- **GIVEN** the machine page of `M12` in a browser whose session cookie names a session of `mhoffman` with `must_change_password` set to true
- **WHEN** the status part sends its next poll
- **THEN** the server returns `204` with the header `HX-Redirect: /me/password`
- **AND** the answer has no body, no `Location` header, no `Set-Cookie` header, and no other `HX-*` header

#### Scenario: Browser after a password redirect of a poll
- **GIVEN** the machine page of `M12` and a poll answer `204` with the header `HX-Redirect: /me/password`
- **WHEN** the page gets that answer
- **THEN** the browser loads `/me/password`
