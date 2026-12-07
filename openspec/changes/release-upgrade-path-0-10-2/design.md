# Design

## Context

- ADR-0242 holds the rules of the upgrade from 0.10.1 to 0.10.2. Its items keep the letters of ADR-0238.
- ADR-0242 (a) amends the key check rule of ADR-0238 (a). ADR-0242 (f) amends the rule of ADR-0238 (f) for part 4 of step 12.
- The runbook rules of ADR-0238 (m) to (s) stay. This change does not edit the key recovery or the form check.
- This change edits the new-key section only in its return-point sentence (ADR-0242 (a), D2).
- This change edits step 11 of "Upgrade" only in its index steps (ADR-0242 (f), D4b).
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

### D1. Lead of the section "Upgrade" (ADR-0242 (a), (f))

The lead gets two paragraphs before the paragraph of tag `v0.8.0`. The first paragraph refers only to the exempt tag `v0.10.1`.

```text
An upgrade to 0.10.2 starts only from 0.10.1 (ADR-0242 (a)). Upgrade an older installation to 0.10.1 first.
For that upgrade, use the directory `deploy/` and the runbook of tag `v0.10.1`.
That runbook checks the file `plc_credential_key` itself before its step 1.
Before that runbook, prepare the shell of `root` with the command below.
When `migrate` of that runbook fails, do the index steps of step 11 below before its new start at step 1 (ADR-0242 (f)).

A database of 0.9.0 first upgrades to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).
A database of 0.8.0 first upgrades to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0229 (a)).
On an installation of 0.8.0 or 0.9.0, run the check of the PLC credential key below before each of these upgrades.
Stop the upgrade when that check fails (ADR-0236 (c), ADR-0237).
```

The key check sentence and the stop sentence do not change. The paragraph of tag `v0.8.0` and the fence of the key check do not change.

The text test compares each of the two paragraphs with its text above, in this order, directly before the paragraph of tag `v0.8.0`.
The exact compare pins the sentence "That runbook checks the file `plc_credential_key` itself before its step 1." directly after the referral to tag `v0.10.1`.
It also pins each pair of a release and a tag. These are the pairs of the lead and of the chain of D3:

| Start release | Tag of the runbook | Target release |
|---|---|---|
| 0.7.1 | `v0.8.0` | 0.8.0 |
| 0.8.0 | `v0.9.0` | 0.9.0 |
| 0.9.0 | `v0.10.0` | 0.10.0 |
| 0.10.0 | `v0.10.1` | 0.10.1 |

A new text stands directly before the line "Before step 1, run the check of the PLC credential key as `root`:" (ADR-0242 (a)):

```text
Do each run of the key check and each upgrade with the runbook of an older tag in one shell of `root` (ADR-0242 (a)).
Before each of them, prepare that shell with this command:
```

A fence `bash` follows that line. It holds this command, on one line:

```bash
unset RECIPE_SECRETS_DIR && dir=$(docker inspect --format '{{index .Config.Labels "com.docker.compose.project.working_dir"}}' "$(docker ps -q --filter label=com.docker.compose.project=recipe-editor --filter label=com.docker.compose.service=app)") && test -n "$dir" && cd -- "$dir" && . ./.env && test -n "${RECIPE_SECRETS_DIR:-}" && printf 'loaded %s\n' "$PWD" || printf 'not loaded\n'
```

A blank line and this paragraph follow the fence:

```text
Continue only when the output is `loaded` and the directory of the running `app`.
After `not loaded` or no output, run no key check and no runbook of an older tag.
This stop is not a failed key check. Fix the cause. Then run the command again.
When you cannot fix the cause, stop the upgrade and keep `app` running.
```

The command fails closed:

- It unsets `RECIPE_SECRETS_DIR` first. So a stale value of the shell never stays after the command.
- It reads the directory `deploy/` of the running `app` from the label `com.docker.compose.project.working_dir`. A site with older directories `deploy/` next to it therefore gets the right one.
- These cases give `not loaded`: an empty result of `docker ps`, two containers of `app`, and an empty label.
- A failed `cd`, a failed load of `.env`, an empty variable, and a read-only variable also give `not loaded`.
- The output word is not `exit`, so the operator cannot mistake it for the output of the key check.

The line before the fence of the key check and that fence do not change. `require_key_fence` of `test_start_release_text.py` then finds the fence of the key check by its command, because the fence of the shell comes first.

The paragraph "When the output has no line `exit`" keeps its first sentence. Its second line becomes "Prepare the shell again with the command above. Then run the check again."
So the runbook has one rule for the load of `.env`, the command of the shell.

The lead sentence "An upgrade to 0.10.2 starts only from 0.10.1 (ADR-0242 (a))." holds the citation `ADR-0242 (a)`. The text of the shell cites it too.
So the negative case 2 of `test_upgrade_path_text.py` binds each of its three needles to the sentence that must hold it, not to the whole lead.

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

The lead gets one paragraph directly after the chain paragraph:

```text
Prepare the shell of `root` of [Upgrade](#upgrade) before each of these upgrades (ADR-0242 (a)).
When `migrate` of the upgrade to 0.10.1 fails, do the index steps of step 11 of [Upgrade](#upgrade) before its new start (ADR-0242 (f)).
```

The new paragraph names no tag. So `require_s7_key_check` still finds one sentence with `v0.10.1`, and `require_referral_key_checks` does not read it as a referral.
The text test compares the chain paragraph and the new paragraph with their texts above, in this order.
So a swap of two sentences of the chain, a wrong tag, and a moved sentence fail the test.

### D4. Rollback texts (ADR-0242 (f), (g), (h))

The section "Rollback" gets three paragraphs before the sentence "The previous release of 0.10.1 is 0.10.0 (ADR-0238 (a))."

```text
The previous release of 0.10.2 is 0.10.1 (ADR-0242 (a)).
Release 0.10.2 adds no migration.
A rollback from 0.10.2 to 0.10.1 skips every count and every adapter step (ADR-0242 (f), (g)).
Check that the images of 0.10.1 exist, as above.
Then do the steps of [Start steps of both rollbacks](#start-steps-of-both-rollbacks) (ADR-0242 (f)).

Release 0.10.1 can refuse a save or a form link of 0.10.2 with the field or the query value `machine_id` (ADR-0242 (f)).
The pages are the machine page, the unit tree page, the unit page, and the new unit form.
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

### D4b. Index steps of step 11 and part 4 of step 12 (ADR-0242 (f))

The sub-steps of step 11 of "Upgrade" become the index steps. The first three lines of step 11 do not change. The rest of step 11 becomes:

````text
    After exit code 0, do these index steps in each upgrade (ADR-0242 (f)):
    1. Run the query below. It prints `true`, `false`, or `absent`:

       ```bash
       docker compose exec -T -u postgres db psql -d recipe -Atc "SELECT coalesce((SELECT indisvalid::text FROM pg_catalog.pg_index WHERE indexrelid = pg_catalog.to_regclass('public.parameter_plc_symbol_ci_unique')), 'absent')"
       ```

    2. After `true`, the index steps end.
    3. After `absent`, run the `CREATE UNIQUE INDEX CONCURRENTLY` statement of `migrations/0023_parameter_plc_symbol_unique.sql` outside a transaction. Then do step 1 again.
    4. After `false`, run `DROP INDEX CONCURRENTLY IF EXISTS public.parameter_plc_symbol_ci_unique` outside a transaction. Then do step 1 again.
    5. After an error of a command, fix the cause. Then do step 1 again.
       When you cannot fix the cause, stop the upgrade and tell the owner.
````

The index steps end only after `true`. The drop of sub-step 4 is the statement of ADR-0233 (h).
In each upgrade, the query also finds an index that a failed `migrate` of the runbook of tag `v0.10.1` dropped.

Part 4 of step 12 of "Upgrade" then holds four paragraphs. The first and the last paragraph do not change. The second and the third paragraph are:

```text
After a failed `migrate` of a release without a migration, skip the restore of this part.
No migration changes the schema, and the running `app` keeps serving (ADR-0238 (f)).
Find the cause of the failure in the output of `migrate`.

Then prepare the shell of `root` with the command before step 1 (ADR-0242 (a)).
In that shell, do the index steps of step 11, because `migrate` can drop an INVALID index before it fails (ADR-0233, ADR-0242 (f)).
Then start the upgrade again at step 1.
```

The skip sentence names only the restore of part 4. The index steps come before the sentence that starts the upgrade again.
The command of the shell changes into the directory `deploy/` that started the running `app` and loads its `.env`. The second paragraph of today does the same with two sentences, so the third paragraph replaces them.

`PART_4_PARAGRAPHS` then holds four paragraphs. The new paragraph is the third.
The tests of `test_rollback_path_text.py` that unpack three paragraphs (lines 577 and 599) or pick paragraphs by index (lines 608 and 609) change to four paragraphs.
The message "does not equal the three paragraphs" and each regex that expects it name four paragraphs.
The case "negated skip" at line 585 replaces "skip the restore of this part" in place of "skip this part too". Else the case does not change the text.

### D4a. Restore guard of the release without a migration (ADR-0242 (f), (h))

`WITHOUT_MIGRATION_TEXT` of `test_rollback_path_text.py` names 0.10.1 as the only release without a migration.
A sentence "Use this restore for 0.10.2 as well." in the lead of "Roll back with the _premigrate set" therefore passes the test.
A separate paragraph "Use this restore after every failed upgrade." names no release and also passes.
Two rules close these gaps:

1. The pattern names 0.10.1 and 0.10.2.
2. The lead of that subsection before the line "Use these placeholders" equals its three paragraphs of today, in this order.

So a fourth restore condition, a new sentence, and a new paragraph in that part of the lead fail the test.
The docstring sentence "The next release changes no constant of this file." changes to name the rules of ADR-0242.

### D5. Text tests

| Test file | Change |
|---|---|
| `test_upgrade_path_text.py` | `START_RELEASE` 0.10.1, `OLDER_RELEASE` 0.9.0, `OLDER_TARGET` 0.10.0, `OLDER_TAG` `v0.10.0`, `START_ADR` ADR-0242 (a). Negative case 2 binds each needle to its sentence (D1). |
| `test_start_release_text.py` | `NEW_RELEASE` 0.10.2, `START_RELEASE` 0.10.1, the four ADR constants of ADR-0242. `EXEMPT_TAGS` gets 0.10.1. The S7 key texts and `S7_KEY_SENTENCE` take the sentence of D3. New rules in D6. A new check compares the two lead paragraphs of D1 with their texts. A new check compares the chain paragraph of D3 and the paragraph after it with their texts. `require_key_fence` finds the fence of the key check by its command. |
| `test_rollback_0_10_1_text.py` | `OLDER_SENTENCE` and `OLDEST_SENTENCE` take the sentences of D4. `locate_new` also skips a paragraph that cites ADR-0242 (h). The docstring names ADR-0242 (h). |
| `test_rollback_path_text.py` | The first sentence of `START_STEPS_LEAD` takes the sentence of D4. `PART_4_PARAGRAPHS` takes the four paragraphs of D4b, and the tests of D4b change to four paragraphs. A new check pins the index steps of step 11 of D4b. The rules of D4a. |
| `test_release_examples_text.py` | `NEW_RELEASE` 0.10.2. |
| `test_failed_upgrade_state_text.py` | The example tags of step 5 name 0.10.2. |
| `test_plc_key_recovery_text.py` | The sentence on the secret files and the return-point sentence take the texts of D2. `KEY_TEXT_LINES` starts with the new text of the shell of D1, and `KEY_TEXT_FIRST` is its first line. The paragraph "When the output has no line `exit`" takes its text of D1. |
| `test_rollback_0_10_2_text.py` (new) | Pins the three paragraphs of D4 in the section "Rollback" and their order. The third paragraph stands directly before the paragraph of 0.10.1. Pins the lead of D4, the paragraph of 0.10.2 of the adapter guide, and its related-ADR item. It loads the helpers of `test_rollback_0_10_1_text.py`. |

No existing test pins the texts of the rollback from 0.10.2, so the new file is necessary.

### D6. Result of the scratch run

The run used the first texts of D1 to D4. It predates the plan reviews of 2026-12-07.
These texts had no run: the six sentences of the second paragraph of D4 and the text of the shell of D1.
The new paragraph of D3, D4b, and D4a had no run either.
The tasks run the tests on these texts.

A dry run of the command of the shell of D1 used `bash -i` and a stub `docker` in a scratch directory. The shell held a stale `RECIPE_SECRETS_DIR`.
With one container of `app` and a `.env` that sets the variable, the command printed `loaded` and the directory. The variable held the value of `.env`.
These cases printed `not loaded` and left the variable unset or empty: no container, two containers, an empty label, and a missing directory.
No `.env` and an empty value gave the same result. A read-only stale variable printed `not loaded` and kept its value, so the operator runs no check.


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
- [A stale `RECIPE_SECRETS_DIR` in the shell, a second shell, or a failed load of `.env`] → The command of the shell of D1 fails closed. Each key check and each runbook of an older tag runs in that one shell.
- [A false `exit 1` in the runbook of tag `v0.10.1` moves a valid key] → The site of 0.10.0 prepares the shell before that runbook (D1). So that check reads the directory of the running `app`.
- [A failed `migrate` dropped an INVALID index] → Part 4 of D4b, the lead of D1, and the paragraph of D3 name the index steps.
  The operator does them before the new start. Step 11 also runs them in each upgrade.
- [The tasks edit one runbook in sequence] → Each task changes one group of texts and its test, so `deploy/ci/check.sh` passes after each task.
- [The release check runs after the archive] → ADR-0242 (i) puts the dispatch with `upgrade_from=v0.10.1` on the final head commit.
