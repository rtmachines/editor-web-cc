# Design

## Context

See `proposal.md`, section "Why". The change records no new decision. These documents hold the rules:

- ADR-0229 (g) to (j): the three counts, the two queries, and the scope of the third count. Item (j) gives the two paths after a count above 0.
- ADR-0227 (bq): the seven load actions and the code-only rollback. ADR-0229 (j) amends it.
- ADR-0202 (q): the two counts of the STRING encoding.
- `reliability.md` §7.10 step 6: the two rollback paths.
- `docs/ops/runbook.md`, section "Roll back on the newer schema", and section "Roll back with the _premigrate set".
- `docs/ops/adapter-account.md`, section "Roll back the code".

The third count runs at each site as a safety check:

- ADR-0227 rule 5 refuses `RequestRecipeLoad` with `E-LNK-001` without a fresh link state from an adapter report.
- Only `ReportMachineState` of an adapter writes that link state. So a load entry needs an adapter run.
- A site can hold load entries of an earlier or a test adapter run, or of an adapter that the site no longer has.

Current tests:

- `crates/recipe-db/tests/storage/rollback_query.rs` reads the first SQL block of the runbook section and expects two columns (ADR-0229 (h)).
- No test reads the count query of `docs/ops/adapter-account.md`.
- No test checks that the runbook section names the third count and links to its query.
- `deploy/ci/test_runbook_text.py` already imports `runbook_heading_section` from `deploy/ci/test_upgrade_runbook.py`. `deploy/ci/check.sh` runs each `deploy/ci/test_*.py`.

## Goals / Non-Goals

**Goals:**

- The delta spec states the three counts, the link, and the two paths of ADR-0229.
- A text test fails when the runbook section loses the third count or the link.
- A storage test fails when the query of `docs/ops/adapter-account.md` misses a load action or does not run.

**Non-Goals:**

- No change of the runbook query or of its two-column tests.
- No new requirement for ADR-0229 (a). See `proposal.md`, section "Out of scope".

## Decisions

### D1. The text test lives in `deploy/ci/test_runbook_text.py`

- The file already uses `runbook_heading_section`. It reads the level-4 section "Roll back on the newer schema".
- Alternative: `deploy/ci/test_upgrade_runbook.py`. That file holds the upgrade workflow tests and is near the file-size limit.
- The test checks literal text: `utf8_machines`, `encoding_entries`, and the words "three counts".
- The test splits the section into its numbered steps. It checks the content of one step, not the whole section.
- The step that names the seven load actions holds the link `adapter-account.md#roll-back-the-code`. The section has that link in more than one place.
- The step that runs `docker compose rm -s -f app` has no condition on an adapter. So the delete applies at each site.
- A permanent negative case patches `pathlib.Path.read_text` with `mock.patch.object`, as the file already does.
- The test cites section names, link targets, and step content, not step numbers. Other edits of release 0.9.0 can change the step numbers.

### D2. The storage test lives in `rollback_query.rs`

- The file already reads a SQL block from a Markdown file and runs it as the superuser.
- A pure function `sql_block(text, heading)` returns the first SQL block after a heading of a Markdown text.
- A pure function `load_action_names(sql)` returns the action names of the `IN` list of the query.
- The new reader applies `sql_block` to the heading `## Roll back the code` of `docs/ops/adapter-account.md`.
- The test runs the query on a fresh database and after one `RequestRecipeLoad`. It expects the column `load_entries` with 0 and then with 1.
- A second check compares the action names of the query with the seven load actions of `AuditAction`. Then a missing or misspelled name fails the test.
- A permanent negative test uses an in-memory copy of the query without one action name. The comparison then fails.
- The reader of the runbook query and its two-column tests stay unchanged (ADR-0229 (h)).

`RequestRecipeLoad` writes an entry only when its preconditions hold:

- The machine has a fresh link state `ready_for_changeover`. The test writes it through the store path of a status report.
- The use case gets `LinkPolicy` and `RequestPolicy`.
- The version has the state approved and is loadable on the platform of the machine.
- The actor holds the permission of `RequestRecipeLoad`. The Administrator `app.user` of the harness holds it.

## Risks / Trade-offs

- [ADR-0229 says "No code or migration changes" in its decision drivers and Consequences] → The same lines name this change and its tests. The tests change no behavior.
- [The worktree has no red state, because the docs are written] → Each test has a permanent negative case on text in memory. Task 1.1 patches `pathlib.Path.read_text`. Task 1.2 uses a copy of the query without one action name.
- [Other edits of release 0.9.0 can rename a heading] → Each test names the heading in one constant. A missing heading gives a clear message.
