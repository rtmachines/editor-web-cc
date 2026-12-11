# Design

## Context

ADR-0246 applies the items (a) to (m) of ADR-0242 to the upgrade to 0.10.3, with one release more.
The change edits `docs/ops/runbook.md`, `docs/ops/adapter-account.md`, and the text tests in `deploy/ci/`.
The archived change `openspec/changes/archive/2026-12-07-release-upgrade-path-0-10-2/` is the precedent. Its design D1 to D6 gives the form of each text.

Each item of ADR-0242 falls into one of four groups:

| Group | Items | Effect on the runbook of 0.10.3 |
|---|---|---|
| Shifts by one release | (a) start release and return point, (b), (c), (d) hash, (e) probe and images, (f) start-step example, (g), (i), (j), (k) lines 1 to 6 | 0.10.1 becomes 0.10.2, and 0.10.2 becomes 0.10.3 |
| Stays as a standing rule | (a) prepared shell, new-key entries, older key check and its S7 citation, (d) and (f) index steps of step 11 and part 4 | No text change |
| Gains a link | (a) tag chain, (f) index sentences of the referral to tag `v0.10.1`, (h) reference texts | Tag `v0.10.2` joins the chain after tag `v0.10.1`. Both handoffs to tag `v0.10.1` also name the index steps after exit code 0 of `migrate` (ADR-0246 (a)). Each "does not apply" sentence also names 0.10.3 |
| Dropped | (f) page list, (k) line 7 | The rollback text of 0.10.3 has no page list |

## Goals and non-goals

- Goal: the runbook of 0.10.3 permits the upgrade only from 0.10.2 and holds the rollback to 0.10.2.
- Goal: each text test pins the texts of 0.10.3 with the least change of its rules.
- Non-goal: a change of the key check, the prepared shell, the index steps of step 11, or part 4 of step 12.
- Non-goal: a change of the new-key section other than its return point.
- Non-goal: `CHANGELOG.md`, `README.md`, `Cargo.toml`, `Cargo.lock`, and `deploy/.env.example`. Other edits of the release write them.

## Decisions

### D1. Lead of the section "Upgrade"

Two paragraphs replace the first paragraph of the section "Upgrade". The next paragraph (0.9.0 and 0.8.0) does not change.

```text
An upgrade to 0.10.3 starts only from 0.10.2 (ADR-0246 (a)). Upgrade an older installation to 0.10.2 first.
For the upgrade from 0.10.1, use the directory `deploy/` and the runbook of tag `v0.10.2`.
That runbook checks the file `plc_credential_key` itself before its step 1.
Before that runbook, prepare the shell of `root` with the command below.

A database of 0.10.0 first upgrades to 0.10.1 with the directory `deploy/` and the runbook of tag `v0.10.1` (ADR-0242 (a)).
That runbook checks the file `plc_credential_key` itself before its step 1.
Before that runbook, prepare the shell of `root` with the command below.
When `migrate` of that runbook fails, do the index steps of step 11 below before its new start at step 1 (ADR-0242 (f)).
After exit code 0 of `migrate` of that runbook, do the index steps of step 11 below, not its own index steps (ADR-0246 (a)).
Then continue that runbook after its step 11.
```

- The runbook of tag `v0.10.2` has its own index steps, so the first paragraph does not name them (ADR-0246 (a)).
- The runbook of tag `v0.10.1` has no inline index commands, so the second paragraph keeps the sentence of ADR-0242 (f).
- Step 11 of the runbook of tag `v0.10.1` creates an index that `migrate` dropped with the file of migration `0023`. A host with only `deploy/` lacks that file (`git show v0.10.1:docs/ops/runbook.md`, step 11).
- So the fifth sentence sends the operator to the index steps of step 11 also after exit code 0 (ADR-0246 (a)). The query of these steps ends at once after `true`.
- The sixth sentence names the return point. The operator continues the runbook of tag `v0.10.1` after its step 11 and not the runbook of 0.10.3.
- The archived design of 0.10.2 relies on the query of the next upgrade. The operator can stop at step 11 of tag `v0.10.1` before that upgrade, so the lead names the steps.
- One paragraph with both referrals has nine sentences. `.claude/rules/docs.md` permits six, so the text uses two paragraphs. The second paragraph has six sentences.

### D2. Section "Check the live S7 machines for a PLC connection record"

- The skip sentence becomes: "The upgrade to 0.10.3 starts only from 0.10.2, so it skips this section (ADR-0246 (a), (b)). Migration `0013` already ran on a database of 0.10.2."
- In the chain, the line of tag `v0.10.1` becomes this line:

  ```text
  Then upgrade to 0.10.1 with the runbook of tag `v0.10.1`, and to 0.10.2 with the runbook of tag `v0.10.2` (ADR-0242 (a), ADR-0246 (a)).
  ```

- One sentence holds both upgrades, so the chain paragraph keeps six sentences. The key check sentence still follows the sentence with `v0.10.2`.
- The chain sentence cites both ADRs, because the hop to tag `v0.10.1` stays a rule of ADR-0242 (a).
- The key check sentence keeps `ADR-0242 (a)`, because it is a standing rule (D7). The test reads this citation from its own constant `S7_KEY_ADR` (D6).
- The paragraph of the shell and of the index steps after the chain gets two sentences after its last sentence:

  ```text
  After exit code 0 of that `migrate`, do the same index steps in place of the index steps of its runbook (ADR-0246 (a)).
  Then continue that runbook after its step 11.
  ```

- The other two sentences of that paragraph do not change.

### D3. Values of the start release

| Place in the runbook | New text |
|---|---|
| Lead, sentence before `perl -v` | "Both are after step 24. An upgrade from 0.10.2 creates no secret file (ADR-0246 (e))." |
| Step 2, first line | "2. Check that the running release is 0.10.2. Else stop the upgrade (ADR-0246 (a))." The sentence after it does not change |
| Step 2, the two outputs | `recipe-server:0.10.2` and `RECIPE_VERSION=0.10.2`. The two commands do not change |
| Step 2, roll forward | "After [Roll back on the newer schema](#roll-back-on-the-newer-schema), `app` runs 0.10.2, and `.env` holds the new tag (ADR-0083 (c))." |
| Skip of the S7 section in the steps | "The upgrade from 0.10.2 skips the section "Check the live S7 machines for a PLC connection record" (ADR-0246 (b))." |
| Images of step 12 | "After a failed upgrade from 0.10.2, they show `recipe-server:0.10.2` and `recipe-pgtools:0.10.2`." |
| Text block "Manifest key file before step 1" | Header: "Manifest key file before step 1 (ADR-0174, ADR-0246 (e)):". Its first sentence after the mount: "The file exists since 0.8.0, so an upgrade from 0.10.2 creates no key." |
| Text block "Probe of the previous image" | "The image `recipe-pgtools:0.10.2` holds the file, so the probe prints `check` in an upgrade from 0.10.2 (ADR-0246 (e))." |
| Step 6 of "Create a new PLC credential key" | "On an installation before 0.10.2, that last step is step 24 of the upgrade to 0.10.3." |

### D4. Rollback texts

1. A new paragraph stands directly before the paragraph "The previous release of 0.10.2 is 0.10.1":

   ```text
   The previous release of 0.10.3 is 0.10.2 (ADR-0246 (a)).
   Release 0.10.3 adds no migration.
   A rollback from 0.10.3 to 0.10.2 skips every count and every adapter step (ADR-0246 (f), (g)).
   Check that the images of 0.10.2 exist, as above.
   Then do the steps of [Start steps of both rollbacks](#start-steps-of-both-rollbacks) (ADR-0246 (f)).
   ```

2. A reference paragraph follows it and stands directly before the paragraphs of 0.10.2:

   ```text
   The rules of a rollback from 0.10.2 to 0.10.1 stay below as the reference of ADR-0242.
   They do not apply to a rollback from 0.10.3 (ADR-0246 (h)).
   ```

3. The three paragraphs of 0.10.2 keep their text, with the page list. The reference sentences of the older texts become:
   - 0.10.1: "They do not apply to a rollback from 0.10.2 or from 0.10.3 (ADR-0242 (h), ADR-0246 (h))."
   - 0.10.0: "This text does not apply to a rollback from 0.10.1, 0.10.2, or 0.10.3 (ADR-0238 (h), ADR-0242 (h), ADR-0246 (h))."
   - 0.9.0: "They do not apply to a rollback from 0.10.0, 0.10.1, 0.10.2, or 0.10.3 (ADR-0234 (h), ADR-0238 (h), ADR-0242 (h), ADR-0246 (h))."
4. In "Roll back on the newer schema", a new lead paragraph stands directly before the lead of 0.10.2. It names no target release:

   ```text
   For a rollback from 0.10.3, skip steps 1 to 9 and every count (ADR-0246 (f)).
   After that, do the [start steps](#start-steps-of-both-rollbacks) of the rollback from 0.10.3 (ADR-0246 (f)).
   ```

5. The first sentence of "Start steps of both rollbacks" becomes this sentence:

   ```text
   Do these steps when your rollback needs no count, as the rollback from 0.10.3 to 0.10.2 does (ADR-0238 (f), ADR-0246 (f)).
   ```

6. In the section "Roll back the code" of `docs/ops/adapter-account.md`, a new paragraph stands directly before the paragraph of 0.10.2:

   ```text
   A rollback from 0.10.3 uses no step of this section (ADR-0246 (g)). Each adapter keeps its route.
   ```

7. In its section "Related", a new item follows the item of ADR-0242:

   ```text
   - [ADR-0246](../adr/0246-upgrade-path-from-0-10-2-to-0-10-3.md): Upgrade path from release 0.10.2, item (g) says that a rollback to 0.10.2 has no adapter step
   ```


The rollback text of 0.10.3 has no page list. Release 0.10.3 changes no template, no fluent text, and no form field (ADR-0246 (f)).

### D5. Release examples

The six example lines of the runbook name `0.10.3` and `v0.10.3`. Three lines are in the section on release tags. The others are step 6 of "Load the images" and steps 1 and 5 of "Upgrade" (ADR-0246 (j)).

### D6. Text tests

The rules stay. The tests change their constants and the fixed texts of D1 to D5.

| File | Change |
|---|---|
| `test_start_release_text.py` | `NEW_RELEASE = "0.10.3"`, `START_RELEASE = "0.10.2"`, `START_ADR = "ADR-0246 (a)"`, `PROBE_ADR = "ADR-0246 (e)"`, `SKIP_ADR_STEP = "ADR-0246 (b)"`, `SKIP_ADR_S7 = "ADR-0246 (a), (b)"`. `EXEMPT_TAGS = (OLDER_RELEASE, "0.10.1", START_RELEASE)` (owner decision D3). The new fixed constant `S7_KEY_ADR = "ADR-0242 (a)"` replaces `START_ADR` in `S7_KEY_TEXTS` and `S7_KEY_SENTENCE`. The docstring names 0.10.3 and lists `S7_KEY_ADR` with the fixed constants |
| `test_upgrade_path_text.py` | `START_RELEASE = "0.10.2"`, `OLDER_RELEASE = "0.10.0"`, `OLDER_TAG = "v0.10.1"`, `OLDER_TARGET = "0.10.1"`, `START_ADR = "ADR-0246 (a)"`. The older hop is the second paragraph of D1 |
| `test_upgrade_handoff_text.py` | `UPGRADE_HANDOFFS` holds the two paragraphs of D1 and the unchanged paragraph of 0.9.0 and 0.8.0. `require_upgrade_handoffs` reads paragraphs 1 to 3, and the referral to tag `v0.8.0` follows them. `S7_HANDOFFS` holds the chain and the shell paragraph of D2. A new pin compares the first paragraph of step 2 with an exact text. A second rule rejects `.env.example` anywhere in step 2. The mutants are in the list below this table |
| `test_plc_key_recovery_text.py` | `KEY_TEXT_LINES` and the list of the new-key section get the two texts of D3 with 0.10.2 and 0.10.3 |
| `test_rollback_0_10_2_text.py` | The third fixed paragraph gets the 0.10.1 sentence of D4 item 3. Its locator skips the paragraph that cites ADR-0246 (h). New checks pin D4 items 1, 2, 4, 6, and 7 |
| `test_rollback_0_10_1_text.py` | `OLDER_SENTENCE` and `OLDEST_SENTENCE` get the texts of D4 item 3. Two existing anchors change with them, else the module stops at import (also in `test_rollback_0_10_2_text.py`, which imports it). The fixture "0.9.0 reference omits 0.10.2" (near line 361) drops 0.10.2 from "0.10.1, 0.10.2, or 0.10.3". The literals of `test_0_8_0_reference_requires_0_10_2` (near line 460) become "0.10.0, 0.10.1, 0.10.2, or 0.10.3" and "0.10.0, 0.10.1, or 0.10.3". Then each negative case that drops 0.10.2 gets a sibling case that drops 0.10.3 |
| `test_rollback_path_text.py` | `START_STEPS_LEAD` gets the sentence of D4 item 5. `WITHOUT_MIGRATION_TEXT` also matches `0.10.3`, and its fail messages name 0.10.3 |
| `test_premigrate_lead_text.py` | One more mutant: "Use this restore for 0.10.3 as well." |
| `test_release_examples_text.py`, `test_failed_upgrade_state_text.py` | `NEW_RELEASE = "0.10.3"`, and the example of step 5 names `0.10.3` and `v0.10.3` |

- `test_start_release_text.py` has 798 lines. It gets one new line, the constant `S7_KEY_ADR`, and then has 799 lines.
- `test_upgrade_path_text.py` has 789 lines and gets no new line. `test_upgrade_runbook.py` has 800 lines and does not change.
- A new case of these rules goes into `test_upgrade_handoff_text.py`. No changed Python test file passes 800 lines.

The pin of step 2 compares the first paragraph of step 2 with this text. That paragraph ends at the first blank line of step 2.
So one more line before that blank line also fails the compare. The rules of `test_start_release_text.py` and `test_upgrade_path_text.py` accept a step 2 that reads `.env.example` or prints `RECIPE_VERSION=0.10.20`. The exact compare rejects both.

```text
2. Check that the running release is 0.10.2. Else stop the upgrade (ADR-0246 (a)). Run the two commands in the directory `deploy/` that started the running `app`.
   `docker inspect --format '{{.Config.Image}}' "$(docker compose ps -q app)"` prints `recipe-server:0.10.2`.
   `grep '^RECIPE_VERSION=' .env` prints `RECIPE_VERSION=0.10.2`.
```

The pin does not read the later paragraphs of step 2. So the `.env.example` rule of step 2 reads all of step 2.
Step 2 starts at the line that starts with "2. " in "Upgrade". It ends before the line that starts with "3. ".
The rule rejects each occurrence of `.env.example` in that text. Step 2 with the texts of D3 and D6 holds no `.env.example`.

A mutant of the lead of "Upgrade" selects its paragraph before it removes, moves, or changes a sentence.
The selector reads only paragraphs 1 to 3 of "Upgrade" and matches the full phrase "runbook of tag" with the tag.
Until task 4.1, steps 1 and 5 of "Upgrade" name tag `v0.10.2` as an example. So the bare tag occurs in three paragraphs of the section.
Each case asserts the message of the rule under test with `assertRaisesRegex`.
The exact pins and the `.env.example` rule of step 2 are the rules under test:

- `require_upgrade_handoffs`: the paragraph of tag `v0.10.2` or of tag `v0.10.1` without its self-check sentence, or without its shell sentence.
- `require_upgrade_handoffs`: the self-check sentence moved from the paragraph of tag `v0.10.1` to the paragraph of tag `v0.9.0`.
- `require_upgrade_handoffs`: the tags `v0.10.2` and `v0.10.1` swapped across the two referral paragraphs.
- `require_upgrade_handoffs`: the paragraph of tag `v0.10.2` without "from 0.10.1", and the referral to tag `v0.10.1` without "0.10.0".
- `require_upgrade_handoffs`: the paragraph of tag `v0.10.1` without its index sentence for a failed `migrate`, or without its index sentence after exit code 0.
- `require_s7_handoffs`: the chain with `v0.10.1` in place of `v0.10.2`, and the key check sentence with `ADR-0246 (a)`.
- `require_s7_handoffs`: the shell paragraph without its sentence after exit code 0.
- `require_upgrade_handoffs` and `require_s7_handoffs`: the paragraph of tag `v0.10.1` or the shell paragraph without its return sentence.
- The pin of step 2: a command that reads `.env.example`, the output `RECIPE_VERSION=0.10.20` or `recipe-server:0.10.20`, and the directory of the new release.
- The pin of step 2: a fourth line in the first paragraph of step 2 that reads `.env.example`.
- The `.env.example` rule of step 2: a separate paragraph after the line "Roll forward with ..." of step 2.
  The paragraph reads "On a new host, `grep '^RECIPE_VERSION=' .env.example` prints the same line."
- The new checks of the rollback of 0.10.3 extend `test_rollback_0_10_2_text.py`. No new test file is necessary.
- `test_rollback_entry_text.py`, `test_index_steps_text.py`, and the fixed negative texts of `test_premigrate_lead_text.py` do not change.

### D7. Citations

- A sentence that names 0.10.2 as the start release or 0.10.3 as the new release cites ADR-0246.
- A sentence of a standing rule keeps its citation of ADR-0242. Examples are the prepared shell, the index steps, and part 4 of step 12.
- The key check sentence of the S7 record check section is a standing rule. It keeps `ADR-0242 (a)`, and the test reads `S7_KEY_ADR`, not `START_ADR`.
- The chain sentence of D2 holds a standing hop and a new hop, so it cites `ADR-0242 (a), ADR-0246 (a)`.
- The new index sentences of D1 and D2 after exit code 0 cite ADR-0246 (a), because ADR-0246 (a) adds them.
- The return sentence after each of them names no release and cites no ADR.
- The header of the text block "Manifest key file before step 1" cites `PROBE_ADR`, so it cites ADR-0246 (e) (D3).

### D8. Work outside the change

- The release check of ADR-0246 (i) is a `workflow_dispatch` of `ci.yml` with `upgrade_from=v0.10.2` on the final head commit of `release/0.10.3`. The maintainer starts a new run and does not rerun a failed run.
- The maintainer records the line `CI: previous manifest probe: check.` of that run as the evidence of the expected probe result of ADR-0246 (e).
- The release notes of ADR-0246 (k) and the section "Known gaps" go into `CHANGELOG.md` with the release section.
- The section "Known gaps" names the owner decision on W-22 of the archived change `2026-12-10-fix-review-lows-2026-12-08` ("Risks / Trade-offs" of its `design.md`).
- `serve` accepts a session timeout up to the bound 9223372036854 s. A value of `session.absolute_timeout` from about 2.1e11 s up to that bound passes the start check and still breaks every session.
  A value of `session.idle_timeout` from about 9.2225e12 s up to that bound also passes the start check and breaks every session.
- The session query subtracts `session.absolute_timeout` from `now()`. PostgreSQL rejects `now() - 2.2e11 s` as out of range.
  The same query adds `session.idle_timeout` to `now()` (`crates/recipe-db/src/session_store.rs`:24). The owner keeps the bound.

## Risks and trade-offs

- A changed constant can make an old negative case pass for a wrong reason. Mitigation: each task runs the changed file before the runbook edit and sees its exact pins fail on the runbook.
  After the edit, each rule must reject its mutant with the expected message.
- The fix rounds of the plan review change the body of ADR-0246. Its Status stays Accepted with no amendment note, because `main` does not hold the ADR yet (owner decision).
- `OLDER_*` of `test_upgrade_path_text.py` read one older hop. The hop 0.9.0 to 0.10.0 then has no constant. Mitigation: `test_upgrade_handoff_text.py` pins its paragraph by exact text.
- The probe of `recipe-pgtools:0.10.2` is not run in this change, so `check` is the expected result. Mitigation: `deploy/pgtools/` has no change since `v0.10.0` (ADR-0246, "Risks and mitigations"). The release check of D8 prints the result, and the maintainer records it.
