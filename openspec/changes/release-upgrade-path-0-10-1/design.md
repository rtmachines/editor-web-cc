# Design

## Context

See `proposal.md`, section "Why". ADR-0238 records the decision. These documents hold the rules:

- ADR-0238 (a), (b): the start release 0.10.0, the key check of an installation of 0.9.0, and step 2 of the runbook section "Upgrade".
- ADR-0238 (f), (g): the rollback to 0.10.0 without a count, an adapter step, or a restore.
- ADR-0238 (h): the reference texts of the older rollbacks.
- ADR-0238 (i): the order of the archive, the commits, and the release check.
- ADR-0238 (j): the examples of a release tag and their item in `CONTRIBUTING.md`.
- ADR-0238 (m): `reliability.md` §7.10 checks the existing key file of `backup_manifest_key` before step 1.
- ADR-0234 (a) to (h): the upgrade from 0.9.0 with the runbook of tag `v0.10.0`. ADR-0234 (g) keeps the adapter step of a rollback to 0.9.0.
- ADR-0236 (a), (b): the key check before step 1 and the block "Key file of step 6". They do not change.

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
- A text test fails when the key check of an installation of 0.9.0 is missing.
- A text test fails when the rollback text to 0.10.0 is missing, holds a count, holds an adapter step, or holds a fence.
- A text test fails when the path selector or the start steps keep the old count rule or the old `.env` rule.
- A text test fails when an example of a release tag is missing or names a release other than 0.10.1.
- The adapter step checks of a rollback to 0.9.0 stay green and keep the release 0.9.0.

**Non-Goals:**

- No Rust test. No requirement needs a database or a binary. No test runs 0.10.0 against a form of 0.10.1.
- No change of `CHANGELOG.md` or `README.md` in this change. Other edits of the release write them.
- No change of the steps of `reliability.md` §7.10 except the key file sentence before step 1.

## Decisions

### D1. Shape of the delta

- The delta removes "Start release of the upgrade to 0.10.0" and adds "Start release of the upgrade to 0.10.1".
  - A MODIFIED block must copy every scenario. The scenario "Upgrade from 0.7.1" does not apply to the upgrade to 0.10.1, so `openspec validate` refuses a MODIFIED block.
  - Alternative: MODIFIED with a scenario for 0.7.1. That scenario names a release two steps back and adds no rule.
- The delta adds "Rollback from 0.10.1 to 0.10.0" and "Rollback path of a release without a migration". They hold ADR-0238 (f) and (g).
- The delta adds "Key check before the upgrade from 0.9.0 to 0.10.0". It holds the key check of ADR-0238 (a).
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
- Key check of 0.9.0: the sentence after the sentence with `v0.10.0` names `0.9.0`, the check of the PLC credential key, and "before that upgrade".
  - The next sentence stops the operator and cites `ADR-0236 (c)`. Both sentences come before the fence with `test -s "$RECIPE_SECRETS_DIR/plc_credential_key"`.
  - The two links after that fence stay. The two sentences hold no second `v0.10.0` and no second `ADR-0238 (a)`.
  - Reason: the negative cases of `test_upgrade_path_text.py` remove one of these values from the lead. A second copy hides the removal.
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
- Each check also has a permanent negative case on synthetic text or on a patched copy of the docs. Each case changes one item: it removes one sentence or changes one value.
- A case of a one-file check patches `pathlib.Path.read_text` with `mock.patch.object`, as `test_runbook_text.py` does. Such a case reads one file only.

### D5. Doc edits

- Lead of "Upgrade": the start release 0.10.0, `ADR-0238 (a)`, and the runbook of tag `v0.10.0` for 0.9.0.
  - The lead also holds the key check of 0.9.0 and the runbook of tag `v0.9.0` for 0.8.0.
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
- Task 3.1 runs the gates after every task of sections 1 and 2.
- The archive of the change and every commit of the release come before the `workflow_dispatch` run of ADR-0238 (i). The run then tests the final head commit.
- A commit after that run needs a new run. The merge needs a green job "Upgrade an older volume" for the exact SHA of the final head commit.

### D7. Findings that need no task

- The follow-up of a later release: move the fixed adapter step checks of 0.9.0 out of `test_upgrade_path_text.py`, for example into `test_rollback_0_9_0_text.py`. That release then has room for its constants.
- `reliability.md` §7.10 step 6 says that `.env` keeps the new tag "because the schema stays newer". It stays, because this change edits §7.10 only for the key file sentence.

## Risks / Trade-offs

- [Three rollbacks now use the subsection "Start steps of both rollbacks".] → The owner decided to keep the heading and its anchor.
  - So no link breaks. The text below the heading names each rollback that uses it.
- [A form of 0.10.1 holds `machine_id`. After a rollback, 0.10.0 refuses it with `422 E-WEB-008`] → A test of tag `v0.10.0` shows the refusal before the use case. The rollback text tells each person to load the page again.
- [`test_upgrade_path_text.py` is at the limit of 800 lines] → Task 1.1 changes names in place and keeps the budget of D2. Every new check goes into a new file.
- [Other release edits change `CHANGELOG.md` and `Cargo.toml` at the same time] → This change edits neither file.
- [A failed key check of 0.9.0 leads to a new key] → The recovery section then runs on a database of 0.9.0.
  - The query of "Create a new PLC credential key" reads `plc_connection.password_sealed` and `machine.archived_at`. Both columns exist since migration `0012`.
