# Design

## Context

- ADR-0242 holds the rules of the upgrade from 0.10.1 to 0.10.2. Its items keep the letters of ADR-0238.
- ADR-0242 (a) amends the key check rule of ADR-0238 (a). ADR-0242 (f) amends the rule of ADR-0238 (f) for part 4 of step 12.
- The runbook rules of ADR-0238 (m) to (s) stay. This change does not edit the key recovery or the form check.
- This change edits the new-key section only in its return-point sentence (ADR-0242 (a), D2).
- The text tests in `deploy/ci/` read `docs/ops/runbook.md`, `docs/ops/adapter-account.md`, and `CONTRIBUTING.md`. `deploy/ci/check.sh` runs each file `deploy/ci/test_*.py`.
- A scratch copy of the docs and the tests at commit `677a862d` took the first texts of D1 to D4 and the constants of D5. Section D6 lists the result.

## Goals / Non-Goals

**Goals:**

- The runbook of 0.10.2 permits the upgrade only from 0.10.1 and holds the rollback to 0.10.1.
- Each new or changed runbook sentence has one text test that pins it.
- Most test changes are changes of a release constant.

**Non-Goals:**

- No change of production code, migrations, Compose files, `reliability.md`, or `CONTRIBUTING.md`.
- No edit of `CHANGELOG.md`, `README.md`, `Cargo.toml`, `Cargo.lock`, or `deploy/.env.example`. Other edits of the release write them.

## Decisions

### D1. Lead of the section "Upgrade" (ADR-0242 (a))

The lead gets two paragraphs before the paragraph of tag `v0.8.0`. The first paragraph refers only to the exempt tag `v0.10.1`.

```text
An upgrade to 0.10.2 starts only from 0.10.1 (ADR-0242 (a)). Upgrade an older installation to 0.10.1 first.
For that upgrade, use the directory `deploy/` and the runbook of tag `v0.10.1`.
That runbook checks the file `plc_credential_key` itself before its step 1.

A database of 0.9.0 first upgrades to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).
A database of 0.8.0 first upgrades to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0229 (a)).
On an installation of 0.8.0 or 0.9.0, run the check of the PLC credential key below before each of these upgrades.
Stop the upgrade when that check fails (ADR-0236 (c), ADR-0237).
```

The key check sentence and the stop sentence do not change. The paragraph of tag `v0.8.0` and the fence of the key check do not change.

The text test pins the sentence "That runbook checks the file `plc_credential_key` itself before its step 1." by its text, not by its position.
It also pins each pair of a release and a tag in the lead and in the chain of D3. These are the pairs of the chain:

| Start release | Tag of the runbook | Target release |
|---|---|---|
| 0.7.1 | `v0.8.0` | 0.8.0 |
| 0.8.0 | `v0.9.0` | 0.9.0 |
| 0.9.0 | `v0.10.0` | 0.10.0 |
| 0.10.0 | `v0.10.1` | 0.10.1 |

A new paragraph stands directly before the line "Before step 1, run the check of the PLC credential key as `root`:" (ADR-0242 (a)):

```text
Before each run of the check, change into the directory `deploy/` that started the running `app` (ADR-0242 (a)).
Load the values of its `.env` with `. ./.env`. A stale value of `RECIPE_SECRETS_DIR` in the shell then cannot pass the check.
```

The line before the fence and the fence do not change, so `require_key_fence` of `test_start_release_text.py` still passes.
The paragraph "When the output has no line `exit`" stays.

### D2. Values of the start release (ADR-0242 (a), (b), (e))

Each line below changes 0.10.0 to 0.10.1 and ADR-0238 to ADR-0242 with the same item letter:

- The sentence on the secret files before step 1: "An upgrade from 0.10.1 creates no secret file (ADR-0242 (e))."
- Step 2: the running release 0.10.1, `recipe-server:0.10.1`, `RECIPE_VERSION=0.10.1`, and "`app` runs 0.10.1" after a rollback.
- The skip sentence of step 2: "The upgrade from 0.10.1 skips the section ... (ADR-0242 (b))."
- The image line of step 12: "After a failed upgrade from 0.10.1, they show `recipe-server:0.10.1` and `recipe-pgtools:0.10.1`."
- The block "Manifest key file before step 1": the header cites ADR-0242 (e), and the text says "an upgrade from 0.10.1 creates no key".
- The block "Probe of the previous image": "The image `recipe-pgtools:0.10.1` holds the file, so the probe prints `check` in an upgrade from 0.10.1 (ADR-0242 (e))."
- The return point of the new-key section: "On an installation before 0.10.1, that last step is step 24 of the upgrade to 0.10.2."

### D3. Lead of the S7 record check section (ADR-0242 (a), (b))

The skip sentence becomes "The upgrade to 0.10.2 starts only from 0.10.1, so it skips this section (ADR-0242 (a), (b)). Migration `0013` already ran on a database of 0.10.1."

The chain paragraph keeps six sentences. Its first sentence joins the two sentences of tag `v0.8.0`.

```text
On a database of 0.7.1, first upgrade to 0.8.0 with the directory `deploy/` and the runbook of tag `v0.8.0` (ADR-0229 (a)).
Then upgrade to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0234 (a)).
Then upgrade to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).
Then upgrade to 0.10.1 with the runbook of tag `v0.10.1` (ADR-0242 (a)).
Before each upgrade with the runbook of tag `v0.9.0` or `v0.10.0`, run the check of the PLC credential key of [Upgrade](#upgrade) (ADR-0242 (a)).
Stop the upgrade when that check fails.
```

### D4. Rollback texts (ADR-0242 (f), (g), (h))

The section "Rollback" gets three paragraphs before the sentence "The previous release of 0.10.1 is 0.10.0 (ADR-0238 (a))."

```text
The previous release of 0.10.2 is 0.10.1 (ADR-0242 (a)).
Release 0.10.2 adds no migration.
A rollback from 0.10.2 to 0.10.1 skips every count and every adapter step (ADR-0242 (f), (g)).
Check that the images of 0.10.1 exist, as above.
Then do the steps of [Start steps of both rollbacks](#start-steps-of-both-rollbacks) (ADR-0242 (f)).

Release 0.10.1 can refuse a save or a form link of 0.10.2 with the field or the query value `machine_id` (ADR-0242 (f)).
These are the machine page, the unit tree page, the unit page, and the new unit form.
They are also the type list, the type page, the type form, and the new recipe page.
Tell each person with one of these pages open to load that page again (ADR-0242 (f)).
When the address of the new unit form or of the type form holds `machine_id`, 0.10.1 can refuse a reload of that form.
A person with one of these two forms open loads the page with the form link again and opens the form from there.

The rules of a rollback from 0.10.1 to 0.10.0 stay below as the reference of ADR-0238.
They do not apply to a rollback from 0.10.2 (ADR-0242 (h)).
```

The third paragraph stands directly before the paragraph of 0.10.1. No other paragraph stands between them.

The six sentences of the paragraph of 0.10.1 do not change. Two reference sentences change:

- "This text does not apply to a rollback from 0.10.1 or from 0.10.2 (ADR-0238 (h), ADR-0242 (h))."
- "They do not apply to a rollback from 0.10.0, 0.10.1, or 0.10.2 (ADR-0234 (h), ADR-0238 (h), ADR-0242 (h))."

The section "Roll back on the newer schema" gets one paragraph before the paragraph of 0.10.1:

```text
For a rollback from 0.10.2, skip steps 1 to 9 and every count (ADR-0242 (f)).
After that, do the [start steps](#start-steps-of-both-rollbacks) of the rollback from 0.10.2 (ADR-0242 (f)).
```

The first sentence of the subsection "Start steps of both rollbacks" becomes:
"Do these steps when your rollback needs no count, as the rollback from 0.10.2 to 0.10.1 does (ADR-0238 (f), ADR-0242 (f))."
It keeps ADR-0238 (f), because `test_rollback_path_text.py` finds the sentence by that citation.

The section "Roll back the code" of `docs/ops/adapter-account.md` gets one paragraph before the sentence of 0.10.1:
"A rollback from 0.10.2 uses no step of this section (ADR-0242 (g)). Each adapter keeps its route."
Its list of related ADRs gets one item after the item of ADR-0238:
"- [ADR-0242](../adr/0242-upgrade-path-from-0-10-1-to-0-10-2.md): Upgrade path from release 0.10.1, item (g) says that a rollback to 0.10.1 has no adapter step".

The new lead and the new guide sentence name no target release. Then `test_rollback_0_10_1_text.py` still finds one sentence of 0.10.1 in each of these two places.

The text test reads the paragraph of 0.10.2 in the adapter guide alone. The paragraph equals its two sentences.
So the sentence "Each adapter keeps its route." of the paragraph of 0.10.1 cannot satisfy the check. The related-ADR item equals its text and its link.

Part 4 of step 12 of "Upgrade" changes in two places (ADR-0242 (f)):

- "The schema stays unchanged, and the running `app` keeps serving (ADR-0238 (f))." becomes "No migration changes the schema, and the running `app` keeps serving (ADR-0238 (f))."
- A new paragraph follows the paragraph of a release without a migration. That paragraph keeps its six sentences.

```text
Before that new start at step 1, check the index `parameter_plc_symbol_ci_unique`.
When it does not exist, create it with steps 2 and 3 of step 11 (ADR-0233, ADR-0242 (f)).
```

`PART_4_PARAGRAPHS` then holds four paragraphs. The new paragraph is the third.

### D4a. Restore guard of the release without a migration (ADR-0242 (f), (h))

`WITHOUT_MIGRATION_TEXT` of `test_rollback_path_text.py` names 0.10.1 as the only release without a migration.
A sentence "Use this restore for 0.10.2 as well." in the lead of "Roll back with the _premigrate set" therefore passes the test.
The pattern then names 0.10.1 and 0.10.2.
The first paragraph of that lead equals its three sentences of today. A fourth restore condition in that paragraph then fails the test.
The rule reads only the first paragraph, because a later paragraph of the lead starts with "Use these placeholders".
The docstring sentence "The next release changes no constant of this file." changes to name the rules of ADR-0242.

### D5. Text tests

| Test file | Change |
|---|---|
| `test_upgrade_path_text.py` | `START_RELEASE` 0.10.1, `OLDER_RELEASE` 0.9.0, `OLDER_TARGET` 0.10.0, `OLDER_TAG` `v0.10.0`, `START_ADR` ADR-0242 (a). |
| `test_start_release_text.py` | `NEW_RELEASE` 0.10.2, `START_RELEASE` 0.10.1, the four ADR constants of ADR-0242. `EXEMPT_TAGS` gets 0.10.1. The S7 key texts and `S7_KEY_SENTENCE` take the sentence of D3. New rules in D6. A new check pins the sentence "That runbook checks the file `plc_credential_key` itself before its step 1." of D1. A new check pins each pair of a release and a tag of D1 and D3. |
| `test_rollback_0_10_1_text.py` | `OLDER_SENTENCE` and `OLDEST_SENTENCE` take the sentences of D4. `locate_new` also skips a paragraph that cites ADR-0242 (h). The docstring names ADR-0242 (h). |
| `test_rollback_path_text.py` | The first sentence of `START_STEPS_LEAD` takes the sentence of D4. `PART_4_PARAGRAPHS` takes the two texts of part 4 of D4. The rules of D4a. |
| `test_release_examples_text.py` | `NEW_RELEASE` 0.10.2. |
| `test_failed_upgrade_state_text.py` | The example tags of step 5 name 0.10.2. |
| `test_plc_key_recovery_text.py` | The sentence on the secret files and the return-point sentence take the texts of D2. `KEY_TEXT_LINES` starts with the two lines of the new paragraph of D1, and `KEY_TEXT_FIRST` is its first line. |
| `test_rollback_0_10_2_text.py` (new) | Pins the three paragraphs of D4 in the section "Rollback" and their order. The third paragraph stands directly before the paragraph of 0.10.1. Pins the lead of D4, the paragraph of 0.10.2 of the adapter guide, and its related-ADR item. It loads the helpers of `test_rollback_0_10_1_text.py`. |

No existing test pins the texts of the rollback from 0.10.2, so the new file is necessary.

### D6. Result of the scratch run

The run used the first texts of D1 to D4. It predates the plan review of 2026-12-07. The six sentences of the second paragraph of D4, part 4 of D4, and D4a had no run. The tasks run the tests on these texts.
A second scratch run at `677a862d` added only the new paragraph of D1 to the runbook. The unchanged files `test_start_release_text.py`, `test_plc_key_recovery_text.py`, `test_upgrade_path_text.py`, and `test_runbook_text.py` passed.

With those texts and the constants of D5, these files passed: `test_upgrade_path_text.py`, `test_rollback_0_10_1_text.py`, `test_rollback_path_text.py`, `test_release_examples_text.py`, `test_failed_upgrade_state_text.py`, `test_plc_key_recovery_text.py`, `test_rollback_entry_text.py`, `test_runbook_text.py`, and `test_upgrade_runbook.py`.

`test_start_release_text.py` had five failures. Each one needs a rule change, not a runbook change:

1. `require_no_stale_release` permits one other lead sentence with 0.9.0. The lead of D1 has two: the chain sentence of 0.9.0 and the chain sentence of 0.8.0. The rule then permits these two sentences.
2. The negative case "referral to an older tag without a key check" adds a referral to tag `v{START_RELEASE}`. That tag is now exempt, so the case uses tag `v0.10.0`.
3. The negative case "key check before the referral to the older tag in the S7 chain" looks for the sentence "Use the directory ... `v0.8.0`". D3 joins that sentence into the first sentence, so the case looks for the new first sentence.
4. The negative case "S7 key check only for a site with a key file" looks for "last two upgrades". It takes the new text of D3.
5. The test `test_no_text_from_step_1_holds_the_release_of_the_key_check` fails for the reason of item 1.

`ste-lint.py` reported 0 hard violations on the changed `runbook.md` and `adapter-account.md`.

## Risks / Trade-offs

- [No test of tag `v0.10.1` sends `machine_id` itself] → Tests of that tag assert `E-WEB-008` for an unknown field on each changed route (ADR-0242, "Risks and mitigations"). The rollback text keeps "can refuse".
- [A reload of a form can fail again] → The type list and the type page open the type form with `machine_id` in its address. A unit form that a link opens without HTMX has it too. The text of D4 tells the person to open the form again through its link.
- [The connection page is not in the list of D4] → Its form is the same in 0.10.1 and 0.10.2. Release 0.10.1 ignores the query value `machine_id` of its form link.
- [A stale `RECIPE_SECRETS_DIR` in the shell] → The new paragraph of D1 loads the `.env` of the running `app` before each run of the key check.
- [A failed `migrate` dropped an INVALID index] → Part 4 of D4 sends the operator to steps 2 and 3 of step 11.
- [The tasks edit one runbook in sequence] → Each task changes one group of texts and its test, so `deploy/ci/check.sh` passes after each task.
- [The release check runs after the archive] → ADR-0242 (i) puts the dispatch with `upgrade_from=v0.10.1` on the final head commit.
