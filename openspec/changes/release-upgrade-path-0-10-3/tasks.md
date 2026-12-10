# Tasks

Each open task of sections 2 to 4 edits `docs/ops/runbook.md` or a text test of it. So these tasks run one after the other in the order below.
Each of these tasks starts with a failing text test and ends when `bash deploy/ci/check.sh` passes.
Each test file runs with `python3 -I -B deploy/ci/<file>.py`. The texts and the constants come from `design.md` D1 to D6.
A named mutant is a changed copy of the runbook in a negative case. The case fails the test when the rules accept the mutant.
`test_start_release_text.py` (798 lines) and `test_upgrade_path_text.py` (789 lines) get no new line. No changed file passes 800 lines.
Task 1.1 is complete. Task 5.1 runs the final gates and starts with no test.

## 1. Decision record

- [x] 1.1 (docs/adr) Write ADR-0246 and the note "Amended by ADR-0246" on the Status line of ADR-0242. Write the index row and the decision map entry in `docs/adr/README.md`.
  - Failing check first: at `af3ee7da`, `docs/adr/0246-upgrade-path-from-0-10-2-to-0-10-3.md` did not exist, and `docs/adr/README.md` and ADR-0242 did not name ADR-0246.
  - Check: the file exists, the README cell of ADR-0242 equals its Status line, and `ste-lint.py` reports 0 hard violations on the three files.

## 2. Upgrade path

- [ ] 2.1 (deploy/ci, docs/ops) Start release 0.10.2 (ADR-0246 (a), (b), (e), design D1, D2, D3, D6).
  - First change the constants of D6 in `test_start_release_text.py`, `test_upgrade_path_text.py`, and `test_plc_key_recovery_text.py`. `EXEMPT_TAGS` becomes `(OLDER_RELEASE, "0.10.1", START_RELEASE)`.
  - In `test_plc_key_recovery_text.py`, change only the two texts of D3 with 0.10.2 and 0.10.3.
  - In `test_upgrade_handoff_text.py`, set `UPGRADE_HANDOFFS` to the two paragraphs of D1 and the unchanged paragraph of 0.9.0 and 0.8.0. Read the referral to tag `v0.8.0` after these three paragraphs.
  - Set `S7_HANDOFFS` to the chain of D2. Retarget the mutant "missing start release" to "For the upgrade from 0.10.1".
  - Run the four files. See them fail on the runbook.
  - Then write D1, D2, and D3 into `docs/ops/runbook.md`.
  - Run the four files, `test_runbook_text.py`, and `bash deploy/ci/check.sh`.
  - When a rule of `test_start_release_text.py` or `test_upgrade_path_text.py` refuses a text of D1, D2, or D3, stop and tell the owner. Do not change these texts.
- [ ] 2.2 (deploy/ci) Negative cases of the new hop (ADR-0246 (a), design D6).
  - Add negative cases to `test_upgrade_handoff_text.py`, not to `test_start_release_text.py`. Write them against the runbook of `af3ee7da` in task 2.1, before the runbook edit, and see them fail there.
  - The mutants: the first paragraph of D1 with the tags `v0.10.1` and `v0.10.2` swapped, and that paragraph without "from 0.10.1".
  - More mutants: the first paragraph of D1 without its sentence "That runbook checks the file `plc_credential_key` itself before its step 1."
  - Also the chain of D2 with `v0.10.1` in place of `v0.10.2`.
  - More mutants: the referral to tag `v0.10.1` without "0.10.0", and the paragraph of tag `v0.10.2` without the sentence of the shell.
  - After task 2.1, run the file. Each case must fail its mutant. When a rule accepts a mutant, make the rule refuse it.
  - The runbook does not change. Run the file, `test_start_release_text.py`, and `bash deploy/ci/check.sh`.

## 3. Rollback path

- [ ] 3.1 (deploy/ci, docs/ops) Rollback from 0.10.3 to 0.10.2 (ADR-0246 (f), (g), (h), design D4 items 1, 2, 4, 6, and 7).
  - First extend `deploy/ci/test_rollback_0_10_2_text.py`. Pin the two paragraphs of D4 items 1 and 2 and their order directly before the paragraphs of 0.10.2.
  - In the same file, set the second sentence of the third fixed paragraph to the 0.10.1 sentence of D4 item 3. Let its locator skip the paragraph that cites ADR-0246 (h).
  - Also pin the lead of D4 item 4 before the lead of 0.10.2.
  - Also pin the adapter paragraph of D4 item 6 and the related-ADR item of D4 item 7.
  - Give it one negative case for each copy of the scenario "Runbook text test of the rollback text of 0.10.3".
  - Run the file and `test_rollback_0_10_1_text.py`. See the file fail on the runbook.
  - Then write D4 items 1, 2, and 4 and the 0.10.1 sentence of D4 item 3 into `docs/ops/runbook.md`. Write D4 items 6 and 7 into `docs/ops/adapter-account.md`.
  - Run both files and `bash deploy/ci/check.sh`.
- [ ] 3.2 (deploy/ci, docs/ops) Reference texts and start steps (ADR-0246 (f), (h), design D4 items 3 and 5).
  - First change `OLDER_SENTENCE` and `OLDEST_SENTENCE` of `test_rollback_0_10_1_text.py` to the texts of D4 item 3. Add a negative case: a reference text without 0.10.3 fails.
  - Change the first sentence of `START_STEPS_LEAD` of `test_rollback_path_text.py` to D4 item 5. Let `WITHOUT_MIGRATION_TEXT` also match `0.10.3`, and name 0.10.3 in its two fail messages.
  - Add the mutant "Use this restore for 0.10.3 as well." to `test_premigrate_lead_text.py`.
  - Run the three files. See the first two fail on the runbook.
  - Then change the reference sentences of 0.10.0 and 0.9.0 and the first sentence of "Start steps of both rollbacks" in `docs/ops/runbook.md`.
  - Run the three files, `test_rollback_entry_text.py`, and `bash deploy/ci/check.sh`.

## 4. Release examples

- [ ] 4.1 (deploy/ci, docs/ops) [mechanical] Example tags 0.10.3 (ADR-0246 (j), design D5).
  - First set `NEW_RELEASE = "0.10.3"` in `test_release_examples_text.py`. Then change the example tags of step 5 in `test_failed_upgrade_state_text.py` to `0.10.3` and `v0.10.3`.
  - Run both files and see them fail. Then change the six example lines of `docs/ops/runbook.md` from 0.10.2 to 0.10.3.
  - Run both files and `bash deploy/ci/check.sh`.

## 5. Final gates

- [ ] 5.1 (workspace) Run each gate and show its output:
  - `cargo test --workspace --all-features --locked`
  - `python3 -I -B` on each changed `deploy/ci/test_*.py`
  - `wc -l deploy/ci/test_*.py`: no changed file has more than 800 lines
  - `bash deploy/ci/check.sh`
  - the `ste-lint.py` command of `CLAUDE.md`, with 0 hard violations, and `ste-lint.py` on the four files of this change
  - `openspec validate --all --strict`
