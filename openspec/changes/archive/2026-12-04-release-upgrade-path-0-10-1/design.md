# Design

## Context

See `proposal.md`, section "Why". ADR-0238 records the decision. These documents hold the rules:

- ADR-0238 (a), (b): the start release 0.10.0, the key check of an older tag, and step 2 of the runbook section "Upgrade".
- ADR-0238 (o): the withdrawal of the recovery of the PLC credential key from the running `app`.
- ADR-0238 (r), (s): the new key in a new private file, and one operator.
- ADR-0238 (p): the form check of the key file with the parser rule of `app`.
- ADR-0238 (q): the state of `deploy/.env` after a failed upgrade in `reliability.md` §7.8 and §7.10.
- ADR-0238 (f), (g): the rollback to 0.10.0 without a count, an adapter step, or a restore.
- ADR-0238 (h): the reference texts of the older rollbacks.
- ADR-0238 (i): the order of the archive, the commits, and the release check.
- ADR-0238 (j): the examples of a release tag and their item in `CONTRIBUTING.md`.
- ADR-0238 (m): `reliability.md` §7.10 checks the existing key file of `backup_manifest_key` before step 1.
- ADR-0234 (a) to (h): the upgrade from 0.9.0 with the runbook of tag `v0.10.0`. ADR-0234 (g) keeps the adapter step of a rollback to 0.9.0.
- ADR-0236 (a), (b): the key check before step 1 and the block "Key file of step 6". ADR-0238 (a) and (r) amend the check and step 1 of ADR-0236 (c).

Current state at commit `1947b61a`:

- `docs/ops/runbook.md` names 0.9.0 as the start release in the lead of "Upgrade", in step 2, and in the text blocks after step 24.
- The runbook section "Rollback" names the rollbacks from 0.10.0 to 0.9.0 and from 0.9.0 to 0.8.0. It has no text for a rollback to 0.10.0.
- Its path selector sends "every other case" to the `_premigrate` restore. The subsection "Start steps of both rollbacks" starts "when every count of your rollback is 0".
- The examples of a release tag name 0.10.0 in the section "Load the images" and in steps 1 and 5 of "Upgrade".
- `deploy/ci/test_upgrade_path_text.py` has 800 lines. Its constant `START_RELEASE` drives the start release checks and the adapter step checks of a rollback to 0.9.0.
- `crates/recipe-db/tests/storage/rollback_query.rs` reads the first SQL block after the headings "Roll back on the newer schema" and "Counts of a rollback to 0.9.0".
- `docs/ops/adapter-account.md` names only the rollbacks to 0.9.0 and to 0.8.0 in its section "Roll back the code".
- Step 1 of the section "Release" of `CONTRIBUTING.md` lists no runbook example.
- `reliability.md` §7.10 tells the operator to create the key file of `backup_manifest_key` before step 1.

## Goals / Non-Goals

**Goals:**

- The delta spec states ADR-0238 (a), (b), (f), and (g), and limits the three counts to a rollback to 0.8.0.
- A text test fails when the runbook names a start release other than 0.10.0, or when one value of the start release is wrong.
- A text test fails when the key check of an installation of 0.8.0 or 0.9.0 is missing.
- A text test fails when a referral to tag `v0.9.0` or `v0.10.0` has no key check.
- A text test fails when the section "Create a new PLC credential key" differs from D13.4 with paragraph 4 of D14.4. It also fails when the runbook still holds the recovery.
- A text test fails when the key check text differs from D14.2, for example when a symbolic link can pass it.
- A text test fails when step 6 of the new-key section lacks the new directory `deploy/` or its `.env` for a stop in the key block.
- A text test fails when a runbook fence line or code span names `plc_credential_key` and is not on the allow-list of D12.6.
- A text test fails when `plc_credential_key` stands in the runbook outside a line or a span of that allow-list, in any Markdown form (D13.6). An allow-list line after a line that ends with `\` does not count (D14.7).
- A text test fails when the rollback text to 0.10.0 is missing, holds a count, holds an adapter step, or holds a fence.
- A text test fails when the path selector or the start steps keep the old count rule or the old `.env` rule.
- A text test fails when an example of a release tag is missing or names a release other than 0.10.1.
- The adapter step checks of a rollback to 0.9.0 stay green and keep the release 0.9.0.

**Non-Goals:**

- No Rust test. No requirement needs a database or a binary. No test runs 0.10.0 against a form of 0.10.1.
- No change of `README.md` in this change. Other edits of the release write it and the release lines of `CHANGELOG.md`.
- Tasks 4.11, 5.12, and 6.8 are the exceptions. They rewrite the Security lines of `CHANGELOG.md` (owner decisions of 2026-12-03 and 2026-12-04, design D8, D9, D10).
- No fix of the known gaps of D13.1 and D14.1 (owner decisions of 2026-12-04). The release notes list them.
- No change of the steps of `reliability.md` §7.10 except the key file sentence before step 1. ADR-0238 (q) also changes one state sentence of §7.8 and of §7.10, and three sentences of §7.10 step 6 on the previous image.

## Decisions

### D1. Shape of the delta

- The delta deletes "Start release of the upgrade to 0.10.0" and adds "Start release of the upgrade to 0.10.1".
  - A MODIFIED block must copy every scenario. The scenario "Upgrade from 0.7.1" does not apply to the upgrade to 0.10.1, so `openspec validate` refuses a MODIFIED block.
  - Alternative: MODIFIED with a scenario for 0.7.1. That scenario names a release two steps back and adds no rule.
- The delta adds "Rollback from 0.10.1 to 0.10.0" and "Rollback path of a release without a migration". They hold ADR-0238 (f) and (g).
- The delta adds "Key check before the runbook of an older tag". It holds the key check of ADR-0238 (a).
- The delta adds "Publication of a new PLC credential key" (ADR-0238 (r)). D11 withdrew the requirements of the recovery and of its cleanup.
- The delta adds "Failed migrate of a release without a migration" (ADR-0238 (f)).
- The delta modifies "New PLC credential key after a lost key". The new-key section applies only when no copy holds the key (ADR-0238 (r)).
- Each requirement text has at most 500 characters. The main spec has no longer text, and `openspec validate --strict` warns above 500.
- The delta renames "Key file check of the upgrade from 0.9.0" to "Key file check of the upgrade" and modifies it. Its scenarios name the start release. The next release then needs no new name.
- The delta modifies "Rollback on the newer schema after the upgrade". The prefix "On a rollback to 0.8.0" limits the three counts to that rollback.
  - Two phrases of that requirement get shorter words, so the text stays below 500 characters.
  - Without that change, the requirement alone asks for three counts in every rollback. The three scenarios stay unchanged.
- "Adapter step of a rollback to 0.9.0" does not change. The runbook keeps its text as a reference (ADR-0238 (h)), and its tests stay.

### D2. Constants of `deploy/ci/test_upgrade_path_text.py`

- A new constant `ROLLBACK_090_RELEASE = "0.9.0"` takes the place of `START_RELEASE` in every adapter step check and in its negative cases.
  - Examples: `KEEP_STOPPED`, `STOP_RULES`, `STOP_TEXT`, the text "restore to 0.9.0", and the cited step of `adapter-account.md` in `require_adapter_citations`.
- The start release constants get new values: `START_RELEASE = "0.10.0"` and `START_ADR = "ADR-0238 (a)"`.
- The older release constants get new values: `OLDER_RELEASE = "0.8.0"`, `OLDER_TARGET = "0.9.0"`, and `OLDER_TAG = "v0.9.0"`.
- `ADAPTER_ADR` stays `"ADR-0234 (g)"`. The docstring names the constants that the next release changes and names `ROLLBACK_090_RELEASE` as fixed.
- Names without a release replace the names with 0.9.0: the class `UpgradePath090RunbookTests` becomes `UpgradePathRunbookTests`. Docstrings, comments, and case labels name no release literal.
- Line budget: one new constant line, one blank line less at line 78, and docstring changes in place. The file stays at most 800 lines.
- The class `ReleaseUpgradeCheckTests` stays in this file, because the scenario "Release step text test" names this file.

### D3. New text test files

Four new files hold the new checks. No new check goes into `test_upgrade_path_text.py`. Each new file has at most 800 lines.

- Each file loads `test_upgrade_path_text.py` or `test_runbook_text.py` with `importlib`. It imports only helpers and constants without a release, and no `TestCase` class.
- Each file defines its own release constants. Its docstring names the constants that the next release changes and the constants that stay fixed.
- `deploy/ci/check.sh` runs each `deploy/ci/test_*.py` through a glob. No list of files needs the new files.
- The checks name no step number. Each failed check gives a message with the missing or unexpected text.

`deploy/ci/test_start_release_text.py` (the next release changes `NEW_RELEASE`, `START_RELEASE`, and `START_ADR`):

- Lead: the "only from" sentence names `0.10.1` as the target and `0.10.0` as the start.
- Key check of an older tag: design D8.1 replaces the first form of this check. The key check sentence names `0.8.0` and `0.9.0`.
  - The next sentence stops the upgrade and cites `ADR-0236 (c)`. Both sentences come before the fence with `test -s "$RECIPE_SECRETS_DIR/plc_credential_key"`.
  - The two links after that fence stay. The two sentences hold no second `v0.10.0` and no second `ADR-0238 (a)`.
  - Reason: the negative cases of `test_upgrade_path_text.py` delete one of these values from the lead. A second copy hides the deletion.
- Step 2: its first paragraph holds "the running release is 0.10.0". Its roll forward paragraph holds "`app` runs 0.10.0".
- S7 skip: step 2, part 3, holds "from 0.10.0" and an ADR citation.
  - The lead of "Check the live S7 machines for a PLC connection record" holds the same items.
- Text blocks: three texts hold "from 0.10.0" and `ADR-0238 (e)`.
  - They are the sentence "creates no secret file", the block "Manifest key file before step 1", and the probe block.
  - The probe block holds `recipe-pgtools:0.10.0` and the word `check` in one sentence.
- Step 12, part 1: one sentence holds `recipe-server:0.10.0` and `recipe-pgtools:0.10.0`.
- Stale release: from step 1 to the end of "Upgrade", no text holds `0.9.0`. In the lead, only the key check sentence of 0.9.0 and the sentence of 0.8.0 hold `0.9.0`.

`deploy/ci/test_rollback_0_10_1_text.py` (no constant of this file changes. The ADR of the next release decides whether the paragraph of 0.10.1 stays as a reference):

- Rollback paragraph: one paragraph of the section "Rollback" before "Roll back on the newer schema" names the rollback from 0.10.1 to 0.10.0.
  - It holds "adds no migration", one sentence that skips every count and every adapter step, the link `#start-steps-of-both-rollbacks`, `ADR-0238 (a)`, and `ADR-0238 (f)`.
  - It holds one sentence that tells each person to load the connection page again.
  - It holds no link `#counts-of-a-rollback-to-090`, no link to `adapter-account.md`, no fence, and none of the phrases "stop each adapter", "counts are 0", and `docker compose rm`.
- Order: that paragraph comes before the paragraph of the rollback from 0.10.0 to 0.9.0.
- Reference texts: the paragraph of the rollback to 0.9.0 and the paragraph of the rollback to 0.8.0 each hold one negated sentence. It says that the text does not apply to a rollback from 0.10.1 and cites `ADR-0238 (h)`.
- Path lead: the text of "Roll back on the newer schema" before its first numbered step holds one sentence for the rollback from 0.10.1.
  - That sentence holds `#start-steps-of-both-rollbacks` and `ADR-0238 (f)`. It holds no link `#counts-of-a-rollback-to-090`.
- Adapter guide: the section "Roll back the code" of `docs/ops/adapter-account.md` holds one sentence with 0.10.1, "no step", and `ADR-0238 (g)`.

`deploy/ci/test_rollback_path_text.py` (its constants `ROLLBACK_ADR` and `COUNT_RELEASES = ("0.9.0", "0.8.0")` stay fixed):

- Path selector: the bullet of "Roll back on the newer schema" permits a release that adds no migration and cites `ADR-0238 (f)`. The bullet of the `_premigrate` restore holds no "every other case".
- Section leads: the lead of "Roll back on the newer schema" permits a release that adds no migration. The lead of "Roll back with the _premigrate set" names a migration that does not follow the expand pattern.
- Start steps: the first sentence of "Start steps of both rollbacks" names a rollback that needs no count. The count rule names only the rollbacks to 0.9.0 and to 0.8.0.
  - The subsection holds no "The schema stays newer" and no "both rollbacks" outside its heading. It holds "Keep the new tag in `.env`" and no sentence that sets the previous tag in `.env`.
- Start app: the lead of "Start app after a rollback" names a rollback on the newer schema, not only the expand pattern.

`deploy/ci/test_release_examples_text.py` (the next release changes `NEW_RELEASE`):

- The check finds each example by its instruction text, not by a release pattern. Six examples must exist: lines 309, 310, 312, and 320 of "Load the images", and steps 1 and 5 of "Upgrade" at `1947b61a`.
- An image tag or a value of `RECIPE_VERSION` is `0.10.1`. A Git tag is `v0.10.1`. A missing example fails the check.
- `CONTRIBUTING.md`: step 1 of the section "Release" names `docs/ops/runbook.md` and its release examples.

### D4. Negative cases and the red state

- Each test task writes its tests before the edit that they check. The tests fail on the docs of `1947b61a`. That is the red state, and the pull request records it.
- Each check also has a permanent negative case on synthetic text or on a patched copy of the docs. Each case changes one item: it deletes one sentence or changes one value.
- A case of a one-file check patches `pathlib.Path.read_text` with `mock.patch.object`, as `test_runbook_text.py` does. Such a case reads one file only.

### D5. Doc edits

- Lead of "Upgrade": the start release 0.10.0, `ADR-0238 (a)`, and the runbook of tag `v0.10.0` for 0.9.0.
  - The lead also holds the runbook of tag `v0.9.0` for 0.8.0 and the key check of 0.8.0 and 0.9.0. Design D8.1 gives the final text.
- Step 2 of "Upgrade": `recipe-server:0.10.0` and `RECIPE_VERSION=0.10.0`. After a rollback on the newer schema, `app` runs 0.10.0, and the operator rolls forward.
- Text before step 1 and the text blocks after step 24: "from 0.10.0" in place of "from 0.9.0". The probe text names `recipe-pgtools:0.10.0` (ADR-0238 (e)).
- Step 2, part 3, and the lead of the S7 record check section: the upgrade from 0.10.0 skips that section.
- Step 12, part 1: after a failed upgrade from 0.10.0, the image lines show `recipe-server:0.10.0` and `recipe-pgtools:0.10.0`.
- Examples: the lines of "Load the images" and steps 1 and 5 of "Upgrade" name `0.10.1` and `v0.10.1`.
- "Rollback": the new paragraph of D3, the two reference sentences, and the path selector of `test_rollback_path_text.py`.
- "Roll back on the newer schema", "Roll back with the _premigrate set", and "Start app after a rollback": the leads of D3.
- "Start steps of both rollbacks": the heading and the anchor stay. The owner decided on 2026-12-03 to keep them. The owner also decided to fix the entry condition and the sentence on the schema.
  - New entry condition: a rollback that needs no count, or a rollback to 0.9.0 or to 0.8.0 with 0 for each of its counts.
  - New step 2: "Keep the new tag in `.env`. The database keeps the schema of the new release." Both sentences hold for a rollback without a migration.
- `docs/ops/adapter-account.md`: one sentence after the list of the section "Roll back the code" (ADR-0238 (g)).
- `CONTRIBUTING.md`: one item in step 1 of "Release" for the release examples of the runbook (ADR-0238 (j)).
- `reliability.md` §7.10: the key file sentence before step 1 (ADR-0238 (m)). This change edits it, so no task does.

### D6. Order of the work and of the release check

- Task 1.1 comes first. Tasks 1.2 to 1.5 then write four separate files and import only helpers, so they can run in parallel.
- Tasks 2.1 to 2.4 edit `docs/ops/runbook.md`. They run one after the other in that order. Each task names the test classes that pass after it.
- Tasks 2.5 and 2.6 edit `docs/ops/adapter-account.md` and `CONTRIBUTING.md`. They can run in parallel with tasks 2.1 to 2.4.
- Task 3.1 runs the gates after every task of sections 1, 2, 4, and 5. Sections 4 and 5 of `tasks.md` give the order of the fix tasks.
- The archive of the change and every commit of the release come before the `workflow_dispatch` run of ADR-0238 (i). The run then tests the final head commit.
- A commit after that run needs a new run. The merge needs a green job "Upgrade an older volume" for the exact SHA of the final head commit.

### D7. Findings that need no task

- The follow-up of a later release: move the fixed adapter step checks of 0.9.0 out of `test_upgrade_path_text.py`, for example into `test_rollback_0_9_0_text.py`. That release then has room for its constants.
- `reliability.md` §7.10 step 6 says that `.env` keeps the new tag "because the schema stays newer". It stays, because this change edits §7.10 only for the key file sentence.

### D8. Fixes of the code review

The code review of tasks 1.1 to 2.6 has the findings CO-01 to CO-11 and CC-01 to CC-14. The owner decided these items on 2026-12-03:

- CO-01 and CC-01 are one rule: ADR-0238 (a). The key check runs before each referral to the runbook of tag `v0.9.0` or `v0.10.0`.
- CC-02 is ADR-0238 (o). The operator first recovers a missing key from the running `app`.
- The project fixes every finding of each severity, except a finding that the fix plan rejects with evidence.
- The Security lines of `CHANGELOG.md` state only the effect for the operator. The visible error codes can stay.

Section 4 of `tasks.md` has one task for each fix unit. Each task writes its failing test first. The final texts below are the texts that the checks read.

#### D8.1 Key check before each runbook of an older tag (ADR-0238 (a))

The first paragraph of the lead of "Upgrade" gets these six sentences, in this order:

1. "An upgrade to 0.10.1 starts only from 0.10.0 (ADR-0238 (a))."
2. "Upgrade an older installation to 0.10.0 first."
3. "For that upgrade, use the directory `deploy/` and the runbook of tag `v0.10.0`."
4. "A database of 0.8.0 first upgrades to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0229 (a))."
5. "On an installation of 0.8.0 or 0.9.0, run the check of the PLC credential key below before each of these upgrades."
6. "Stop the upgrade when that check fails (ADR-0236 (c), ADR-0237)."

The second paragraph holds the sentences of 0.7.1:

1. "A database of 0.7.1 first upgrades to 0.8.0 with the runbook of tag `v0.8.0` (ADR-0197, ADR-0229 (a))."
2. "A database of 0.7.1 has no PLC credential key. The runbook of tag `v0.8.0` creates its first key."

The line before the fence of the check is "Before step 1, run the check of the PLC credential key:". It replaces "The check of the PLC credential key is this command:".

The S7 record check section splits its lead into two paragraphs. The second paragraph holds the upgrade chain from 0.7.1 and gets two more sentences after the sentence with `v0.10.0`:

1. `` Before each of the last two upgrades, run the check of the PLC credential key of [Upgrade](#upgrade) (ADR-0238 (a)). ``
2. "Stop the upgrade when that check fails."

Checks of `deploy/ci/test_start_release_text.py` that change:

- `locate_key_sentences` finds the key check sentence by its text, not by its place after the sentence with `v0.10.0`. The stop sentence follows it.
- The key check sentence holds `0.8.0`, `0.9.0`, "run the check of the PLC credential key", and "before each of these upgrades". It holds no negation and no "skip".
- The stop sentence starts with "Stop the upgrade when" and ends the condition with "fails". It holds no negation.
- The fence of the check holds exactly one line, `test -s "$RECIPE_SECRETS_DIR/plc_credential_key"`. The line before it is the sentence above.
- `require_no_stale_release` keeps its rule: the lead holds `0.9.0` only in the key check sentence and in the sentence of 0.8.0.
- A new check reads each paragraph of `docs/ops/runbook.md` outside a fence. A paragraph with "runbook of tag `vX.Y.Z`" must hold an affirmative key check sentence with "before" and a stop sentence.
  - The named exception is the tag `v0.8.0`, because release 0.7.1 has no key file. Each other tag fails by default, so the ADR of a later release decides it.

`deploy/ci/test_upgrade_path_text.py` keeps its checks. The six sentences keep one `v0.10.0`, one `ADR-0238 (a)`, and one sentence with `0.8.0` and `v0.9.0`.

#### D8.2 Recovery of the key from the running app (ADR-0238 (o))

The paragraph after the fence of the key check gets these sentences:

1. "Stop the upgrade when the check fails. The check runs before any change of `.env` or of the database."
2. "Do not stop, restart, or recreate `app` then."
3. `` First, do [Recover the PLC credential key from the running app](#recover-the-plc-credential-key-from-the-running-app) (ADR-0238 (o)). ``
4. `` For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site). ``
5. `` When the recovery fails and no copy holds the key, see [Create a new PLC credential key](#create-a-new-plc-credential-key). ``

The sentences on the manifest key block and the probe go into a new paragraph after it.

A new subsection "Recover the PLC credential key from the running app" comes before "Create a new PLC credential key". Its lead:

- "Use this section when the check of the PLC credential key fails (ADR-0238 (o))."
- "The running `app` can still read the original key file after a removal or a replacement of the host file."
- "A stop, a restart, or a recreate of `app` loses that file. Do not stop, restart, or recreate `app` before step 5."

Its steps, in the directory `deploy/` that started the running `app`:

1. Read the image of `app` with `docker inspect --format '{{.Config.Image}}' "$(docker compose ps -q app)"`. The output is `recipe-server:<running tag>`.
   When no container of `app` runs, the key is lost. Continue with the copies of the secret files.
2. Copy the key into a new file. The command does not show the key:

   ```bash
   ( umask 077 && docker run --rm --pid=container:"$(docker compose ps -q app)" --cap-add SYS_PTRACE --user 0 --entrypoint cat recipe-pgtools:<running tag> /proc/1/root/run/secrets/plc_credential_key > "$RECIPE_SECRETS_DIR/plc_credential_key.recovered" )
   ```

3. Check the size and the form, as the block "Key file of step 6" does. The size is `64` or `65`. The count of lines with 64 lower-case hex characters is `1`.
   When a check fails, delete the file `plc_credential_key.recovered`. The key is lost. Continue with the copies of the secret files.
4. Set the owner `65532` and the mode `0400` of the new file with `chown` and `chmod`.
5. Run `mv -f "$RECIPE_SECRETS_DIR/plc_credential_key.recovered" "$RECIPE_SECRETS_DIR/plc_credential_key"`. The old name holds no file or an empty file, because the check failed.
6. Start the upgrade again at the check before step 1. The recovered key is the old key, so no person enters a PLC password again.

A paragraph after the steps gives the limits of ADR-0238 (o). A truncated host file is lost. The copy works only while the old container of `app` runs.

The section "Create a new PLC credential key" gets one sentence before its step 1:

- `` Before step 1, while `app` still runs, do [Recover the PLC credential key from the running app](#recover-the-plc-credential-key-from-the-running-app). Continue only when it gives no valid key (ADR-0238 (o)). ``

Its step 6 gets the sentence of CO-09: "On an installation before 0.10.0, that last step is step 24 of the upgrade to 0.10.1."

The new file `deploy/ci/test_plc_key_recovery_text.py` holds the checks. `deploy/ci/test_runbook_text.py` has 714 lines, so it gets no new check.

- The section exists, and its anchor matches the two links.
- The fence of step 2 holds `umask 077`, `--pid=container:`, `--cap-add SYS_PTRACE`, `--user 0`, `--entrypoint cat`, `recipe-pgtools:<running tag>`, the path `/proc/1/root/run/secrets/plc_credential_key`, and the target `plc_credential_key.recovered`.
- Step 3 holds the size check and the form check. Step 4 holds `chown 65532` and `chmod 0400`. Step 5 holds the `mv`.
- The paragraph after the fence of the key check holds "Do not stop, restart, or recreate `app`". Its link to the recovery comes before its link to the new-key section.
- In "Create a new PLC credential key", the link to the recovery comes before the command that creates a key.

#### D8.3 Texts of the rollback and of the start steps

The text tests pin these texts. Each wording fix goes in the same task as the check that reads it.

- Path lead of "Roll back on the newer schema" (CO-10, CC-14): one paragraph per topic. The sentences of 0.10.1 are these two:
  1. "For a rollback from 0.10.1 to 0.10.0, skip steps 1 to 9 and every count (ADR-0238 (f))."
  2. `` After that, do the [start steps](#start-steps-of-both-rollbacks) of the rollback from 0.10.1 (ADR-0238 (f)). ``
- Lead of "Start steps of both rollbacks" (CO-10):
  1. "Do these steps when your rollback needs no count, as the rollback from 0.10.1 to 0.10.0 does (ADR-0238 (f))."
  2. "A rollback to 0.9.0 or to 0.8.0 also uses these steps, but it first needs 0 for each of its counts."
  3. "These steps apply to each rollback on the newer schema:"
- The rollback paragraph of 0.10.1, the two reference sentences, and the sentence of `adapter-account.md` keep the texts of tasks 2.3 and 2.5. The checks compare each sentence with these texts.
- Part 4 of step 12 of "Upgrade" (CO-08) gets two sentences after its first sentence:
  1. "After a failed `migrate` of a release without a migration, skip this part."
  2. "The schema stays unchanged, and the running `app` keeps serving (ADR-0238 (f))."

#### D8.4 Fixes without a new rule

- Step 4 of "Upgrade" (CC-05) reads "Load the new images with steps 1 to 5 of the section "Load the images". Do not stop the running stack."
  - Step 10, part 2, reads "The previous tag is the value of `RECIPE_VERSION` that step 2 printed."
  - Step 6 of "Load the images" writes `.env`, so the old text gave the new tag.
- The state of `.env` after a failed upgrade (CC-06) depends on the probe of the previous image. Step 12 adds `COMPOSE_FILE` only for `no-check`.
  - Two sections name both states: "Roll back with the _premigrate set" and "Failed rollback restore after a failed upgrade".
  - Each state has the previous tag. Only the state of `no-check` also has `COMPOSE_FILE`.
  - "The previous image has no mode `--check-only`" becomes "An image without the tag check has no mode `--check-only`". ADR-0174 (aj) limits that fact to the release before ADR-0174.
  - `reliability.md` §7.10 and the main spec say "keeps the previous tag and `COMPOSE_FILE`". D9 and ADR-0238 (q) replace this sentence: both now give the condition `no-check`.
- The Security lines of `CHANGELOG.md` (CO-05, CC-04) state only the effect. They can keep `409 E-PLT-057` and `422 E-PLT-058`. They name no field and no condition of the old fault.
- `deploy/ci/test_upgrade_path_text.py` has 800 lines. The docstring line of CO-11 replaces another docstring line, so the count stays 800.

### D9. Fixes of the re-review

The re-review of section 4 has the findings RO-01 to RO-13 and RC-01 to RC-19. The owner decided these items on 2026-12-04:

- The section "Recover the PLC credential key from the running app" stays and gets a new design (ADR-0238 (o)).
- One form check with the parser rule of `app` replaces the size check and the line count of the key file (RC-05, ADR-0238 (p)).
- `reliability.md` §7.8 and §7.10 give the state of `.env` with the condition `no-check` (RO-07, ADR-0238 (q)).
- The project fixes every LOW finding of both reports and the two Pyright errors of `deploy/ci/test_upgrade_path_text.py`.
- `v0.8.0` stays the one exception of the key check rule. A host key that differs from the running `app` stays a risk.

D9 replaces the texts of D8.2 and the sentence of D8.4 on `reliability.md`. Section 5 of `tasks.md` has one task for each fix unit. The checks read the texts below.
A runbook text below stands in a code span, so a link in it does not point to a heading of this file (RC-19).

#### D9.1 Form check of the key file (ADR-0238 (p))

The block "Key file of step 6" gets one more sentence after "Run the steps before step 8, so `docker compose up` finds the file.":

- ``The form check runs `perl` on the Docker host.``

The paragraph before step 1 on the text block "Manifest key file before step 1" gets three sentences at its end:

- ``Before step 1, also run `perl -v`. The form check of the text block "Key file of step 6" needs it. Install Perl from the distribution if the command fails.``

Steps 2 and 3 of the block become one step 2. Steps 4 and 5 become steps 3 and 4 with the same text:

- Step 2: ``Check the form of the file. Check that the output is `valid`. The command prints `valid` or `invalid` and never the key:``

```bash
perl -0777 -e '$_ = <STDIN>; print /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "$RECIPE_SECRETS_DIR/plc_credential_key"
```

- The line after the fence: ``The check accepts 64 lower-case hex characters and one optional final line feed, as `app` does (ADR-0238 (p)).``

- The section "Upgrade" then holds 17 fences of `bash`, not 18. Task 5.1 changes the count of `test_upgrade_runbook.py`.
- The test runs the command of each place on sample files. The samples and the expected outputs follow the parser of `crates/recipe-server/src/config/plc_key_file.rs`:

| Sample | Output |
|---|---|
| 64 hex characters | `valid` |
| 64 hex characters and a line feed | `valid` |
| A line feed and 64 hex characters | `invalid` |
| 64 hex characters and two line feeds | `invalid` |
| 64 hex characters, a carriage return, and a line feed | `invalid` |
| 63 or 65 hex characters | `invalid` |
| One upper-case hex character | `invalid` |
| An empty file | `invalid` |

#### D9.2 Recovery of the key from the running app (ADR-0238 (o))

The line before the fence of the key check becomes ``Before step 1, run the check of the PLC credential key as `root`:``. The fence does not change.
Sentence 5 of the paragraph after that fence becomes:

- ``When the recovery cannot recover the key and no copy holds the key, see [Create a new PLC credential key](#create-a-new-plc-credential-key).``

The section "Recover the PLC credential key from the running app" gets this text. It replaces the whole section of D8.2:

Each item below is one line of the runbook. The lead has three paragraphs of three, three, and two items.
In the runbook, each fence stands under its step with an indent of three spaces, as in D8.2. Each sub-item is a line of its step after the fence.

- `` Use this section when the check of the PLC credential key fails (ADR-0238 (o)). ``
- `` The running `app` can still read the original key file when a person deletes or replaces the host file. ``
- `` When you stop, restart, or recreate `app`, the key is lost. Do not stop, restart, or recreate `app` before step 9. ``
- `` The operator does each step of this section as `root`, in one shell. The shell variable `recovered` holds the name of the new file. ``
- `` No command of this section shows the key on the terminal or writes it into a log. ``
- `` When a command fails, keep `app` running. Fix the cause and do the step again. A failed command never means that the key is lost. ``
- `` Before you leave this section without a key, check each earlier file `plc_credential_key.recovered.*` with the command of step 6. ``
- `` When a file gives `valid`, set `recovered` to its name and continue at step 7. In a new shell, set `recovered` the same way. ``
1. Step 1: `` Go to the directory `deploy/` that started the running `app`. Load `.env` and check the shell. The output is `ok`: ``

```bash
. ./.env && test "$(id -u)" = 0 && test -d "${RECIPE_SECRETS_DIR:?}" && printf 'ok\n'
```

   - `` Then run the check of the PLC credential key again in this shell. When it passes now, leave this section and continue at the place where the check failed. ``
2. Step 2: `` Find the running container of `app`. The output is its id and the line `exit 0`: ``

```bash
docker compose ps --status running -q app; printf 'exit %s\n' "$?"
```

   - `` When the output is `exit 0` without an id, no `app` runs. Check the earlier files as the lead says. ``
   - `` When no file gives `valid`, this section cannot recover the key. Continue with the copies of the secret files. ``
3. Step 3: `` Read the image of `app`. The output is `recipe-server:<running tag>`: ``

```bash
docker inspect --format '{{.Config.Image}}' "$(docker compose ps -q app)"
```

4. Step 4: `` Create a new private file for this try. The command prints its name: ``

```bash
recovered=$(mktemp "$RECIPE_SECRETS_DIR/plc_credential_key.recovered.XXXXXX") && printf '%s\n' "$recovered"
```

   - `` `mktemp` creates the file with the mode `0600`. Each try gets a new file, so no try overwrites an earlier copy. ``
5. Step 5: `` Copy the key into the new file. The helper container writes no log and has no network. The output is `exit 0`: ``

```bash
docker run --rm --log-driver none --network none --security-opt no-new-privileges:true --pid=container:"$(docker compose ps -q app)" --cap-add SYS_PTRACE --user 0 --entrypoint cat recipe-pgtools:<running tag> /proc/1/root/run/secrets/plc_credential_key > "${recovered:?}"; printf 'exit %s\n' "$?"
```

   - `` When the output is not `exit 0`, keep `app` running and keep the file. Fix the cause. Then do steps 4 and 5 again. ``
6. Step 6: `` Check the form of the new file. The output is `valid` or `invalid`: ``

```bash
perl -0777 -e '$_ = <STDIN>; print /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "${recovered:?}"
```

   - `` When step 5 printed `exit 0` and the output is `invalid`, the copy read an empty or a bad key file from `app`. Check the earlier files as the lead says. ``
   - `` When no file gives `valid`, the key is lost. Delete each file `plc_credential_key.recovered.*` with the command of step 8. Continue with the copies of the secret files. ``
   - `` When the command prints no word, keep `app` running. Fix the cause and do this step again. ``
7. Step 7: `` Set the owner and the mode of the new file. The output is `400 65532`: ``

```bash
chown 65532 "${recovered:?}" && chmod 0400 "${recovered:?}" && stat -c '%a %u' "${recovered:?}"
```

8. Step 8: `` Move the new file to the name `plc_credential_key`. The command refuses a non-empty file with that name: ``

```bash
if test -s "$RECIPE_SECRETS_DIR/plc_credential_key"; then printf 'refused\n'; else mv -f -- "${recovered:?}" "$RECIPE_SECRETS_DIR/plc_credential_key" && printf 'moved\n'; fi
```

   - `` When the output is `refused`, a person or a step wrote a key file during this section. Keep `app` and both files. Ask the owner which file holds the key of the running `app`. ``
   - `` When the output is `moved`, delete the files of the earlier tries: ``

```bash
rm -f -- "$RECIPE_SECRETS_DIR"/plc_credential_key.recovered.*
```

9. Step 9: `` Run the check of the PLC credential key again, at the place where it failed. The recovered key is the old key, so no person enters a PLC password again. ``
   - `` On an installation of 0.8.0 or 0.9.0, that place is before the runbook of the older tag (ADR-0238 (a)). On an installation of 0.10.0, it is before step 1 of [Upgrade](#upgrade). ``
- `` A truncated host file is lost. The copy works only while the old container of `app` runs (ADR-0238 (o)). ``


The section "Create a new PLC credential key" changes in two places:

- The second sentence of its lead becomes ``Continue only when that section sends you to the copies of the secret files (ADR-0238 (o)).``
- The first sentence of its step 6 becomes three sentences. The other sentences of step 6 stay:

- ``6. Run the check of the PLC credential key again, at the place where it failed.``
- ``On an installation of 0.8.0 or 0.9.0, that place is before the runbook of the older tag (ADR-0238 (a)). On an installation of 0.10.0, it is before step 1 of [Upgrade](#upgrade).``

The return sentence names no tag. The referral check of design D8.1 reads each paragraph with "runbook of tag", so a tag there needs a key check sentence.

#### D9.3 Failed migrate of a release without a migration (ADR-0238 (f))

Part 4 of step 12 of "Upgrade" gets three paragraphs, one for each topic (RO-06, RO-09, RC-01, RC-17):

- First paragraph:
  - ``4. Skip this part after a failed `backup-premigrate`.``
  - ``Then the case "Step 8 or 9 fails" of the text block "Recovery after a failure between two steps" applies.``
- Second paragraph:
  - ``After a failed `migrate` of a release without a migration, skip this part too.``
  - ``The schema stays unchanged, and the running `app` keeps serving (ADR-0238 (f)).``
  - ``Find the cause of the failure in the output of `migrate`. Then start the upgrade again at step 1.``
- Third paragraph:
  - ``After a failed `migrate` of a release with a migration, a `_premigrate` restore uses [Roll back with the _premigrate set](#roll-back-with-the-_premigrate-set).``
  - The two sentences on `<stamp>` and `<new tag>` stay.

The case "Step 11 fails" of the text block "Recovery after a failure between two steps" becomes:

- ``Step 11 fails: follow step 12. The guard function stays old. A release without a migration needs no restore (part 4 of step 12, ADR-0238 (f)). For a release with a migration, choose a forward fix or a restore with [Roll back with the _premigrate set](#roll-back-with-the-_premigrate-set) (ADR-0083).``

The third sentence of the lead of "Roll back with the _premigrate set" becomes:

- ``Use it also for a `_premigrate` restore after a failed upgrade of a release with a migration.``

#### D9.4 Other runbook texts

- The S7 record check section splits its paragraph of the upgrade chain after ``Stop the upgrade when that check fails.``. The two sentences on the reference of ADR-0197 become a new paragraph (RC-17).
- The probe block names the condition in its sentence on `COMPOSE_FILE` (RC-10):
  - ``After a failed upgrade and in a rollback with the result `no-check`, `COMPOSE_FILE` in `.env` names `compose.yaml` and `compose.previous.yaml` while `.env` holds that tag.``
- The lead of the recovery names the actions with verbs (RO-13). D9.2 holds that text.

#### D9.5 Security lines of `CHANGELOG.md` (RC-07, RO-12)

The two Security lines of task 4.11 become:

1. "A save of an old form of another machine cannot change the connection. That save gets `409 E-PLT-057` (`ADR-0235`)."
2. "A stored PLC password stays with the connection target that a person entered it for. A changed target of a mode with credentials needs the password again (`422 E-PLT-058`, `ADR-0235`)."

#### D9.6 Checks of the text tests

- Each check of a fixed text compares the whole sentence or the whole command line. A substring check alone does not pin a text (RO-04, RC-08 to RC-14).
- The recovery test pins the full copy command and each sentence of the section. It refuses `cat`, `tee`, and `echo` on a path with `plc_credential_key` outside the copy command.
- A test that compares a list of sentences also compares their order, when the order is a rule (RC-14).
- Each negative case changes one item and expects one message. A case does not accept two messages (RO-10).
- The mutation sets of the re-review are in `~/editor-web-cc-archive/release-0.10.1/rereview2/`. Each task adds its mutations as negative cases.

#### D9.7 Docker probe of the copy command

No Docker command ran in the design step. The Docker documentation names `none` as a log driver of `docker run`. With it, Docker keeps no log of the container.
Before task 5.2 starts, the orchestrator runs probe P1 with a sample key:

1. The copy command of D9.2 writes the sample key byte for byte into the new file.
2. The daemon keeps no log of the helper container, and the journal of the host holds no sample key.
3. `--security-opt no-new-privileges:true` does not stop the read of `/proc/1/root`.
4. A copy with a wrong tag ends with an exit code other than 0, and the file of an earlier try does not change.

When step 3 fails, the owner decides the command again before task 5.2.

The probe P1 ran on 2026-12-04 and passed all four items. With `--log-driver none`, Docker keeps no log of the container. A control run without the flag kept the key in `docker logs`. So the command must use the flag.

`no-new-privileges` does not block the read. A copy with a wrong tag ends with exit code 125 and leaves the earlier file unchanged. The form check of D9.1 gives the outputs of its table. The details are in P1-result.md.

### D10. Fixes of review round 3

Review round 3 has the findings R3O-01 to R3O-11 and R3C-01 to R3C-19. The owner decided these items on 2026-12-04:

- The manual recovery stays. It has one path, and it deletes no file (ADR-0238 (o)).
- Each path of a secret file in a command of this change uses `${RECIPE_SECRETS_DIR:?}`.
- A new shell starts the recovery again at step 1.
- The files of the tries stay until the key check passes at the place where it failed. The cleanup command after the fence of that check deletes them.
- The cleanup command deletes only when the form check of the key file prints `valid`. This design step adds that condition to decision 1, because `test -s` also passes for a bad key.
- `ln` gives the key file its name and never replaces a file. A check of the target proves the result.
- The form check tells a read error apart from a bad key (ADR-0238 (p)). The key check prints a visible result.
- The tests compare the whole recovery section and the whole section "Create a new PLC credential key" with the texts below.
- When review round 4 finds a CRITICAL finding in the recovery section, the section leaves release 0.10.1.

D10 replaces the texts of D9.1 and D9.2. The texts of D9.3 and D9.4 stay. D10.6 replaces the first Security line of D9.5.

Format of the runbook texts below:

- Each label "Paragraph" starts one paragraph of the runbook. Each item under it is one line of the runbook, in this order.
- An item that starts with "indent N:" has N spaces before its text. Each other item starts in the first column.
- Each label "Fence" starts one fence. Each line of the fence has the indent of its label.
- One blank line separates two paragraphs, two fences, or a paragraph and a fence.
- A code span or a fence holds each text, so a link in it does not point to a heading of this file.
- The design step built the runbook text again from these items and compared it with its source. The two texts were equal.

#### D10.1 Paths of the secret files (R3O-01, R3C-04)

These commands use `${RECIPE_SECRETS_DIR:?}` in each path of a secret file:

- The fence of the key check before step 1 and the cleanup command after it (D10.3).
- The four commands of the block "Key file of step 6" (D10.2).
- Steps 2, 5, 9, and 10 of the recovery (D10.4).
- Steps 3 and 4 of the section "Create a new PLC credential key" (D10.5).

Without the variable, an interactive shell prints an error and does not run the rest of the command line. No command then opens a file.
The inline check of `backup_manifest_key` in the text block "Manifest key file before step 1" keeps its text. Without the variable, that check fails, and the upgrade stops.

#### D10.2 Form check of the key file (R3C-02, R3C-15, ADR-0238 (p))

The block "Key file of step 6" gets this text from its step 1 to its step 4. The lines before its step 1 do not change:

Paragraph 1:

- `1. Set the owner and the mode of the file:`

Fence:

```bash
chown 65532 "${RECIPE_SECRETS_DIR:?}/plc_credential_key"
chmod 0400 "${RECIPE_SECRETS_DIR:?}/plc_credential_key"
```

Paragraph 2:

- ``2. Check the form of the file. Check that the output is `valid`. The command prints `valid`, `invalid`, or `unreadable` and never the key:``

Fence:

```bash
perl -e 'my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; defined $n or do { print "unreadable\n"; exit 1 }; $n or last } print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "${RECIPE_SECRETS_DIR:?}/plc_credential_key"
```

Paragraph 3:

- ``The check accepts 64 lower-case hex characters and one optional final line feed, as `app` does (ADR-0238 (p)).``
- ``The output `unreadable` means that the command could not read the file. It does not mean a bad key.``

Paragraph 4:

- ``3. Read the owner and the mode. Check that the output is `400 65532`:``

Fence:

```bash
stat -c '%a %u' "${RECIPE_SECRETS_DIR:?}/plc_credential_key"
```

Paragraph 5:

- ``4. Stop the upgrade when a check fails. Do not run `docker compose up` before the file passes.``

The program reads the file with `sysread`. On a read error, `sysread` returns no value, and the command prints `unreadable` with exit code 1.
When the shell cannot open the file, the command prints no word. Steps 2 and 7 of the recovery use the same program (D10.4).
The test of the block compares the ordered lines of each fence with the text above (R3C-15).

The samples and the outputs follow the parser of `crates/recipe-server/src/config/plc_key_file.rs`. This table replaces the table of D9.1:

| Sample | Output |
|---|---|
| 64 hex characters | `valid` |
| 64 hex characters and a line feed | `valid` |
| A line feed and 64 hex characters | `invalid` |
| 64 hex characters and two line feeds | `invalid` |
| 64 hex characters, a carriage return, and a line feed | `invalid` |
| 63 or 65 hex characters | `invalid` |
| One upper-case hex character | `invalid` |
| An empty file | `invalid` |
| 64 hex characters and a NUL byte | `invalid` |
| A directory in place of the file | `unreadable` and exit code 1 |

A text test first compares each command with its text in this design. Then it runs the program of the design as `perl -e <program>` with an argument vector and the sample file as standard input (R3C-05).
No test runs a command that it reads from the runbook.

#### D10.3 Key check and cleanup (R3O-02, R3O-09, ADR-0238 (a), (o))

The text from the line before the fence of the key check up to step 1 of "Upgrade" becomes:

Paragraph 1:

- ``Before step 1, run the check of the PLC credential key as `root`:``

Fence:

```bash
test -f "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -s "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; printf 'exit %s\n' "$?"
```

Paragraph 2:

- ``The check passes only when the output is `exit 0`. Stop the upgrade when the check fails.``
- ``The check runs before any change of `.env` or of the database.``

Paragraph 3:

- ``After a failed check, do not stop, restart, or recreate `app`.``
- `First, do [Recover the PLC credential key from the running app](#recover-the-plc-credential-key-from-the-running-app) (ADR-0238 (o)).`
- `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- `When the recovery cannot recover the key and no copy holds the key, see [Create a new PLC credential key](#create-a-new-plc-credential-key).`

Paragraph 4:

- `When the check passes after a recovery, run the cleanup command below. It deletes the files that the recovery left only when the key file has a valid form.`
- ``It deletes no file `plc_credential_key`. The output is `deleted` or `skipped`:``

Fence:

```bash
if test "$(perl -e 'my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; defined $n or do { print "unreadable\n"; exit 1 }; $n or last } print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "${RECIPE_SECRETS_DIR:?}/plc_credential_key")" = valid; then rm -f -- "${RECIPE_SECRETS_DIR:?}"/plc_credential_key.recovered.* && find "${RECIPE_SECRETS_DIR:?}" -maxdepth 1 -type f -name 'plc_credential_key.empty.*' -empty -delete && printf 'deleted\n'; else printf 'skipped\n'; fi
```

Paragraph 5:

- ``When the output is `skipped`, the form check did not print `valid`. Stop the upgrade. Keep `app` and every file.``
- ``Ask the owner which file holds the key of the running `app`.``
- `Do not delete the files of the tries with another command. A file of a try can hold the only copy of the key.`

Paragraph 6:

- `Before step 1, do the check of the text block "Manifest key file before step 1" and run the "Probe of the previous image".`
- `Both are after step 24. An upgrade from 0.10.0 creates no secret file (ADR-0238 (e)).`

Paragraph 7:

- ``Before step 1, also run `perl -v`. The form check of the text block "Key file of step 6" needs it. Install Perl from the distribution if the command fails.``

The section "Upgrade" then holds 18 fences of `bash`. On an installation of 0.8.0 or 0.9.0, the operator runs the same check before the runbook of the older tag.
So the cleanup stands at the place of the check for each start release.
The cleanup command deletes only after the form check of the key file prints `valid`. A bad key, a directory, a missing `perl`, or an unset variable gives `skipped`. Only an upgrade after a recovery runs the cleanup command.

#### D10.4 Recovery of the key from the running app (ADR-0238 (o))

The section "Recover the PLC credential key from the running app" gets this text. It replaces the text of D9.2:

Paragraph 1:

- `### Recover the PLC credential key from the running app`

Paragraph 2:

- `Use this section when the check of the PLC credential key fails (ADR-0238 (o)).`
- ``The running `app` can still read the original key file when a person deletes or replaces the host file.``
- ``When you stop, restart, or recreate `app`, step 6 cannot read the key. Do not stop, restart, or recreate `app` before step 11.``

Paragraph 3:

- ``Do each step of this section as `root`, in one shell. The shell variable `recovered` holds the name of the file of a try.``
- `No command of this section shows the key on the terminal or writes it into a log.`
- ``When a command fails, keep `app` running. Fix the cause and do the step again. A failed command never means that the key is lost.``

Paragraph 4:

- `In a new shell, start again at step 1. Step 2 checks the files of the earlier tries.`
- `This section deletes no file. The cleanup command after the fence of the key check deletes the files of the tries.`

Paragraph 5:

- ``1. Go to the directory `deploy/` that started the running `app`. Load `.env` and check the shell. The output is `ok`:``

Fence, indent of 3 spaces:

```bash
. ./.env && test "$(id -u)" = 0 && test -d "${RECIPE_SECRETS_DIR:?}" && printf 'ok\n'
```

Paragraph 6:

- indent 3: ``Then run the check of the PLC credential key again in this shell. When the output is `exit 0`, continue at step 11.``

Paragraph 7:

- ``2. Check the file of each earlier try by its own name. Each line of the output holds a file name and `valid`, `invalid`, or `unreadable`. The last line is `end`:``

Fence, indent of 3 spaces:

```bash
for f in "${RECIPE_SECRETS_DIR:?}"/plc_credential_key.recovered.*; do test -e "$f" || continue; printf '%s ' "$f"; perl -e 'my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; defined $n or do { print "unreadable\n"; exit 1 }; $n or last } print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "$f"; done; printf 'end\n'
```

Paragraph 8:

- indent 3: ``When a line ends with `valid`, set `recovered` to the file name of that line, for example `recovered='<file name>'`. Then continue at step 8.``

Paragraph 9:

- indent 3: ``When a line ends with `unreadable` or has no result, keep `app` and every file. Fix the cause and do this step again.``

Paragraph 10:

- indent 3: ``When no line ends with `valid`, continue at step 3.``

Paragraph 11:

- ``3. Find the running container of `app`. The output is its id and the line `exit 0`:``

Fence, indent of 3 spaces:

```bash
docker compose ps --status running -q app; printf 'exit %s\n' "$?"
```

Paragraph 12:

- indent 3: ``When the output is `exit 0` without an id, no `app` runs. This section cannot recover the key. Keep every file. Continue with the copies of the secret files.``

Paragraph 13:

- ``4. Read the image of `app`. The output is `recipe-server:<running tag>`:``

Fence, indent of 3 spaces:

```bash
docker inspect --format '{{.Config.Image}}' "$(docker compose ps -q app)"
```

Paragraph 14:

- `5. Create a new private file for this try. The command prints its name:`

Fence, indent of 3 spaces:

```bash
recovered=$(mktemp "${RECIPE_SECRETS_DIR:?}/plc_credential_key.recovered.XXXXXX") && printf '%s\n' "$recovered"
```

Paragraph 15:

- indent 3: ```mktemp` creates the file with the mode `0600`. Each try gets a new file, so no try overwrites an earlier copy.``

Paragraph 16:

- ``6. Copy the key into the new file. The helper container writes no log and has no network. The output is `exit 0`:``

Fence, indent of 3 spaces:

```bash
docker run --rm --log-driver none --network none --security-opt no-new-privileges:true --pid=container:"$(docker compose ps -q app)" --cap-add SYS_PTRACE --user 0 --entrypoint cat recipe-pgtools:<running tag> /proc/1/root/run/secrets/plc_credential_key > "${recovered:?}"; printf 'exit %s\n' "$?"
```

Paragraph 17:

- indent 3: ``When the output is not `exit 0`, keep `app` running and keep the file. Fix the cause. Then do steps 5 and 6 again.``

Paragraph 18:

- ``7. Check the form of the new file. The output is `valid`, `invalid`, or `unreadable`:``

Fence, indent of 3 spaces:

```bash
perl -e 'my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; defined $n or do { print "unreadable\n"; exit 1 }; $n or last } print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "${recovered:?}"
```

Paragraph 19:

- indent 3: ``When the output is `valid`, continue at step 8.``

Paragraph 20:

- indent 3: ``When step 6 printed `exit 0` and the output is `invalid`, `app` holds an empty or a bad key file. Then the key is lost.``
- indent 3: `Keep every file. Continue with the copies of the secret files.`

Paragraph 21:

- indent 3: ``When the output is `unreadable` or holds no word, keep `app` and every file. Fix the cause and do this step again.``

Paragraph 22:

- ``8. Set the owner and the mode of the file in `recovered`. The output is `400 65532`:``

Fence, indent of 3 spaces:

```bash
chown 65532 "${recovered:?}" && chmod 0400 "${recovered:?}" && stat -c '%a %u' "${recovered:?}"
```

Paragraph 23:

- ``9. Move an empty file `plc_credential_key` to a new name. The command moves no file with content. The output is `free` or `kept`:``

Fence, indent of 3 spaces:

```bash
if test -f "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && ! test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && ! test -s "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; then aside=$(mktemp "${RECIPE_SECRETS_DIR:?}/plc_credential_key.empty.XXXXXX") && mv -T -- "${RECIPE_SECRETS_DIR:?}/plc_credential_key" "$aside"; fi; if test -e "${RECIPE_SECRETS_DIR:?}/plc_credential_key" || test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; then printf 'kept\n'; else printf 'free\n'; fi
```

Paragraph 24:

- indent 3: `When the command prints an error, fix the cause and do this step again.`

Paragraph 25:

- indent 3: ``When the output is `free`, no file has the name `plc_credential_key`. Continue at step 10.``

Paragraph 26:

- indent 3: ``When the output is `kept`, a file with content, a directory, or a link has that name. A person or a step wrote it during this section.``
- indent 3: ``Keep `app` and every file. Ask the owner which file holds the key of the running `app`. Run no other command until the owner answers.``
- indent 3: ``When the owner names the file in `recovered`, the owner gives the other file a new name. Then do step 9 again.``
- indent 3: ``When the owner names the file `plc_credential_key`, continue at step 11.``

Paragraph 27:

- ``10. Give the file in `recovered` the second name `plc_credential_key`. The command never replaces a file. The output is `linked`, `refused`, or `failed`:``

Fence, indent of 4 spaces:

```bash
ln -T -- "${recovered:?}" "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; if test "${RECIPE_SECRETS_DIR:?}/plc_credential_key" -ef "${recovered:?}"; then printf 'linked\n'; elif test -e "${RECIPE_SECRETS_DIR:?}/plc_credential_key" || test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; then printf 'refused\n'; else printf 'failed\n'; fi
```

Paragraph 28:

- indent 4: ``When the output is `linked`, `plc_credential_key` and the file in `recovered` are the same file. Continue at step 11.``

Paragraph 29:

- indent 4: ``When the output is `refused`, a file with the name `plc_credential_key` appeared after step 9. Do step 9 again.``

Paragraph 30:

- indent 4: ``When the output is `failed`, no file has that name. Fix the cause that `ln` printed. Then do this step again.``

Paragraph 31:

- `11. Run the check of the PLC credential key again, at the place where it failed. The recovered key is the old key, so no person enters a PLC password again.`
- indent 4: `On an installation of 0.8.0 or 0.9.0, that place is before the runbook of the older tag (ADR-0238 (a)). On an installation of 0.10.0, it is before step 1 of [Upgrade](#upgrade).`
- indent 4: `After the check passes, run the cleanup command after the fence of that check. It deletes the files of the tries only after a valid form check.`

Paragraph 32:

- ``A truncated host file is lost. The copy works only while the old container of `app` runs (ADR-0238 (o)).``

The text has one path:

1. A new shell starts at step 1. When the key check passes there, for example after a link in an earlier shell, step 11 follows (R3O-01, R3C-04).
2. Step 2 checks each earlier file by its own path before a new copy. A valid file goes to step 8 (R3C-01).
3. The output `unreadable` keeps `app` and every file (R3C-02). Only `invalid` after a copy with exit code 0 means a lost key.
4. Step 9 moves only an empty file to a new name. Step 10 gives the name `plc_credential_key` with `ln`, which never replaces a file (R3C-03).
5. The section deletes no file. The cleanup follows the key check and a valid form check (D10.3).
6. The output `kept` of step 9 stops the section until the owner answers. The answer leads to step 9 or to step 11.

The lead names what a stop of `app` loses: the read of step 6 (R3C-06). Each case after a fence is one paragraph (R3O-08). The text uses the imperative (R3O-10).
The section "Upgrade" names the steps of the recovery nowhere, so no other text changes with the new numbers.

#### D10.5 Section "Create a new PLC credential key" (R3O-05, R3O-06, R3C-10)

The section gets this text. Step 1 gets the return point after a restored copy (R3O-06). Steps 3 and 4 get `${RECIPE_SECRETS_DIR:?}`:

Paragraph 1:

- `### Create a new PLC credential key`

Paragraph 2:

- `A new key cannot open a stored PLC password of the old key. A person must enter each live machine's stored password again.`
- ``Before step 1, while `app` still runs, do [Recover the PLC credential key from the running app](#recover-the-plc-credential-key-from-the-running-app). Continue only when that section sends you to the copies of the secret files (ADR-0238 (o)).``

Paragraph 3:

- ``1. Search every copy of the secret files for the file `plc_credential_key`.``
- indent 3: `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- indent 3: ``If a copy holds the key, restore the file to `RECIPE_SECRETS_DIR`. Then do steps 1 to 4 of the text block "Key file of step 6" on that file.``
- indent 3: `Then run the check of the PLC credential key again, at the place where it failed.`
- indent 3: `Continue only when no copy holds the key (ADR-0236 (c)).`
- ``2. Tell the persons with the permission `MachineManage` to enter no PLC password until the upgrade ends.``
- `3. Create the new key on purpose. Use the form of step 2 of [Create the secret files](#create-the-secret-files) for this one file:`

Fence:

```bash
( umask 077 && openssl rand -hex 32 > "${RECIPE_SECRETS_DIR:?}/plc_credential_key" )
```

Paragraph 4:

- `4. Set the owner and the mode, as in step 7 of "Create the secret files":`

Fence:

```bash
chown 65532 "${RECIPE_SECRETS_DIR:?}/plc_credential_key"
chmod 0400 "${RECIPE_SECRETS_DIR:?}/plc_credential_key"
```

Paragraph 5:

- `5. Run the query below. Keep the list.`

Fence:

```bash
docker compose exec -T -u postgres db psql -d recipe -v ON_ERROR_STOP=1 <<'SQL'
SELECT machine.code
FROM plc_connection
JOIN machine ON machine.id = plc_connection.machine_id
WHERE plc_connection.password_sealed IS NOT NULL
  AND machine.archived_at IS NULL
ORDER BY machine.code;
SQL
```

Paragraph 6:

- `The list holds only live machines with stored passwords, and no route opens any unreadable password that an archived machine keeps (ADR-0237).`

Paragraph 7:

- `6. Run the check of the PLC credential key again, at the place where it failed.`
- indent 3: `On an installation of 0.8.0 or 0.9.0, that place is before the runbook of the older tag (ADR-0238 (a)).`
- indent 3: `On an installation of 0.10.0, it is before step 1 of [Upgrade](#upgrade).`
- indent 3: ``The new `app` reads the new key at its start (ADR-0236 (d)).``
- indent 3: `After the last step of the upgrade, return to step 7 of this section.`
- indent 3: `On an installation before 0.10.0, that last step is step 24 of the upgrade to 0.10.1.`
- ``7. Tell the persons with the permission `MachineManage` that the stop in step 2 ends now.``
- indent 3: ``After the upgrade, a person with `MachineManage` enters the PLC password again in the connection form of each listed machine.``

Paragraph 8:

- ``Until a person enters the password again, the connection document of a listed machine gives `500 E-WEB-014` (ADR-0236 (da)).``

#### D10.6 Other texts

- The first Security line of `CHANGELOG.md` becomes (R3O-11, R3C-08):
  - ``A save whose field `machine_id` names another machine than the live machine of the code in the path cannot change the connection. That save gets `409 E-PLT-057` (`ADR-0235`).``
- The design step changed three sentences of `reliability.md` §7.10 step 6 (R3C-07, ADR-0238 (q)):
  - ``When the probe finds no tag check, the previous image does not check the tag of that set.``
  - ``An image without the tag check stops with `usage: restore-volume <stamp>` (the usage check of `restore-volume`).``
  - ``An image without the tag check has no mode `--check-only`.``
- The design step also split the paragraph of the P1 result in D9.7 (R3C-19) and changed the risks of this design (R3C-16, R3C-18).

#### D10.7 Checks of the text tests

- A check compares a whole block with its approved text. A block is a section, a list item with its next lines, a paragraph, a sentence, or the ordered lines of a fence.
- These texts get such a check (R3O-04, R3O-07, R3C-11 to R3C-14):
  - Parts 2 and 3 of step 12.
  - The case "Step 8 or 9 fails".
  - The line on `COMPOSE_FILE` in step 2 of "Roll back with the _premigrate set".
  - The sentence "They set `COMPOSE_FILE` when the probe finds no tag check." of "Leave the file compose.previous.yaml".
  - The two state sentences of `reliability.md` §7.8 and §7.10 and the three sentences of D10.6.
  - The lead of "Failed rollback restore after a failed upgrade" in the runbook.
  - The whole list item "Step 11 fails", with each line that continues it.
  - The paragraph of the referral to tag `v0.8.0`, the key check sentence of the S7 section, and its stop sentence.
  - The roll forward sentence of step 2, the two skip sentences of the S7 section, and the probe sentence of 0.10.0.
- Each pinned block gets one negative case that changes one line and expects one message. The tests get no case for each mutation of the reviews (owner decision of 2026-12-04).
- The negative case of the link order swaps only the two links. Each wording case of the key block expects one message (R3C-17).
- After the last task of section 6, the orchestrator runs the mutations of review round 3 on a scratch copy. Each mutation must fail a test.

#### D10.8 Probe P1b of the commands

The commands of D10 change the form check and the key check, so the samples of D9.7 item 5 no longer apply. The Docker part of P1 stays valid, because the copy command does not change.
Before task 6.1, the orchestrator runs these samples as `root` on the Docker host, in a scratch directory. The variable `RECIPE_SECRETS_DIR` names that directory:

| Id | Command | Case | Expected output |
|---|---|---|---|
| F1 to F10 | Form check of D10.2 | The ten samples of the D10.2 table without the directory | The output of the table, exit code 0 |
| F11 | Form check of D10.2 | A directory with the name `plc_credential_key` | `unreadable`, exit code 1 |
| F12 | Form check of D10.2 | No file `plc_credential_key` | An error of the shell and no word |
| F13 | Form check of D10.2 | `RECIPE_SECRETS_DIR` unset | An error of the shell and no word |
| K1 | Key check of D10.3 | A file of 65 bytes | `exit 0` |
| K2 | Key check of D10.3 | An empty file | `exit 1` |
| K3 | Key check of D10.3 | No file | `exit 1` |
| K4 | Key check of D10.3 | `RECIPE_SECRETS_DIR` unset, interactive shell | An error of the shell and no line `exit` |
| K5 | Key check of D10.3 | A directory with one file at the key path | `exit 1` |
| E1 | Step 2 of D10.4 | No file of a try | `end` |
| E2 | Step 2 of D10.4 | Three files of tries: a valid key, an empty file, a directory | `<path> valid`, `<path> invalid`, `<path> unreadable`, `end` |
| A1 | Step 9 of D10.4 | No file `plc_credential_key` | `free` |
| A2 | Step 9 of D10.4 | An empty file `plc_credential_key` | `free`, and one empty file `plc_credential_key.empty.*` |
| A3 | Step 9 of D10.4 | A file with content | `kept`, and the file does not change |
| A4 | Step 9 of D10.4 | A directory or a link with the name `plc_credential_key` | `kept` |
| A5 | Step 9 of D10.4 | `RECIPE_SECRETS_DIR` unset | An error of the shell and no word |
| L1 | Step 10 of D10.4 | A valid file in `recovered` with the owner `65532` and the mode `0400`, no file `plc_credential_key` | `linked`, and `stat -c '%h'` gives `2` |
| L2 | Step 10 of D10.4 | The same command again | An error of `ln` and `linked` |
| L3 | Step 10 of D10.4 | A file with content as `plc_credential_key` | `refused`, and the file does not change |
| L4 | Step 10 of D10.4 | An empty file as `plc_credential_key` | `refused` |
| L5 | Step 10 of D10.4 | No file in `recovered` | `failed` |
| L6 | Step 10 of D10.4 | `RECIPE_SECRETS_DIR` unset | An error of the shell and no word |
| C1 | Cleanup of D10.3 | After L1: two files of tries, and two files `plc_credential_key.empty.*`. One is empty. | `deleted`. The key file and the non-empty file stay. The key file keeps its bytes |
| C2 | Cleanup of D10.3 | A file of a try with a valid key, and a file `plc_credential_key` with a bad key | `skipped`, and no file changes |
| C3 | Cleanup of D10.3 | A file of a try with a valid key, and a directory `plc_credential_key` | `skipped`, and no file changes |
| C4 | Cleanup of D10.3 | A file of a try, and no file `plc_credential_key` | `skipped`, and no file changes |
| C5 | Cleanup of D10.3 | The files of C1, and `RECIPE_SECRETS_DIR` unset | An error of the shell, then `skipped`, and no file changes |
| C6 | Cleanup of D10.3 | A valid key file and no file of a try | `deleted`, and the key file keeps its bytes |

The design step ran each sample of this table as a normal user. It used files of that user, `perl` 5.44, and GNU coreutils. Each gave the expected output.
L1 as `root` checks that `fs.protected_hardlinks` does not stop the link of a file of another owner. When a sample fails, the owner decides the command again before task 6.1.

### D11. Fixes of review round 4

Review round 4 has the findings R4O-01 to R4O-14 and R4C-01 to R4C-17. The owner decided these items on 2026-12-04:

- The fallback of the design step of round 3 applies. The recovery section and its cleanup leave release 0.10.1 (ADR-0238 (o)).
- The new key goes into a new private file. A command never overwrites a file `plc_credential_key` (ADR-0238 (r)).
- One operator does the upgrade and the key sections. A second actor is out of scope (ADR-0238 (s)).
- Review round 5 is the last round. It covers only the fixes of round 4. A CRITICAL finding of round 5 goes to the owner before any round 6.
- The earlier decisions stay. `v0.8.0` is the one exception of the key check rule, and the host needs `perl`.
- A host key that differs from the running `app` stays a risk. The tests compare whole blocks and run no runbook command.
- A stop in the block "Key file of step 6" leads to the new-key section. That section then returns to step 1 of the block (D11.3, D11.4).
- The text of a failed key check keeps "do not stop, restart, or recreate `app`". The kept directories and the files of failed tries stay until the owner decides.

D11 replaces the texts of D10.3 and D10.5 and withdraws D10.4. Steps 1 to 3 of D10.2 stay. D11.3 changes the lines before step 1 and step 4 of that block.
The format of D10 applies to the runbook texts below. The design step built each runbook text again from its items and compared it with its source. The two texts were equal.

#### D11.1 Withdrawal of the recovery (R4O-01, R4C-01, R4C-02, ADR-0238 (o))

- The runbook loses the section "Recover the PLC credential key from the running app" and its line in the table of contents.
- The text of the key check loses the link to the recovery, the cleanup command, and the two paragraphs around the cleanup (D11.2).
- The section "Create a new PLC credential key" loses the line that sends the operator to the recovery first (D11.4).
- The delta spec loses two requirements. They are "Recovery of the PLC credential key from the running app" and "Cleanup of the files of the key recovery".
  - The main spec does not hold them, so the delta gets no entry in its part for old requirements.
- The test file `deploy/ci/test_plc_key_recovery_text.py` keeps its name. It loses each check of the recovery and of the cleanup.
  - It keeps the checks of the key check text, of the new-key section, and of the key output. It gets the checks of D11.6.
- The list of D10.1 then holds only three places:
  - The fence of the key check.
  - The four commands of the block "Key file of step 6".
  - Steps 3 and 4 of the section "Create a new PLC credential key".
- The rows E, A, L, and C of D10.8 no longer apply. The rows F and K stay.
- These hits of the repository name the recovery. Each hit gets this result:

| File | Hit | Result |
|---|---|---|
| `docs/ops/runbook.md` | Table of contents, key check text, recovery section, lead of the new-key section | Deleted by D11.2 and D11.4 |
| `docs/adr/0238-upgrade-path-from-0-10-0-to-0-10-1.md` | Item (o), Status line, Context, Consequences | Changed by this design step. The Context keeps the facts of rounds 3 and 4. Item (o) names the old heading |
| `docs/adr/0236-missing-plc-credential-key-in-an-upgrade.md`, `docs/adr/README.md` | Status line, rows 0236 and 0238, decision map | Changed by this design step |
| `openspec/changes/release-upgrade-path-0-10-1/specs/operations/spec.md` | Two requirements, three sentences, two scenarios | Changed by this design step. One new scenario names the old heading as a case that fails |
| `openspec/changes/release-upgrade-path-0-10-1/design.md` | D8.2, D9.2, D10.3, D10.4 | Stay as the record. D11 replaces them |
| `openspec/changes/release-upgrade-path-0-10-1/tasks.md` | Tasks of sections 4 to 6 | Stay as the record. Section 7 deletes the text |
| `deploy/ci/test_plc_key_recovery_text.py` | Constants and checks of the recovery and the cleanup | Deleted by task 7.1 |
| `CHANGELOG.md`, `README.md`, `reliability.md` | No hit | No change |

#### D11.2 Key check (R4O-12, ADR-0238 (a), (s))

The text from the line before the fence of the key check up to step 1 of "Upgrade" becomes:

Paragraph 1:

- ``Before step 1, run the check of the PLC credential key as `root`:``

Fence:

```bash
test -f "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -s "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; printf 'exit %s\n' "$?"
```

Paragraph 2:

- ``The check passes only when the output is `exit 0`. Stop the upgrade when the check fails.``
- ``The check runs before any change of `.env` or of the database.``

Paragraph 3:

- ``When the output has no line `exit`, the shell did not run the check, for example without the variable `RECIPE_SECRETS_DIR`.``
- ``Go to the directory `deploy/` that started the running `app`. Load the values of `.env` with `. ./.env`. Then run the check again.``

Paragraph 4:

- ``After a failed check, do not stop, restart, or recreate `app`.``
- `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- `When no copy holds the key, see [Create a new PLC credential key](#create-a-new-plc-credential-key).`
- ``One operator does this check and these sections. No other person writes to `RECIPE_SECRETS_DIR` during that time (ADR-0238 (s)).``

Paragraph 5:

- `Before step 1, do the check of the text block "Manifest key file before step 1" and run the "Probe of the previous image".`
- `Both are after step 24. An upgrade from 0.10.0 creates no secret file (ADR-0238 (e)).`

Paragraph 6:

- ``Before step 1, also run `perl -v`. The form check of the text block "Key file of step 6" needs it. Install Perl from the distribution if the command fails.``

The section "Upgrade" then holds 17 fences of `bash`. On an installation of 0.8.0 or 0.9.0, the operator runs the same check before the runbook of the older tag.
Paragraph 3 covers K4 of D10.8. An unset variable gives a shell error and no line `exit`.

#### D11.3 Lead and step 4 of the block "Key file of step 6" (R4O-02, R4O-08, R4C-11)

The lines of the block from its label up to its step 1 become:

Paragraph 1:

- `Key file of step 6 (ADR-0236):`
- ``The new `app` refuses to start when the file `plc_credential_key` is missing or has a wrong form.``
- ``This block checks the existing file and creates no key. Run the steps before step 8, so `docker compose up` finds the file. The form check runs `perl` on the Docker host.``
- `Never replace an existing file. A new key makes every stored PLC password unreadable.`

The lead then has six sentences. Steps 1 to 3 of D10.2 do not change.

Step 4 of the block becomes this text (owner decision of 2026-12-04 on the stop in the block):

Paragraph 1:

- ``4. Stop the upgrade when a check fails. Do not run `docker compose up` before the file passes.``
- indent 3: ``When step 2 prints `invalid`, see [Create a new PLC credential key](#create-a-new-plc-credential-key). Keep `app` running.``
- indent 3: `For each other failed check, fix the cause. Then do steps 1 to 4 again.`

Only the output `invalid` leads to a new key. The output `unreadable`, no word, or a wrong owner or mode is a cause to fix. The section "Create a new PLC credential key" first searches the copies.

#### D11.4 Section "Create a new PLC credential key" (R4C-03, ADR-0238 (r), (s))

The section gets this text. Steps 3 and 4 replace the old steps 3 and 4. Step 1 and step 6 get the return point after a stop in the block "Key file of step 6". Steps 5 and 7 keep their text:

Paragraph 1:

- `### Create a new PLC credential key`

Paragraph 2:

- `A new key cannot open a stored PLC password of the old key. A person must enter each live machine's stored password again.`
- ``One operator does this section. No other person writes to `RECIPE_SECRETS_DIR` during this section (ADR-0238 (s)).``
- ``Run steps 3 and 4 as `root` in the directory `deploy/` that started the running `app`. First load the values of `.env` with `. ./.env`.``

Paragraph 3:

- ``1. Search every copy of the secret files for the file `plc_credential_key`.``
- indent 3: `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- indent 3: ``If a copy holds the key, run the command of step 3 until it prints `free`.``
- indent 3: ``Then restore the file to `RECIPE_SECRETS_DIR`. Then do steps 1 to 4 of the text block "Key file of step 6" on that file.``
- indent 3: `Then go back to the place that step 6 names.`
- indent 3: `Continue only when no copy holds the key (ADR-0236 (c)).`
- ``2. Tell the persons with the permission `MachineManage` to enter no PLC password until the upgrade ends.``
- ``3. Free the name `plc_credential_key`. The command never deletes or overwrites a file or a directory.``
- indent 3: ``The output is `free`, or `moved` and the name of a new directory:``

Fence:

```bash
if test -e "${RECIPE_SECRETS_DIR:?}/plc_credential_key" || test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; then kept=$(mktemp -d "${RECIPE_SECRETS_DIR:?}/plc_credential_key.kept.XXXXXX") && mv -T -- "${RECIPE_SECRETS_DIR:?}/plc_credential_key" "${kept:?}/plc_credential_key" && printf 'moved %s\n' "$kept"; else printf 'free\n'; fi
```

Paragraph 4:

- ``After `moved`, the moved file can hold the real key, for example a key with CRLF line ends.``
- `Keep that directory. Tell the owner its name. Then run the command again.`
- ``Continue at step 4 only when the output is `free`.``

Paragraph 5:

- `When the command prints no word, it failed. Keep every file. Fix the cause. Then run the command again.`

Paragraph 6:

- `4. Create the new key on purpose, in the form of step 2 of [Create the secret files](#create-the-secret-files).`
- indent 3: `The command writes the key into a new private file and checks its form.`
- indent 3: ``It sets the owner `65532` and the mode `0400`, as in step 7 of "Create the secret files".``
- indent 3: ``Then `ln -T` gives the file the name `plc_credential_key`. The output is `created`:``

Fence:

```bash
new=$(mktemp "${RECIPE_SECRETS_DIR:?}/plc_credential_key.new.XXXXXX") && openssl rand -hex 32 > "${new:?}" && test "$(perl -e 'my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; defined $n or do { print "unreadable\n"; exit 1 }; $n or last } print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "${new:?}")" = valid && chown 65532 "${new:?}" && chmod 0400 "${new:?}" && ln -T -- "${new:?}" "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && rm -- "${new:?}" && printf 'created\n'
```

Paragraph 7:

- `When the command prints no word, it failed. Keep every file. Fix the cause. Then do steps 3 and 4 again.`
- ``A failed try can leave a file `plc_credential_key.new.*`. Keep it until the owner decides.``

Paragraph 8:

- `5. Run the query below. Keep the list.`

Fence:

```bash
docker compose exec -T -u postgres db psql -d recipe -v ON_ERROR_STOP=1 <<'SQL'
SELECT machine.code
FROM plc_connection
JOIN machine ON machine.id = plc_connection.machine_id
WHERE plc_connection.password_sealed IS NOT NULL
  AND machine.archived_at IS NULL
ORDER BY machine.code;
SQL
```

Paragraph 9:

- `The list holds only live machines with stored passwords, and no route opens any unreadable password that an archived machine keeps (ADR-0237).`

Paragraph 10:

- `6. Run the check of the PLC credential key again, at the place where it failed.`
- indent 3: `On an installation of 0.8.0 or 0.9.0, that place is before the runbook of the older tag (ADR-0238 (a)).`
- indent 3: `On an installation of 0.10.0, it is before step 1 of [Upgrade](#upgrade).`
- indent 3: `After a stop in the text block "Key file of step 6", go back to step 1 of that block. Do not run the check of the PLC credential key.`
- indent 3: ``Steps 1 to 5 of "Upgrade" are done. The `.env` of the new release already holds the new tag.``
- indent 3: ``The new `app` reads the new key at its start (ADR-0236 (d)).``
- indent 3: `After the last step of the upgrade, return to step 7 of this section.`
- indent 3: `On an installation before 0.10.0, that last step is step 24 of the upgrade to 0.10.1.`
- ``7. Tell the persons with the permission `MachineManage` that the stop in step 2 ends now.``
- indent 3: ``After the upgrade, a person with `MachineManage` enters the PLC password again in the connection form of each listed machine.``

Paragraph 11:

- ``Until a person enters the password again, the connection document of a listed machine gives `500 E-WEB-014` (ADR-0236 (da)).``

- Step 3 moves each entry with the name `plc_credential_key` into a new directory. A file, an empty file, a directory, and a link all move. `mv -T` moves a link and not its target.
- Step 4 runs only on a free name. `ln -T` without `-f` never replaces a file, so a second run or a new file of another person stops the command with an error of `ln`.
- Step 4 deletes the name of the private file only after `ln` gave the file its second name. A failed `ln` keeps the private file.
- No command prints the key. `openssl` writes it into the file, and the form check prints only `valid`, `invalid`, or `unreadable`.
- A stop in the block "Key file of step 6" comes after step 5 of "Upgrade". The new directory `deploy/` and its `.env` with the new tag then exist.
  - Step 4 of the block sends the operator to this section when the form check prints `invalid` (D11.3).
  - Step 3 of this section moves the bad file into a kept directory. No step of this section reads `RECIPE_VERSION` or checks the old tag.
  - Step 6 sends the operator back to step 1 of the block and not to step 1 of "Upgrade". A new start at step 1 would repeat steps 1 to 5.

#### D11.5 Other texts

- The section "Rollback" gets a new paragraph after the list of its two paths (R4O-14):

Paragraph 1:

- ``After a failed `backup-premigrate` or `migrate`, use step 12 of [Upgrade](#upgrade) and not this section (ADR-0238 (f)).``

- The first Security line of D10.6 names the field `machine_id`. That line replaces the rule of D8.4 that the Security lines name no field (R4O-13).
- `reliability.md` §7.10 does not change. Only its tests change (R4O-05).
- `CHANGELOG.md` and `README.md` hold no line on the recovery. Line 4 of ADR-0238 (k) names no recovery.

#### D11.6 Checks of the text tests

- `deploy/ci/test_plc_key_recovery_text.py` compares the text of D11.2 with the runbook. The block starts at the line before the fence and ends before step 1.
- The same file compares the lead of D11.3, from the label up to step 1, line by line (R4O-02, R4C-11).
  - A negative case changes one lead line. Another negative case adds one line between the lead and step 1.
- The same file compares the whole section of D11.4 with the runbook, with the indent of each line.
- The same file fails when the runbook holds the heading "Recover the PLC credential key from the running app", its anchor, `plc_credential_key.recovered.`, or `plc_credential_key.empty.`.
- These parts of `deploy/ci/test_plc_key_recovery_text.py` leave with the recovery, each with its positive and negative cases:
  - The functions `require_anchor`, `require_every_line`, `require_lead`, `require_step`, `require_tail`, and `require_copy_command`.
  - The functions `require_no_app_change`, `require_form_check`, `key_block_form_check`, `require_key_paragraph`, and `key_paragraph`.
  - The functions `recover_steps`, `step_items`, `lead_paragraphs`, and `tail_items`.
  - The constants of the recovery and of the cleanup, for example `LEAD_ITEMS`, `STEP_ITEMS`, `TAIL_ITEMS`, `KEY_CLEANUP`, and `COPY_COMMAND`.
  - The negative case of the link order. It reversed the paragraph with the link to the recovery (R4O-07, R4C-16).
- These parts stay. `require_key_check_text` compares with `KEY_TEXT_LINES` of D11.2. `require_new_key_section` compares with `NEW_KEY_ITEMS` of D11.4.
- `require_no_key_output` stays and loses the exception of `COPY_COMMAND`. `KEY_NAMES` becomes `plc_credential_key|\$\{?new\b`, so it also covers the private file of step 4.
- `RECOVER_HEADING` and the anchor stay only for the check of the absence of the recovery.
- `deploy/ci/test_runbook_text.py` gets the command of step 4 of D11.4 as `create_key`. It keeps 800 lines.
  - Each wording case of `perl -v` expects one message (R4O-07).
- `deploy/ci/test_upgrade_runbook.py` counts 17 fences of `bash` in the section "Upgrade".
- `KEY_BLOCK_STEPS` of `deploy/ci/test_upgrade_runbook.py` gets the three lines of step 4 of D11.3. The file keeps at most 800 lines.
- `deploy/ci/test_rollback_path_text.py` gets these checks:
  - It compares the paragraph of D11.5 with the runbook.
  - It compares this line of the section "Upgrade" with the runbook (R4O-03):
    - ``Choose one of two actions (ADR-0083). The first is a forward fix. The second is a restore of the `_premigrate` dump with [Roll back with the _premigrate set](#roll-back-with-the-_premigrate-set).``
  - Its parser of a list item keeps each line that continues the item, a nested bullet included. A negative case adds a nested bullet to "Step 11 fails" (R4C-08).
- `deploy/ci/test_failed_upgrade_state_text.py` gets these checks:
  - It compares three `COMPOSE_FILE` sentences (R4O-04). They are in step 5 of "Upgrade", item 3 of "Leave the file compose.previous.yaml", and step 3 of "Switch back".
  - It compares three sentences of `reliability.md` §7.10 in their blocks (R4O-05). They are in sub-item 3 of step 3, in step 6, and in sub-item 2 of the `_premigrate` bullet of step 6.
  - Each compare first cuts the named paragraph, item, or subsection. It then compares the whole text and accepts no prefix (R4C-09).
  - Each state sentence gives the full condition `no-check`. A negative case outside the pinned lead gives the condition `check` (R4C-10).
- Each pinned block gets one negative case that changes one line and expects one message.
- After the last task of section 7, the orchestrator runs the mutation sets of rounds 3 and 4 on a scratch copy.
  - A mutation of a deleted text gives "NOT APPLIED". Each other mutation must fail a test.

#### D11.7 Probe P1c of the new-key commands

Before task 7.2, the orchestrator runs these samples as `root` on the Docker host, in a scratch directory. The variable `RECIPE_SECRETS_DIR` names that directory.
The script `review4/p1c/p1c.py` of the archive runs each row and prints PASS or FAIL.

| Id | Command | Case | Expected output |
|---|---|---|---|
| S1 | Step 3 of D11.4 | No entry `plc_credential_key` | `free`, and no file changes |
| S2 | Step 3 of D11.4 | An empty file | `moved` and a directory name. The directory holds the file. A second run gives `free` |
| S3 | Step 3 of D11.4 | A file with a key and CRLF line ends | As S2. The moved file keeps its bytes |
| S4 | Step 3 of D11.4 | A valid key file | As S3 |
| S5 | Step 3 of D11.4 | A link to a file | As S2. The link moves, and its target does not change |
| S6 | Step 3 of D11.4 | A link to no file | As S5 |
| S7 | Step 3 of D11.4 | A directory with one file | As S2. The directory moves with its file |
| S8 | Step 3 of D11.4 | `RECIPE_SECRETS_DIR` unset | An error of the shell and no word. No file changes |
| S9 | Step 3 of D11.4 | `RECIPE_SECRETS_DIR` unset, interactive shell | As S8 |
| C1 | Step 4 of D11.4 | A free name | `created`. The key file is valid, has the owner `65532`, the mode `0400`, and one link. No file `plc_credential_key.new.*` stays |
| C2 to C7 | Step 4 of D11.4 | The entries of S2 to S7 at the name | An error of `ln` and no word. The entry does not change. One file `plc_credential_key.new.*` stays |
| C8 | Step 4 of D11.4 | `RECIPE_SECRETS_DIR` unset | An error of the shell and no word. No file changes |
| C9 | Step 4 of D11.4 | `RECIPE_SECRETS_DIR` unset, interactive shell | As C8 |
| C10 | Step 4 of D11.4 | A second run after C1 | An error of `ln` and no word. The key file does not change |
| C11 | Step 4 of D11.4 | No `openssl` | No word, and the name stays free |
| C12 | Step 4 of D11.4 | No `perl` | No word, and the name stays free |

The design step ran each row as a normal user with GNU bash 5.3 and GNU coreutils. The script then sets the owner to that user. Each row gave the expected output.
On 2026-12-04, the orchestrator ran P1c as `root` in `debian:trixie-slim`, with `fs.protected_hardlinks=1`, GNU bash 5.2, and Perl 5.40. All 21 rows passed.
C1 gave the owner `65532`, the mode `0400`, and one link. The result is `review4/p1c/result-root.txt` of the archive.

### D12. Fixes of review round 5

Review round 5 has the findings R5C-01 to R5C-15 and R5O-01 to R5O-11. The owner decided these items on 2026-12-04:

- Fix units fix each finding of round 5 that survives the triage, of every severity, LOW included.
- Then Opus and Codex check only the fixes of round 5. No full review round 6 follows.
- The owner saw the CRITICAL finding R5C-01 before this design step and decided to fix it in this round.
- The decisions of round 4 stay. D11 lists them. A finding that needs a second actor is out of scope (ADR-0238 (s)).

D12 replaces the texts of D11.2 and D11.4 and the paragraph of D11.5. It also replaces the second paragraph of part 4 of step 12 (D9.3). D11.3 stays.
The format of D10 applies to the runbook texts below. The design step built each runbook text again from its items and compared it with its source. The two texts were equal.

#### D12.1 Verdicts

The design step checked each finding against the files of `ae11656c`. The archive file `fix-plan-5.md` gives the evidence of each verdict.

| Finding | Severity | Verdict | Item |
|---|---|---|---|
| R5C-01 | CRITICAL | accept | D12.2, D12.4 |
| R5O-01 | HIGH | duplicate of R5C-01 | D12.2, D12.4 |
| R5C-02 | HIGH | accept | D12.3 |
| R5C-03 | HIGH | accept | D12.3, D12.7 |
| R5C-04 | HIGH | accept | D12.4 |
| R5O-02 | MEDIUM | accept | D12.2, ADR-0236, ADR-0238, delta spec |
| R5C-05 | MEDIUM | duplicate of R5O-02 | D12.2 |
| R5O-03 | MEDIUM | accept | D12.6 |
| R5C-06 to R5C-12 | MEDIUM | accept | D12.6 |
| R5O-04 to R5O-11 | LOW | accept | D12.3 to D12.6 |
| R5C-13, R5C-15 | LOW | accept | D12.6 |
| R5C-14 | LOW | duplicate of R5O-10 | D12.4 |

#### D12.2 Return points (R5C-01, R5O-01, R5O-02)

After a stop in the block "Key file of step 6", steps 1 to 5 of "Upgrade" are done. The operator then works in the directory `deploy/` of the new release.
The new-key section of D11.4 ran its steps in the directory that started the running `app`. Its step 6 then sent the operator to step 1 of the block without a change of directory.
Steps 7 to 24 of "Upgrade" could then run with the `.env` of the previous release, so `docker compose up` could start 0.10.0 again.

Each route that leaves "Upgrade" and comes back now names its directory `deploy/` and its `.env`:

| Route | Return point | Directory and `.env` |
|---|---|---|
| Failed key check before the runbook of an older tag | The key check and the form check before that runbook | The directory that started the running `app`. The operator loads its `.env` |
| Failed key check before step 1 | The key check before step 1 | The directory that started the running `app`. The operator loads its `.env` |
| Key check without a line `exit` | The same check | The directory that started the running `app`. The operator loads its `.env` |
| Step 2 of the block "Key file of step 6" prints `invalid` | Step 1 of the block | The directory `deploy/` of the new release. The operator loads its `.env` with the new tag |
| Another failed check of the block | Steps 1 to 4 of the block | No change. Item 3 of "Installation of step 2" keeps the operator in the new directory |
| Step 1 of the new-key section finds a copy that passes | The return point of step 6 of that section | As in the rows above |
| Step 3 of the new-key section, started from step 1 | The next sub-step of step 1 | The directory of the return point of step 6 |
| Failed `migrate` of a release without a migration (step 12, part 4) | Step 1 of "Upgrade" | The directory that started the running `app`. The operator loads its `.env` |
| Failed `migrate` of a release with a migration (step 12, part 4) | No return. The operator restores the `_premigrate` set | Not applicable |
| Step 8 or 9 fails | No return. The operator stops | Not applicable |
| Step 2 of "Upgrade" finds the new tag after a rollback on the newer schema | No return. The operator rolls forward (ADR-0238 (b)) | Not applicable |
| A section of "Rollback" | No return to "Upgrade". The paragraph of D12.5 sends a failed `migrate` to step 12 | Not applicable |

- The lead of the new-key section names the directory of the return point of step 6. Steps 1, 3, and 4 run there.
- On the route of the block, steps 1 to 4 of the block then run twice on a restored copy. They set the same owner and mode again and write no key, so the second run is harmless.
- ADR-0236 (c) 3 and (e) get an amendment note of ADR-0238 (r). Step 3 of (c) returns to the place where the check failed. After a stop in the block, (c) runs inside the upgrade.
- The requirement "New PLC credential key after a lost key" of the delta spec names the three return points.
- `reliability.md` §7.10 does not change. It names no key check of `plc_credential_key`, and its step 2 already runs each later command in the new directory.

#### D12.3 Key check (R5C-02, R5C-03, R5O-08, ADR-0238 (a), (p))

The text from the line before the fence of the key check up to step 1 of "Upgrade" becomes:

Paragraph 1:

- ``Before step 1, run the check of the PLC credential key as `root`:``

Fence:

```bash
if test -f "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -s "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; then printf 'exit 0\n'; else printf 'exit 1\n'; fi
```

Paragraph 2:

- ``The check passes only when the output is `exit 0`. Stop the upgrade when the check fails.``
- ``The check runs before any change of `.env` or of the database.``

Paragraph 3:

- ``When the output has no line `exit`, the shell did not run the check, for example without the variable `RECIPE_SECRETS_DIR`.``
- ``Go to the directory `deploy/` that started the running `app`. Load the values of `.env` with `. ./.env`. Then run the check again.``

Paragraph 4:

- ``After a failed check, do not stop, restart, or recreate `app`.``
- `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- `Then do step 1 of [Create a new PLC credential key](#create-a-new-plc-credential-key). Step 1 restores and checks each copy.`
- `Do the other steps of that section only when no copy passes step 1.`

Paragraph 5:

- ``One operator does this check and that section. No other person writes to `RECIPE_SECRETS_DIR` during that time (ADR-0238 (s)).``

Paragraph 6:

- `Where the runbook asks for the check before the runbook of an older tag, also run the form check there (ADR-0238 (p)).`
- `After the check passes, run the command of step 2 of the text block "Key file of step 6".`
- ``Continue only when the output is `valid`. A valid file also passes the size check and the line count of the older runbook.``
- ``After `invalid`, do the steps of a failed check above. After another output, fix the cause and run the command again.``

Paragraph 7:

- `Before step 1, do the check of the text block "Manifest key file before step 1" and run the "Probe of the previous image".`
- `Both are after step 24. An upgrade from 0.10.0 creates no secret file (ADR-0238 (e)).`

Paragraph 8:

- ``Before step 1, also run `perl -v`. The form check of the text block "Key file of step 6" needs it. Install Perl from the distribution if the command fails.``

- The fence prints `exit 0` or `exit 1` in each shell mode. The form `a && b; printf` of D11.2 ended a shell with `set -e` before `printf` (R5C-03).
- Paragraph 4 sends the operator to step 1 of the new-key section. That step restores and checks each copy (R5C-02).
- Paragraph 6 adds the form check before the runbook of an older tag (R5O-08). It names no release literal and no second "ADR-0238 (a)", so the tests of the referrals keep their scope.
- Paragraph 6 says "the runbook", so it also covers the referral of the S7 record check section. That referral sends the operator to this text.
- A file that passes the form check has 64 or 65 bytes and one line of 64 hex characters. The size check and the line count of tags `v0.9.0` and `v0.10.0` then accept it.
- Paragraph 8 stays the last paragraph before step 1. The section "Upgrade" keeps 17 fences of `bash`.

#### D12.4 Section "Create a new PLC credential key" (R5C-01, R5C-04, R5O-06, R5O-09, R5O-10)

The section gets this text. The lead, step 1, the text after the fence of step 3, and step 6 change. The fences of steps 3, 4, and 5 do not change, so probe P1c stays valid:

Paragraph 1:

- `### Create a new PLC credential key`

Paragraph 2:

- `A new key cannot open a stored PLC password of the old key. A person must enter each live machine's stored password again.`
- ``One operator does this section. No other person writes to `RECIPE_SECRETS_DIR` during this section (ADR-0238 (s)).``

Paragraph 3:

- ``Run steps 1, 3, and 4 as `root`. Run them in the directory `deploy/` that step 6 names for the place where the check failed.``
- ``First load the values of its `.env` with `. ./.env`.``

Paragraph 4:

- ``1. Search every copy of the secret files for the file `plc_credential_key`.``
- indent 3: `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- indent 3: `Try each copy once. For each copy, do these sub-steps:`
- indent 3: ``1. Run the command of step 3 until it prints `free`.``
- indent 3: ``2. Restore the copy to `RECIPE_SECRETS_DIR`.``
- indent 3: `3. Do steps 1 to 4 of the text block "Key file of step 6" on that file.`
- indent 3: `4. When these steps pass, go back to the place that step 6 names. Do not do steps 2 to 7 of this section.`
- indent 3: `5. When a check fails, try the next copy from sub-step 1. Do not restore a copy a second time.`

Paragraph 5:

- indent 3: `Continue at step 2 only when no copy passes (ADR-0236 (c)).`
- ``2. Tell the persons with the permission `MachineManage` to enter no PLC password until the upgrade ends.``
- ``3. Free the name `plc_credential_key`. The command never deletes or overwrites a file or a directory.``
- indent 3: ``The output is `free`, or `moved` and the name of a new directory:``

Fence:

```bash
if test -e "${RECIPE_SECRETS_DIR:?}/plc_credential_key" || test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; then kept=$(mktemp -d "${RECIPE_SECRETS_DIR:?}/plc_credential_key.kept.XXXXXX") && mv -T -- "${RECIPE_SECRETS_DIR:?}/plc_credential_key" "${kept:?}/plc_credential_key" && printf 'moved %s\n' "$kept"; else printf 'free\n'; fi
```

Paragraph 6:

- ``After `moved`, the moved file can hold the real key, for example a key with CRLF line ends.``
- `Keep that directory. Then run the command again.`

Paragraph 7:

- ``When you came from step 1, go back to step 1 after the output `free`.``
- `Else give the owner the name of each kept directory and of each copy that failed in step 1.`
- ``Continue at step 4 only when the output is `free` and the owner agrees to a new key.``

Paragraph 8:

- `When the command prints no word, it failed. Keep every file. Fix the cause. Then run the command again.`

Paragraph 9:

- `4. Create the new key on purpose, in the form of step 2 of [Create the secret files](#create-the-secret-files).`
- indent 3: `The command writes the key into a new private file and checks its form.`
- indent 3: ``It sets the owner `65532` and the mode `0400`, as in step 7 of "Create the secret files".``
- indent 3: ``Then `ln -T` gives the file the name `plc_credential_key`. The output is `created`:``

Fence:

```bash
new=$(mktemp "${RECIPE_SECRETS_DIR:?}/plc_credential_key.new.XXXXXX") && openssl rand -hex 32 > "${new:?}" && test "$(perl -e 'my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; defined $n or do { print "unreadable\n"; exit 1 }; $n or last } print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "${new:?}")" = valid && chown 65532 "${new:?}" && chmod 0400 "${new:?}" && ln -T -- "${new:?}" "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && rm -- "${new:?}" && printf 'created\n'
```

Paragraph 10:

- `When the command prints no word, it failed. Keep every file. Fix the cause. Then do steps 3 and 4 again.`
- ``A failed try can leave a file `plc_credential_key.new.*`. Keep it until the owner decides.``

Paragraph 11:

- `5. Run the query below. Keep the list.`

Fence:

```bash
docker compose exec -T -u postgres db psql -d recipe -v ON_ERROR_STOP=1 <<'SQL'
SELECT machine.code
FROM plc_connection
JOIN machine ON machine.id = plc_connection.machine_id
WHERE plc_connection.password_sealed IS NOT NULL
  AND machine.archived_at IS NULL
ORDER BY machine.code;
SQL
```

Paragraph 12:

- `The list holds only live machines with stored passwords, and no route opens any unreadable password that an archived machine keeps (ADR-0237).`

Paragraph 13:

- `6. Run the check of the PLC credential key again, at the place where it failed. Do the one item that applies:`
- indent 3: ``- After a failed check before the runbook of an older tag, change into the directory `deploy/` that started the running `app`.``
- indent 5: ``Load the values of its `.env` with `. ./.env`. Run the check there, and then the form check (ADR-0238 (a)).``
- indent 3: ``- After a failed check before step 1 of [Upgrade](#upgrade), change into the directory `deploy/` that started the running `app`.``
- indent 5: ``Load the values of its `.env` with `. ./.env`. Run the check there.``
- indent 3: ``- After a stop in the text block "Key file of step 6", change into the directory `deploy/` of the new release.``
- indent 5: ``Load the values of its `.env` with `. ./.env`. Then go back to step 1 of that block. Do not run the check of the PLC credential key.``
- indent 5: ``Steps 1 to 5 of "Upgrade" are done, and that `.env` holds the new tag.``

Paragraph 14:

- indent 3: ``The new `app` reads the new key at its start (ADR-0236 (d)).``
- indent 3: `After the last step of the upgrade, go back to step 7 of this section.`
- indent 3: `On an installation before 0.10.0, that last step is step 24 of the upgrade to 0.10.1.`
- ``7. Tell the persons with the permission `MachineManage` that the stop in step 2 ends now.``
- indent 3: ``After the upgrade, a person with `MachineManage` enters the PLC password again in the connection form of each listed machine.``

Paragraph 15:

- ``Until a person enters the password again, the connection document of a listed machine gives `500 E-WEB-014` (ADR-0236 (da)).``

- Step 1 tries each copy once. A copy that fails goes out of the list, so the operator cannot restore one bad copy again and again (R5C-04).
- The text after the fence of step 3 sends an operator who came from step 1 back to step 1 (R5O-06).
- Step 4 needs the agreement of the owner. The owner can first look at a kept directory, for example a key with CRLF line ends (R5O-09).
- Step 1 and step 6 hold sub-items, so no list item has more than six sentences. The section uses "go back" for each return (R5O-10, R5C-14).
- The third item of step 6 changes into the new directory and loads its `.env`. It names the state of steps 1 to 5 (R5C-01).

#### D12.5 Step 12 and the section "Rollback" (R5O-07)

The second paragraph of part 4 of step 12 becomes:

Paragraph 1:

- indent 7: ``After a failed `migrate` of a release without a migration, skip this part too.``
- indent 7: ``The schema stays unchanged, and the running `app` keeps serving (ADR-0238 (f)).``
- indent 7: ``Find the cause of the failure in the output of `migrate`. Then change into the directory `deploy/` that started the running `app`.``
- indent 7: ``Load the values of its `.env` with `. ./.env`. Then start the upgrade again at step 1.``

The paragraph of D11.5 in the section "Rollback" becomes:

Paragraph 1:

- ``After a failed `backup-premigrate` or `migrate`, use step 12 of [Upgrade](#upgrade). Step 12 names the rollback that applies, if any (ADR-0238 (f)).``

- Part 4 then names the directory and the `.env` of the new start at step 1.
- The paragraph of "Rollback" no longer says "not this section". Step 12 sends a release with a migration to a subsection of "Rollback".

#### D12.6 Checks of the text tests

- `deploy/ci/test_plc_key_recovery_text.py` compares the texts of D12.3 and D12.4 with the runbook. `KEY_FENCE`, `KEY_TEXT_LINES`, and `NEW_KEY_ITEMS` get the texts of D12.
  - A negative case gives step 6 the return to step 1 of the block without the change into the new directory (R5C-01).
  - A negative case deletes "Try each copy once." from step 1 (R5C-04).
- `deploy/ci/test_runbook_text.py` and `deploy/ci/test_start_release_text.py` get the fence of D12.3. `test_runbook_text.py` keeps 800 lines.
- `require_key_check_text`, `require_key_block_lead`, and `require_new_key_section` compare each line exactly, with no `rstrip` (R5C-11).
  - The compare of the text block "Key file of step 6" in `test_runbook_text.py` does the same. Mutation D12M06 adds a space after the end word `SQL` of a here-document.
- The negative cases of the instruction lines keep the line feed after the changed line. The red state is the changed text and not a changed line count (R5C-13).
- The docstring of `require_key_check_text` names D12.3 and not D10.3 (R5O-11).
- A new file `deploy/ci/test_plc_key_commands_text.py` holds these checks. Its name holds `text`, so the mutation tool runs it:
  - Each fence line of the runbook that names `plc_credential_key` equals one line of an allow-list. The list holds nine lines (R5O-03, R5O-05).
  - The nine lines are the `chown` and `chmod` lines of "Create the secret files" and the fence of D12.3.
  - They are also the `chown`, `chmod`, form check, and `stat` lines of the block "Key file of step 6".
  - The last two lines are the fences of steps 3 and 4 of D12.4.
  - Each inline code span outside a fence that holds `plc_credential_key` equals `plc_credential_key`, `plc_credential_key.new.*`, or `security.plc_credential_key_file`.
  - Negative cases: mutation R5M04 (a write with `>` in step 6 of "Upgrade") and mutation R5M05 (a fence with `dd`).
  - The runbook holds none of `--pid=container`, `SYS_PTRACE`, `/proc/1/root`, and "from the running `app`". Mutation R5M01 is the negative case (R5O-04).
  - The table of contents holds the line of the new-key section. Mutation R5M02 is the negative case (R5O-04).
  - The runbook holds no link to the fragment `#recover-the-plc-credential-key-from-the-running-app`, in each form of link. Mutation D12M07 is the negative case (R5C-12).
  - The three items of "Installation of step 2" equal the runbook. Mutation R5M09 is the negative case.
- The new file `deploy/ci/test_rollback_entry_text.py` gets these checks. It imports the helpers of `deploy/ci/test_rollback_path_text.py`:
  - It compares the three lines from "The old `app` of step 18" to "Choose one of two actions" as one paragraph. Mutation D12M01 is the negative case (R5C-06).
  - `list_items_with_prefix` of `test_rollback_path_text.py` counts the indent in columns. A tab counts up to the next multiple of four (R5C-09).
  - Mutation D12M04 is the negative case.
  - It selects the path list of "Rollback" by its lead "This section has two paths:". The list, its two items, and the paragraph of D12.5 are one block (R5C-10).
  - A third item before that paragraph fails. Mutation D12M05 is the negative case.
  - `deploy/ci/test_rollback_path_text.py` compares part 4 of step 12 and the paragraph of D12.5 with their constants.
- `deploy/ci/test_failed_upgrade_state_text.py` gets these checks:
  - Each of the five runbook sentences on the state of `.env` after a failed upgrade equals its text. Mutation D12M02 is the negative case (R5C-07).
  - Each compare finds its item by a key that is not in the sentence under test. It then compares the whole item. Mutation D12M03 is the negative case (R5C-08).
  - The compare of step 12 selects parts 2 and 3 inside step 12. The prefix case keeps its key and expects the message of the compare.
- `deploy/ci/test_upgrade_runbook.py` renames `test_upgrade_has_eighteen_bash_blocks` to `test_upgrade_has_seventeen_bash_blocks` (R5C-15).
- After the last task of section 8, the orchestrator runs the mutation sets of rounds 3 to 5 on a scratch copy. A mutation of a deleted or rewritten text gives "NOT APPLIED". Each other mutation must fail a test.

#### D12.7 Probe P1d of the key check

Only the fence of the key check changes. The commands of steps 3 and 4 of the new-key section and the form check do not change. Probe P1c covers them.
Before task 8.1, the orchestrator runs these rows as `root` on the Docker host, in a scratch directory. The variable `RECIPE_SECRETS_DIR` names that directory.
The script `review5/p1d/p1d.py` of the archive runs the fence of `review5/p1d/check.sh` and prints PASS or FAIL. Each row also checks that no file changes.

| Id | Case | Shell | Expected output |
|---|---|---|---|
| K1 | A valid key file | `bash --norc -s` | `exit 0` |
| K2 | No entry `plc_credential_key` | `bash --norc -s` | `exit 1` |
| K3 | An empty file | `bash --norc -s` | `exit 1` |
| K4 | A directory | `bash --norc -s` | `exit 1` |
| K5 | A link to a valid file | `bash --norc -s` | `exit 0` |
| K6 | A link to no file | `bash --norc -s` | `exit 1` |
| K7 | A link to an empty file | `bash --norc -s` | `exit 1` |
| K8 | An empty file | `bash --norc -e -s` | `exit 1` |
| K9 | No entry `plc_credential_key` | `bash --norc -e -s` | `exit 1` |
| K10 | `RECIPE_SECRETS_DIR` unset | `bash --norc -s` | An error of the shell and no line `exit` |
| K11 | `RECIPE_SECRETS_DIR` unset | `bash --norc -i -s` | As K10 |
| K12 | `RECIPE_SECRETS_DIR` unset | `bash --norc -e -s` | As K10 |
| K0 | An empty file, fence of D11.2 | `bash --norc -e -s` | No line `exit`. This row shows the red state of R5C-03 |

The design step ran each row as a normal user with GNU bash 5.3. Each row gave the expected output. The result is `review5/p1d/result-normal-user.txt` of the archive.

### D13. Fixes of the narrow verification of round 5

The narrow verification of round 5 has the findings V5O-01 to V5O-06 and V5C-01 to V5C-12. The owner decided these items on 2026-12-04:

- Step 1 of the new-key section and the text after the fence of its step 3 become one text. The route table of D13.2 goes with that text.
- A prose fix comes before a new command. A changed command needs a new probe P1e.
- A test that accepts a crafted Markdown text gets a fix only when a command that writes the key passes. D13.1 lists the other cases as known gaps.
- Ruff fixes apply only to the lines that this change added.
- After section 9, Opus and Codex check only the diff of section 9 against the route table of D13.2. A new finding outside that diff opens no new round. A CRITICAL finding goes to the owner.
- The decisions of D11 and D12 stay.

D13 replaces the texts of D12.3 and D12.4 and two rows of the table of D12.2. D12.5 to D12.7 stay. No command changes, so no probe P1e runs.
The format of D10 applies to the runbook texts below. The design step built each runbook text again from its items and compared it with its source. The two texts were equal.

#### D13.1 Verdicts

The design step checked each finding against the files of `e5775d20`. The archive file `fix-plan-6.md` gives the evidence of each verdict.

| Finding | Severity | Verdict | Item |
|---|---|---|---|
| V5O-01 | CRITICAL | accept | D13.2, D13.3, D13.4, delta spec |
| V5C-01 | HIGH | accept | D13.2, D13.4 |
| V5O-05 | LOW | duplicate of V5C-01. Its parts 1 and 3 are also fixed | D13.4 |
| V5C-02 | HIGH | accept | D13.3, D13.4 |
| V5C-03 | HIGH | accept | D13.4 |
| V5C-04 | MEDIUM | accept | D13.5 |
| V5C-08 | MEDIUM | accept | D13.6 |
| V5O-02 | MEDIUM | duplicate of V5C-08 | D13.6 |
| V5C-05, V5C-06, V5C-07, V5C-09 | MEDIUM | known gap | none |
| V5O-03 | LOW | known gap | none |
| V5O-04 | LOW | accept | D13.5, delta spec |
| V5O-06 | LOW | accept | D13.3, D13.4, D13.5 |
| V5C-10 | LOW | accept | D13.4 |
| V5C-11 | LOW | accept | D13.6 |
| V5C-12 | LOW | accept | D13.6 |

The release notes of 0.10.1 list the known gaps. Release 0.10.1 does not fix them:

- The text test of "Installation of step 2" does not compare the text between the label and item 1 (V5C-05).
- The rollback test does not compare the text between the paragraph of D12.5 and the paragraph of the release (V5C-06).
- The compare of parts 2 and 3 of step 12 ends at a nested list item (V5C-07).
- The test of the table of contents counts its line in the whole runbook and not only in "Contents" (V5C-09).
- The allow-list of the key commands looks for the name `plc_credential_key`. A glob or a copy of a directory into `RECIPE_SECRETS_DIR` passes it (V5O-03).

#### D13.2 Route table (V5O-01, V5C-01, V5C-03)

The table covers step 1 of the section "Create a new PLC credential key" and the text after the fence of its step 3. It is the object of the check after section 9.
Each row names the lines below. Each line is a quote of D13.3 or D13.4.

Entry points:

- E1: the key check, or steps 1 to 3 of the block after it, fails before the runbook of an older tag. Paragraph 4 of D13.3 sends the operator to step 1. The operator works in the directory `deploy/` that started the running `app`.
- E2: the same check fails before step 1 of "Upgrade". The directory is the same as for E1.
- E3: step 2 of the block "Key file of step 6" prints `invalid` in step 6 of "Upgrade". Step 4 of the block sends the operator to the section. The operator works in the directory `deploy/` of the new release.

Copy results, from sub-step 3 of one copy:

- C1: step 2 prints `valid`, and step 3 prints `400 65532`.
- C2: step 2 prints `invalid`, or the output of step 3 starts with `777`.
- C3: step 2 prints `unreadable`, or a command gives another output or an error.
- C4: each copy failed, or no copy exists.

The column of the command of step 3 means the run of sub-step 1 before the restore of that copy for C1 to C3. For C4, it means the run of step 3 after step 2.

Lines:

- L1: sub-step 1 of step 1: "1. Run the command of step 3 until it prints `free`."
- L2: the two lines after the fence of step 3:
  - "After `moved`, the moved file can hold the real key, for example a key with CRLF line ends."
  - "Keep that directory. Give the owner its name. Then run the command again."
- L3: "After the output `free` in sub-step 1 of step 1, go back to sub-step 2 of step 1."
- L4: three lines of the text after the fence of step 3:
  - "After the output `free` in step 3, give the owner the name of each copy that failed in step 1."
  - "Also give the owner the output that made each of those copies fail."
  - "Continue at step 4 only when the output is `free` and the owner agrees to a new key."
- L5: the two lines of the last paragraph after the fence of step 3:
  - "When the command prints no word, it failed. Keep every file. Fix the cause. Then run the command again."
  - "When you cannot fix the cause, stop the upgrade. Keep `app` running, and tell the owner."
- L6: sub-steps 2 and 3 of step 1:
  - "2. Restore only the key file of that copy to `RECIPE_SECRETS_DIR`, with the name `plc_credential_key`. Restore no other file."
  - "3. Do steps 1 to 3 of the text block "Key file of step 6" on that file. Do not do its step 4."
- L7: sub-step 4: "4. When step 2 prints `valid` and step 3 prints `400 65532`, the copy passes. Go back to the place that step 6 names. Do not do steps 2 to 7 of this section."
- L8: sub-step 5: "5. When step 2 prints `invalid`, or step 3 prints an output that starts with `777`, the copy fails. Try the next copy from sub-step 1. Do not restore a copy a second time."
- L9: sub-step 6: "6. After `unreadable`, another output, or an error of a command, fix the cause. Then do sub-step 3 again on the same file. When you cannot fix the cause, the copy fails. Try the next copy from sub-step 1."
- L10: the last line of step 1: "Continue at step 2 only when each copy failed or no copy exists (ADR-0236 (c))."
- R1: the first item of step 6:
  - "- The check failed before step 1 of [Upgrade](#upgrade) or before the runbook of an older tag."
  - "Change into the directory `deploy/` that started the running `app`. Load the values of its `.env` with `. ./.env`."
  - "Run the check there. Then do steps 1 to 3 of the text block "Key file of step 6"."
- R2: the second item of step 6:
  - "- Step 4 of the text block "Key file of step 6" stopped step 6 of "Upgrade"."
  - "Change into the directory `deploy/` of the new release. Load the values of its `.env` with `. ./.env`."
  - "Then go back to step 1 of that block. Do not run the check of the PLC credential key."

| Row | Entry | Copy result | Output of the command of step 3 | Next line after that output | Next line after the copy result |
|---|---|---|---|---|---|
| 1 | E1 | C1 pass | `free` | L3, then L6 | L7, then R1, then the runbook of the older tag |
| 2 | E1 | C1 pass | `moved` and a directory | L2, then L1 again | L7, then R1, then the runbook of the older tag |
| 3 | E1 | C1 pass | no word | L5, then L1 again. Exit: the stop of L5 | L7, then R1, then the runbook of the older tag |
| 4 | E1 | C2 `invalid` or `777` | `free` | L3, then L6 | L8, then L1 for the next copy. With no copy left, the row of C4 |
| 5 | E1 | C2 `invalid` or `777` | `moved` and a directory | L2, then L1 again | L8, then L1 for the next copy. With no copy left, the row of C4 |
| 6 | E1 | C2 `invalid` or `777` | no word | L5, then L1 again. Exit: the stop of L5 | L8, then L1 for the next copy. With no copy left, the row of C4 |
| 7 | E1 | C3 `unreadable` or another failure | `free` | L3, then L6 | L9, then sub-step 3 again on the same file, with no new restore. Exit: the last sentences of L9 |
| 8 | E1 | C3 `unreadable` or another failure | `moved` and a directory | L2, then L1 again | L9, then sub-step 3 again on the same file, with no new restore. Exit: the last sentences of L9 |
| 9 | E1 | C3 `unreadable` or another failure | no word | L5, then L1 again. Exit: the stop of L5 | L9, then sub-step 3 again on the same file, with no new restore. Exit: the last sentences of L9 |
| 10 | E1 | C4 no copy left | `free` | L4. Step 4 only after `free` and the agreement of the owner | L10, step 2, step 3. After L4: steps 4 and 5, then R1, then the runbook of the older tag |
| 11 | E1 | C4 no copy left | `moved` and a directory | L2, then the command of step 3 again | L10, step 2, step 3. After L4: steps 4 and 5, then R1, then the runbook of the older tag |
| 12 | E1 | C4 no copy left | no word | L5, then the command of step 3 again. Exit: the stop of L5 | L10, step 2, step 3. After L4: steps 4 and 5, then R1, then the runbook of the older tag |
| 13 | E2 | C1 pass | `free` | L3, then L6 | L7, then R1, then paragraph 7 of the key check and step 1 of "Upgrade" |
| 14 | E2 | C1 pass | `moved` and a directory | L2, then L1 again | L7, then R1, then paragraph 7 of the key check and step 1 of "Upgrade" |
| 15 | E2 | C1 pass | no word | L5, then L1 again. Exit: the stop of L5 | L7, then R1, then paragraph 7 of the key check and step 1 of "Upgrade" |
| 16 | E2 | C2 `invalid` or `777` | `free` | L3, then L6 | L8, then L1 for the next copy. With no copy left, the row of C4 |
| 17 | E2 | C2 `invalid` or `777` | `moved` and a directory | L2, then L1 again | L8, then L1 for the next copy. With no copy left, the row of C4 |
| 18 | E2 | C2 `invalid` or `777` | no word | L5, then L1 again. Exit: the stop of L5 | L8, then L1 for the next copy. With no copy left, the row of C4 |
| 19 | E2 | C3 `unreadable` or another failure | `free` | L3, then L6 | L9, then sub-step 3 again on the same file, with no new restore. Exit: the last sentences of L9 |
| 20 | E2 | C3 `unreadable` or another failure | `moved` and a directory | L2, then L1 again | L9, then sub-step 3 again on the same file, with no new restore. Exit: the last sentences of L9 |
| 21 | E2 | C3 `unreadable` or another failure | no word | L5, then L1 again. Exit: the stop of L5 | L9, then sub-step 3 again on the same file, with no new restore. Exit: the last sentences of L9 |
| 22 | E2 | C4 no copy left | `free` | L4. Step 4 only after `free` and the agreement of the owner | L10, step 2, step 3. After L4: steps 4 and 5, then R1, then paragraph 7 of the key check and step 1 of "Upgrade" |
| 23 | E2 | C4 no copy left | `moved` and a directory | L2, then the command of step 3 again | L10, step 2, step 3. After L4: steps 4 and 5, then R1, then paragraph 7 of the key check and step 1 of "Upgrade" |
| 24 | E2 | C4 no copy left | no word | L5, then the command of step 3 again. Exit: the stop of L5 | L10, step 2, step 3. After L4: steps 4 and 5, then R1, then paragraph 7 of the key check and step 1 of "Upgrade" |
| 25 | E3 | C1 pass | `free` | L3, then L6 | L7, then R2, then step 1 of the block and, after a pass, step 7 of "Upgrade" |
| 26 | E3 | C1 pass | `moved` and a directory | L2, then L1 again | L7, then R2, then step 1 of the block and, after a pass, step 7 of "Upgrade" |
| 27 | E3 | C1 pass | no word | L5, then L1 again. Exit: the stop of L5 | L7, then R2, then step 1 of the block and, after a pass, step 7 of "Upgrade" |
| 28 | E3 | C2 `invalid` or `777` | `free` | L3, then L6 | L8, then L1 for the next copy. With no copy left, the row of C4 |
| 29 | E3 | C2 `invalid` or `777` | `moved` and a directory | L2, then L1 again | L8, then L1 for the next copy. With no copy left, the row of C4 |
| 30 | E3 | C2 `invalid` or `777` | no word | L5, then L1 again. Exit: the stop of L5 | L8, then L1 for the next copy. With no copy left, the row of C4 |
| 31 | E3 | C3 `unreadable` or another failure | `free` | L3, then L6 | L9, then sub-step 3 again on the same file, with no new restore. Exit: the last sentences of L9 |
| 32 | E3 | C3 `unreadable` or another failure | `moved` and a directory | L2, then L1 again | L9, then sub-step 3 again on the same file, with no new restore. Exit: the last sentences of L9 |
| 33 | E3 | C3 `unreadable` or another failure | no word | L5, then L1 again. Exit: the stop of L5 | L9, then sub-step 3 again on the same file, with no new restore. Exit: the last sentences of L9 |
| 34 | E3 | C4 no copy left | `free` | L4. Step 4 only after `free` and the agreement of the owner | L10, step 2, step 3. After L4: steps 4 and 5, then R2, then step 1 of the block and, after a pass, step 7 of "Upgrade" |
| 35 | E3 | C4 no copy left | `moved` and a directory | L2, then the command of step 3 again | L10, step 2, step 3. After L4: steps 4 and 5, then R2, then step 1 of the block and, after a pass, step 7 of "Upgrade" |
| 36 | E3 | C4 no copy left | no word | L5, then the command of step 3 again. Exit: the stop of L5 | L10, step 2, step 3. After L4: steps 4 and 5, then R2, then step 1 of the block and, after a pass, step 7 of "Upgrade" |

The rows meet the four rules of the owner:

- No row restores more than the key file. L6 restores only the key file of one copy and no other file.
- No row skips the notice of a kept directory. L2 gives the owner the name at each output `moved`, before any branch.
- No row reaches step 4 without `free` and the agreement of the owner. Only L4 leads to step 4.
- Each repeat has an exit. L2 ends when the next run prints `free`, because one operator works (ADR-0238 (s)). L5 ends with its stop.
- L9 ends when the cause is fixed or the copy fails. L8 ends when no copy is left.
- When the owner does not agree in L4, the upgrade stays stopped, and `app` keeps running.

#### D13.3 Key check (V5C-02, V5O-01, V5O-06, ADR-0238 (a), (p))

The text from the line before the fence of the key check up to step 1 of "Upgrade" becomes:

Paragraph 1:

- ``Before step 1, run the check of the PLC credential key as `root`:``

Fence:

```bash
if test -f "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -s "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; then printf 'exit 0\n'; else printf 'exit 1\n'; fi
```

Paragraph 2:

- ``The check passes only when the output is `exit 0`. Stop the upgrade when the check fails.``
- ``The check runs before any change of `.env` or of the database.``

Paragraph 3:

- ``When the output has no line `exit`, the shell did not run the check, for example without the variable `RECIPE_SECRETS_DIR`.``
- ``Change into the directory `deploy/` that started the running `app`. Load the values of `.env` with `. ./.env`. Then run the check again.``

Paragraph 4:

- ``After a failed check, do not stop, restart, or recreate `app`.``
- `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- `Then do step 1 of [Create a new PLC credential key](#create-a-new-plc-credential-key). Step 1 restores and checks the key file of each copy.`
- `Do the other steps of that section only when no copy passes step 1.`

Paragraph 5:

- ``One operator does this check and that section. No other person writes to `RECIPE_SECRETS_DIR` during that time (ADR-0238 (s)).``

Paragraph 6:

- `After the check passes, do steps 1 to 3 of the text block "Key file of step 6" (ADR-0238 (p)).`
- ``Continue only when step 2 prints `valid` and step 3 prints `400 65532`.``
- ``When `plc_credential_key` is a symbolic link, the output of step 3 starts with `777`.``
- ``After `invalid`, or an output of step 3 that starts with `777`, do the steps of a failed check above.``
- `After another output, fix the cause and do steps 1 to 3 again.`
- `A regular file that passes also passes the size check, the line count, and the owner check of the runbook of an older tag.`

Paragraph 7:

- `Before step 1, do the check of the text block "Manifest key file before step 1" and run the "Probe of the previous image".`
- `Both are after step 24. An upgrade from 0.10.0 creates no secret file (ADR-0238 (e)).`

Paragraph 8:

- ``Before step 1, also run `perl -v`. The form check of the text block "Key file of step 6" needs it. Install Perl from the distribution if the command fails.``

- Paragraph 3 uses "Change into", as each other return point does (V5O-06).
- Paragraph 4 names the key file of each copy as the object of the restore (V5O-01).
- Paragraph 6 applies at each place of the key check: before step 1 and before the runbook of an older tag (V5C-02).
  - Steps 1 to 3 of the block set the owner and the mode, check the form, and read the owner and the mode. None of them writes a key.
- A symbolic link to a valid file passes the key check and the form check. `stat -c '%a %u'` of step 3 reads the link, so its output starts with `777`.
  - A scratch run with GNU coreutils 9.12 printed `777 1000` for such a link. The size check `stat -c '%s'` of tags `v0.9.0` and `v0.10.0` printed `11`, the length of the link.
  - D12.3 said: "A valid file also passes the size check and the line count of the older runbook."
  - That sentence was false for a link. D13.3 drops it.
- A regular file that passes steps 1 to 3 has 64 or 65 bytes and one line of 64 hex characters. It also has the owner `65532` and the mode `0400`.
  - The blocks of tags `v0.9.0` and `v0.10.0` then pass.
- A link now fails before step 1 of "Upgrade" too. The block of step 6 of "Upgrade" meets a link only when the file changes after the check.
- Paragraph 6 names no release literal and no "ADR-0238 (a)". In the dry run, the referral tests of `test_start_release_text.py` and `test_upgrade_path_text.py` pass.

#### D13.4 Section "Create a new PLC credential key" (V5O-01, V5C-01, V5O-05, V5C-02, V5C-03, V5C-10, V5O-06)

The section gets this text. Step 1, the text after the fence of step 3, and step 6 change. The fences of steps 3, 4, and 5 do not change, so probe P1c stays valid:

Paragraph 1:

- `### Create a new PLC credential key`

Paragraph 2:

- `A new key cannot open a stored PLC password of the old key. A person must enter each live machine's stored password again.`
- ``One operator does this section. No other person writes to `RECIPE_SECRETS_DIR` during this section (ADR-0238 (s)).``

Paragraph 3:

- ``Run steps 1, 3, and 4 as `root`. Run them in the directory `deploy/` that step 6 names for the place where the check failed.``
- ``First load the values of its `.env` with `. ./.env`.``

Paragraph 4:

- ``1. Search each copy of the secret files for the key file `plc_credential_key`.``
- indent 3: `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- indent 3: ``When `plc_credential_key` is a symbolic link, write down the file that the link names.``
- indent 3: `That file is also a copy of the key file.`
- indent 3: `Try the key file of each copy once. For each copy, do these sub-steps:`
- indent 3: ``1. Run the command of step 3 until it prints `free`.``
- indent 3: ``2. Restore only the key file of that copy to `RECIPE_SECRETS_DIR`, with the name `plc_credential_key`. Restore no other file.``
- indent 3: `3. Do steps 1 to 3 of the text block "Key file of step 6" on that file. Do not do its step 4.`
- indent 3: ``4. When step 2 prints `valid` and step 3 prints `400 65532`, the copy passes. Go back to the place that step 6 names. Do not do steps 2 to 7 of this section.``
- indent 3: ``5. When step 2 prints `invalid`, or step 3 prints an output that starts with `777`, the copy fails. Try the next copy from sub-step 1. Do not restore a copy a second time.``
- indent 3: ``6. After `unreadable`, another output, or an error of a command, fix the cause. Then do sub-step 3 again on the same file. When you cannot fix the cause, the copy fails. Try the next copy from sub-step 1.``

Paragraph 5:

- indent 3: `Continue at step 2 only when each copy failed or no copy exists (ADR-0236 (c)).`
- ``2. Tell the persons with the permission `MachineManage` to enter no PLC password until the upgrade ends.``
- ``3. Free the name `plc_credential_key`. The command never deletes or overwrites a file or a directory.``
- indent 3: ``The output is `free`, or `moved` and the name of a new directory:``

Fence:

```bash
if test -e "${RECIPE_SECRETS_DIR:?}/plc_credential_key" || test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; then kept=$(mktemp -d "${RECIPE_SECRETS_DIR:?}/plc_credential_key.kept.XXXXXX") && mv -T -- "${RECIPE_SECRETS_DIR:?}/plc_credential_key" "${kept:?}/plc_credential_key" && printf 'moved %s\n' "$kept"; else printf 'free\n'; fi
```

Paragraph 6:

- ``After `moved`, the moved file can hold the real key, for example a key with CRLF line ends.``
- `Keep that directory. Give the owner its name. Then run the command again.`

Paragraph 7:

- ``After the output `free` in sub-step 1 of step 1, go back to sub-step 2 of step 1.``
- ``After the output `free` in step 3, give the owner the name of each copy that failed in step 1.``
- `Also give the owner the output that made each of those copies fail.`
- ``Continue at step 4 only when the output is `free` and the owner agrees to a new key.``

Paragraph 8:

- `When the command prints no word, it failed. Keep every file. Fix the cause. Then run the command again.`
- ``When you cannot fix the cause, stop the upgrade. Keep `app` running, and tell the owner.``

Paragraph 9:

- `4. Create the new key on purpose, in the form of step 2 of [Create the secret files](#create-the-secret-files).`
- indent 3: `The command writes the key into a new private file and checks its form.`
- indent 3: ``It sets the owner `65532` and the mode `0400`, as in step 7 of "Create the secret files".``
- indent 3: ``Then `ln -T` gives the file the name `plc_credential_key`. The output is `created`:``

Fence:

```bash
new=$(mktemp "${RECIPE_SECRETS_DIR:?}/plc_credential_key.new.XXXXXX") && openssl rand -hex 32 > "${new:?}" && test "$(perl -e 'my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; defined $n or do { print "unreadable\n"; exit 1 }; $n or last } print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "${new:?}")" = valid && chown 65532 "${new:?}" && chmod 0400 "${new:?}" && ln -T -- "${new:?}" "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && rm -- "${new:?}" && printf 'created\n'
```

Paragraph 10:

- `When the command prints no word, it failed. Keep every file. Fix the cause. Then do steps 3 and 4 again.`
- ``A failed try can leave a file `plc_credential_key.new.*`. Keep it until the owner decides.``

Paragraph 11:

- `5. Run the query below. Keep the list.`

Fence:

```bash
docker compose exec -T -u postgres db psql -d recipe -v ON_ERROR_STOP=1 <<'SQL'
SELECT machine.code
FROM plc_connection
JOIN machine ON machine.id = plc_connection.machine_id
WHERE plc_connection.password_sealed IS NOT NULL
  AND machine.archived_at IS NULL
ORDER BY machine.code;
SQL
```

Paragraph 12:

- `The list holds only live machines with stored passwords, and no route opens any unreadable password that an archived machine keeps (ADR-0237).`

Paragraph 13:

- `6. Run the check of the PLC credential key again, at the place where it failed. Do the one item that applies:`
- indent 3: `- The check failed before step 1 of [Upgrade](#upgrade) or before the runbook of an older tag.`
- indent 5: ``Change into the directory `deploy/` that started the running `app`. Load the values of its `.env` with `. ./.env`.``
- indent 5: `Run the check there. Then do steps 1 to 3 of the text block "Key file of step 6".`
- indent 3: `- Step 4 of the text block "Key file of step 6" stopped step 6 of "Upgrade".`
- indent 5: ``Change into the directory `deploy/` of the new release. Load the values of its `.env` with `. ./.env`.``
- indent 5: `Then go back to step 1 of that block. Do not run the check of the PLC credential key.`
- indent 5: ``Steps 1 to 5 of "Upgrade" are done, and that `.env` holds the new tag.``

Paragraph 14:

- indent 3: ``The new `app` reads the new key at its start (ADR-0236 (d)).``
- indent 3: `After the last step of the upgrade, go back to step 7 of this section.`
- indent 3: `On an installation before 0.10.0, that last step is step 24 of the upgrade to 0.10.1.`
- ``7. Tell the persons with the permission `MachineManage` that the stop in step 2 ends now.``
- indent 3: ``After the upgrade, a person with `MachineManage` enters the PLC password again in the connection form of each listed machine.``

Paragraph 15:

- ``Until a person enters the password again, the connection document of a listed machine gives `500 E-WEB-014` (ADR-0236 (da)).``

- Sub-step 2 restores only the key file of one copy (V5O-01). A copy of the secret files also holds `deploy/.env` and the database passwords. Sub-step 2 changes none of them.
- Sub-step 3 does steps 1 to 3 of the block and not its step 4. Sub-steps 4 to 6 give one route for each result (V5C-01, V5O-05).
- The output `unreadable` never counts as a bad key. The operator fixes the cause and checks the same file again.
  - Only a cause that the operator cannot fix makes the copy fail. The owner then gets the name and the output of that copy (L4 of D13.2).
- After the output `free` in sub-step 1, the operator goes back to sub-step 2 and not to step 1 (V5O-05).
- Each output `moved` gives the owner the name of the kept directory at once, before any branch (V5C-03).
- When `plc_credential_key` is a symbolic link, the file of the link is a copy of the key file. The command of step 3 moves the link and not its file (V5C-02).
- Step 6 has two items. Each item starts with its condition as one sentence, so no sentence of step 6 has more than 20 words (V5C-10, V5O-06).
  - The second item names step 4 of the block in step 6 of "Upgrade". A copy that fails in step 1 is not that stop (V5O-05).
- No item of steps 1 and 6 has more than six sentences.

#### D13.5 Other fixes (V5C-04, V5O-04, V5O-06)

D13 replaces two rows of the table of D12.2 (V5C-04). Part 4 of step 12 and the case "Step 11 fails" permit a forward fix or a restore (ADR-0083):

| Route | Return point | Directory and `.env` |
|---|---|---|
| Failed `migrate` of a release with a migration (step 12, part 4) | No return. The operator chooses a forward fix or a restore of the `_premigrate` set (ADR-0083) | Not applicable |
| A section of "Rollback" | No return to "Upgrade". The paragraph of D12.5 sends a failed `backup-premigrate` or `migrate` to step 12 | Not applicable |

- The requirement "Key file check of the upgrade" of the delta spec names the path of the PLC key file (V5O-04). It no longer names each key path.
  - The path of `backup_manifest_key` keeps its form.
- ADR-0236 and ADR-0238 use "goes back to" in their Status lines, as item (r) does (V5O-06).
  - Their rows in `docs/adr/README.md` and the decision map entry of 0238 do the same.

#### D13.6 Checks of the text tests

- `deploy/ci/test_plc_key_recovery_text.py` compares the texts of D13.3 and D13.4 with the runbook. `KEY_TEXT_LINES` and `NEW_KEY_ITEMS` get the texts of D13. New negative cases:
  - Sub-step 2 says "Restore the copy to `RECIPE_SECRETS_DIR`." (V5O-01).
  - Sub-step 3 says "steps 1 to 4" and has no "Do not do its step 4." (V5C-01). Sub-step 6 has no exit for a cause that the operator cannot fix (V5C-01).
  - The line after `free` in sub-step 1 goes back to step 1 (V5O-05). The text after the fence of step 3 has no "Give the owner its name." (V5C-03).
  - Paragraph 6 of the key check continues after `valid` alone. Step 1 has no sentence on the file of a link (V5C-02).
  - Each negative case that names a changed line of D12 gets the line of D13. The dry run lists them in `fix-plan-6.md`.
- `deploy/ci/test_plc_key_commands_text.py` gets one more check (V5C-08, V5O-02). It does not depend on the Markdown structure:
  - The check ignores each line that equals a line of the fence allow-list. It also ignores each code span of the span allow-list.
  - No other part of the runbook may hold `plc_credential_key`.
  - Negative cases: an indented code block, a `~~~` fence in a block quote, and a line indented with tabs.
  - More negative cases: a quoted fence with `wc -c plc_credential_key`, and a block quote in a list item.
  - The check also refuses a sentence that names the key without a code span. It does not refuse a glob or a copy of a directory without the key name (V5O-03, known gap).
  - The prototype of the design step found no hit on the runbook of `e5775d20` and on the runbook after D13.
- `deploy/ci/test_rollback_path_text.py` names D12.5 in the docstring, the message, and the negative assertion of the paragraph after the two paths. The combined test gets a name that states its behavior (V5C-11).
- Ruff reports no diagnostic on a line that this change added after `ae11656c` in `deploy/ci/` (V5C-12). The script `verify5/ruff_added.py` of the archive lists them. Each expected string keeps its bytes.
- `verify5/muts_d13.json` has no mutation for V5C-04, V5O-04, V5C-11, V5C-12, and the ADR part of V5O-06. No text test reads those lines.
- After the last task of section 9, the orchestrator runs the mutation sets of task 8.7 and `verify5/muts_d13.json` on a scratch copy. Each mutation must fail a test, except a "NOT APPLIED" one.

#### D13.7 No probe P1e

- No command changes. The fences of the key check and of the block "Key file of step 6" stay byte-equal.
  - The fences of steps 3 to 5 of the new-key section stay byte-equal too. Probes P1c and P1d stay valid.
- The scratch run of `stat` on a link in D13.3 checks a fact of an existing command. It is not a probe of a new command.

### D14. Fixes of the route-table check

The route-table check of section 9 has the findings V6O-01 to V6O-06 and V6C-01 to V6C-07. The owner decided these items on 2026-12-04:

- The key check fails for a symbolic link. The operator then goes to step 1 of the new-key section. Step 3 there moves the link into a kept directory.
- The file that the link names counts as a copy of the key file, so step 1 can restore it as a regular file.
- Each route to step 1 of the block "Key file of step 6" passed the new key check. Or the key name holds a regular file that the new-key section wrote. D14.5 shows each route.
- Section 10 also fixes V6O-01, V6O-02, V6C-02, and V6O-03. D14.1 lists the known gaps. A LOW finding gets a fix only when a text of section 10 rewrites its sentence.
- No review follows section 10. Probe P1e, the mutation sets, and the gates check it.
- The decisions of D11, D12, and D13 stay.

D14 replaces the text of D13.3 and paragraph 4 of D13.4. D14.5 replaces 9 rows of the table of D13.2 and adds 9 rows. The other texts of D13 stay.
The format of D10 applies to the runbook texts below. The design step built each runbook text again from its items and compared it with the runbook of a dry run.

#### D14.1 Verdicts

The design step checked each finding against the files of `7d14ec6f`. The archive file `fix-plan-7.md` gives the evidence of each verdict.

| Finding | Severity | Verdict | Item |
|---|---|---|---|
| V6C-01 | CRITICAL | accept | D14.2, D14.3, D14.4, D14.5, delta spec |
| V6C-02 | HIGH | accept | D14.2, D14.5, delta spec |
| V6O-04 | LOW | duplicate of V6C-02. The fix of V6C-02 rewrites its sentence | D14.2 |
| V6O-01 | MEDIUM | accept | D14.7 |
| V6O-02 | MEDIUM | accept | D14.4, D14.5, delta spec |
| V6O-03 | MEDIUM | accept | D14.6, delta spec |
| V6C-05 | MEDIUM | duplicate of V6O-03 | D14.6 |
| V6C-03, V6C-04 | HIGH | known gap | none |
| V6C-06, V6C-07 | MEDIUM | known gap | none |
| V6O-05, V6O-06 | LOW | known gap | none |

The release notes of 0.10.1 list these known gaps in addition to the gaps of D13.1. Release 0.10.1 does not fix them:

- Sub-step 3 of step 1 of the new-key section can give a command error and also the outputs `valid` and `400 65532`. That result matches sub-steps 4 and 6 (V6C-03).
- When `mv` of step 3 of the new-key section succeeds and `printf` fails, the next run prints `free`. No line then gives the owner the name of the kept directory (V6C-04).
- Two scenarios of the delta spec give different next steps for the output `unreadable` of a restored copy (V6C-06).
- The key name check of `test_plc_key_commands_text.py` ignores an allowed code span also inside an indented code block (V6C-07).
- Step 6 of the new-key section starts its first item with a condition. That condition names only a failed check and not a failed step of the block (V6O-05).
- ADR-0238 (r) says that step 6 names three return points. Step 6 has two items for these three places (V6O-06).

#### D14.2 Key check (V6C-01, V6C-02, V6O-04, ADR-0238 (a), (p))

The text from the line before the fence of the key check up to step 1 of "Upgrade" becomes:

Paragraph 1:

- ``Before step 1, run the check of the PLC credential key as `root`:``

Fence:

```bash
if ! test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -f "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -s "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; then printf 'exit 0\n'; else printf 'exit 1\n'; fi
```

Paragraph 2:

- ``The check passes only when the output is `exit 0`. Stop the upgrade when the check fails.``
- ``The check runs before any change of `.env` or of the database.``

Paragraph 3:

- ``When the output has no line `exit`, the shell did not run the check, for example without the variable `RECIPE_SECRETS_DIR`.``
- ``Change into the directory `deploy/` that started the running `app`. Load the values of `.env` with `. ./.env`. Then run the check again.``

Paragraph 4:

- ``After a failed check, do not stop, restart, or recreate `app`.``
- `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- `Then do step 1 of [Create a new PLC credential key](#create-a-new-plc-credential-key). Step 1 restores and checks the key file of each copy.`
- `Do the other steps of that section only when no copy passes step 1.`

Paragraph 5:

- ``One operator does this check and that section. No other person writes to `RECIPE_SECRETS_DIR` during that time (ADR-0238 (s)).``

Paragraph 6:

- `After the check passes, do steps 1 to 3 of the text block "Key file of step 6" (ADR-0238 (p)).`
- ``Continue only when step 2 prints `valid` and step 3 prints `400 65532`.``
- ``After `invalid`, do the steps of a failed check above.``
- `After another output, fix the cause. Then run the check and do steps 1 to 3 again.`
- `When you cannot fix the cause, do the steps of a failed check above.`
- `A regular file that passes also passes the size check, the line count, and the owner check of the runbook of an older tag.`

Paragraph 7:

- `Before step 1, do the check of the text block "Manifest key file before step 1" and run the "Probe of the previous image".`
- `Both are after step 24. An upgrade from 0.10.0 creates no secret file (ADR-0238 (e)).`

Paragraph 8:

- ``Before step 1, also run `perl -v`. The form check of the text block "Key file of step 6" needs it. Install Perl from the distribution if the command fails.``

- The fence starts with `! test -L`. `test -L` does not follow a link, so a symbolic link at the key name gives `exit 1` (V6C-01).
  - A link to a valid file, a link to a directory, and a link to no file all fail. Probe P1e of D14.3 checks each case.
  - `!` negates one command of the `&&` list. The `if` form keeps the two outputs `exit 0` and `exit 1`, also in a shell with `set -e`.
- A link therefore never reaches step 1 of the block after the check. Paragraph 6 drops the sentence on a link and the branch of `777`.
- The retry of paragraph 6 runs the check again before steps 1 to 3. So step 1 of the block never meets a name that the check did not pass.
- The new line after the retry gives an exit for a cause that the operator cannot fix (V6C-02, V6O-04).
  - The file then goes to step 1 of the new-key section. Step 3 there moves it into a kept directory, and the owner gets its name.
- Paragraph 3 keeps the new load of `.env` for an output without a line `exit`.
- These places hold the same fence: the runbook, ADR-0238 (a), D14.2, and `verify6/p1e/check.sh` of the release archive.
  - The tests hold it too: `KEY_FENCE` of `test_plc_key_recovery_text.py` and of `test_start_release_text.py`, `key_check` of `test_runbook_text.py`, and `FENCE_ALLOW_LIST` of `test_plc_key_commands_text.py`.
  - `test_runbook_text.py` has 800 lines. Its constant `key_check` keeps its two lines, so the file keeps 800 lines.

#### D14.3 Probe P1e of the key check

The archive holds `verify6/p1e/p1e.py` and `verify6/p1e/check.sh` in the form of P1d. `check.sh` holds the fence of D14.2.
Each row runs the fence in `bash --norc` on a scratch directory. Each row also compares the names, the modes, the owners, and the bytes of the files before and after the run.

| Row | Key name | Shell | Variable | Expected output |
|---|---|---|---|---|
| K1 | valid regular file | `-s` | set | `exit 0` |
| K2 | missing | `-s` | set | `exit 1` |
| K3 | empty regular file | `-s` | set | `exit 1` |
| K4 | directory | `-s` | set | `exit 1` |
| K5 | link to a valid file | `-s` | set | `exit 1` (P1d: `exit 0`) |
| K6 | link to no file | `-s` | set | `exit 1` |
| K7 | link to an empty file | `-s` | set | `exit 1` |
| K8 | empty regular file | `-e -s` | set | `exit 1` |
| K9 | missing | `-e -s` | set | `exit 1` |
| K10 | valid regular file | `-s` | unset | no line `exit` |
| K11 | valid regular file | `-i -s` | unset | no line `exit` |
| K12 | valid regular file | `-e -s` | unset | no line `exit` |
| K13 | link to a directory | `-s` | set | `exit 1` |
| K14 | link to a valid file | `-e -s` | set | `exit 1` |
| K15 | link to no file | `-e -s` | set | `exit 1` |
| K16 | link to a directory | `-e -s` | set | `exit 1` |
| K17 | valid regular file | `-i -s` | set | `exit 0` |
| K18 | link to a valid file | `-i -s` | set | `exit 1` |
| K0 | empty regular file, form without `if` | `-e -s` | set | no line `exit` |

- Each row also expects no change of a file. K0 shows again why the check needs the `if` form.
- The design step ran P1e as a normal user on 2026-12-04. Each row passed. The old fence of P1d gave `exit 0` in rows K5, K14, and K18.
- The orchestrator runs P1e as `root` before task 10.1. A failed row stops section 10.

#### D14.4 Step 1 of the section "Create a new PLC credential key" (V6C-01, V6O-02)

Paragraph 4 of D13.4 becomes the text below. The other paragraphs of D13.4 stay. The fences of steps 3, 4, and 5 do not change, so probe P1c stays valid:

Paragraph 4:

- ``1. Search each copy of the secret files for the key file `plc_credential_key`.``
- indent 3: `For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).`
- indent 3: ``When `plc_credential_key` is a symbolic link, write down the file that the link names.``
- indent 3: `That file is also a copy of the key file.`
- indent 3: `Try the key file of each copy once. For each copy, do these sub-steps:`
- indent 3: ``1. Run the command of step 3 until it prints `free`.``
- indent 3: ``2. Restore only the key file of that copy to `RECIPE_SECRETS_DIR`, as a regular file with the name `plc_credential_key`. Restore no other file.``
- indent 3: `3. Do steps 1 to 3 of the text block "Key file of step 6" on that file. Do not do its step 4.`
- indent 3: ``4. When step 2 prints `valid` and step 3 prints `400 65532`, the copy passes. Go back to the place that step 6 names. Do not do steps 2 to 7 of this section.``
- indent 3: ``5. When step 2 prints `invalid`, or step 3 prints an output that starts with `777`, the copy fails. Try the next copy from sub-step 1. Do not restore a copy a second time.``
- indent 3: ``6. After `unreadable`, another output, or an error of a command of sub-step 3, fix the cause. Then do sub-step 3 again on the same file.``
- indent 6: `After an error of the restore in sub-step 2, fix the cause. Then do sub-steps 1 and 2 again for the same copy.`
- indent 6: `A restore that gave an error does not count as the one try of that copy.`
- indent 6: `When you cannot fix the cause, the copy fails. Try the next copy from sub-step 1.`

- Sub-step 2 restores the key file as a regular file (V6C-01). The file that a link names gets its bytes at the key name, and no link goes back to that name.
- Sub-step 6 gives an error of the restore its own route (V6O-02). Sub-step 1 first moves a partial file into a kept directory, and the owner gets its name.
  - A restore that gave an error is not the one try of the copy. So "Do not restore a copy a second time" of sub-step 5 does not apply to it.
  - The last line of sub-step 6 is the exit of both repeats.
- Sub-step 5 keeps the branch of `777`. After sub-steps 1 and 2, only a restore against the text of sub-step 2 can put a link at the name.

#### D14.5 Route table (V6C-01, V6C-02, V6O-02)

The entry points, the copy results, and the lines of D13.2 stay, with these changes:

- E1 and E2 now also start when the key check meets a symbolic link. They also start when the operator cannot fix the cause of another output of steps 1 to 3.
- C3: step 2 prints `unreadable`, or a command of sub-step 3 gives another output or an error.
- C5 is new: the restore of sub-step 2 gives an error.
- L6: sub-steps 2 and 3:
  - "2. Restore only the key file of that copy to `RECIPE_SECRETS_DIR`, as a regular file with the name `plc_credential_key`. Restore no other file."
  - "3. Do steps 1 to 3 of the text block "Key file of step 6" on that file. Do not do its step 4."
- L9: the first line of sub-step 6: "6. After `unreadable`, another output, or an error of a command of sub-step 3, fix the cause. Then do sub-step 3 again on the same file."
- L11: the second and third lines of sub-step 6:
  - "After an error of the restore in sub-step 2, fix the cause. Then do sub-steps 1 and 2 again for the same copy."
  - "A restore that gave an error does not count as the one try of that copy."
- L12: the last line of sub-step 6: "When you cannot fix the cause, the copy fails. Try the next copy from sub-step 1."

These rows replace the rows of D13.2 with the same number. Rows 37 to 45 are new:

| Row | Entry | Copy result | Output of the command of step 3 | Next line after that output | Next line after the copy result |
|---|---|---|---|---|---|
| 7 | E1 | C3 `unreadable` or another failure | `free` | L3, then L6 | L9, then sub-step 3 again on the same file, with no new restore. Exit: L12 |
| 8 | E1 | C3 `unreadable` or another failure | `moved` and a directory | L2, then L1 again | L9, then sub-step 3 again on the same file, with no new restore. Exit: L12 |
| 9 | E1 | C3 `unreadable` or another failure | no word | L5, then L1 again. Exit: the stop of L5 | L9, then sub-step 3 again on the same file, with no new restore. Exit: L12 |
| 19 | E2 | C3 `unreadable` or another failure | `free` | L3, then L6 | L9, then sub-step 3 again on the same file, with no new restore. Exit: L12 |
| 20 | E2 | C3 `unreadable` or another failure | `moved` and a directory | L2, then L1 again | L9, then sub-step 3 again on the same file, with no new restore. Exit: L12 |
| 21 | E2 | C3 `unreadable` or another failure | no word | L5, then L1 again. Exit: the stop of L5 | L9, then sub-step 3 again on the same file, with no new restore. Exit: L12 |
| 31 | E3 | C3 `unreadable` or another failure | `free` | L3, then L6 | L9, then sub-step 3 again on the same file, with no new restore. Exit: L12 |
| 32 | E3 | C3 `unreadable` or another failure | `moved` and a directory | L2, then L1 again | L9, then sub-step 3 again on the same file, with no new restore. Exit: L12 |
| 33 | E3 | C3 `unreadable` or another failure | no word | L5, then L1 again. Exit: the stop of L5 | L9, then sub-step 3 again on the same file, with no new restore. Exit: L12 |
| 37 | E1 | C5 error of the restore | `free` | L3, then L6 | L11, then L1 and L6 again for the same copy. Exit: L12 |
| 38 | E1 | C5 error of the restore | `moved` and a directory | L2, then L1 again | L11, then L1 and L6 again for the same copy. Exit: L12 |
| 39 | E1 | C5 error of the restore | no word | L5, then L1 again. Exit: the stop of L5 | L11, then L1 and L6 again for the same copy. Exit: L12 |
| 40 | E2 | C5 error of the restore | `free` | L3, then L6 | L11, then L1 and L6 again for the same copy. Exit: L12 |
| 41 | E2 | C5 error of the restore | `moved` and a directory | L2, then L1 again | L11, then L1 and L6 again for the same copy. Exit: L12 |
| 42 | E2 | C5 error of the restore | no word | L5, then L1 again. Exit: the stop of L5 | L11, then L1 and L6 again for the same copy. Exit: L12 |
| 43 | E3 | C5 error of the restore | `free` | L3, then L6 | L11, then L1 and L6 again for the same copy. Exit: L12 |
| 44 | E3 | C5 error of the restore | `moved` and a directory | L2, then L1 again | L11, then L1 and L6 again for the same copy. Exit: L12 |
| 45 | E3 | C5 error of the restore | no word | L5, then L1 again. Exit: the stop of L5 | L11, then L1 and L6 again for the same copy. Exit: L12 |

- After a repeat of L11, the copy gets one of the results C1 to C5 again, with the row of that result.
- The rules of D13.2 hold for the new rows. L6 restores only the key file, L2 gives the owner each kept directory, and only L4 leads to step 4.
- L11 ends when the restore gives no error. L12 ends it when the operator cannot fix the cause.

Each place that leads to step 1 of the block, with the state of the key name before `chown` and `chmod`:

| Place | Line that leads to step 1 of the block | State of the key name |
|---|---|---|
| B1 | Paragraph 6 of D14.2, first pass at E1 or E2 | The new check printed `exit 0` just before. The name is a regular file and not a link |
| B2 | Paragraph 6 of D14.2, retry after another output | The retry runs the check again. Only `exit 0` continues |
| B3 | R1, the first item of step 6 of the new-key section | R1 runs the check first. Paragraph 6 continues only after `exit 0`, and paragraph 4 handles `exit 1` |
| B4 | Step 6 of "Upgrade", the first pass (E3) | The check before step 1 passed in the same upgrade. Steps 1 to 5 run no command on the key name |
| B5 | Step 4 of the block, retry after another failure | As B4. The lead of the block says "Never replace an existing file", and one operator works (ADR-0238 (s)) |
| B6 | Sub-step 3 of step 1 of the new-key section, and its repeat in L9 | Sub-step 1 printed `free` just before. Sub-step 2 then restored the key file as a regular file (L6) |
| B7 | R2 after a copy passed | The file of B6 |
| B8 | R2 after step 4 of the new-key section | Step 4 printed `created`. `mktemp` made a regular file, and `ln -T` gave it the name after `free` (probe P1c) |

- B4 and B5 also hold after part 4 of step 12, which starts the upgrade again at step 1. No step after the check writes the key name.
  - The allow-list test of `test_plc_key_commands_text.py` shows this. Only the fences of the block and of the new-key section name the key.
- Before the runbook of an older tag, the check of E1 now fails a link. So the `chown` of tags `v0.9.0` and `v0.10.0` never meets a link either.
- B6 depends on the text of sub-step 2. The design keeps that text and adds no new command (decision 2 of D13).

#### D14.6 Other fixes (V6O-03, V6C-05)

- ADR-0238 (r) and the scenario "A copy that the form check cannot read" now limit one notice to the route to step 4. Before step 4, the owner gets the name and the output of each failed copy, as L4 of D13.2 says.
- The runbook does not change for V6O-03. A copy that fails and a later copy that passes give the owner only the names of the kept directories (L2).
- ADR-0238 (a) and the Status lines of ADR-0236 and ADR-0238 state that a link fails the key check. Their rows and the map entry in `docs/adr/README.md` state it too.
- Item (r) of ADR-0238 states the restore as a regular file and the route of an error of the restore.

#### D14.7 Checks of the text tests

- `deploy/ci/test_plc_key_recovery_text.py` compares the runbook with D14.2 and with D13.4 after the change of D14.4.
  - `KEY_FENCE` and `KEY_TEXT_LINES` get the text of D14.2. `NEW_KEY_ITEMS` gets paragraph 4 of D14.4, with the indent of each line.
  - New negative cases: the mutations D14M01 to D14M05 and D14M07 of `verify6/muts_d14.json`, as changes in memory.
  - Each existing negative case that names a changed line gets the line of D14. The dry run lists them in `fix-plan-7.md`.
- `deploy/ci/test_runbook_text.py` and `deploy/ci/test_start_release_text.py` get the fence of D14.2 in place. Neither file gets a new line.
- `deploy/ci/test_plc_key_commands_text.py` gets the fence of D14.2 in `FENCE_ALLOW_LIST` (V6O-01).
  - The check of the key name skips an allow-list line only when the line before it does not end with `\`. A continued line counts as part of the command before it.
  - Negative case: the text of D14M06 at the end of the runbook, with no final line feed.
  - Negative case: a line `tee \` before the `chmod` line of the block.
  - The prototype of the design step passed on the runbook after D14 and failed on both negative cases.
- `verify6/muts_d14.json` has one or more mutations for each accepted finding with a text test. V6O-03 gets none, because no text test reads ADR-0238 or the delta spec.
- After the last task of section 10, the orchestrator runs the mutation sets of task 9.6 and `verify6/muts_d14.json` on a scratch copy.
  - D13M01 then gives "NOT APPLIED", because D14.4 rewrites its line. D14M04 tests the new line.
  - Each other mutation must fail a test.

## Risks / Trade-offs

- [Three rollbacks now use the subsection "Start steps of both rollbacks".] → The owner decided to keep the heading and its anchor.
  - So no link breaks. The text below the heading names each rollback that uses it.
- [A form of 0.10.1 holds `machine_id`. After a rollback, 0.10.0 refuses it with `422 E-WEB-008`] → A test of tag `v0.10.0` shows the refusal before the use case. The rollback text tells each person to load the page again.
- [`test_upgrade_path_text.py` is at the limit of 800 lines] → Task 1.1 changes names in place and keeps the budget of D2. Every new check goes into a new file.
- [Other release edits change `CHANGELOG.md` and `Cargo.toml` at the same time] → This change edits `Cargo.toml` never and `CHANGELOG.md` only in tasks 4.11, 5.12, and 6.8.
- [The copy command ran only in probe P1, on one host with Docker 29.10.1] → Withdrawn with the recovery (D11.1). Release 0.10.1 has no copy command.
- [Probe P1b of D10.8] → P1b passed as `root` on 2026-12-04, with `fs.protected_hardlinks=1`, in a container of `debian:trixie-slim`. Each row gave the expected output, K5 included.
- [Probe P1c of D11.7] → P1c passed as `root` on 2026-12-04 in a container of `debian:trixie-slim`, with `fs.protected_hardlinks=1`. A change of the commands of steps 3 and 4 needs a new probe.
- [The form check needs `perl` on the Docker host] → The runbook tells the operator to run `perl -v` before step 1. Without `perl`, the check prints no word and fails.
- [The new-key section needs `ln -T` and `mv -T` of GNU on the Docker host] → The runbook already uses `stat -c` of GNU. Probe P1c runs each command on the host.
- [Review round 4 found two CRITICAL findings in the recovery section] → The section left release 0.10.1 (D11.1). A failed key check sends the operator to the copies of the secret files and to the new-key section.
- [No recovery of a lost key from a running `app` in 0.10.1] → A later release can bring the recovery back (ADR-0238 (o)).
- [A second person writes to `RECIPE_SECRETS_DIR` during the new-key section] → ADR-0238 (s) puts a second actor out of scope. `ln -T` never replaces a file.
- [Review round 5 finds a CRITICAL finding] → Round 5 found R5C-01. The owner decided on 2026-12-04 to fix it in this round, with a narrow check of the fixes and no round 6.
- [Probe P1d of D12.7] → The orchestrator runs P1d as `root` before task 8.1. A change of the fence of the key check needs a new probe.
- [The narrow check reads only the fixes of round 5] → Task 8.7 runs the mutation sets of rounds 3 to 5 again.
- [A restored copy runs the block twice] → Steps 1 to 4 of the block write no key (D12.2).
- [The owner does not answer before step 4 of the new-key section] → The upgrade stays stopped, and `app` keeps running. The key check text tells the operator not to stop, restart, or recreate `app`.
- [A failed key check of 0.9.0 leads to a new key] → The new-key section then runs on a database of 0.9.0.
  - The query of "Create a new PLC credential key" reads `plc_connection.password_sealed` and `machine.archived_at`. Both columns exist since migration `0012`.
- [The narrow verification of round 5 finds a CRITICAL finding] → It found V5O-01. The owner decided on 2026-12-04 to fix it in section 9.
  - After section 9, Opus and Codex check only the diff of section 9 against the route table of D13.2.
- [A symbolic link at the name `plc_credential_key`] → The key check prints `exit 1` (D14.2). The key check text sends the link to step 1 of the new-key section.
  - `chown` and `chmod` of the block follow a link. D14.5 shows that no route runs them on a link.
  - The file of the link counts as a copy of the key file. The command of step 3 moves the link and keeps its file.
- [Steps 1 to 3 of the block run before step 1 of the upgrade from 0.10.0] → They write no key.
  - They set the owner and the mode that step 6 of "Upgrade" also sets.
- [Each output `moved` gives the owner one more name] → A copy that fails leaves its file in a kept directory. The owner decides when to delete it.
- [Five test gaps stay in 0.10.1] → The release notes list them as known gaps (D13.1). No task fixes them.
- [The route-table check finds a CRITICAL finding] → It found V6C-01. The owner decided on 2026-12-04 to fix it in section 10, with no review after it.
  - Probe P1e, the mutation sets, and the gates check section 10.
- [Probe P1e of D14.3] → The orchestrator runs P1e as `root` before task 10.1. A change of the fence of the key check needs a new probe.
- [Six findings of the route-table check stay open] → The release notes list them as known gaps (D14.1). No task fixes them.
