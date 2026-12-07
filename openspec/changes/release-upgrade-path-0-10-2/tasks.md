# Tasks

Each open task of sections 2 to 4, except task 2.1, edits `docs/ops/runbook.md` or a text test of it. So these tasks run one after the other in the order below.
Each of these tasks starts with a failing text test and ends when `bash deploy/ci/check.sh` passes. Task 2.1 starts with a failing real-host check.
Task 1.1 is complete. Task 5.1 runs the final gates and starts with no test.
Each test file runs with `python3 -I -B deploy/ci/<file>.py`. The texts and the constants come from `design.md` D1 to D5.
A named mutant is a changed copy of the runbook in a negative case. The case fails the test when the rules accept the mutant.
No test file passes 800 lines (design D5). These files get no new check and no new case:
`test_upgrade_path_text.py`, `test_start_release_text.py`, and `test_rollback_path_text.py`.
Their new checks and cases go into the sibling files `test_upgrade_handoff_text.py`, `test_index_steps_text.py`, and `test_premigrate_lead_text.py`.
The task that first needs a sibling file creates it. The file loads its helper module with `importlib`.
A changed rule can make one of these three files pass 800 lines. Then move an existing case of that rule into its sibling file.

## 1. Decision record

- [x] 1.1 (docs/adr) Write ADR-0242 and the note "Amended by ADR-0242" on the Status line of ADR-0238. Write the index row and the decision map entry in `docs/adr/README.md`.
  - Failing check first: at the parent commit `fa96bdf9`, `docs/adr/0242-upgrade-path-from-0-10-1-to-0-10-2.md` did not exist, and `docs/adr/README.md` and ADR-0238 did not name ADR-0242.
  - At `9f32c64e`, the file exists, and the index row and the note name ADR-0242. Check the three files with `ste-lint.py`.

## 2. Upgrade path

- [ ] 2.1 (deploy) Real-host check of the commands of D1 and D1a (ADR-0242 (a)).
  - Failing check first: no run of these commands against a real Docker host exists.
  - Never start, stop, or change a container whose name starts with `recipe-editor-`. Never publish port 8080.
  - Start an isolated stack of the dev Compose files with `docker compose -p d1check`. Override every published port to a free port other than 8080.
  - Run the command of D1 in a new shell, with the project filter `recipe-editor` replaced by `d1check` only for this run. See `loaded` and the directory `deploy/` of the stack.
  - Copy that `.env` into a scratch directory, and set another `RECIPE_SECRETS_DIR` in the copy.
  - Run the command of D1a in the scratch directory, with the same filter change. See `not loaded`.
  - Run the command of D1a in the directory `deploy/` of the stack, with the same filter change. See `loaded`.
  - Write the three outputs into the task report. Then run `docker compose -p d1check down -v` and remove the scratch directory.
  - When an output differs, stop. Edit no other file, and tell the owner. The owner decides on the commands of D1 and D1a.
- [ ] 2.2 (deploy/ci, docs/ops) Prepared shell of the key check (ADR-0242 (a)).
  - First put the text of the shell of D1 and a blank line at the start of `KEY_TEXT_LINES` in `test_plc_key_recovery_text.py`. `KEY_TEXT_FIRST` becomes its first line.
  - In the same list, change the second line of the paragraph "When the output has no line `exit`". Use its text of D1.
  - Add negative cases to `test_plc_key_recovery_text.py`. The mutants: no text of the shell, and the text of the shell after the fence of the key check.
  - More mutants: a command without `unset RECIPE_SECRETS_DIR`, without the label `com.docker.compose.project.working_dir`, or without `test -n "${RECIPE_SECRETS_DIR:-}"`.
  - More mutants of C3-01: a command without the compare with the mount `/run/secrets/login_hmac_key`.
  - Also a command that compares with the mount of `plc_credential_key` in place of `login_hmac_key`.
  - More mutants of C3-09: the text after the fence without "Do not use that value."
  - Also that text with "The command unsets `RECIPE_SECRETS_DIR`." in place of that sentence.
  - More mutants: a first sentence without "each upgrade with the runbook of an older tag".
  - Also a paragraph "no line `exit`" that names `. ./.env` in place of the command.
  - Also a command that changes into the directory `deploy/` of the new release in place of `"$dir"`.
  - Retarget the mutant of C3-10 in `test_negative_case_key_check_text_with_one_changed_line_fails` as design D6 says.
  - Its old target "Change into the directory" leaves the key text. The new mutant replaces "Prepare the shell again with the command above.".
  - Create `test_upgrade_handoff_text.py`. First add the positive fixture of C3-11 there.
  - The fixture is a copy of the runbook with two correct fences.
  - The fence of the shell comes before the fence of the key check.
  - The fixture calls `require_key_fence` and must pass. Run the file and see it fail under the old rule.
  - Then change `require_key_fence` in `test_start_release_text.py`. It finds the fence of the key check by its command.
  - The case "commented key command" of `test_start_release_text.py` stays. After the runbook edit, its copy holds the fence of the shell first.
  - Run `test_plc_key_recovery_text.py` and the sibling file. See the mutants of the shell fail on the runbook.
  - Then write the text of the shell, its fence, and the two paragraphs after it of D1 into `docs/ops/runbook.md`.
  - The text stands directly before the line "Before step 1, run the check of the PLC credential key as `root`:".
  - Also write the changed paragraph "When the output has no line `exit`" of D1.
  - Run both files, `test_start_release_text.py`, `test_runbook_text.py`, and `bash deploy/ci/check.sh`.
- [ ] 2.3 (deploy/ci, docs/ops) Index steps of step 11 and part 4 of step 12 (ADR-0242 (f)).
  - First change `PART_4_PARAGRAPHS` of `test_rollback_path_text.py` to the four paragraphs of D4b. The new paragraph is its third item.
  - Change the existing tests to four paragraphs, as D4b says (mutants of C2-06). The tests at lines 577 and 599 unpack four items. The test at lines 608 and 609 picks the paragraphs by their new index.
  - Change the message "does not equal the three paragraphs" and each regex that expects it to four paragraphs.
  - The case "negated skip" replaces "skip the restore of this part". Each changed case must still change the text and fail.
  - Change `STEP_11_CASE` to the line of D4b with its two new sentences.
  - Create `test_index_steps_text.py`. It loads the helpers of `test_rollback_path_text.py`.
  - In it, add a check that pins the index steps of step 11 of D4b by exact text.
  - Add a check that reads `migrations/0023_parameter_plc_symbol_unique.sql`.
  - The SQL of the create command of sub-step 3 must equal its one statement.
  - The compare ignores the statement terminator at the end of the file.
  - Add negative cases with these mutants: part 4 with "The schema stays unchanged" or with "skip this part too".
  - Also part 4 without its third paragraph.
  - The mutant of C2-03 changes part 4. It puts the sentence "Then start the upgrade again at step 1." before the sentence of the index steps.
  - More mutants: step 11 without the query, without the value `absent`, or without the sub-step after `false`.
  - More mutants of C3-03: a create command on `public.parameter`, on `(recipe_version_id, plc_symbol)`, or without its `WHERE` clause.
  - Also a create command without `UNIQUE`, and a step 11 without the drop command.
  - More mutants of C3-04: a case "Step 11 fails" without its two new sentences.
  - Also that case with "follow step 12" in place of "do not follow step 12".
  - Run `test_rollback_path_text.py` and the new file. See them fail on the runbook.
  - Then change step 11, part 4 of step 12, and the case "Step 11 fails" in `docs/ops/runbook.md` as D4b says.
  - Run both files, `test_rollback_entry_text.py`, and `bash deploy/ci/check.sh`.
- [ ] 2.4 (deploy/ci, docs/ops) Start release 0.10.1 (ADR-0242 (a), (b), (e), (f)).
  - First change the constants of D5 in `test_upgrade_path_text.py`, `test_start_release_text.py`, and `test_plc_key_recovery_text.py`.
  - In `test_plc_key_recovery_text.py`, change `KEY_TEXT_LINES` only in the texts of D2.
  - In `test_start_release_text.py`, also change the four rules of design D6 items 1 to 4. `EXEMPT_TAGS` gets 0.10.1.
  - Retarget the mutant of C3-10 in the S7 chain case as design D6 item 3 says.
  - It finds the sentence with "with the directory" and `v0.8.0`. It inserts "after the check of the PLC credential key".
  - Move negative case 2 of `test_upgrade_path_text.py` into `test_upgrade_handoff_text.py`.
  - There, bind each needle of the case to the sentence that must hold it (D1).
  - The mutant of C2-05: the start sentence without `ADR-0242 (a)`, while the text of the shell keeps that citation. The case must fail.
  - Run the three files and `test_upgrade_handoff_text.py`. See them fail on the runbook.
  - Then write the two lead paragraphs of D1 and the texts of D2 into `docs/ops/runbook.md`.
  - Also write the skip sentence, the chain, and the new paragraph of D3.
  - Run the four files and `bash deploy/ci/check.sh`.
- [ ] 2.5 (deploy/ci) Exact text of the handoffs (ADR-0242 (a), (f)).
  - First add negative cases to `test_upgrade_handoff_text.py`, not to `test_start_release_text.py`.
  - Cover the two lead paragraphs of D1, the chain paragraph of D3, and the next paragraph of D3.
  - The mutants of C2-07 add the sentence "That runbook checks the file `plc_credential_key` itself before its step 1." to the paragraph of tag `v0.9.0`.
  - Also the chain of D3 with the second and the third sentence in swapped order.
  - More mutants swap the tags `v0.9.0` and `v0.10.0` in the second lead paragraph. Another mutant names tag `v0.10.0` for the upgrade from 0.8.0 in the chain.
  - More mutants: the first lead paragraph without the sentence of the shell or of the index steps.
  - Also the paragraph after the chain without one of its two sentences.
  - The mutant of C3-06 changes the referral to tag `v0.10.1`.
  - It has "For that upgrade" in place of "For the upgrade from 0.10.0".
  - Run the file. See each case fail whose mutant the rules of today accept.
  - Then add the checks of D1 and D3 to the same file. Each of the four paragraphs equals its text, in its place and in this order.
  - The runbook does not change. Run the file, `test_start_release_text.py`, and `bash deploy/ci/check.sh`.
- [ ] 2.6 (deploy/ci, docs/ops) Prepared shell at the entries of the new-key section (ADR-0242 (a)).
  - First change `NEW_KEY_ITEMS` of `test_plc_key_recovery_text.py` to the texts of D1a: the lead, its fence, and its paragraph.
  - Also change the first and the second item of step 6 in that list. Use their texts of D1a.
  - Retarget the mutant of C3-10 in `test_negative_case_step_6_without_the_directory_of_the_new_release_fails` as design D6 says.
  - Its old target " Load the values of its `.env` with `. ./.env`." leaves step 6. The new mutant removes the command sentence.
  - Add negative cases with these mutants of C3-02: the lead with "First load the values of its `.env` with `. ./.env`.".
  - More mutants: the command of D1a without `unset RECIPE_SECRETS_DIR`, or without the compare with the mount.
  - Also the first item of step 6 with its old load of `.env`.
  - Also the second item of step 6 with `. ./.env` in place of the command.
  - Also the lead without the item for a stop in the text block "Key file of step 6".
  - Run the file and see it fail on the runbook.
  - Then write the texts of D1a into the section "Create a new PLC credential key" of `docs/ops/runbook.md`.
  - Run the file, `test_plc_key_commands_text.py`, `test_runbook_text.py`, and `bash deploy/ci/check.sh`.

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
  - Create `test_premigrate_lead_text.py`. It loads the helpers of `test_rollback_path_text.py`.
  - First add four negative cases to it for the lead of "Roll back with the _premigrate set".
  - One mutant adds "Use this restore for 0.10.2 as well." Another mutant adds a fourth sentence to the first paragraph of that lead.
  - The mutant of C2-09 adds a separate paragraph "Use this restore after every failed upgrade." before "Use these placeholders".
  - The mutant of C3-05 adds the same paragraph after the last placeholder, directly before step 1.
  - Run the file and see the four cases fail, because the rules of today accept these copies.
  - Then change `WITHOUT_MIGRATION_TEXT` of `test_rollback_path_text.py`. It names 0.10.1 and 0.10.2 (D4a rule 1).
  - Add the check of D4a rule 2 to the new file. The whole lead before step 1 equals its text of today.
  - Change the docstring sentence on the constants as D4a says. Run both files and `bash deploy/ci/check.sh`. The runbook does not change.

## 4. Release examples

- [ ] 4.1 (deploy/ci, docs/ops) [mechanical] Example tags 0.10.2 (ADR-0242 (j)).
  - First set `NEW_RELEASE = "0.10.2"` in `test_release_examples_text.py`. Then change the example tags of step 5 in `test_failed_upgrade_state_text.py` to `0.10.2` and `v0.10.2`.
  - Run both files and see them fail. Then change the six example lines of `docs/ops/runbook.md` from 0.10.1 to 0.10.2.
  - Three lines are the examples of the section on release tags. The others are step 6 of "Load the images" and steps 1 and 5 of "Upgrade".
  - Run both files and `bash deploy/ci/check.sh`.

## 5. Final gates

- [ ] 5.1 (workspace) Run each gate and show its output:
  - `cargo test --workspace --all-features --locked`
  - `python3 -I -B` on each changed or new `deploy/ci/test_*.py`, with the three sibling files
  - `wc -l deploy/ci/test_*.py`: no changed or new file has more than 800 lines
  - `bash deploy/ci/check.sh`
  - the `ste-lint.py` command of `CLAUDE.md`, with 0 hard violations, and `ste-lint.py` on the four files of this change
  - `openspec validate --all --strict`
