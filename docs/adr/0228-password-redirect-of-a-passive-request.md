# ADR-0228: Password redirect of a passive request

Status: Accepted. Amends ADR-0227 (bh) and (cb).
Date: 2026-11-29
Deciders: project owner

## Context

The status part `#machine-link-panel` of the machine page sends a passive request every `ui.link_poll_interval` (ADR-0227 (bg), `api.md` §7.2).

ADR-0227 (bh) and (cb) give the answer of a passive request that fails in the error layer:

- The answer is `204` with no body and no `HX-*` header. The status part keeps its content and its render time.
- `E-WEB-004` is the one exception. It keeps `HX-Redirect: /login`, so a poll of an ended session sends the user to the login page.

The password gate gives `E-IDN-007` to a session with `must_change_password` on every route except four (`api.md` §7.4, ADR-0134). The normal answer is `303` to `/me/password`.

The error layer therefore gives `204` to a poll of such a session. The status part stops its updates, and the user sees no reason. The review of the change `machine-link` found this fault (F59).

A poll can carry such a session in one case. `ResetPassword` deletes the sessions of the user, and a session with the flag cannot open a machine page. A new login in the same browser can replace the session cookie under an open machine page:

1. The user has an open machine page in one tab.
2. An Administrator resets the password of the user. This deletes the session of the first tab.
3. A browser can delay the timer of a background tab. The user can log in with the one-time password in a second tab before the next poll of the first tab.
4. The next poll of the first tab then sends the new cookie, and the gate gives `E-IDN-007`.

A `303` does not work for a poll. The browser follows the redirect inside the request, so HTMX gets the answer of `GET /me/password`. HTMX would then swap that page into the status part.

The project owner decided on 2026-11-29 that a poll of a session with `must_change_password` gets an `HX-Redirect` like `E-WEB-004`, with the target `/me/password`. The answer carries `HX-Redirect: /me/password`. Every other failure of a passive request keeps `204`.

## Decision drivers

- The user of an open machine page sees why the page stops, and the user gets to the password form (R21, R39).
- The status part never shows an error page or the password page (ADR-0227 (bh)).
- The session stays valid. The answer does not end the session cookie.
- The change stays small. One branch of the error layer changes, and the gate does not change.

## Considered options

### Option A: `204` with `HX-Redirect: /me/password`

- Pros: the vendored HTMX 2 reads `HX-Redirect` before it reads the status and the value `responseHandling` (`api.md` §9). The browser then loads `/me/password`.
- Pros: a client that does not read the header swaps nothing, as for every other failed poll. The status stays the status of a failed poll.
- Cons: the column HTTP of `reliability.md` §1.2 gives `303` for `E-IDN-007`. The `204` of every failed poll already differs from that column, and `api.md` §5.3 records the difference.

### Option B: `200` with `HX-Redirect: /me/password` and no body

- Pros: HTMX loads `/me/password`, as in Option A.
- Cons: a `200` states a success for a refused request. A client that does not read the header swaps an empty body into the status part, and the status part disappears.

### Option C: `303` to `/me/password`, as on a normal route

- Pros: the answer equals the answer of every other route.
- Cons: the browser follows the redirect inside the request. HTMX then swaps the password page into the status part.

### Option D: the full answer of `E-WEB-004`

The answer would be `401` with the fragment, the header `HX-Redirect`, and the end of the session cookie.

- Pros: one answer shape for both session codes of a poll.
- Cons: a `401` states that the session is not valid, but the session is valid. The end of the session cookie forces a new login before the password change.

### Option E: keep `204` with no header

- Pros: no code change.
- Cons: the status part stops its updates and the user sees no reason. The owner refused this option.

## Decision

The project uses **Option A**. It rejects Option B to Option E for the reasons of their cons.

- (a) A passive request of `api.md` §7.2 that fails with `E-IDN-007` gets `204` with the header `HX-Redirect: /me/password`.
- (b) That answer has no body, no `Location` header, and no other `HX-*` header. It has no `Set-Cookie` header, because the session stays valid.
- (c) The error layer writes the one log line of `E-IDN-007`, as for every other error (`reliability.md` §1.1).
- (d) The vendored HTMX 2 reads `HX-Redirect` before it applies `responseHandling`. The browser thus loads `/me/password`, and the gate lets that page through.
- (e) Every other failure of a passive request keeps `204` with no body and no `HX-*` header. `E-WEB-004` keeps its answer with `HX-Redirect: /login` (ADR-0227 (bh)).
- (f) A normal request of a session with `must_change_password` keeps the `303` to `/me/password`. This applies also to an HTMX request (`api.md` §7.4).
- (g) The column HTTP of `reliability.md` §1.2 keeps `303` for `E-IDN-007`. `api.md` §5.3 holds the answer of a passive request.
- (h) `api.md` §5.1 states that `E-WEB-004` and the poll answer of `E-IDN-007` are the two answers with `HX-Redirect`. `api.md` §7.4 links to §5.3.

### Amended items

Each item gives the new rule of one item of ADR-0227.

- (i) ADR-0227 (bh): a passive request that fails in the error layer gives `204`. The status part thus keeps its content and its render time.
  - `E-WEB-004` keeps `HX-Redirect: /login`.
  - `E-IDN-007` gives `204` with `HX-Redirect: /me/password` (item (a)).
- (j) ADR-0227 (cb): `render_errors` gives `204` to a passive request of item (bg) that fails in the error layer.
  - `E-WEB-004` keeps `HX-Redirect: /login`. `E-IDN-007` gives `204` with `HX-Redirect: /me/password` (item (a)).

ADR-0134 does not change. Its items cover the login routes only, and the login routes stay outside the gate.

## Consequences

### Positive

- The user of an open machine page gets to the password form at the next poll. The status part never shows the password page.
- The session stays valid, so the user changes the password without a new login.
- The change touches one branch of the error layer. The gate, the session layer, and the scripts do not change.

### Negative

- `E-IDN-007` has two answers: `303` on a normal request and `204` with `HX-Redirect` on a passive request.
- Each open machine page of the browser loads `/me/password` at its next poll.

### Risks and mitigations

- Risk: a later version of HTMX could read the status before `HX-Redirect`. Mitigation: the project vendors HTMX 2 unchanged (`api.md` §9). A browser test proves that the vendored script loads `/me/password` after the answer of item (a).
- Risk: a later change of the error layer drops the branch of item (a). Mitigation: an HTTP test of `recipe-web` asserts the status, the header, the missing `Location` and `Set-Cookie` headers, and the one log line.

## Related

- ADR-0014 (sessions), ADR-0134 (login routes outside the password gate), ADR-0227 (bg), (bh), (cb) (passive request and its answers)
- `api.md` §5.1, §5.3, §7.2, §7.4, §9. `reliability.md` §1.1, §1.2
- Code: `crates/recipe-web/src/error/layer.rs`, `crates/recipe-web/src/gates.rs`, `crates/recipe-web/static/htmx.min.js`
- `overview.md` §7: R21, R39. §9: A55
- Change `openspec/changes/poll-password-redirect`
