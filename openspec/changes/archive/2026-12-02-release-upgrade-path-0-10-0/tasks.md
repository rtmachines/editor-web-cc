# Tasks

## 1. Test of the start release and the adapter step

- [x] 1.1 (deploy/ci) Add the class `UpgradePath090RunbookTests` in the new file `deploy/ci/test_upgrade_path_text.py`.
  - Before the start, read these parts of `docs/ops/runbook.md` again. Other edits of release 0.10.0 can change them.
    - The section "Upgrade".
    - The subsection "Counts of a rollback to 0.9.0".
    - The section "Roll back with the _premigrate set".
  - File: load `deploy/ci/test_runbook_text.py` with `importlib`, as that file loads `test_upgrade_runbook.py`.
    Import the helpers and the constants by name. Do not import a `TestCase` class, because `unittest` then runs it twice.
  - CI: `deploy/ci/check.sh` runs each `deploy/ci/test_*.py` through a glob, and CI runs `check.sh`. No list of files needs the new file.
  - Reader: give `runbook_heading_section` of `deploy/ci/test_upgrade_runbook.py` an optional argument `path`. Its default is `docs/ops/runbook.md`.
    Read the level-2 section "Roll back the code" of `docs/ops/adapter-account.md` with that argument.
  - Constants: reuse `LOAD_COUNT_LINK`, `COUNTS_090_HEADING`, and `COUNTS_090_QUERY` of `test_runbook_text.py`.
    Name `START_RELEASE = "0.9.0"` and the heading "Upgrade" once each. A docstring says that the next release changes these constants.
  - Start release, text before the first numbered step of "Upgrade": the text names 0.9.0 as the only start release.
    That text also names `ADR-0234 (a)`, the tag `v0.9.0`, and the tag `v0.8.0` for 0.7.1.
  - Start release, step: at least one numbered step holds `recipe-server:0.9.0` and `RECIPE_VERSION=0.9.0`.
    The first paragraph of that step holds "stop the upgrade" and `ADR-0234 (a)`.
    The sub-steps of that step stop the upgrade for other reasons, so the check reads only the first paragraph.
  - Start release, roll forward: the same step holds the link `#roll-back-on-the-newer-schema` and `docker compose up -d --no-deps app`.
  - Counts at 0: at least one numbered step of the subsection "Counts of a rollback to 0.9.0" names the v1 connection route.
    That step holds `LOAD_COUNT_LINK`.
  - `_premigrate` restore after a count: one sentence of a numbered step of that subsection holds `_premigrate` and `LOAD_COUNT_LINK`.
    The text `_premigrate` in the link `#roll-back-with-the-_premigrate-set` does not satisfy this check.
  - `_premigrate` section: the section "Roll back with the _premigrate set" holds the adapter step after its command that starts `app`.
    That paragraph names a restore to 0.9.0 and holds `LOAD_COUNT_LINK` and `ADR-0234 (g)`. The check finds it by content, not by step number.
    The check reads the section text outside fences. `runbook_numbered_steps` does not find the paragraph, because an unindented fence ends the step.
  - No condition: the numbered step with "both counts are 0" holds no word "adapter", as `require_unconditional_delete_step` does.
  - Order: the step with the v1 connection route comes after the step that matches `COUNTS_090_QUERY`.
  - Cross-reference: a pure function of two strings checks the citations. The strings are one pinned adapter text and the section "Roll back the code".
    - The function applies to the three pinned adapter texts: the v1 route step, the `_premigrate` step, and the `_premigrate` section paragraph.
    - It matches "Step N" and "step N" before `[Roll back the code](adapter-account.md#roll-back-the-code)`.
    - It requires at least one citation in each pinned text, so the check is never empty.
    - It finds the cited step by its own number, not by its list index. It fails when no step has that number.
    - The cited step names 0.9.0 and the v1 connection route.
  - The checks name no step number of their own. Each failed check gives a message with the missing text.
  - Negative cases: a case of a one-file check patches `pathlib.Path.read_text` with `mock.patch.object`, as `test_runbook_text.py` does.
    A cross-reference case gives synthetic text directly to the pure function, without a patch.
  - Each negative case changes one item, and its check fails:
    1. The case removes only the sentence "Else stop the upgrade (ADR-0234 (a))".
    2. The case removes `ADR-0234 (a)`, the tag `v0.9.0`, or the tag `v0.8.0` from the text before the first numbered step of "Upgrade".
    3. The case removes the step with the v1 connection route.
    4. The case removes the sentence with `_premigrate` and `LOAD_COUNT_LINK`.
    5. The case removes the adapter paragraph of the section "Roll back with the _premigrate set".
    6. The case adds the word "adapter" to the step with "both counts are 0".
    7. The case moves the step with the v1 connection route before the step with the count query.
    8. The case cites a step number that no step of "Roll back the code" has.
    9. The case cites a step without the v1 connection route.
    10. The case gives a pinned adapter text without a citation.
    11. The case removes the roll forward command from the start release step.
  - Red test: run the new checks once on the text of commit `aab15cd6`, the base of the release branch.
    Use `git show aab15cd6:docs/ops/runbook.md` and `git show aab15cd6:docs/ops/adapter-account.md`. That text holds no "v1 connection route".
    Record the red output in the pull request.
  - Check: `python3 -I -B deploy/ci/test_upgrade_path_text.py` and `python3 -I -B deploy/ci/test_runbook_text.py` pass on the docs of the worktree.
  - Check: `bash deploy/ci/check.sh` passes. The new file stays under 800 lines.
  - C1: The route step of "Counts of a rollback to 0.9.0" and the cited step of `adapter-account.md` keep each adapter stopped until `app` of 0.9.0 runs. Otherwise, each adapter stays stopped until a release with the v2 connection route runs. The `_premigrate` paragraph also keeps each adapter stopped.
  - C2: The route step names both rollback paths. It holds no condition wording, such as "only after" or "skip the step".
  - C4: The lead of "Upgrade" says that an older installation upgrades to 0.9.0 first, with the runbook of tag `v0.9.0`. It also says that 0.7.1 first upgrades to 0.8.0, with the runbook of tag `v0.8.0`. Write each sentence without negation.

## 2. Gates

- [x] 2.1 (workspace) [mechanical] Run the local checks and record their last lines in the pull request.
  - Red test: none, because the task writes no code.
  - Check: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features --locked` pass.
  - Check: each `deploy/ci/test_*.py` passes, and `bash deploy/ci/check.sh` passes.
  - Check: `openspec validate release-upgrade-path-0-10-0 --strict` and `openspec validate --specs --strict` pass.
  - Check: the `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations on the scope of ADR-0023 and ADR-0135.

## Workflow follow-up

- Run `code-review` on task 1.1. Fix every CRITICAL, HIGH, and MEDIUM finding.
- The code review findings C1 to C7 of task 1.1 are fixed.
- The owner decided on ADR-0234 (design, section "Risks / Trade-offs"). The release docs edit writes the new sentence. This change does not edit ADR-0234.
- Archive with `openspec-archive-change` after `cargo test` and `openspec validate` pass.
