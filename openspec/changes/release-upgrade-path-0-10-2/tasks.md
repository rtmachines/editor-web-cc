# Tasks

Each open task of sections 2 to 4 edits `docs/ops/runbook.md` or a text test of it. So these tasks run one after the other in the order below.
Each of these tasks starts with a failing text test and ends when `bash deploy/ci/check.sh` passes.
Task 1.1 is complete. Task 5.1 runs the final gates and starts with no test.
Each test file runs with `python3 -I -B deploy/ci/<file>.py`. The texts and the constants come from `design.md` D1 to D5.

## 1. Decision record

- [x] 1.1 (docs/adr) Write ADR-0242 and the note "Amended by ADR-0242" on the Status line of ADR-0238. Write the index row and the decision map entry in `docs/adr/README.md`. Check with `ste-lint.py` on the three files.

## 2. Upgrade path

- [ ] 2.1 (deploy/ci, docs/ops) Start release 0.10.1 (ADR-0242 (a), (b), (e)).
  - First change the constants of D5 in `test_upgrade_path_text.py`, `test_start_release_text.py`, and `test_plc_key_recovery_text.py`.
  - Do not change `KEY_TEXT_LINES` and `KEY_TEXT_FIRST` of `test_plc_key_recovery_text.py` beyond the texts of D2. Task 2.2 changes them.
  - In `test_start_release_text.py`, also change the four rules of design D6 items 1 to 4.
  - In `test_start_release_text.py`, add a check of the sentence "That runbook checks the file `plc_credential_key` itself before its step 1." The lead holds it exactly once. Its negative case deletes that sentence.
  - In `test_start_release_text.py`, add a check of each pair of a release and a tag of the D1 table. The check reads the lead and the chain of D3.
  - Give that check a negative case for each of the two texts. Each case names a wrong tag for one upgrade, for example tag `v0.10.0` for the upgrade from 0.8.0.
  - Run the three files and see them fail on the runbook.
  - Then write the texts of D1, D2, and D3 into `docs/ops/runbook.md`, but not the new paragraph before the key check. Run the three files and `bash deploy/ci/check.sh`.
- [ ] 2.2 (deploy/ci, docs/ops) Load `.env` before each run of the key check (ADR-0242 (a)).
  - First put the two lines of the new paragraph of D1 and a blank line at the start of `KEY_TEXT_LINES`. That list is in `test_plc_key_recovery_text.py`. `KEY_TEXT_FIRST` becomes the first of these lines.
  - Add three negative cases. The first copy lacks the two lines, and the second copy has them after the fence.
  - The third copy names the directory `deploy/` of the new release.
  - Run the file and see it fail on the runbook.
  - Then write the paragraph of D1 into `docs/ops/runbook.md`. It stands directly before the line "Before step 1, run the check of the PLC credential key as `root`:".
  - Run `test_plc_key_recovery_text.py`, `test_start_release_text.py`, and `bash deploy/ci/check.sh`.

## 3. Rollback path

- [ ] 3.1 (deploy/ci, docs/ops) Rollback from 0.10.2 to 0.10.1 (ADR-0242 (f), (g), (h)).
  - First write the new file `deploy/ci/test_rollback_0_10_2_text.py`. Load the helpers of `test_rollback_0_10_1_text.py` and copy its form.
  - The new file pins the three paragraphs of D4 in the section "Rollback" and their order. The third paragraph stands directly before the paragraph of 0.10.1.
  - It also pins the lead of D4, the paragraph of 0.10.2 of the adapter guide, and its related-ADR item.
  - It reads the paragraph of 0.10.2 of the adapter guide alone and requires its two sentences. The paragraph of 0.10.1 cannot satisfy this check.
  - Give it one negative case for each copy of the scenario "Runbook text test of the rollback text of 0.10.2".
  - In `test_rollback_0_10_1_text.py`, let `locate_new` also skip a paragraph that cites ADR-0242 (h). Run both files and see the new file fail.
  - Then write the three paragraphs and the lead of D4 into `docs/ops/runbook.md`. Write the sentence and the related-ADR item of D4 into `docs/ops/adapter-account.md`. Run both files and `bash deploy/ci/check.sh`.
- [ ] 3.2 (deploy/ci, docs/ops) Reference texts and start steps (ADR-0242 (f), (h)).
  - First change `OLDER_SENTENCE` and `OLDEST_SENTENCE` of `test_rollback_0_10_1_text.py` and the first sentence of `START_STEPS_LEAD` of `test_rollback_path_text.py` to the texts of D4.
  - Add a negative case to `test_rollback_0_10_1_text.py`: a reference text without 0.10.2 fails. Update its docstring with the decision of ADR-0242 (h).
  - Run both files and see them fail. Then change the two reference sentences and the first sentence of "Start steps of both rollbacks" in `docs/ops/runbook.md`.
  - Run both files and `bash deploy/ci/check.sh`.
- [ ] 3.3 (deploy/ci) Restore guard of 0.10.2 (ADR-0242 (f), (h)).
  - First add two negative cases to `test_rollback_path_text.py` for the lead of "Roll back with the _premigrate set".
  - One case adds "Use this restore for 0.10.2 as well." The other case adds a fourth sentence to the first paragraph of that lead.
  - Run the file and see both cases fail, because the rules of today accept these copies.
  - Then change the rules of D4a: `WITHOUT_MIGRATION_TEXT` names 0.10.1 and 0.10.2, and the first paragraph of that lead equals its three sentences.
  - Change the docstring sentence on the constants as D4a says. Run the file and `bash deploy/ci/check.sh`. The runbook does not change.
- [ ] 3.4 (deploy/ci, docs/ops) Index steps after a failed `migrate` (ADR-0242 (f)).
  - First change `PART_4_PARAGRAPHS` of `test_rollback_path_text.py` to the two changes of part 4 of D4. The new paragraph is its third item.
  - Add two negative cases. One copy holds "The schema stays unchanged". The other copy lacks the new paragraph of part 4.
  - Run the file and see it fail on the runbook.
  - Then change part 4 of step 12 of "Upgrade" in `docs/ops/runbook.md` as D4 says. Run the file, `test_rollback_entry_text.py`, and `bash deploy/ci/check.sh`.

## 4. Release examples

- [ ] 4.1 (deploy/ci, docs/ops) [mechanical] Example tags 0.10.2 (ADR-0242 (j)).
  - First set `NEW_RELEASE = "0.10.2"` in `test_release_examples_text.py`. Then change the example tags of step 5 in `test_failed_upgrade_state_text.py` to `0.10.2` and `v0.10.2`.
  - Run both files and see them fail. Then change the six example lines of `docs/ops/runbook.md` from 0.10.1 to 0.10.2.
  - Three lines are the examples of the section on release tags. The others are step 6 of "Load the images" and steps 1 and 5 of "Upgrade".
  - Run both files and `bash deploy/ci/check.sh`.

## 5. Final gates

- [ ] 5.1 (workspace) Run each gate and show its output:
  - `cargo test --workspace --all-features --locked`
  - `python3 -I -B` on each changed or new `deploy/ci/test_*.py`
  - `bash deploy/ci/check.sh`
  - the `ste-lint.py` command of `CLAUDE.md`, with 0 hard violations, and `ste-lint.py` on the four files of this change
  - `openspec validate --all --strict`
