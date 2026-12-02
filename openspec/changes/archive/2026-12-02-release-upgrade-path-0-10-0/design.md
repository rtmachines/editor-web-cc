# Design

## Context

See `proposal.md`, section "Why". The change records no new decision. These documents hold the rules:

- ADR-0234 (a): the start release 0.9.0. ADR-0234 (g): the adapter step of each rollback to 0.9.0.
- ADR-0229 (a): an installation of 0.7.1 first upgrades to 0.8.0.
- ADR-0232: release 0.9.0 has the v1 connection route and no v2 connection route.
- ADR-0230 (l), ADR-0231 (x): the two counts of a rollback to 0.9.0.
- `reliability.md` §7.10 steps 1 and 6: the upgrade and the two rollback paths.
- `docs/ops/runbook.md`, section "Upgrade": the text before step 1 and the start release step.
- `docs/ops/runbook.md`, subsection "Counts of a rollback to 0.9.0": the step on the v1 connection route and the step on the `_premigrate` restore.
- `docs/ops/runbook.md`, section "Roll back with the _premigrate set": the adapter step after the start of `app`. Another edit of release 0.10.0 writes it.
- `docs/ops/adapter-account.md`, section "Roll back the code", the step on the v1 connection route.

Current tests:

- `deploy/ci/test_runbook_text.py` has the classes `RollbackCountRunbookTests` and `RollbackTo090CountRunbookTests`. They pin the counts, the stop of the adapters, and the delete of `app`.
- No test reads the start release of the section "Upgrade".
- No test reads the adapter step of a rollback to 0.9.0 in the runbook or in `docs/ops/adapter-account.md`.
- `runbook_heading_section` of `deploy/ci/test_upgrade_runbook.py` reads only `docs/ops/runbook.md`.
- `test_runbook_text.py` has 676 lines.

## Goals / Non-Goals

**Goals:**

- The delta spec states ADR-0234 (a) and (g) as two requirements.
- A text test fails when the runbook loses the start release check or its stop sentence.
- A text test fails when one of the three adapter texts of a rollback to 0.9.0 loses its link to the adapter step.
- The first two texts are the step after the counts at 0 and the step after a `_premigrate` restore.
- The third text is the adapter paragraph of the section "Roll back with the _premigrate set".
- A text test fails when `docs/ops/adapter-account.md` loses the adapter step or the runbook cites a wrong step number.
- A text test fails when the adapter step becomes a condition of the rollback or moves before the counts.

**Non-Goals:**

- No Rust test. No requirement needs a database or a binary.
- No change of the docs. The other edits of release 0.10.0 write them.

## Decisions

### D1. Two ADDED requirements and no MODIFIED requirement

- Two current requirements do not conflict: "Rollback on the newer schema after the upgrade" and "Rollback counts of the modes and the PLC symbols".
- The second requirement limits the three counts of the first one to a rollback to 0.8.0.
- Alternative: add the adapter step to "Rollback counts of the modes and the PLC symbols". A MODIFIED block copies the whole requirement, and its text is near 500 characters. The adapter step is also no count.
- The requirement "Adapter step of a rollback to 0.9.0" applies to each rollback to 0.9.0 (ADR-0234 (g)). The subsection "Counts of a rollback to 0.9.0" and the section "Roll back with the _premigrate set" give the step.

### D2. The text test lives in the new file `deploy/ci/test_upgrade_path_text.py`

- `test_runbook_text.py` has 124 free lines below the limit of 800. The new class likely needs more lines than that.
- The new file loads `test_runbook_text.py` with `importlib`, as that file loads `test_upgrade_runbook.py`.
- The new file imports helpers and constants by name, and no `TestCase` class. Else `unittest` runs that class twice.
- `deploy/ci/check.sh` runs each `deploy/ci/test_*.py` through a glob. CI runs `check.sh`. No list of files needs the new file.
- `runbook_heading_section` gets an optional argument `path` with the runbook as the default. A second reader of headings then does not exist.

### D3. The test checks content, not step numbers

- Start release: the text of the section "Upgrade" before its first numbered step names 0.9.0 as the only start release.
- That text also names `ADR-0234 (a)` and the tags `v0.9.0` and `v0.8.0`.
- Start release: at least one numbered step holds `recipe-server:0.9.0` and `RECIPE_VERSION=0.9.0`. Two steps of the section hold `recipe-server:0.9.0`.
- The first paragraph of that step holds "stop the upgrade" and `ADR-0234 (a)`. Its sub-steps stop the upgrade for other reasons, so the check reads only the first paragraph.
- Start release, roll forward: the same step holds the link to the section "Roll back on the newer schema" and the roll forward command.
- Counts at 0: at least one numbered step of the subsection "Counts of a rollback to 0.9.0" names the v1 connection route.
  That step links to `adapter-account.md#roll-back-the-code`.
- `_premigrate` restore: one sentence of a numbered step of that subsection holds `_premigrate` and the same link. The link to the section "Roll back with the _premigrate set" also holds `_premigrate`, so the check reads one sentence.
- `_premigrate` section: a paragraph after the command that starts `app` names a restore to 0.9.0 and holds the link and `ADR-0234 (g)`.
- An unindented fence precedes that paragraph and ends the step in `runbook_numbered_steps`. The check therefore reads the section text outside fences.
- No condition: the step with "both counts are 0" holds no word "adapter". The step with the v1 connection route comes after the step that runs the count query.
- Other edits of release 0.10.0 can change the step numbers. The checks name no step number, so a renumbered step still passes.

### D4. The cross-reference check is a pure function of two strings

- The function gets one pinned adapter text and the section "Roll back the code" of `docs/ops/adapter-account.md`. It reads no file.
- It matches "Step N" and "step N" before the link to "Roll back the code". Each pinned text holds at least one citation.
- It finds the cited step by its own number, not by its list index. It fails when no step has that number.
- The cited step names 0.9.0 and the v1 connection route.
- The positive case reads the real sections without a patch. The negative case gives synthetic text directly to the function.

### D5. Negative cases and the red state

- The docs of the worktree already hold the text, so the worktree has no red state.
- The text of commit `aab15cd6`, the base of the release branch, holds no "v1 connection route". The new checks run once on that text and fail. The pull request records that red output.
- Each check also has a permanent negative case on synthetic text.
- A case of a one-file check patches `pathlib.Path.read_text` with `mock.patch.object`, as `test_runbook_text.py` does now.
- That patch affects every `Path`. Such a case therefore reads one file only. A cross-reference case uses no patch (D4).

## Risks / Trade-offs

- [ADR-0234 said "No code, test, or migration changes." in its decision drivers and in its consequences] → The owner decided. The release docs edit replaces both lines with this sentence: "No code or migration changes. The release changes the constant `ROLL_FORWARD_COMMAND` of `deploy/ci/test_runbook_text.py`. The change `release-upgrade-path-0-10-0` adds tests of the runbook text." This change does not edit ADR-0234.
- [Other edits of release 0.10.0 can change the steps of the rollback to 0.9.0] → The test checks content, not step numbers.
- [A later edit renames a heading] → Each test names the heading in one constant. A missing heading gives a clear message.
