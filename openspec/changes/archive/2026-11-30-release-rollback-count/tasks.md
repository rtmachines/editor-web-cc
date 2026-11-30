# Tasks

## 1. Tests of the three counts

- [x] 1.1 (deploy/ci) Add the class `RollbackCountRunbookTests` to `deploy/ci/test_runbook_text.py`.
  - The test reads the level-4 section "Roll back on the newer schema" with `runbook_heading_section`.
  - It requires `utf8_machines`, `encoding_entries`, and the words "three counts" in the section.
  - A helper splits the section into its numbered steps. Each step includes its continuation lines.
  - It requires the link `adapter-account.md#roll-back-the-code` in the step that names the seven load actions. A link in another step does not count.
  - It requires one step that runs `docker compose rm -s -f app`. That step has no condition "At a site with an adapter".
  - It names no step number. Each failed check gives a message with the missing text.
  - Red test: a permanent negative case patches the text with `mock.patch.object(pathlib.Path, "read_text", ...)`, as the file does now.
  - The negative case gives a section with two counts and no link. It also gives a section whose delete step has the adapter condition. Each check fails.
  - Check: `python3 -I -B deploy/ci/test_runbook_text.py` passes on the runbook of the worktree. `bash deploy/ci/check.sh` passes.
- [x] 1.2 (recipe-db) Add the tests of the third count to `crates/recipe-db/tests/storage/rollback_query.rs`.
  - Add the pure function `sql_block(text: &str, heading: &str) -> String`. It returns the first SQL block after the heading.
  - Add the pure function `load_action_names(sql: &str) -> BTreeSet<String>`. It returns the names of the `IN` list.
  - A new reader applies `sql_block` to the heading `## Roll back the code` of `docs/ops/adapter-account.md`.
  - One test compares `load_action_names` of the query with `as_str` of the seven `AuditAction` variants `RecipeLoadRequested` to `RecipeLoadReleased`.
  - The same test asserts that `AuditAction::ALL` has exactly these seven variants with the prefix `RecipeLoad`.
  - Red test: a permanent negative test uses an in-memory copy of the query without one action name. It asserts that the comparison fails.
  - One test expects `load_entries` 0 on a fresh database.
  - One test expects `load_entries` 1 after one `RequestRecipeLoad`. The test seeds these preconditions:
    - A fresh link state `ready_for_changeover` of the machine. Write it through `MachineLinkStore::record` with a report like the helper `report(...)` of `crates/recipe-db/tests/storage/machine_link_store_lease.rs:49`.
    - The status entry of that report has the state `MachineState::ReadyForChangeover`. The helper `entry(...)` of that file writes `Running`.
    - The use case `RequestRecipeLoad::new(app.context(), LinkPolicy::default(), RequestPolicy::default())` with an id from `new_load_request_id()`.
    - An approved version of a recipe of that machine. At the start, the implementer checks that this version is loadable on the platform of the machine.
    - The actor `app.user`. This Administrator holds the permission of `RequestRecipeLoad`.
  - The reader of the runbook query and its two-column tests stay unchanged (ADR-0229 (h)).
  - Check: `cargo test -p recipe-db --all-features --locked rollback_query` passes.

## 2. Gates

- [x] 2.1 (workspace) [mechanical] Run the local checks and record their last lines in the pull request.
  - Red test: none, because the task writes no code.
  - Check: `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features --locked`, and `cargo fmt --check` pass.
  - Check: `openspec validate release-rollback-count --strict` and `openspec validate --specs --strict` pass.
  - Check: the `ste-lint.py` command of `CLAUDE.md` gives 0 hard violations on the scope of ADR-0023 and ADR-0135.

## Workflow follow-up

- Run `code-review` on tasks 1.1 and 1.2. Correct every CRITICAL, HIGH, and MEDIUM finding.
- Archive with `openspec-archive-change` after `cargo test` and `openspec validate` pass.
