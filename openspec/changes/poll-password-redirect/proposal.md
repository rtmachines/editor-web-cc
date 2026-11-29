# Proposal

## Why

The status part of the link panel polls the machine page with a passive request. Task 7.14 of `machine-link` gave `204` with no `HX-*` header to every failed poll, except `E-WEB-004`. A poll of a session with `must_change_password` thus gets `204`. The status part stops its updates, and the user sees no reason (F59).

The change satisfies R21 and R39.

## What Changes

- ADR-0228 records the decision of the owner of 2026-11-29. It amends ADR-0227 (bh) and (cb).
- A passive request that fails with `E-IDN-007` gets `204` with `HX-Redirect: /me/password`. The answer has no body, no `Location` header, and no `Set-Cookie` header.
- Every other failure of a passive request keeps `204` with no `HX-*` header. `E-WEB-004` keeps `HX-Redirect: /login`.
- `api.md` §5.1, §5.3, and §7.4 state the new answer. `.claude/rules/web.md` gets the same exception in two lines after the approval of the owner.
- The plan and the code merge in one pull request on this branch. The edits of `api.md` and the note "Amended by ADR-0228" on ADR-0227 therefore stay in the plan commit.
- When the owner does not merge the code, ADR-0228 stays "Proposed". Then the note "Amended by ADR-0228" on ADR-0227, the index row, the decision map, and the edits of `api.md` go out of the branch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `web-ui`: the requirements "Failed poll of the link panel" and "Session end response" get the exception of `E-IDN-007`.
- `identity-access`: the requirement "Password change gate" names the answer of a passive request.

## Impact

- `recipe-web`: one branch of `passive_answer` in `src/error/layer.rs`, and HTTP tests in `src/error/layer/passive_error_tests.rs`.
- `e2e`: one browser test with a stubbed poll answer in `tests/request-state-passive.spec.ts`.
- `docs/`: ADR-0228, the Status line of ADR-0227, the index and the decision map of `docs/adr/README.md`, and `api.md`.
- `CHANGELOG.md`: one line under "Fixed".

## Out of scope

- A normal request of a session with `must_change_password`. It keeps the `303` to `/me/password`, also with HTMX.
- The column HTTP of `E-IDN-007` in `reliability.md` §1.2 and the function `status_of`. They keep `303`.
- The answer of every other failed poll, and the plain `500` of the backstop panic layer.
- The LOW follow-ups F29 to F63 of `machine-link`, except F59.
