# Tasks

Order and dependencies (design D6):

1. Task 1.1 comes first.
2. Tasks 1.2, 1.3, 1.4, and 1.5 start after task 1.1. They write separate files, so they can run in parallel.
3. Tasks 2.1, 2.2, 2.3, and 2.4 edit `docs/ops/runbook.md`. Do them one after the other, in this order.
4. Tasks 2.5 and 2.6 edit other files. They can run in parallel with tasks 2.1 to 2.4.
5. Task 3.1 starts after every task of sections 1, 2, 4, and 5. Section 4 holds the fixes of the code review. Section 5 holds the fixes of the re-review.

Rules for each test task: write the test before the doc edit. The test fails on the docs of `1947b61a`. Record that red output in the pull request.
Each negative case changes one item only. It removes one sentence or changes one value (design D4). Each test file has at most 800 lines.

## 1. Text tests of the upgrade path to 0.10.1

- [x] 1.1 (deploy/ci) Split the start release from the release of the adapter step in `deploy/ci/test_upgrade_path_text.py` (design D2).
  - Add `ROLLBACK_090_RELEASE = "0.9.0"`. Use it in every adapter step check and in its negative cases, in place of `START_RELEASE`.
  - That includes `require_adapter_citations`: the cited step of `adapter-account.md` must hold `ROLLBACK_090_RELEASE`.
  - Set `START_RELEASE = "0.10.0"`, `START_ADR = "ADR-0238 (a)"`, `OLDER_RELEASE = "0.8.0"`, `OLDER_TARGET = "0.9.0"`, and `OLDER_TAG = "v0.9.0"`.
  - Keep `ADAPTER_ADR = "ADR-0234 (g)"`.
  - Update the module docstring. It names the constants that the next release changes. It names `ROLLBACK_090_RELEASE` as fixed.
  - Rename the class `UpgradePath090RunbookTests` to `UpgradePathRunbookTests`.
  - Remove the release literals from the docstring of `require_upgrade_first_sentences` and from the comment in it.
  - Remove the release literals from the labels of its negative cases.
  - Line budget: one new constant line, one blank line less at line 78, docstring changes in place. Add no check and no case.
  - Keep `ReleaseUpgradeCheckTests` in this file, because the scenario "Release step text test" names this file.
  - Red test: `python3 -I -B deploy/ci/test_upgrade_path_text.py` fails on the runbook of `1947b61a`.
    The start release checks name 0.10.0, and the runbook names 0.9.0. The adapter step checks pass.
  - Check: `wc -l deploy/ci/test_upgrade_path_text.py` gives at most 800.
  - Check: `grep -n START_RELEASE deploy/ci/test_upgrade_path_text.py` shows it only in the start release checks and in their cases.
- [x] 1.2 (deploy/ci) Add the new file `deploy/ci/test_start_release_text.py` with the checks of design D3 for the start release.
  - Import only helpers and release-free constants. Define `NEW_RELEASE = "0.10.1"`, `START_RELEASE = "0.10.0"`, `START_ADR = "ADR-0238 (a)"`, and `PROBE_ADR = "ADR-0238 (e)"`.
  - Write the docstring. It names these four constants as the constants that the next release changes.
  - Positive checks: write one check for each item of design D3 for this file. The items are these:
    1. The lead names 0.10.1 as the target of the "only from" sentence.
    2. The key check sentence of 0.9.0 follows the sentence with `v0.10.0`. The next sentence stops the operator.
    3. The first paragraph of step 2 holds "the running release is 0.10.0".
    4. The roll forward paragraph of step 2 holds "`app` runs 0.10.0".
    5. Step 2, part 3, and the lead of the S7 record check section hold "from 0.10.0".
    6. The sentence "creates no secret file", the manifest key block, and the probe block hold "from 0.10.0" and `ADR-0238 (e)`.
    7. One sentence of the probe block holds `recipe-pgtools:0.10.0` and `check`.
    8. One sentence of step 12, part 1, holds `recipe-server:0.10.0` and `recipe-pgtools:0.10.0`.
    9. From step 1 to the end of "Upgrade", no text holds `0.9.0`. The lead holds `0.9.0` only in two sentences.
  - Negative cases: write one case for each positive check. Also write these cases:
    1. The case removes the key check sentence of 0.9.0.
    2. The case removes the stop sentence after it.
    3. The case changes the target 0.10.1 of the lead to 0.10.0.
    4. The case sets "`app` runs" in step 2 to `0.9.0`.
    5. The case puts "from 0.9.0" back into step 2, part 3.
    6. The case puts `recipe-server:0.9.0` back into step 12, part 1.
    7. The case removes the `check` sentence of the probe block.
  - Red test: `python3 -I -B deploy/ci/test_start_release_text.py` fails on the runbook of `1947b61a`.
- [x] 1.3 (deploy/ci) Add the new file `deploy/ci/test_rollback_0_10_1_text.py` with the checks of design D3 for the rollback text.
  - Import only helpers and release-free constants. Define `NEW_RELEASE = "0.10.1"` and `PREVIOUS_RELEASE = "0.10.0"`.
  - Also define `START_ADR = "ADR-0238 (a)"`, `ROLLBACK_ADR = "ADR-0238 (f)"`, `ADAPTER_GUIDE_ADR = "ADR-0238 (g)"`, and `REFERENCE_ADR = "ADR-0238 (h)"`.
  - Write the docstring. It names every constant as fixed. The ADR of the next release decides the fate of this file.
  - Positive checks: write the checks of design D3 for this file.
    They cover the rollback paragraph, the order, the two reference texts, the path lead, and the adapter guide.
  - Negative cases: each case changes one item, and its check fails:
    1. The case removes the rollback paragraph to 0.10.0.
    2. The case removes "adds no migration" from that paragraph.
    3. The case removes the link `#start-steps-of-both-rollbacks` from that paragraph.
    4. The case removes `ADR-0238 (a)` from that paragraph.
    5. The case removes `ADR-0238 (f)` from that paragraph.
    6. The case removes the sentence that skips every count and every adapter step.
    7. The case removes the sentence that tells each person to load the connection page again.
    8. The case adds the link `#counts-of-a-rollback-to-090` to that paragraph.
    9. The case adds a link to `adapter-account.md` to that paragraph.
    10. The case adds an SQL fence with a count query to that paragraph.
    11. The case adds the sentence "Stop each adapter." without a link to that paragraph.
    12. The case adds the sentence "Check that both counts are 0." to that paragraph.
    13. The case moves that paragraph after the paragraph of the rollback to 0.9.0.
    14. The case removes the sentence with `ADR-0238 (h)` from the paragraph of the rollback to 0.9.0.
    15. The case removes the word "not" from that sentence.
    16. The case removes the sentence with `ADR-0238 (h)` from the paragraph of the rollback to 0.8.0.
    17. The case removes the sentence of the rollback from 0.10.1 from the lead of "Roll back on the newer schema".
    18. The case adds the link `#counts-of-a-rollback-to-090` to that sentence.
    19. The case removes the sentence of 0.10.1 from the section "Roll back the code" of `adapter-account.md`.
  - Red test: `python3 -I -B deploy/ci/test_rollback_0_10_1_text.py` fails on the docs of `1947b61a`.
- [x] 1.4 (deploy/ci) Add the new file `deploy/ci/test_rollback_path_text.py` with the checks of design D3 for the rollback path.
  - Import only helpers. Define `ROLLBACK_ADR = "ADR-0238 (f)"` and `COUNT_RELEASES = ("0.9.0", "0.8.0")`.
  - The docstring says that both constants stay fixed.
  - Positive checks: write the checks of design D3 for this file.
    They cover the path selector, the two section leads, the start steps, and the section "Start app after a rollback".
  - Negative cases: each case puts one old text of `1947b61a` back, and its check fails. The other new texts stay as task 2.4 writes them.
    1. The bullet of the `_premigrate` restore says "Use it in every other case."
    2. The bullet of "Roll back on the newer schema" loses the sentence for a release without a migration.
    3. The lead of "Roll back on the newer schema" says "Use this path only when the migration follows the expand pattern."
    4. The lead of "Roll back with the _premigrate set" says "Use this path when the migration does not follow the expand pattern."
    5. The start steps say "Do these steps when every count of your rollback is 0."
    6. The start steps say "They apply to both rollbacks".
    7. The start steps say "The schema stays newer."
    8. The start steps say "Set the previous tag in `.env`." in place of "Keep the new tag in `.env`."
    9. The section "Start app after a rollback" says "After a rollback with the expand pattern".
  - Red test: `python3 -I -B deploy/ci/test_rollback_path_text.py` fails on the runbook of `1947b61a`.
- [x] 1.5 (deploy/ci) Add the new file `deploy/ci/test_release_examples_text.py` with the checks of design D3 for the examples.
  - Import only helpers. Define `NEW_RELEASE = "0.10.1"`. The docstring names it as the constant that the next release changes.
  - Find each example by its instruction text. Six examples must exist. An image tag and `RECIPE_VERSION` use `0.10.1`. A Git tag uses `v0.10.1`.
  - Check that step 1 of the section "Release" of `CONTRIBUTING.md` names `docs/ops/runbook.md` and its release examples.
  - Negative cases: each case changes one item, and its check fails:
    1. The case removes one example.
    2. The case sets one example tag back to `0.10.0`.
    3. The case writes `v0.10.1` as the value of `RECIPE_VERSION`.
    4. The case removes the second Git tag from the sentence of step 5 of "Upgrade".
    5. The case removes the runbook item from step 1 of "Release".
  - Red test: `python3 -I -B deploy/ci/test_release_examples_text.py` fails on the docs of `1947b61a`.

## 2. Doc edits

- [x] 2.1 (docs/ops) [mechanical] Set the examples of a release tag in `docs/ops/runbook.md` to 0.10.1 (ADR-0238 (j)).
  - Edit lines 309, 310, 312, and 320 of "Load the images" at `1947b61a`.
  - Edit steps 1 and 5 of "Upgrade", at lines 1479 and 1521.
  - Red test: the example checks of task 1.5 fail before the edit.
  - Write `0.10.1` for an image tag and `v0.10.1` for a Git tag. Change no other release literal.
  - Check: the example checks of `test_release_examples_text.py` pass. The `CONTRIBUTING.md` check still fails until task 2.6.
- [x] 2.2 (docs/ops) Change the start release of the section "Upgrade" in `docs/ops/runbook.md` to 0.10.0 (ADR-0238 (a), (b), (e)).
  - Red test: the start release checks of `test_upgrade_path_text.py` and every check of `test_start_release_text.py` fail before the edit.
  - Write the lead in this form, because the checks read these exact phrases (design D5):
    1. "An upgrade to 0.10.1 starts only from 0.10.0 (ADR-0238 (a))."
    2. "Upgrade an older installation to 0.10.0 first."
    3. "For that upgrade, use the directory `deploy/` and the runbook of tag `v0.10.0`."
    4. "On an installation of 0.9.0, run the check of the PLC credential key below before that upgrade."
    5. "Stop when that check fails (ADR-0236 (c), ADR-0237)."
    6. "A database of 0.8.0 first upgrades to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0229 (a))."
  - Keep sentences 1, 2, 3, and 6 without a negation. Keep the two links after the fence of the key check.
  - Write `v0.10.0` and `ADR-0238 (a)` only once in the lead. A second copy hides a removal from the checks of task 1.1.
  - Text before step 1: write "An upgrade from 0.10.0 creates no secret file (ADR-0238 (e))."
  - Step 2: write "Check that the running release is 0.10.0", `recipe-server:0.10.0`, `RECIPE_VERSION=0.10.0`, and `ADR-0238 (a)`.
  - Step 2, roll forward paragraph: write "`app` runs 0.10.0". Keep the link and the roll forward command.
  - Step 2, part 3: write "The upgrade from 0.10.0 skips the section" and cite `ADR-0238 (b)`.
  - Lead of the section "Check the live S7 machines for a PLC connection record": change the first sentence.
    Write "The upgrade to 0.10.1 starts only from 0.10.0, so it skips this section".
    Cite `ADR-0238 (a), (b)`. Add the step from 0.9.0 to 0.10.0 with the runbook of tag `v0.10.0` to the upgrade chain from 0.7.1.
  - Block "Manifest key file before step 1": write "an upgrade from 0.10.0 creates no key". Cite `ADR-0238 (e)`.
  - Block "Probe of the previous image": write that `recipe-pgtools:0.10.0` holds the file. Write that the probe prints `check` in an upgrade from 0.10.0.
    Cite `ADR-0238 (e)`.
  - Step 12, part 1: write that after a failed upgrade from 0.10.0, the lines show `recipe-server:0.10.0` and `recipe-pgtools:0.10.0`.
  - Check: `test_upgrade_path_text.py` and `test_start_release_text.py` pass.
  - Check: `python3 -I -B deploy/ci/test_runbook_text.py` and `python3 -I -B deploy/ci/test_upgrade_runbook.py` pass.
- [x] 2.3 (docs/ops) Add the rollback text to 0.10.0 in the section "Rollback" of `docs/ops/runbook.md` (ADR-0238 (f), (g), (h)).
  - Red test: four checks of task 1.3 fail before the edit.
    They are the rollback paragraph, the order, the reference texts, and the path lead.
  - Add a new paragraph before "The previous release of 0.10.0 is 0.9.0". Write these sentences:
    1. "The previous release of 0.10.1 is 0.10.0 (ADR-0238 (a))."
    2. "Release 0.10.1 adds no migration."
    3. "A rollback from 0.10.1 to 0.10.0 skips every count and every adapter step (ADR-0238 (f), (g))."
    4. "Check that the images of 0.10.0 exist, as above."
    5. "Then do the steps of [Start steps of both rollbacks](#start-steps-of-both-rollbacks) (ADR-0238 (f))."
    6. "Tell each person with an open connection page to load that page again (ADR-0238 (f))."
  - Add no fence, no count, no adapter link, and no adapter instruction to that paragraph.
  - Paragraph of the rollback to 0.9.0: add "This text does not apply to a rollback from 0.10.1 (ADR-0238 (h))."
  - Paragraph of the rollback to 0.8.0: write "They do not apply to a rollback from 0.10.0 or from 0.10.1".
    Cite `ADR-0234 (h)` and `ADR-0238 (h)`.
  - Lead of "Roll back on the newer schema": add one sentence for the rollback from 0.10.1 to 0.10.0.
    It skips steps 1 to 9 and every count. It links `#start-steps-of-both-rollbacks` and cites `ADR-0238 (f)`.
  - Check: the checks of task 1.3 pass, except the check of `adapter-account.md` before task 2.5.
  - Check: `test_upgrade_path_text.py` and `test_runbook_text.py` pass.
- [x] 2.4 (docs/ops) Change the rollback path of `docs/ops/runbook.md` for a release without a migration (ADR-0238 (f)).
  - Red test: every check of task 1.4 fails before the edit.
  - Write these exact sentences. The checks of task 1.4 read them.
  - Path selector, bullet of "Roll back on the newer schema": keep the link and the first sentence. Then write:
    1. "Use it when the migration follows the expand pattern."
    2. "Use it also when the release adds no migration (ADR-0238 (f))."
  - Path selector, bullet of the `_premigrate` restore: keep the link, the first sentence, and the line of `ADR-0229 (j)`. Then write:
    1. "Use it when the release has a migration that does not follow the expand pattern."
  - Lead of "Roll back on the newer schema": replace the first sentence with these two sentences:
    1. "Use this path when the migration follows the expand pattern, or when the release adds no migration (ADR-0238 (f))."
    2. "Never use it for a rollback from 0.8.0 to 0.7.1."
  - Lead of "Roll back with the _premigrate set": replace the first sentence. Write:
    1. "Use this path when the release has a migration that does not follow the expand pattern."
  - "Start steps of both rollbacks": keep the heading. Replace the first line with these sentences:
    1. "Do these steps when your rollback needs no count, as the rollback from 0.10.1 to 0.10.0 does (ADR-0238 (f))."
    2. "A rollback to 0.9.0 or to 0.8.0 first needs 0 for each of its counts."
    3. "They apply to each rollback on the newer schema:"
  - "Start steps of both rollbacks", step 2: write "Keep the new tag in `.env`. The database keeps the schema of the new release."
  - "Start app after a rollback": replace the first sentence. Write:
    1. "After a rollback on the newer schema, `.env` keeps the new tag."
  - Add no fence before the first SQL fence of "Roll back on the newer schema".
  - Check: every check of task 1.4 passes. Every check of tasks 1.2 and 1.3 that passed before still passes.
  - Check: `cargo test -p recipe-db --test storage rollback_query` passes. It reads the first SQL block after two headings of this section.
- [x] 2.5 (docs/ops) Add the rollback from 0.10.1 to "Roll back the code" of `docs/ops/adapter-account.md` (ADR-0238 (g)).
  - Red test: the adapter guide check of task 1.3 fails before the edit.
  - After the list of two rollbacks, write "A rollback from 0.10.1 to 0.10.0 uses no step of this section (ADR-0238 (g))."
  - Add a second sentence: "Each adapter keeps its route."
  - Check: the adapter guide check of `test_rollback_0_10_1_text.py` passes. `test_upgrade_path_text.py` and `test_runbook_text.py` pass.
- [x] 2.6 (root) Add the item of the runbook examples to step 1 of the section "Release" of `CONTRIBUTING.md` (ADR-0238 (j)).
  - Red test: the `CONTRIBUTING.md` check of task 1.5 fails before the edit.
  - Write the item "`docs/ops/runbook.md`: Set the release examples to `X.Y.Z` and `vX.Y.Z`."
  - Write a second item: "`deploy/ci/`: Set the release constants of the upgrade path text tests, as the upgrade path ADR says."
  - Check: every check of `test_release_examples_text.py` passes. `ReleaseUpgradeCheckTests` of `test_upgrade_path_text.py` passes.

## 3. Acceptance gates

This section has no red test, because its task writes no code. It is not an implementation task.

- [ ] 3.1 (workspace) Run each command below in `/home/rtm/editor-web-cc-release-0.10.1`. Record the last lines of each in the pull request.
  1. `cargo fmt --check`: exit code 0 and no output.
  2. `cargo clippy --all-targets --all-features -- -D warnings`: exit code 0 and no line that starts with `warning` or `error`.
  3. `cargo test --workspace --all-features --locked`: exit code 0. Each line `test result:` says `ok` and `0 failed`. The `recipe-db` tests need Docker.
  4. `for f in deploy/ci/test_*.py; do python3 -I -B "$f" || exit 1; done`: exit code 0. Each file ends with `OK`.
  5. `bash deploy/ci/check.sh`: exit code 0.
  6. `wc -l deploy/ci/test_upgrade_path_text.py deploy/ci/test_start_release_text.py deploy/ci/test_rollback_0_10_1_text.py`: each count is at most 800.
  7. `wc -l deploy/ci/test_rollback_path_text.py deploy/ci/test_release_examples_text.py deploy/ci/test_plc_key_recovery_text.py deploy/ci/test_failed_upgrade_state_text.py deploy/ci/test_upgrade_runbook.py`: each count is at most 800.
  8. `openspec validate release-upgrade-path-0-10-1 --strict`: exit code 0. The output says that the change is valid.
  9. `openspec validate --specs --strict`: exit code 0. The output names no failed spec.
  10. The `ste-lint.py` command of `CLAUDE.md`: exit code 0 and 0 hard violations on the scope of ADR-0023 and ADR-0135.
  11. `python -I tools/ste-lint/ste-lint.py openspec/changes/release-upgrade-path-0-10-1/*.md openspec/changes/release-upgrade-path-0-10-1/specs/operations/spec.md`: 0 hard violations.
  12. `pyright deploy/ci/test_upgrade_path_text.py`: 0 errors.
  13. `ruff check --preview --select E3 deploy/ci/test_rollback_path_text.py`: no finding.

## 4. Code review fixes

Design D8 gives the decisions and the final texts. Each task is one fix unit for one agent. It writes its failing test first and records the red output.
Order (design D8):

1. Tasks 4.1, 4.2, 4.4, 4.5, 4.6, 4.7, and 4.8 edit `docs/ops/runbook.md`. Do them one after the other, in this order.
2. Task 4.3 starts after task 4.1, because both edit `deploy/ci/test_start_release_text.py`. Task 4.10 also starts after task 4.1.
3. Tasks 4.9 and 4.11 edit other files. They can start at once and run in parallel with the other tasks.
4. Task 4.8 comes after task 4.5, because both edit `deploy/ci/test_rollback_path_text.py`. The order of item 1 already does this.

Each task ends with these checks: every `deploy/ci/test_*.py` file ends with `OK`, `bash deploy/ci/check.sh` gives exit code 0, and each changed test file has at most 800 lines.
A task that edits a doc also runs the `ste-lint.py` command of `CLAUDE.md` with 0 hard violations.

- [x] 4.1 (docs/ops, deploy/ci) Key check before each runbook of an older tag (ADR-0238 (a)).
  - Findings: CO-01, CC-01, CO-04, CO-07, CC-03, CC-07 items 1 to 3, CC-14 item 1.
  - Red test, in `deploy/ci/test_start_release_text.py`: change the checks as design D8.1 says. Add the referral check over every paragraph of the runbook, with `v0.8.0` as the one named exception.
  - Negative cases, each with its own message:
    1. The key check sentence lacks `0.8.0`.
    2. The key check sentence says "skip the check" in place of "run the check".
    3. The stop sentence says "Do not stop the upgrade when that check fails".
    4. The stop sentence says "check passes" in place of "check fails".
    5. The fence holds `# test -s "$RECIPE_SECRETS_DIR/plc_credential_key"`.
    6. The line before the fence lacks "Before step 1, run".
    7. The S7 section lacks its key check sentence before the referral to `v0.9.0`.
    8. A synthetic paragraph adds a referral to the runbook of tag `v0.10.0` without a key check.
  - Positive case: a synthetic paragraph with a referral to the runbook of tag `v0.8.0` and no key check passes.
  - Doc edit, `docs/ops/runbook.md`: write the texts of design D8.1. They are the lead of "Upgrade", the line before the fence, and the S7 lead.
  - Check: `test_start_release_text.py`, `test_upgrade_path_text.py`, and `test_runbook_text.py` pass.
- [x] 4.2 (docs/ops, deploy/ci) Recovery of the PLC credential key from the running `app` (CC-02, CO-09). ADR-0238 (o).
  - Red test: the new file `deploy/ci/test_plc_key_recovery_text.py` with the checks of design D8.2. Load the helpers of `test_runbook_text.py` with `importlib`.
  - Negative cases, one for each item: no `--cap-add SYS_PTRACE`, no `--user 0`, a wrong path in `/proc/1/root`, and no `umask 077`.
  - Also one case each for no size check, no form check, and no `chown 65532`.
  - More negative cases: the key check text lacks "Do not stop, restart, or recreate `app`".
  - The new-key section creates a key before its link to the recovery.
  - Doc edit, `docs/ops/runbook.md`: write the texts of design D8.2.
  - They are the paragraph after the fence of the key check, the new subsection, and two texts of "Create a new PLC credential key".
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, and `test_start_release_text.py` pass. The anchor of the new subsection matches both links.
- [x] 4.3 (deploy/ci) Pin the start release texts that no check pins now (CO-06 item 1, CC-07 item 4, CC-08, CC-09). Test only, the runbook already holds the right texts.
  - Red test, in `deploy/ci/test_start_release_text.py`, one negative case for each text:
    1. The roll forward paragraph says "`.env` holds the previous tag". The check requires "`.env` holds the new tag".
    2. The probe sentence says that `recipe-pgtools:0.10.0` prints `no-check`. The check requires the code span `check` after "prints".
    3. Step 2 says "does not skip the section". The skip sentences hold no negation.
    4. Step 2 cites `ADR-0234 (b)`. The skip sentence of step 2 cites `ADR-0238 (b)`, and the S7 lead cites `ADR-0238 (a), (b)`.
    5. The manifest key block says "Always replace an existing file". The block holds "Never replace an existing file."
  - A case passes on the real runbook before its check exists. Record the passing run of each case on the old check as the red state.
- [x] 4.4 (docs/ops, deploy/ci) Close the checks of the rollback text of 0.10.1.
  - Findings: CO-02, CO-06 item 2, CC-10 item 2, CC-12, CO-10 item 1, CC-14 item 2, CO-11 items 2 and 3.
  - Red test, in `deploy/ci/test_rollback_0_10_1_text.py`:
    1. Each sentence of the rollback paragraph equals one of the six sentences of task 2.3. The paragraph holds each of them once.
    2. The sentences of 0.10.1 in the path lead equal the two sentences of design D8.3.
    3. Each reference paragraph holds its sentence of task 2.3 exactly, and no other sentence names 0.10.1.
    4. The adapter guide holds "A rollback from 0.10.1 to 0.10.0 uses no step of this section (ADR-0238 (g))." and "Each adapter keeps its route.".
  - Negative cases: the six texts of CO-02, and "run steps 1 to 9" in the path lead.
  - Negative cases of the adapter guide: the texts "no step 11" and "Use the v1 route".
  - More negative cases: a reference sentence that excludes 0.10.0 and includes 0.10.1, and an adapter guide sentence with the target 0.8.0.
  - Cleanup: use `NEGATION` of `test_upgrade_path_text.py` and its loaded `runbook_text`. Add the two blank lines before `class RollbackCase`.
  - Doc edit, `docs/ops/runbook.md`: the path lead of "Roll back on the newer schema", with one paragraph for each topic (design D8.3).
  - Check: `test_rollback_0_10_1_text.py`, `test_upgrade_path_text.py`, and `test_runbook_text.py` pass. `cargo test -p recipe-db --test storage rollback_query` passes.
- [x] 4.5 (docs/ops, deploy/ci) Close the checks of the rollback path.
  - Findings: CO-03, CC-10 item 1, CC-11, CO-10 items 2 and 3, CO-11 item 1.
  - Red test, in `deploy/ci/test_rollback_path_text.py`:
    1. The sentences of `NO_COUNT` and `KEEP_NEW_TAG` hold no negation. `KEEP_NEW_TAG_SENTENCE` is a full sentence of the subsection.
    2. The bullet and the lead of the `_premigrate` restore hold no sentence with "no migration" or with 0.10.1.
    3. The lead of "Roll back on the newer schema" holds no negated sentence that names 0.10.1 or a release without a migration.
    4. The count rule says "to 0.9.0" and "to 0.8.0". The start command is exactly `RECIPE_VERSION=<previous tag> docker compose up -d --no-deps app`.
    5. The three sentences of the start steps lead equal design D8.3.
  - Negative cases: the four texts of CO-03, the three texts of CC-11, and "Use this restore for 0.10.1 as well." of CC-10.
  - Replace the three needle errors of CO-03 with positive checks of the same texts. Remove the unused import `holds`.
  - Doc edit, `docs/ops/runbook.md`: the lead of "Start steps of both rollbacks" (design D8.3).
  - Check: `test_rollback_path_text.py` and `test_rollback_0_10_1_text.py` pass. `cargo test -p recipe-db --test storage rollback_query` passes.
- [x] 4.6 (docs/ops, deploy/ci) The previous tag of the change log entry (CC-05).
  - Red test, in `deploy/ci/test_upgrade_runbook.py`: the step that loads the images names "steps 1 to 5" of "Load the images". Step 10, part 2, takes the previous tag from step 2.
  - Negative cases: the old step 4 text, and the old text "before step 5".
  - Doc edit, `docs/ops/runbook.md`: step 4 and step 10, part 2, of "Upgrade" (design D8.4).
  - Check: `test_upgrade_runbook.py` and `test_release_examples_text.py` pass.
- [x] 4.7 (docs/ops, deploy/ci) The state of `.env` after a failed upgrade (CC-06).
  - Red test: the new file `deploy/ci/test_failed_upgrade_state_text.py`. No sentence of the runbook says that `.env` holds the previous tag and `COMPOSE_FILE` without the condition `no-check`.
  - The sentence on the mode `--check-only` names an image without the tag check.
  - Negative cases: the old text of each of the four places of design D8.4.
  - Doc edit, `docs/ops/runbook.md`: steps 1 to 3 of "Roll back with the _premigrate set".
  - Also the lead of "Failed rollback restore after a failed upgrade".
  - Check: the new file, `test_runbook_text.py`, and `test_upgrade_runbook.py` pass.
- [x] 4.8 (docs/ops, deploy/ci) A failed `migrate` of a release without a migration (CO-08). ADR-0238 (f).
  - Red test, in `deploy/ci/test_rollback_path_text.py`: part 4 of step 12 holds the two sentences of design D8.3, without a negation.
  - Negative cases: the sentence is missing, and the sentence says "do not skip this part".
  - Doc edit, `docs/ops/runbook.md`: part 4 of step 12 of "Upgrade".
  - Check: `test_rollback_path_text.py`, `test_start_release_text.py`, and `test_upgrade_path_text.py` pass.
- [x] 4.9 (deploy/ci) Pin the instruction of the release examples (CC-13). Test only.
  - Red test, in `deploy/ci/test_release_examples_text.py`: both lines of `RECIPE_VERSION` hold "Never write the Git tag `v0.10.1`.".
  - Negative case: "Always write the Git tag `v0.10.1`." The cases of a removed example and of a changed prefix stay.
- [x] 4.10 (deploy/ci) [mechanical] Name the helper users of `deploy/ci/test_upgrade_path_text.py` (CO-11 item 4).
  - Red test: none. The task changes a docstring only.
  - Replace one docstring line with a line that names `test_start_release_text.py`, `test_rollback_0_10_1_text.py`, and `test_rollback_path_text.py`.
  - Check: `wc -l deploy/ci/test_upgrade_path_text.py` gives at most 800. Each `deploy/ci/test_*.py` file ends with `OK`.
- [x] 4.11 (root) The Security lines of `CHANGELOG.md` (CO-05, CC-04). Owner decision of 2026-12-03.
  - Red test: none. No test reads `CHANGELOG.md`. The review checks the two lines.
  - Write the effect only, and keep the codes:
    1. "A save of an old connection form cannot change the connection of another machine. The save gets `409 E-PLT-057` (`ADR-0235`)."
    2. "A stored PLC password stays with the connection target that a person entered it for. A new target needs the password again (`422 E-PLT-058`, `ADR-0235`)."
  - Check: the `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.
- [x] 4.12 (docs/ops, deploy/ci) The state of `.env` after a failed upgrade in every section (CC-06 rest).
  - Red test, in `deploy/ci/test_failed_upgrade_state_text.py`: each prose sentence of the whole runbook outside fences that names `.env`, the previous tag, and `COMPOSE_FILE` gives the condition `no-check`.
  - Negative case: the old text of the sentence in "Restore into production".
  - Doc edit, `docs/ops/runbook.md`: the sentence on a failed upgrade in "Restore into production".
  - Check: `test_failed_upgrade_state_text.py`, `test_runbook_text.py`, and `test_upgrade_runbook.py` pass.

## 5. Re-review fixes

Design D9 gives the decisions and the final texts. Each task is one fix unit for one agent. It writes its failing test first and records the red output.
Order (design D9):

1. Probe P1 of design D9.7 runs before task 5.2. When P1 fails on `no-new-privileges`, the owner decides the copy command again before task 5.2.
2. Tasks 5.1, 5.2, 5.3, 5.4, 5.6, and 5.8 edit `docs/ops/runbook.md`. Do them one after the other, in this order.
3. Task 5.9 starts after task 5.1, because both edit `deploy/ci/test_upgrade_runbook.py`.
4. Task 5.5 starts after task 5.4, because both edit `deploy/ci/test_rollback_path_text.py`.
5. Task 5.7 starts after task 5.6, because both edit `deploy/ci/test_start_release_text.py`. Task 5.2 also edits that file, so task 5.6 comes after task 5.2.
6. Tasks 5.10, 5.11, and 5.12 edit other files. They can start at once and run in parallel with the other tasks.

Each task ends with these checks: every `deploy/ci/test_*.py` file ends with `OK`, `bash deploy/ci/check.sh` gives exit code 0, and each changed test file has at most 800 lines.
A task that edits a doc also runs the `ste-lint.py` command of `CLAUDE.md` with 0 hard violations. The mutation sets of design D9.6 give more negative cases.

- [x] 5.1 (docs/ops, deploy/ci) The form check of the key file (RC-05). ADR-0238 (p).
  - Red test, in `deploy/ci/test_runbook_text.py`: step 2 of the block "Key file of step 6" holds the command of design D9.1 exactly. The block holds no `stat -c '%s'` and no `grep -c`.
  - The test runs the command of the block on the sample files of design D9.1 and compares each output with the table. The test fails when `perl` is missing.
  - Negative cases: the old size check and the old line count, a pattern without `\A` or `\z`, and a command that prints the file.
  - Doc edit, `docs/ops/runbook.md`: the block "Key file of step 6" and the sentences on `perl -v` before step 1 (design D9.1).
  - Also change the count of the `bash` fences of "Upgrade" in `deploy/ci/test_upgrade_runbook.py` from 18 to 17.
  - Check: `test_runbook_text.py`, `test_upgrade_runbook.py`, and `test_start_release_text.py` pass.
- [x] 5.2 (docs/ops, deploy/ci) The new design of the recovery (RO-01, RO-02, RO-03, RO-04, RO-13, RC-02, RC-03, RC-04, RC-08). ADR-0238 (o).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: the section holds the lead and the nine steps of design D9.2. The test compares each sentence and each command line exactly.
  - The form check of step 6 equals the command of the block "Key file of step 6" except the file name. The test runs it on the sample files of design D9.1.
  - The test refuses `cat`, `tee`, and `echo` on a path with `plc_credential_key` outside the copy command, in the whole runbook.
  - In `deploy/ci/test_start_release_text.py`, the line before the fence of the key check names `root`. Design D9.2 gives that line.
  - Negative cases, one for each item:
    1. The copy command lacks `--rm`, `--log-driver none`, `--network none`, or `--security-opt no-new-privileges:true`.
    2. The copy command names `ps -q backup` in place of `ps -q app`, or writes into a fixed file name.
    3. The copy command or the move ends with `&& cat` of the new file.
    4. Step 1 lacks the check of the user `root` or of `RECIPE_SECRETS_DIR`.
    5. Step 5 says that the key is lost after an exit code other than 0.
    6. Step 6 says "keep the file and continue" after the output `invalid`.
    7. Step 7 names the old file name. Step 8 swaps the two names of `mv`, or has no `test -s` guard.
    8. A sentence adds `docker compose stop app` before step 1, or a restart of `app` before step 9.
    9. The lead says "Continue also when it gives a valid key", or the key paragraph drops "and no copy holds the key".
    10. Step 1 lacks the second run of the key check after it loads `.env`, or goes on to step 2 when that check passes.
    11. Step 2 or step 6 leaves the section without a key and does not check the earlier files `plc_credential_key.recovered.*`.
    12. The lead drops the sentence that sets `recovered` in a new shell.
  - Doc edit, `docs/ops/runbook.md`: the line before the fence of the key check, sentence 5 after that fence, and the whole section of design D9.2.
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, and `test_start_release_text.py` pass. The anchor of the section matches each link.
- [x] 5.3 (docs/ops, deploy/ci) The return point after the recovery or a new key (RO-05).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: step 9 of the recovery holds the two return sentences of design D9.2.
  - Step 6 of "Create a new PLC credential key" holds the same two sentences.
  - The lead of that section holds its new second sentence of design D9.2.
  - Negative cases: the old return text of D8.2, a return to step 5 of "Upgrade", and a return sentence without 0.8.0.
  - Doc edit, `docs/ops/runbook.md`: the lead and step 6 of "Create a new PLC credential key" (design D9.2).
  - Also change the check of the new-key steps in `deploy/ci/test_runbook_text.py`, which now reads the old return text.
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, and `test_start_release_text.py` pass.
- [x] 5.4 (docs/ops, deploy/ci) The `_premigrate` restore after a failed `migrate` (RO-06, RO-09, RC-01, RC-17 part 4). ADR-0238 (f).
  - Red test, in `deploy/ci/test_rollback_path_text.py`: part 4 of step 12 holds the three paragraphs of design D9.3 exactly, in this order.
  - The case "Step 11 fails" equals its text of design D9.3.
  - The third sentence of the lead of "Roll back with the _premigrate set" equals its text of design D9.3.
  - Negative cases: append "Then restore the `_premigrate` set." to the second paragraph of part 4.
  - More negative cases: write "After each failed `migrate`, also of a release without a migration" in part 4. Offer the restore in each case in "Step 11 fails". Drop "of a release with a migration" from the lead.
  - Doc edit, `docs/ops/runbook.md`: the three texts of design D9.3.
  - Check: `test_rollback_path_text.py`, `test_start_release_text.py`, and `test_upgrade_path_text.py` pass.
- [x] 5.5 (deploy/ci) Close the check of the path selector and clean `deploy/ci/test_rollback_path_text.py` (RC-12, RO-10, RC-18). Test only.
  - Red test: the bullet of the `_premigrate` restore in the path selector holds its fixed sentences only. The test reads both permitted conditions of the restore.
  - Negative cases: append "Use this restore for all releases.", and change "does not follow the expand pattern" to "follows the expand pattern".
  - Each negative case expects one message. The cases at the old lines 379 and 449 get one message each.
  - Add the blank lines of `ruff check --preview --select E3`. That command gives no finding.
  - A case passes on the real runbook before its check exists. Record the passing run of each case on the old check as the red state.
- [x] 5.6 (docs/ops, deploy/ci) The S7 paragraph and the key check sentences (RC-17 S7, RO-08, RC-09).
  - Red test, in `deploy/ci/test_start_release_text.py`: the paragraph of the upgrade chain in the S7 section holds at most six sentences. Its two key check sentences equal the texts of design D8.1.
  - The paragraph with the referral to tag `v0.8.0` holds no sentence with "check of the PLC credential key".
  - The stop sentences of the lead of "Upgrade" and of the S7 section equal the texts of design D8.1.
  - Negative cases: a key check before the referral to tag `v0.8.0` (R23), and a stop sentence for the manifest check.
  - One more negative case: an S7 key check only for a site with a key file.
  - Doc edit, `docs/ops/runbook.md`: split the S7 paragraph (design D9.4).
  - Check: `test_start_release_text.py`, `test_upgrade_path_text.py`, and `test_runbook_text.py` pass.
- [x] 5.7 (deploy/ci) Bind the step 2 texts and the probe text to their objects (RC-11). Test only.
  - Red test, in `deploy/ci/test_start_release_text.py`: the roll forward sentence names the `.env` of the running stack. The skip sentence names the whole S7 section. The probe sentence names the upgrade from 0.10.0 and the result `check`.
  - Negative cases: only a copy of `.env` holds the new tag. The operator skips the lead and does the S7 section. The probe prints `check` in a test and `no-check` in the upgrade from 0.10.0.
  - A case passes on the real runbook before its check exists. Record the passing run of each case on the old check as the red state.
- [x] 5.8 (docs/ops, deploy/ci) The condition of `COMPOSE_FILE` in the probe block (RC-10).
  - Red test, in `deploy/ci/test_failed_upgrade_state_text.py`: each sentence on the state of `.env` names the result `no-check` without a negation between "only" and `no-check`.
  - The sentence of the probe block on `COMPOSE_FILE` equals the text of design D9.4.
  - Negative cases: "only when the probe of the previous image did not print `no-check`", and the old sentence of the probe block.
  - Doc edit, `docs/ops/runbook.md`: the sentence of the probe block (design D9.4).
  - Check: `test_failed_upgrade_state_text.py`, `test_runbook_text.py`, and `test_upgrade_runbook.py` pass.
- [x] 5.9 (deploy/ci) The whole text of step 4 of "Upgrade" (RC-13). Test only.
  - Red test, in `deploy/ci/test_upgrade_runbook.py`: step 4 holds exactly the two sentences of design D8.4.
  - Negative case: append "Then do step 6 of that section." after the first sentence.
  - A case passes on the real runbook before its check exists. Record the passing run of each case on the old check as the red state.
- [x] 5.10 (deploy/ci) The order of the fixed sentences of the rollback text of 0.10.1 (RC-14). Test only.
  - Red test, in `deploy/ci/test_rollback_0_10_1_text.py`: `require_exact_sentences` also compares the order of the sentences where the order is a rule.
  - The check of the images of 0.10.0 comes before the sentence that sends the operator to the start steps.
  - Negative case: move the check of the images after the sentence with the start steps.
  - A case passes on the real runbook before its check exists. Record the passing run of each case on the old check as the red state.
- [x] 5.11 (deploy/ci) [mechanical] The return type of `fail` and the docstring of `deploy/ci/test_upgrade_path_text.py` (RO-11, RC-16, owner decision of 2026-12-04).
  - Red test: `pyright deploy/ci/test_upgrade_path_text.py` reports two errors at lines 326 and 329. Record that output.
  - Give `fail` the return type `NoReturn` with `from typing import NoReturn`.
  - Replace the line "Helper users: ..." with "Each `test_*_text.py` file that loads this module by its file name uses its helpers."
  - The import adds one line, so remove one other line of the docstring. The file stays at most 800 lines.
  - Check: `pyright deploy/ci/test_upgrade_path_text.py` reports 0 errors. Each `deploy/ci/test_*.py` file ends with `OK`.
- [x] 5.12 (root) [mechanical] The Security lines of `CHANGELOG.md` (RC-07, RO-12).
  - Red test: none. No test reads `CHANGELOG.md`. The review checks the two lines.
  - Write the two lines of design D9.5.
  - Check: the `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.

## 6. Review round 3 fixes

Design D10 gives the decisions and the final texts. Each task is one fix unit for one agent. It writes its failing test first and records the red output.
A fix agent copies each text of design D10 verbatim. The files `review3/d10-texts/*.md` of the release archive hold the same texts as runbook Markdown.
Order (design D10):

1. Probe P1b of design D10.8 runs before task 6.1. When a sample fails, the owner decides the command again before task 6.1.
2. Tasks 6.1, 6.2, 6.3, and 6.4 edit `docs/ops/runbook.md`. Do them one after the other, in this order.
3. Tasks 6.5, 6.6, and 6.8 edit other files. They can start at once and run in parallel with task 6.1.
4. Task 6.7 starts after task 6.2, because both edit `deploy/ci/test_start_release_text.py`.
5. After the last task, the orchestrator runs the mutations of `review3/muts3.json` on a scratch copy. A mutation whose old text left the runbook gets the same edit on the text of design D10.

Each task ends with these checks: every `deploy/ci/test_*.py` file ends with `OK`, `bash deploy/ci/check.sh` gives exit code 0, and each changed test file has at most 800 lines.
A task that edits a doc also runs the `ste-lint.py` command of `CLAUDE.md` with 0 hard violations.
A test-only task has no red run on the real runbook. Its red state is the named mutation of `review3/muts3.json`, which passes the old tests and fails the new check.

- [x] 6.1 (docs/ops, deploy/ci) The form check with a result for a read error (R3C-02, R3C-05, R3C-15, R3C-17 part 2). ADR-0238 (p).
  - Red test, in `deploy/ci/test_runbook_text.py`: the block "Key file of step 6" equals the text of design D10.2 line for line.
  - The test compares the command with the approved text first. Then it runs the program of the command with an argument vector and no shell (R3C-05).
  - The test runs the samples of the table of design D10.2. The directory sample gives `unreadable` and exit code 1.
  - In `deploy/ci/test_plc_key_recovery_text.py`: the form check of the recovery equals the command of design D10.2 with the file `"${recovered:?}"`. Each wording case expects one message (R3C-17).
  - In `deploy/ci/test_upgrade_runbook.py`: the helper of the samples runs the program with an argument vector.
  - Negative cases: one changed line of the block, and the line `chmod 0644` after the `chmod` line (mutation R3C-15).
  - Doc edit, `docs/ops/runbook.md`: the block "Key file of step 6" (design D10.2) and the form check line of the recovery.
  - Check: `test_runbook_text.py`, `test_upgrade_runbook.py`, and `test_plc_key_recovery_text.py` pass. `test_runbook_text.py` stays at most 800 lines.
- [x] 6.2 (docs/ops, deploy/ci) The key check, its result, and the cleanup (R3O-02, R3O-09). ADR-0238 (a), (o).
  - Red test, in `deploy/ci/test_start_release_text.py`: the fence of the key check holds exactly the line of design D10.3.
  - In `deploy/ci/test_plc_key_recovery_text.py`: the text from the line before that fence to the paragraph on `perl -v` equals design D10.3.
  - In `deploy/ci/test_runbook_text.py`: the checks of the key check and of the paragraph on `perl -v` accept the text of design D10.3. The file stays at most 800 lines.
  - No test runs the cleanup command. Probe P1b runs samples C1 to C6 (R3C-05).
  - In `deploy/ci/test_upgrade_runbook.py`: the count of the `bash` fences of "Upgrade" changes from 17 to 18.
  - Negative cases: a fence without `printf 'exit %s\n'`, a cleanup command without the check `= valid`, and one changed line of a paragraph.
  - Doc edit, `docs/ops/runbook.md`: replace the text from "Before step 1, run the check of the PLC credential key as `root`:" up to "1. Read the release notes." with design D10.3.
  - Check: `test_start_release_text.py`, `test_plc_key_recovery_text.py`, `test_runbook_text.py`, and `test_upgrade_runbook.py` pass.
- [x] 6.3 (docs/ops, deploy/ci) The whole recovery section (R3O-01, R3O-03, R3O-08, R3O-10, R3C-01, R3C-03, R3C-04, R3C-06, R3C-09, R3C-17 part 1). ADR-0238 (o).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: the section "Recover the PLC credential key from the running app" equals design D10.4 line for line.
  - The compare replaces the checks of single sentences and the twelve negative cases of task 5.2. Keep the check of `cat`, `tee`, and `echo` in the whole runbook.
  - Negative case: one changed line of the section, for example the line of mutation R3C-09.
  - Doc edit, `docs/ops/runbook.md`: replace the whole section with design D10.4.
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, and `test_start_release_text.py` pass. The anchor of the section matches each link.
- [x] 6.4 (docs/ops, deploy/ci) The whole section "Create a new PLC credential key" (R3O-05, R3O-06, R3C-10).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: the section equals design D10.5 line for line.
  - In `deploy/ci/test_runbook_text.py`: the check of the steps of the section accepts the paths with `${RECIPE_SECRETS_DIR:?}`. The file stays at most 800 lines.
  - Negative case: one changed line of the section, for example the line of mutation R3C-10a.
  - Doc edit, `docs/ops/runbook.md`: replace the whole section with design D10.5.
  - Check: `test_plc_key_recovery_text.py` and `test_runbook_text.py` pass. The anchor of the section matches each link.
- [x] 6.5 (deploy/ci) Pin the texts on `COMPOSE_FILE` in the runbook and in `reliability.md` (R3O-04, R3O-07, R3C-07, R3C-13). Test only.
  - Red test, in `deploy/ci/test_failed_upgrade_state_text.py`: each text of items 1 to 6 of the list of design D10.7 equals its approved text.
  - Red state: mutations N11, N12, N17, P01, P02, P08, P10, and R3C-13a pass the old tests. Each one fails the new checks.
  - Negative case: one changed line for each pinned block.
  - Check: `test_failed_upgrade_state_text.py` passes and has at most 800 lines.
- [x] 6.6 (deploy/ci) Pin the whole list item "Step 11 fails" (R3C-11). Test only.
  - Red test, in `deploy/ci/test_rollback_path_text.py`: the list item and each line that continues it equal the approved text.
  - Red state: mutation R3C-11 passes the old tests and fails the new check.
  - Check: `test_rollback_path_text.py` passes and has at most 800 lines.
- [x] 6.7 (deploy/ci) Pin the texts of the start release (R3C-12, R3C-14). Test only.
  - Red test, in `deploy/ci/test_start_release_text.py`: the texts of items 8 and 9 of the list of design D10.7 equal their approved texts.
  - Replace the partial patterns of those checks in place. The file has 789 lines and stays at most 800 lines.
  - Red state: mutation R3C-12 passes the old tests and fails the new check. For R3C-14, a sentence with one more clause passes the old patterns and fails the new check.
  - Check: `test_start_release_text.py` passes.
- [x] 6.8 (root) [mechanical] The first Security line of `CHANGELOG.md` (R3O-11, R3C-08).
  - Red test: none. No test reads `CHANGELOG.md`. The review checks the line.
  - Write the line of design D10.6.
  - Check: the `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations.

## 7. Review round 4 fixes

Design D11 gives the decisions and the final texts. Each task is one fix unit for one agent. It writes its failing test first and records the red output.
The owner approved this section on 2026-12-04. Tasks 7.2 and 7.3 add the return point after a stop in the block "Key file of step 6".
A fix agent copies each text of design D11 verbatim. The files `review4/d11-texts/*.md` of the release archive hold the same texts as runbook Markdown.
Order (design D11):

1. Probe P1c of design D11.7 ran as `root` on 2026-12-04. All 21 rows passed (`review4/p1c/result-root.txt`).
2. Tasks 7.1, 7.2, 7.3, and 7.4 edit `docs/ops/runbook.md`. Do them one after the other, in this order.
3. Task 7.5 edits only `deploy/ci/test_failed_upgrade_state_text.py`. It can start at once and run in parallel with task 7.1.
4. Task 7.6 starts after task 7.2, because both edit `deploy/ci/test_runbook_text.py`.
5. Task 7.7 is the last task.

Each task ends with these checks: every `deploy/ci/test_*.py` file ends with `OK`, `bash deploy/ci/check.sh` gives exit code 0, and each changed test file has at most 800 lines.
A task that edits a doc also runs the `ste-lint.py` command of `CLAUDE.md` with 0 hard violations.
A test-only task has no red run on the real runbook. Its red state is the named mutation of the archive, which passes the old tests and fails the new check.

- [x] 7.1 (docs/ops, deploy/ci) Withdraw the recovery and its cleanup, and write the key check text (R4O-01, R4O-12, R4C-01, R4C-02). ADR-0238 (a), (o), (s).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: the text of the key check equals design D11.2.
  - That text starts at the line before the fence of the key check and ends before step 1.
  - A new check of the same file fails on the heading "Recover the PLC credential key from the running app" or its anchor.
  - It also fails on `plc_credential_key.recovered.` or `plc_credential_key.empty.` in the runbook.
  - Remove the functions, constants, and cases of design D11.6 in that file. Keep the check that no command prints the key, with the `KEY_NAMES` of design D11.6.
  - In `NEW_KEY_ITEMS`, remove only the line that sends the operator to the recovery. Task 7.2 writes the whole section.
  - In `deploy/ci/test_upgrade_runbook.py`: the count of the `bash` fences of "Upgrade" changes from 18 to 17.
  - In `deploy/ci/test_start_release_text.py`: the negative case of the stack directory changes the sentence of step 2 and not the first match in "Upgrade".
  - Paragraph 3 of design D11.2 holds the same directory text, so the old case changes that paragraph and no longer fails.
  - Negative cases: one changed line of the text of design D11.2, and a copy with the heading of the recovery section.
  - Doc edit, `docs/ops/runbook.md`, part 1: remove the line of the recovery section in the table of contents.
  - Part 2: replace the text from "Before step 1, run the check of the PLC credential key as `root`:" up to "1. Read the release notes." with design D11.2.
  - Part 3: remove the section "Recover the PLC credential key from the running app" up to the heading "Create a new PLC credential key".
  - Part 4: remove the line of the new-key section that names the recovery.
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, `test_start_release_text.py`, and `test_upgrade_runbook.py` pass. No link of the runbook names a missing anchor.
- [x] 7.2 (docs/ops, deploy/ci) The whole section "Create a new PLC credential key" with a new private file (R4C-03). ADR-0238 (r), (s).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: the section equals design D11.4 line for line, with the indent of each line.
  - In `deploy/ci/test_runbook_text.py`: `create_key` becomes the command of step 4 of design D11.4. The file keeps 800 lines.
  - Negative cases: one changed line of the section, and the fence of step 4 with `> "${RECIPE_SECRETS_DIR:?}/plc_credential_key"`.
  - Another negative case: step 6 without the line that returns to step 1 of the block "Key file of step 6".
  - Doc edit, `docs/ops/runbook.md`: replace the whole section with design D11.4. Its steps 1 and 6 hold the return point after a stop in the block.
  - Check: `test_plc_key_recovery_text.py` and `test_runbook_text.py` pass. The anchor of the section matches each link.
- [x] 7.3 (docs/ops, deploy/ci) The lead and step 4 of the block "Key file of step 6" (R4O-02, R4O-08, R4C-11, owner 2026-12-04).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: the lines from the label of the block up to its step 1 equal design D11.3 and one blank line.
  - Red state: mutations M03 and M18 of `review4/muts_r4.json` and R4C-11-intro of `review4/muts5.json` pass the old tests.
  - In `deploy/ci/test_upgrade_runbook.py`: `KEY_BLOCK_STEPS` gets the three lines of step 4 of design D11.3. The file has 799 lines, so join two lines of the tuple to stay at most 800.
  - The compare of `test_runbook_text.py` with `KEY_BLOCK_STEPS` then fails on the old step 4. That is the red state of step 4.
  - Negative cases: one changed line of the lead, and one more line between the lead and step 1.
  - Another negative case: step 4 without the link to the new-key section.
  - Doc edit, `docs/ops/runbook.md`: replace the lines of the lead and step 4 with design D11.3.
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, and `test_upgrade_runbook.py` pass.
- [x] 7.4 (docs/ops, deploy/ci) The entry of "Rollback" after a failed `migrate`, and the pins of the rollback path (R4O-03, R4O-14, R4C-08). ADR-0238 (f).
  - Red test, in `deploy/ci/test_rollback_path_text.py`: the paragraph after the list of the two paths equals design D11.5.
  - The line on the two actions after a failed migration in the section "Upgrade" equals the line of design D11.6 (R4O-03).
  - The parser of a list item keeps each line that continues the item, a nested bullet included (R4C-08).
  - Red state: mutation M22 of `review4/muts_r4.json` and R4C-08-nested of `review4/muts5.json` pass the old tests.
  - Negative cases: one changed line of each pinned text, and a nested bullet under "Step 11 fails".
  - Doc edit, `docs/ops/runbook.md`: add the paragraph of design D11.5 after the list of the two paths.
  - Check: `test_rollback_path_text.py` passes.
- [x] 7.5 (deploy/ci) Pin the sentences on `COMPOSE_FILE` and on the state after a failed upgrade (R4O-04, R4O-05, R4C-09, R4C-10). Test only.
  - Red test, in `deploy/ci/test_failed_upgrade_state_text.py`: the three runbook sentences and the three sentences of `reliability.md` §7.10 of design D11.6 equal their approved texts.
  - `require_run` first cuts the named paragraph, item, or subsection. Then it compares the whole text and accepts no prefix (R4C-09).
  - Each state sentence gives the full condition `no-check` (R4C-10).
  - Red state: mutations M13, M14, and M17 of `review4/muts_r4.json`, R01, R02, and R03 of `review4/muts_r4b.json`, and R4C-09-prefix and R4C-10-both of `review4/muts5.json`.
  - Negative cases: one changed line for each pinned block, and a state sentence with the condition `check` outside the pinned lead.
  - Check: `test_failed_upgrade_state_text.py` passes.
- [x] 7.6 (deploy/ci) [mechanical] One message for each wording case of `perl -v` (R4O-07). Test only.
  - Red test: none. The edit makes each negative case of the paragraph on `perl -v` in `deploy/ci/test_runbook_text.py` expect one message.
  - The file keeps 800 lines.
  - Check: `test_runbook_text.py` passes.
- [x] 7.7 (deploy/ci) Run the mutation sets again. Test only.
  - The orchestrator copies the head with `git archive HEAD | tar -x` into a scratch directory.
  - It runs `review3/tools/mut.py` with `review3/muts3.json`, `review3/muts4-ported.json`, `review4/muts_r4.json`, `review4/muts_r4b.json`, and `review4/muts5.json`.
  - A mutation of a text that design D11 removed gives "NOT APPLIED". A mutation of a text that design D11 changed gets the same edit on the new text.
  - Each other mutation must fail a test. A surviving mutation gets a fix unit before review round 5.

## 8. Review round 5 fixes

Design D12 gives the decisions and the final texts. Each task is one fix unit for one agent. It writes its failing test first and records the red output.
The owner decided on 2026-12-04 to fix each finding of round 5, LOW included. Then Opus and Codex check only the fixes of round 5. No round 6 follows.
A fix agent copies each text of design D12 verbatim. The files `review5/d12-texts/*.md` of the release archive hold the same texts as runbook Markdown.
Order (design D12):

1. The orchestrator runs probe P1d of design D12.7 as `root` before task 8.1. Each row must pass.
2. Tasks 8.1, 8.2, and 8.3 edit `docs/ops/runbook.md`. Do them one after the other, in this order.
3. Task 8.4 edits only `deploy/ci/test_failed_upgrade_state_text.py`. It can start at once and run in parallel with task 8.1.
4. Tasks 8.5 and 8.6 start after task 8.2. They can run in parallel with task 8.3.
5. Task 8.7 is the last task.

Each task ends with these checks: every `deploy/ci/test_*.py` file ends with `OK`, `bash deploy/ci/check.sh` gives exit code 0, and each changed test file has at most 800 lines.
Each function of a changed test file has at most 50 lines. `deploy/ci/test_runbook_text.py` keeps at most 800 lines.
A task that edits a doc also runs the `ste-lint.py` command of `CLAUDE.md` with 0 hard violations.
A test-only task has no red run on the real runbook. Its red state is the named mutation of the archive, which passes the old tests and fails the new check.

- [x] 8.1 (docs/ops, deploy/ci) The key check text with the `if` form, the new route, and the form check (R5C-02, R5C-03, R5O-08). ADR-0238 (a), (p).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: `KEY_FENCE` and `KEY_TEXT_LINES` equal design D12.3.
  - The fence constants of `deploy/ci/test_runbook_text.py` and `deploy/ci/test_start_release_text.py` get the fence of design D12.3.
  - Red state: the old fence and the old paragraph 4 fail the new compare.
  - Negative cases: one changed line of the text, and the fence of design D11.2 in place of the new fence.
  - Doc edit, `docs/ops/runbook.md`: replace the text from "Before step 1, run the check of the PLC credential key as `root`:" up to "1. Read the release notes." with design D12.3.
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, `test_start_release_text.py`, and `test_upgrade_path_text.py` pass. "Upgrade" keeps 17 fences of `bash`.
- [x] 8.2 (docs/ops, deploy/ci) The section "Create a new PLC credential key" with its return points (R5C-01, R5O-01, R5C-04, R5O-06, R5O-09, R5O-10). ADR-0238 (r).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: the section equals design D12.4 line for line, with the indent of each line.
  - Negative cases: one changed line, and step 6 without the change into the directory of the new release.
  - Another negative case: step 1 without "Try each copy once.".
  - Doc edit, `docs/ops/runbook.md`: replace the whole section with design D12.4.
  - Check: `test_plc_key_recovery_text.py` and `test_runbook_text.py` pass. The fences of steps 3, 4, and 5 do not change.
- [x] 8.3 (docs/ops, deploy/ci) Step 12 part 4, the paragraph of "Rollback", and the pins of the rollback entry (R5O-07, R5C-06, R5C-09, R5C-10). ADR-0238 (f).
  - Red test, in `deploy/ci/test_rollback_path_text.py`: `PART_4_PARAGRAPHS` and `FAILED_MIGRATE_PARAGRAPH` equal design D12.5.
  - The new file `deploy/ci/test_rollback_entry_text.py` holds the three checks below. It imports the helpers of `test_rollback_path_text.py`.
  - The three lines from "The old `app` of step 18" to "Choose one of two actions" are one pinned paragraph (R5C-06).
  - `list_items_with_prefix` of `test_rollback_path_text.py` counts the indent in columns. A tab counts up to the next multiple of four (R5C-09).
  - The path list of "Rollback", its two items, and the paragraph of design D12.5 are one pinned block (R5C-10).
  - Red state: mutations D12M01, D12M04, and D12M05 of `review5/muts_d12.json`.
  - Negative cases: one changed line of each pinned text, a tab child under "Step 11 fails", and a third item in the path list.
  - Doc edit, `docs/ops/runbook.md`: replace the second paragraph of part 4 of step 12 with design D12.5.
  - Also replace the paragraph after the list of the two paths with design D12.5.
  - Check: `test_rollback_path_text.py` and `test_rollback_entry_text.py` pass.
- [x] 8.4 (deploy/ci) Pin the five state sentences and their items (R5C-07, R5C-08). Test only.
  - Red test, in `deploy/ci/test_failed_upgrade_state_text.py`: each of the five runbook sentences on the state of `.env` after a failed upgrade equals its text.
  - Each compare finds its item by a key that is not in the sentence under test, and compares the whole item.
  - The compare of step 12 selects parts 2 and 3 inside step 12. The prefix case keeps its key and expects the message of the compare.
  - Red state: mutations D12M02 and D12M03 of `review5/muts_d12.json`.
  - Negative cases: "`COMPOSE_FILE` after either result" outside the pinned lead, and "Disregard the next sentence." before a pinned sentence.
  - Check: `test_failed_upgrade_state_text.py` passes.
- [x] 8.5 (deploy/ci) The allow-list of the commands that name the key, and the absence checks (R5O-03, R5O-04, R5O-05, R5C-12). Test only.
  - Red test, in the new file `deploy/ci/test_plc_key_commands_text.py`: the checks of design D12.6 for this file.
  - The file name holds `text`, so `review3/tools/mut.py` and `deploy/ci/check.sh` run it.
  - Red state: mutations R5M01, R5M02, R5M04, R5M05, and R5M09 of `review5/muts_r5.json`, and D12M07 of `review5/muts_d12.json`.
  - Negative cases: each named mutation, and one more fence line that names `plc_credential_key`.
  - Check: `test_plc_key_commands_text.py` passes.
- [x] 8.6 (deploy/ci) Exact compares, line feeds of the negative cases, and stale names (R5C-11, R5C-13, R5C-15, R5O-11). Test only.
  - Red test: `require_key_check_text`, `require_key_block_lead`, and `require_new_key_section` of `deploy/ci/test_plc_key_recovery_text.py` compare each line with no `rstrip`.
  - The compare of the text block "Key file of step 6" in `deploy/ci/test_runbook_text.py` does the same. The file keeps at most 800 lines.
  - Red state: mutation D12M06 of `review5/muts_d12.json`.
  - The negative cases of the instruction lines in `test_plc_key_recovery_text.py` keep the line feed after the changed line (R5C-13).
  - The docstring of `require_key_check_text` names design D12.3 (R5O-11).
  - In `deploy/ci/test_upgrade_runbook.py`, rename `test_upgrade_has_eighteen_bash_blocks` to `test_upgrade_has_seventeen_bash_blocks` (R5C-15).
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, and `test_upgrade_runbook.py` pass.
- [x] 8.7 (deploy/ci) Run the mutation sets again. Test only.
  - The orchestrator copies the head with `git archive HEAD | tar -x` into a scratch directory.
  - It runs `review3/tools/mut.py` with `review3/muts3.json`, `review3/muts4-ported.json`, `review4/muts7-ported.json`, `review5/muts_r5.json`, `review5/muts_r5t.json`, and `review5/muts_accept_rerun.json`.
  - It also runs `review5/muts_d12.json` of this design step.
  - A mutation of a removed or rewritten text gives "NOT APPLIED". Each other mutation must fail a test.
  - A surviving mutation gets a fix unit before the narrow check of round 5.

## 9. Narrow verification fixes

Design D13 gives the decisions and the final texts. Each task is one fix unit for one agent. It writes its failing test first and records the red output.
The owner decided on 2026-12-04 which findings of the narrow verification of round 5 this section fixes (design D13.1). The known gaps of design D13.1 get no task.
A fix agent copies each text of design D13 verbatim. The files `verify5/d13-texts/*.md` of the release archive hold the same texts as runbook Markdown.
Order (design D13):

1. Tasks 9.1 and 9.2 edit `docs/ops/runbook.md` and `deploy/ci/test_plc_key_recovery_text.py`. Do them one after the other, in this order.
2. Tasks 9.3 and 9.4 can start at once. They share no file with task 9.1 or task 9.2.
3. Task 9.5 starts after tasks 9.1 to 9.4, because it edits their test files.
4. Task 9.6 is the last task.

Each task ends with these checks: every `deploy/ci/test_*.py` file ends with `OK`, `bash deploy/ci/check.sh` gives exit code 0, and each changed test file has at most 800 lines.
Each function of a changed test file has at most 50 lines. A test file of 800 lines gets no new line.
A task that edits a doc also runs the `ste-lint.py` command of `CLAUDE.md` with 0 hard violations.
A test-only task has no red run on the real runbook. Its red state is the named mutation of `verify5/muts_d13.json`, which passes the old tests and fails the new check.

- [x] 9.1 (docs/ops, deploy/ci) The key check text of design D13.3 (V5C-02, V5O-01, V5O-06). ADR-0238 (a), (p).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: `KEY_TEXT_LINES` equals design D13.3.
  - Red state: paragraphs 3, 4, and 6 of the key check text of `e5775d20` fail the new compare.
  - Negative cases: mutations D13M06 (paragraph 6 continues after `valid` alone) and D13M11 ("Go to the directory") as changes in memory.
  - Each existing negative case that names a changed line of design D12.3 gets the line of design D13.3.
  - Doc edit, `docs/ops/runbook.md`: replace the text from "Before step 1, run the check of the PLC credential key as `root`:" up to "1. Read the release notes." with design D13.3.
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, `test_start_release_text.py`, and `test_upgrade_path_text.py` pass. "Upgrade" keeps 17 fences of `bash`.
- [x] 9.2 (docs/ops, deploy/ci) The section "Create a new PLC credential key" of design D13.4 (V5O-01, V5C-01, V5O-05, V5C-02, V5C-03, V5C-10, V5O-06). ADR-0238 (r).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: `NEW_KEY_ITEMS` equals design D13.4 line for line, with the indent of each line.
  - Red state: step 1, the text after the fence of step 3, and step 6 of `e5775d20` fail the new compare.
  - Negative cases: mutations D13M01 to D13M05, D13M07, and D13M10 of `verify5/muts_d13.json` as changes in memory.
  - Each existing negative case that names a changed line of design D12.4 gets the line of design D13.4. `fix-plan-6.md` lists the cases of the dry run.
  - Doc edit, `docs/ops/runbook.md`: replace the whole section with design D13.4.
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, and `test_plc_key_commands_text.py` pass. The fences of steps 3, 4, and 5 do not change.
- [x] 9.3 (deploy/ci) The key name only on the allow-list, in each Markdown form (V5C-08, V5O-02). Test only.
  - Red test, in `deploy/ci/test_plc_key_commands_text.py`: a new check ignores each line that equals a line of `FENCE_ALLOW_LIST`.
  - It also ignores each code span of `SPAN_ALLOW_LIST`. No other part of the runbook may hold `plc_credential_key`.
  - Red state: mutations D13M08 (an indented code block) and D13M09 (a `~~~` fence in a block quote) of `verify5/muts_d13.json`.
  - Negative cases: an indented code block, a `~~~` fence in a block quote, and a line indented with tabs.
  - More negative cases: a quoted fence with `wc -c plc_credential_key`, and a block quote in a list item.
  - Do not change `runbook_fence_lines` of `deploy/ci/test_upgrade_runbook.py`. That file has 800 lines.
  - Check: `test_plc_key_commands_text.py` passes on the runbook of `e5775d20` and on a copy with the texts of `verify5/d13-texts/`.
- [x] 9.4 (deploy/ci) [mechanical] The names of design D12.5 in the rollback test (V5C-11). Test only.
  - Red check: `grep -n 'D11.5' deploy/ci/test_rollback_path_text.py` lists the lines 333, 338, 341, and 661 of `e5775d20`.
  - Edit: the docstring, the two failure messages, and the negative assertion name design D12.5.
  - Rename `test_failed_migrate_paragraph_and_two_actions_line_equal_design_d11` to `test_failed_migrate_paragraph_and_two_actions_line_equal_their_texts`.
  - Check: the grep lists no line, `test_rollback_path_text.py` passes, and its line count does not change.
- [x] 9.5 (deploy/ci) [mechanical] Ruff diagnostics on the lines that this change added (V5C-12). Test only.
  - Red check: `python3 -I verify5/ruff_added.py <worktree>` of the release archive lists the 22 diagnostics of round 5 (ISC004, SIM117, I001) in four files.
  - It also lists each diagnostic on a line of tasks 9.1 to 9.4.
  - Edit: put parentheses around each string element of more than one line, combine the nested `with` statements, and sort the import block. Each expected string keeps its bytes.
  - Check: the script prints `0 diagnostics`. Every test file passes, with the same count of tests.
- [x] 9.6 (deploy/ci) Run the mutation sets again. Test only.
  - The orchestrator copies the head with `git archive HEAD | tar -x` into a scratch directory.
  - It runs `review3/tools/mut.py` with the seven sets of task 8.7 and with `verify5/muts_d13.json` of the release archive.
  - A mutation of a removed or rewritten text gives "NOT APPLIED". Each other mutation must fail a test.
  - A surviving mutation goes to the owner. It opens no new round.

## 10. Route-table check fixes

Design D14 gives the decisions and the final texts. Each task is one fix unit for one agent. It writes its failing test first and records the red output.
The owner decided on 2026-12-04 which findings of the route-table check this section fixes (design D14.1). The known gaps of design D14.1 get no task.
A fix agent copies each text of design D14 verbatim. The files `verify6/d14-texts/*.md` of the release archive hold the same texts as runbook Markdown.
Before task 10.1, the orchestrator runs probe P1e of design D14.3 as `root`. A failed row stops section 10.
Order (design D14):

1. Task 10.1 is the first task. It edits `docs/ops/runbook.md` and four test files.
2. Tasks 10.2 and 10.3 start after task 10.1. Task 10.2 edits the runbook and the recovery test. Task 10.3 edits only the commands test. They can run at the same time.
3. Task 10.4 is the last task.

Each task ends with these checks: every `deploy/ci/test_*.py` file ends with `OK`, `bash deploy/ci/check.sh` gives exit code 0, and each changed test file has at most 800 lines.
Each function of a changed test file has at most 50 lines. A test file of 800 lines gets no new line.
`python3 -I verify5/ruff_added.py <worktree>` of the release archive prints `0 diagnostics`.
A task that edits a doc also runs the `ste-lint.py` command of `CLAUDE.md` with 0 hard violations.
A test-only task has no red run on the real runbook. Its red state is the named mutation of `verify6/muts_d14.json`, which passes the old tests and fails the new check.

- [x] 10.1 (docs/ops, deploy/ci) The key check text of design D14.2 (V6C-01, V6C-02, V6O-04). ADR-0238 (a).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: `KEY_FENCE` and `KEY_TEXT_LINES` equal design D14.2.
  - Red test: `key_check` of `deploy/ci/test_runbook_text.py` and `KEY_FENCE` of `deploy/ci/test_start_release_text.py` hold the fence of design D14.2.
  - Red test: the line of the key check in `FENCE_ALLOW_LIST` of `deploy/ci/test_plc_key_commands_text.py` equals the fence of design D14.2.
  - Red state: the fence and paragraph 6 of the key check text of `7d14ec6f` fail the new compares.
  - Negative cases: mutations D14M01, D14M02, D14M03, and D14M05 of `verify6/muts_d14.json` as changes in memory.
  - Each existing negative case that names a changed line of design D13.3 gets the line of design D14.2. `fix-plan-7.md` lists the cases of the dry run.
  - Edit each constant in place. `test_runbook_text.py` keeps 800 lines.
  - Doc edit, `docs/ops/runbook.md`: replace the text from "Before step 1, run the check of the PLC credential key as `root`:" up to "1. Read the release notes." with design D14.2.
  - Doc edit, `CHANGELOG.md` entry 0.10.1 (owner answer Q5 of `fix-plan-7.md`): replace "is missing or empty" with "is missing, is empty, or is a symbolic link".
  - Check: `test_plc_key_recovery_text.py`, `test_plc_key_commands_text.py`, `test_runbook_text.py`, and `test_start_release_text.py` pass.
- [x] 10.2 (docs/ops, deploy/ci) Step 1 of the section "Create a new PLC credential key" of design D14.4 (V6C-01, V6O-02). ADR-0238 (r).
  - Red test, in `deploy/ci/test_plc_key_recovery_text.py`: `NEW_KEY_ITEMS` equals design D13.4 with paragraph 4 of design D14.4, with the indent of each line.
  - Red state: sub-steps 2 and 6 of step 1 of `7d14ec6f` fail the new compare.
  - Negative cases: mutations D14M04 and D14M07 of `verify6/muts_d14.json` as changes in memory.
  - Each existing negative case that names a changed line of design D13.4 gets the line of design D14.4. `fix-plan-7.md` lists the cases of the dry run.
  - Doc edit, `docs/ops/runbook.md`: replace paragraph 4 of the section, from "1. Search each copy" up to the line before "Continue at step 2 only when", with design D14.4.
  - Check: `test_plc_key_recovery_text.py`, `test_runbook_text.py`, and `test_plc_key_commands_text.py` pass. The fences of steps 3, 4, and 5 do not change.
- [x] 10.3 (deploy/ci) An allow-list line after a continued line (V6O-01). Test only.
  - Red test, in `deploy/ci/test_plc_key_commands_text.py`: the key name check skips an allow-list line only after a line that does not end with `\`.
  - Red state: mutation D14M06 of `verify6/muts_d14.json` passes every test of `7d14ec6f`.
  - Negative case: the text of D14M06 at the end of the runbook, with no final line feed.
  - Negative case: a line `tee \` before the `chmod` line of the block "Key file of step 6".
  - Check: `test_plc_key_commands_text.py` passes on the runbook after task 10.1.
- [ ] 10.4 (deploy/ci) Run the mutation sets again. Test only.
  - The orchestrator copies the head with `git archive HEAD | tar -x` into a scratch directory.
  - It runs `review3/tools/mut.py` with the eight sets of task 9.6 and with `verify6/muts_d14.json` of the release archive.
  - D13M01 gives "NOT APPLIED", because design D14.4 rewrites its line. Each other mutation must fail a test.
  - A surviving mutation goes to the owner. It opens no new round.

## Workflow follow-up

Do these steps in this order (ADR-0238 (i), design D6):

1. Run `code-review` on tasks 1.1 to 2.6. Section 4 fixes its findings. Run `code-review` on section 4. Section 5 fixes the findings of that re-review. Run `code-review` on section 5. Section 6 fixes the findings of review round 3. Run review round 4 on section 6.
   Review round 4 found two CRITICAL findings in the recovery section, so the section leaves 0.10.1 (design D11.1). Section 7 fixes the findings of round 4.
   Run review round 5 on section 7 only. Round 5 found one CRITICAL finding (R5C-01). The owner decided on 2026-12-04 to fix it and the other findings in section 8.
   After section 8, Opus and Codex check only the fixes of round 5, on the diff of section 8. No round 6 follows.
   The narrow check found one CRITICAL finding (V5O-01). The owner decided on 2026-12-04 to fix the accepted findings in section 9.
   After section 9, Opus and Codex check only the diff of section 9 against the route table of design D13.2. No new round follows.
   The route-table check found one CRITICAL finding (V6C-01). The owner decided on 2026-12-04 to fix the accepted findings in section 10.
   No review follows section 10. Probe P1e, the mutation sets of task 10.4, and the gates check it. Then run task 3.1 again.
2. Archive with `openspec-archive-change`. The hook runs `cargo test --workspace` before the archive.
3. Run `openspec validate --specs --strict` after the archive. It must give exit code 0 and no warning.
4. Commit the archive and every other edit of release 0.10.1. Push the branch `release/0.10.1`.
5. Run `gh workflow run ci.yml --ref release/0.10.1 -f upgrade_from=v0.10.0` on that final head commit.
6. Wait until the job "Upgrade an older volume" passes for the SHA of `git rev-parse HEAD`.
7. After a new commit, run step 5 again. Merge only after a green job for the SHA of the final head commit.
