# Tasks

Marks: a task without a mark is a Sonnet task. `[mechanical]` is a Haiku task. Run every command from the root of the worktree. Each task takes at most 2 hours.

ADR-0228 and the changes of `api.md` §5.1, §5.3, and §7.4 are part of the plan. The Status line of ADR-0227, the index row, and the decision map are also part of the plan. No task writes them again.

## Order and shared files

- Task 1.1 comes first, because task 2.1 and the documents describe its answer.
- Tasks 2.1, 3.1, and 3.2 change different files. They can run in parallel after task 1.1.
- Task 4.1 comes after the code review. Task 4.2 comes last.

## 1. Server answer

- [x] 1.1 (recipe-web) Give `E-IDN-007` of a passive request the answer of ADR-0228 (a) to (c), as `design.md` D1 and D2 state.
  - Red test: add `passive_error_password_change_gives_the_password_redirect` to `src/error/layer/passive_error_tests.rs`.
  - The test seeds the session 4 of `world()` with `Role::Operator` and `must_change_password` set to true. It sends the poll of `M7` with that session.
  - A second case sends the poll of `/machines/by-id/{uuid}` of the same machine (`api.md` §7.2) with that session. It asserts the same answer.
  - Each case asserts `204`, `hx-redirect` equal to `/me/password`, an empty body, no `location` header, no `set-cookie` header, and no other `hx-*` header.
  - Each case also asserts one log line with `error_code=E-IDN-007`. The test fails before the change, because the answer has no `hx-redirect`.
  - Guard test: add a test that a normal HTMX `GET /machines/M7` of that session keeps `303` with `location` equal to `/me/password`.
  - The log capture of `capture_logs` holds `INFO` lines. `E-IDN-007` logs its line `request failed` at `INFO`, so `failure_lines` finds it.
  - No current test pins the old `204` with no header for `E-IDN-007`. `error/tests.rs` asserts no `hx-redirect` on other codes and keeps passing.
  - Code: add the `pub(super)` function of D2 to `src/error/answer.rs`. Add the branch of D1 to `passive_answer` in `src/error/layer.rs`.
  - Update the doc comments of `passive_answer`, of `render_errors`, and of the module `passive_error_tests.rs`. They name `E-IDN-007` and ADR-0228.
  - Check: `cargo test -p recipe-web passive_error` passes. `cargo clippy --all-targets --all-features -- -D warnings` and `cargo fmt --check` pass.
  - Run note: red `passive_error_password_change_gives_the_password_redirect` failed on a missing `hx-redirect`. Green after the change, with `passive_error_password_change_of_a_normal_htmx_request_keeps_the_see_other` as guard.

## 2. Browser test

- [x] 2.1 (e2e) Add the test "a poll answer 204 with HX-Redirect loads the password form" to `tests/request-state-passive.spec.ts` (`design.md` D3).
  - Red test: none, because the task changes no product code. The test guards ADR-0228 (d) for the vendored HTMX 2.
  - The test signs in as `engineer`, makes a machine, and opens its page with the stopped clock of that file.
  - It answers one poll with `204` and the header `HX-Redirect: /me/password` through `answerPolls`.
  - Then it calls `page.clock.runFor(ONE_POLL_MS)` and `page.waitForURL` for the path `/me/password`. It does not use `firePollAndSettle`, because the new page can end its `page.evaluate`.
  - It asserts that the page URL has the path `/me/password` and that the page sent one poll.
  - Check: `cd e2e && E2E_PASSWORD=<12 to 128 characters> npx playwright test tests/request-state-passive.spec.ts` passes.
  - Mutation proof: run the same test once with the stub answer `204` and no `HX-Redirect`. The test must fail, for example with a timeout of `waitForURL`. Restore the header, and record both runs in the pull request.
  - Run note: the test passed with the header (3 passed). With the stub `204` and no `HX-Redirect`, it failed at `waitForURL` after the 10 s timeout (1 failed, 2 passed). After the restore of the header it passed again (3 passed).

## 3. Rules and changelog

- [x] 3.1 (.claude/rules) [mechanical] Add the exception of ADR-0228 to two lines of `.claude/rules/web.md`.
  - Condition: the owner approves the edit of `.claude/rules/web.md`. The approval of `tasks.md` counts as this approval (`proposal.md`).
  - Line 64, the rule line of `must_change_password`: put this sentence after the first sentence: "A passive request gets `204` with `HX-Redirect: /me/password` instead (ADR-0228)."
  - Keep the rest of line 64. The line still names ADR-0134.
  - Line 99, the rule line of the passive request: replace "`E-WEB-004` keeps `HX-Redirect: /login`." with "`E-WEB-004` keeps `HX-Redirect: /login`. `E-IDN-007` gets `HX-Redirect: /me/password` (ADR-0228)."
  - Red test: none, because the task writes no code.
  - Check: `grep -c 'ADR-0228' .claude/rules/web.md` gives 2. Done: check gives 2.
- [x] 3.2 (CHANGELOG.md) [mechanical] Add one line under "Fixed" in the section `[Unreleased]` of `CHANGELOG.md`.
  - The line: "A poll of the link panel from a session with `must_change_password` gets `HX-Redirect: /me/password`. Before, the panel stopped its updates and showed no reason (ADR-0228)."
  - Red test: none, because the task writes no code.
  - Check: `python -I tools/ste-lint/ste-lint.py CHANGELOG.md` gives 0 hard violations.
  - Done: 0 hard.

## 4. Acceptance and local checks

- [x] 4.1 (docs/adr) [mechanical] After the code review, set the status of ADR-0228 to "Accepted".
  - Change the word "Proposed" in the Status line of `docs/adr/0228-password-redirect-of-a-passive-request.md` and in its index row of `docs/adr/README.md`.
  - Red test: none, because the task writes no code.
  - Done: both checks give 1.
  - Check: `grep -c '^Status: Accepted. Amends ADR-0227 (bh) and (cb).' docs/adr/0228-password-redirect-of-a-passive-request.md` gives 1. `grep -c '| Accepted. Amends ADR-0227 (bh) and (cb)' docs/adr/README.md` gives 1.
- [x] 4.2 (workspace) Run the local checks of CI and record their last lines in the pull request.
  - Red test: none, because the task writes no code.
  - Check: `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features --locked`, and `cargo fmt --check` pass.
  - Check: `openspec validate poll-password-redirect --strict` passes.
  - Check: the `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations on the scope of ADR-0023 and ADR-0135.
  - Done: fmt, clippy, and `cargo test --workspace` pass (39 suites). `openspec validate --strict` passes. ste-lint gives 0 hard.

## Workflow follow-up

- Code review with `code-review`, then `superpowers:verification-before-completion`, then `openspec-archive-change`.
- The archive closes F59 of the LOW follow-ups of `machine-link`.
