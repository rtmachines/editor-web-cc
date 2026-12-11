# Tasks

Each open task of sections 2 to 4 edits `docs/ops/runbook.md` or a text test of it. So these tasks run one after the other in the order below.
Each of these tasks starts with a failing text test and ends when `bash deploy/ci/check.sh` passes.
Each test file runs with `python3 -I -B deploy/ci/<file>.py`. The texts and the constants come from `design.md` D1 to D6.
A named mutant is a changed copy of the runbook in a negative case. The case fails the test when the rules accept the mutant.
`test_start_release_text.py` (798 lines) gets one new line. `test_upgrade_path_text.py` (789 lines) gets no new line.
No changed Python test file passes 800 lines.
Task 1.1 is complete. Task 5.1 runs the final gates and starts with no test.

## 1. Decision record

- [x] 1.1 (docs/adr) Write ADR-0246 and the note "Amended by ADR-0246" on the Status line of ADR-0242. Write the index row and the decision map entry in `docs/adr/README.md`.
  - Failing check first: at `af3ee7da`, `docs/adr/0246-upgrade-path-from-0-10-2-to-0-10-3.md` did not exist, and `docs/adr/README.md` and ADR-0242 did not name ADR-0246.
  - Check: the file exists, the README cell of ADR-0242 equals its Status line, and `ste-lint.py` reports 0 hard violations on the three files.

## 2. Upgrade path

- [ ] 2.1 (deploy/ci, docs/ops) Start release 0.10.2 and the handoffs (ADR-0246 (a), (b), (e), design D1, D2, D3, D6, D7).
  - First change the constants of D6 in `test_start_release_text.py`, `test_upgrade_path_text.py`, and `test_plc_key_recovery_text.py`. `EXEMPT_TAGS` becomes `(OLDER_RELEASE, "0.10.1", START_RELEASE)`.
  - In `test_start_release_text.py`, add `S7_KEY_ADR = "ADR-0242 (a)"`. Use it in place of `START_ADR` in `S7_KEY_TEXTS` and `S7_KEY_SENTENCE`.
  - In `test_plc_key_recovery_text.py`, change only the two texts of D3 with 0.10.2 and 0.10.3.
  - In `test_upgrade_handoff_text.py`, set `UPGRADE_HANDOFFS` to the two paragraphs of D1 and the unchanged paragraph of 0.9.0 and 0.8.0.
  - Let `require_upgrade_handoffs` read paragraphs 1 to 3 and the referral to tag `v0.8.0` after them.
  - Set `S7_HANDOFFS` to the chain and the shell paragraph of D2. Retarget the mutant "missing start release" to "For the upgrade from 0.10.1".
  - Add the pin of step 2. It compares the first paragraph of step 2, up to its first blank line, with the exact text of D6.
  - Add the `.env.example` rule of step 2. It refuses `.env.example` anywhere in step 2 of "Upgrade", from the line "2. " up to the line "3. ".
  - This rule passes on the runbook before and after the edit.
  - Add the mutants of the list in D6.
  - Fix three existing cases: `test_removed_self_check_fails`, `test_moved_self_check_fails`, and the case "missing shell sentence" of `test_upgrade_handoff_mutants_fail`.
  - On the text of D1, these cases stop with "exactly once, found 2", because D1 holds their sentence twice.
  - Let each case first select its paragraph among paragraphs 1 to 3 by the full phrase "runbook of tag" and the tag.
  - Steps 1 and 5 of "Upgrade" name tag `v0.10.2` as an example, so the selector does not read the whole section.
  - Each mutant case asserts the message of its rule with `assertRaisesRegex`.
  - Run the four files. See the pins of D1, D2, D3, and step 2 fail on the runbook.
  - Only these exact pins must fail before the runbook edit. The mutant cases prove their rules after that edit.
  - Then write D1, D2, and D3 into `docs/ops/runbook.md`.
  - Run the four files, `test_runbook_text.py`, and `bash deploy/ci/check.sh`. Each rule must refuse its mutant with its own message.
  - When a rule of `test_start_release_text.py` or `test_upgrade_path_text.py` refuses a text of D1, D2, or D3, stop and tell the owner. Do not change these texts.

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
  - First change `OLDER_SENTENCE` and `OLDEST_SENTENCE` of `test_rollback_0_10_1_text.py` to the texts of D4 item 3.
  - In the same edit, retarget the two existing anchors of D6. Else the file and `test_rollback_0_10_2_text.py`, which imports it, stop at import.
  - The anchors are the fixture "0.9.0 reference omits 0.10.2" (near line 361) and the literals of `test_0_8_0_reference_requires_0_10_2` (near line 460).
  - Then add the sibling cases of D6: a reference text without 0.10.3 fails.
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
  - `wc -l deploy/ci/test_*.py`: no changed Python test file has more than 800 lines
  - `bash deploy/ci/check.sh`
  - the `ste-lint.py` command of `CLAUDE.md`, with 0 hard violations
  - `ste-lint.py` with 0 hard violations on the four files of this change: `proposal.md`, `design.md`, `tasks.md`, and `specs/operations/spec.md` of `openspec/changes/release-upgrade-path-0-10-3/`
  - `openspec validate --all --strict`
