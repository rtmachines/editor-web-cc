# Tasks

Order and dependencies (design D6):

1. Task 1.1 comes first.
2. Tasks 1.2, 1.3, 1.4, and 1.5 start after task 1.1. They write separate files, so they can run in parallel.
3. Tasks 2.1, 2.2, 2.3, and 2.4 edit `docs/ops/runbook.md`. Do them one after the other, in this order.
4. Tasks 2.5 and 2.6 edit other files. They can run in parallel with tasks 2.1 to 2.4.
5. Task 3.1 starts after every task of sections 1, 2, and 4. Section 4 holds the fixes of the code review.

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

## Workflow follow-up

Do these steps in this order (ADR-0238 (i), design D6):

1. Run `code-review` on tasks 1.1 to 2.6. Section 4 fixes its findings. Run `code-review` on section 4. Then run task 3.1 again.
2. Archive with `openspec-archive-change`. The hook runs `cargo test --workspace` before the archive.
3. Run `openspec validate --specs --strict` after the archive. It must give exit code 0 and no warning.
4. Commit the archive and every other edit of release 0.10.1. Push the branch `release/0.10.1`.
5. Run `gh workflow run ci.yml --ref release/0.10.1 -f upgrade_from=v0.10.0` on that final head commit.
6. Wait until the job "Upgrade an older volume" passes for the SHA of `git rev-parse HEAD`.
7. After a new commit, run step 5 again. Merge only after a green job for the SHA of the final head commit.
