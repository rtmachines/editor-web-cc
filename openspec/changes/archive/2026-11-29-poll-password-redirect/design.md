# Design

## Context

See `proposal.md`, section "Why". ADR-0228 records the decision, its options, and its amended items. `api.md` §5.3 holds the rule of the answer.

Current code:

- `render_errors` in `crates/recipe-web/src/error/layer.rs` sends every error of a passive request to `passive_answer`.
- `passive_answer` calls `answer` for `E-WEB-004`. It writes the log line with `logged` and returns `204` for every other code.
- The gate in `crates/recipe-web/src/gates.rs` gives `E-IDN-007` to a session with `must_change_password` before the handler runs. A poll of such a session therefore reaches `passive_answer` with `E-IDN-007`.
- `answer` cannot serve `E-IDN-007` of a poll. Its `session_redirect` returns `303` to `/me/password` also for HTMX (ADR-0228, Option C).
- `crates/recipe-web/src/error/answer.rs` holds the constants `PASSWORD_PATH` and `HX_REDIRECT`. Both are private to that module.

## Goals / Non-Goals

**Goals:**

- One new branch in `passive_answer` for `E-IDN-007` (ADR-0228 (a) to (c)).
- HTTP tests that a plausible fault fails: a `303` with the header added, a cleared cookie, a missing log line, or a second log line.
- One browser test that proves the vendored HTMX 2 loads `/me/password` after a `204` with `HX-Redirect` (ADR-0228 (d)).

**Non-Goals:**

- No change of the gate, the session layer, `status_of`, `session_redirect`, or the scripts in `static/`.
- No browser test with a real reset and a second login. The stubbed answer proves the client side, and the HTTP tests prove the server side.

## Decisions

### D1. The branch lives in `passive_answer`

`passive_answer` keeps its order: `E-WEB-004` first, then `E-IDN-007`, then the `204` of every other code. The `E-IDN-007` branch calls `logged` once, as the `204` branch does.

Alternative: a check in the gate that skips `E-IDN-007` for a passive request. Rejected, because the gate then needs the passive rule, and the answer rules of `api.md` §5.3 belong to the error layer.

### D2. `answer.rs` builds the answer

`answer.rs` gets one `pub(super)` function that returns `204` with `HX-Redirect: /me/password` and no body. It uses the constants `PASSWORD_PATH` and `HX_REDIRECT` of that module.

Alternative: copy the two values into `layer.rs`. Rejected, because one value would then live in two places.

### D3. The browser test stubs the poll answer

The test in `e2e/tests/request-state-passive.spec.ts` fulfills one poll with `204` and `HX-Redirect: /me/password`. Then it waits for the URL `/me/password`. It uses the fake clock and the helpers of that file.

Alternative: a real flow with `ResetPassword` and a second login in a second page. Rejected, because it needs the one-time password, a second page, and a careful order of the polls. The HTTP test of task 1.1 covers the server side of that flow.

## Risks / Trade-offs

- Risk: a later version of HTMX could read the status before `HX-Redirect`. Mitigation: the browser test of task 2.1 fails on such a version. `api.md` §9 keeps HTMX 2 vendored unchanged.
- Risk: a seeded session can differ from a real session after a login. Mitigation: the test seeds the flag on the user row. The gate reads the flag from that row on each request (`api.md` §7.2).

## Migration Plan

No migration and no setting. A rollback of the image restores the `204` with no header.
