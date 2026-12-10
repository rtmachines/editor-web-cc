# Design: fix-review-lows-2026-12-08

## Context

The findings W-05 to W-26 are in `docs/plan/review/2026-12-02-full-repo-review.md` §4. B-02, B-04, and the two CSRF tests come from the review of 2026-11-21 (`docs/plan/review/2026-11-21-fix-plan-closure.md`). The triage of 2026-12-08 read each finding again at `97a47f3f`. Two plan reviews of 2026-12-08 (Opus and Codex) changed this plan. The owner answered the open questions on 2026-12-08.

- Three ADRs record the decisions. ADR-0244 and ADR-0245 each hold one decision (`.claude/rules/docs.md`).
- ADR-0243 groups its items (a) to (d) as "documents follow the code", like ADR-0168, ADR-0191, and ADR-0213. The owner approved this grouping on 2026-12-08.
  - ADR-0243 records W-07, W-14, W-20, and the index rule of W-26. Its item (c) adds the relation Export → Machine Link to the graph of `overview.md` §4.
  - ADR-0243 (d) applies the index rule of `data-model.md` §1 to each foreign key. `data-model.md` §1 and `.claude/rules/sql.md` get the same text.
  - ADR-0244 records B-02. It amends ADR-0211 (c) and adds one sentence to `reliability.md` §4.4.
  - ADR-0245 records the saved notice of W-21 and W-24. It amends ADR-0163 (c), `api.md` §5.4, and `reliability.md` §1.1.
- The plan writes the three ADRs, their amend notes, the index rows, the decision map, the edits of `docs/architecture/`, and the rule of `.claude/rules/sql.md`.
- The plan pull request also runs task 1.1 (W-19) before task 1.2, so check A passes in full there.
- The decision map has no row for Machine Link. A new row "Bounded contexts and the context graph" holds ADR-0243 (c).
- The Rust tests read only the rows of `reliability.md` §1.2 and §7.11 and `api.md` §3.3. The scripts of `deploy/ci/` read `overview.md` §5 and `reliability.md` §7.
- The plan changes none of these parts. The plan pull request thus probably keeps CI green.

## Goals / Non-Goals

**Goals:**

- Each selected finding gets one test-first task, or one mechanical text task whose check command fails on the wrong text.
- Each task has one crate or one directory and a fixed file set. The owner approved one exception on 2026-12-08: task 7.1 changes `deploy/ci/` and `.github/workflows/`.
- The texts of `docs/architecture/` state the code after this change.

**Non-Goals:**

- `proposal.md` "Out of scope" lists the four items of the owner decision.
- No migration, no new route, and no new error code.

## Decisions

### D1: One read of the open requests (W-05)

- `open_requests` in `crates/recipe-db/src/machine_link_store.rs` runs one statement. The macro `open_request!` keeps the prefix `WHERE l.machine_id = $1 AND`.
- The condition after the prefix is one group: `((l.state = 'pending' AND now() < l.claim_deadline) OR (l.state = 'claimed' AND l.claimed_by = $2))`. Both alternatives stay under the machine predicate.
- The statement also returns `l.state`. The function puts the row into `pending` or into `claimed` by that state.
- The unique index `load_request_machine_id_active_unique` permits one active request per machine, so the statement returns at most one row.
- ADR-0227 (t) and the row `ReportMachineState` of `data-model.md` §6 do not change. They name the two fields, not the count of statements.

Race test (owner decision 1). The block lives only in the test database of the test. Production code gets no seam.

1. As superuser, the test creates the function `gate_open_read()`. It is `VOLATILE` PL/pgSQL and returns `true`.
2. The function calls `pg_advisory_xact_lock_shared` with the gate key of `tests/storage/support/gate.rs`, but only when `current_query()` holds the text `FROM load_request l JOIN recipe_version`.
3. That text is in both old statements and in the new statement. The statements of the claim use the alias `r`, so the gate never stops the claim.
4. The test enables row-level security on `load_request`. It creates one policy `FOR ALL TO recipe_app USING (gate_open_read()) WITH CHECK (true)`.
5. No second policy exists. A permissive `true` policy would join the gate with `OR`, and the planner could then skip the call.
6. The test closes the gate and starts the report of `plc-m12` for `M12` with `claim: null`. It polls `pg_stat_activity` until the report waits at the gate.
7. The test runs the claim of `L1` by `plc-m12` to its commit. Then it opens the gate and reads the entry result.

- Today the read of `pending` keeps the snapshot from before the claim and returns `L1`. The read of `claimed` takes a new snapshot and returns `L1` again. The test expects `L1` in one field only, so it fails today.
- Locks: the report holds `machine FOR SHARE` and its `machine_link_state` row. With `claim: null`, it locks no `load_request` row.
- The claim reads the identity of the request without a lock (`claim.rs`, `ClaimScope::lock`). Then it takes `machine FOR SHARE` and `recipe_version FOR SHARE`, and reads the recipe.
- Then it takes `load_request FOR UPDATE`. It does not read `machine_link_state`. Its statements use the aliases `r` and `a`, so the gate does not stop them. The claim therefore commits while the report waits.
- Doubt: if the claim waits for the report, the race cannot occur, and the implementer stops and reports.
- Guard test of the machine predicate: one account serves `M12` and `M13`, and `L2` of `M13` is `claimed` by it. The report for `M12` gives `null` in both fields.
- The guard test passes today. Mutation proof: it fails when the `OR` stands outside the machine predicate.

### D2: Next load request id before the command (W-06)

- `WebState` in `crates/recipe-web/src/state.rs` gets the field `load_request_ids: fn() -> Result<LoadRequestId, AppError>`. Its doc comment names the problem that it solves (R43).
- `WebState::new` sets it to `recipe_app::machine_link::new_load_request_id`, so `recipe-server` does not change.
- The builder `with_load_request_ids` replaces the function. It has `#[cfg(test)]`, so no production caller exists. This is the smallest injection that `.claude/rules/rust.md` permits: a plain function pointer and no new trait.
- The handler `load` in `crates/recipe-web/src/pages/versions/load.rs` calls the function before `RequestRecipeLoad::execute`, and only for an HTMX request. A request without HTMX gets `303` and needs no id.
- `LoadForm::fresh` gets the id as a parameter. `load_part` of the version page calls `new_load_request_id()` as today.
- A failed read of the random bytes gives `AppError::TaskFailed` with the stage `Token`. That is `500 E-WEB-011` (`reliability.md` §1.2). The command then does not run, so no request and no audit entry `RecipeLoadRequested` exist.
- Red step: the route test uses `with_load_request_ids` with a function that fails. The test does not compile today.
- Mutation proof: the test fails when the handler calls the function after the command.
- Guard test: a request without HTMX and the same failing function gets `303`, one new load request, and one audit entry `RecipeLoadRequested`. It fails when the handler calls the function for every request.
- The render after the commit does not change. ADR-0227 (bm) stays (proposal "Out of scope").

### D3: Integer fields of an adapter body (W-11)

- The fields `seq` and `version` (`crates/recipe-web/src/adapter/reports.rs`) and `vendor_code` (`crates/recipe-web/src/adapter/result.rs`) share `integer`.
- With the feature `arbitrary_precision`, a JSON number and the object `{"$serde_json::private::Number": "7"}` both reach the visitor `visit_map` of `serde_json::Number`. A visitor cannot tell them apart.
- Mechanism (owner decision Q8): `integer` reads the field as `Box<serde_json::value::RawValue>` with the feature `raw_value`. It refuses a text that does not start with `-` or a digit. Then it parses the text as an `i128`.
- `serde_path_to_error` 0.1.20 passes the name of `deserialize_newtype_struct` unchanged, so the path of the field stays.
- `RawValue` has its own private key `$serde_json::private::RawValue`. A test sends that object as `seq` and expects `422 E-LNK-009` at `$.seq`. The fault path drops a last segment with a private key of `serde_json`. Reason: `api.md` §10 permits no name that the client sent (owner decision of 2026-12-10).
- Required behavior: every refusal gives `422 E-LNK-009` with the path of the field. The paths of `reports_tests.rs` for `1042.0`, `1.042e3`, `3.0`, and `3e0` do not change.
- Further cases: a fraction such as `1042.5`, an exponent such as `1e3`, and a value outside the range of the field.
- A refusal changes no link state, lease, load request, or audit entry. The Basic check before the body still records its login attempt (ADR-0109).
- Rejected: `i128::deserialize` with `deserialize_i128`. A zero fraction then gives a syntax fault with the path `$`.
- The body reaches each field through `serde_json::Deserializer` and the `MapAccess` of `Object` in `adapter_json_body.rs`. No `serde_json::Value` holds the body first.
- Doubt: if a test shows that a refusal case is still accepted or that a path is lost, the implementer stops and reports. The new feature of `serde_json` needs a pass of `cargo deny check`.

### D4: Error of a failed hashed body at approval (W-16)

- `check_and_hash` in `crates/recipe-app/src/recipe/approve_version/prepare.rs` gets an extracted hash step. The step maps the error of `HashedBody::build` to `ExportError::Serialize` (`E-EXP-004`).
- The row `ApproveVersion` of `data-model.md` §6 and the requirement "Content hash at approval" already state this code.
- The mapping uses `serde_json::Error::custom` with a fixed text, like `year_out_of_range` in `crates/recipe-domain/src/export/facts.rs`. The text ends with the code of the dropped build error and holds no value of the draft.
- `check_for_approval` runs first and checks the same units and types as `HashedBody::build` (`crates/recipe-domain/src/export/body.rs`). No input of the command thus reaches the mapping.
- Red step: the unit test calls the extracted step with `LiveUnits` that lack the unit of a parameter. The step does not exist, so the test does not compile today.
- A second assertion pins that a fault of `check_for_approval` keeps `E-RCP-020`.
- No fault seam injects a failure of the build after valid checks. Owner decision 1 approves seams only for W-05 and W-06.

### D5: Target of the rebind toast (W-21)

- `rebind` in `crates/recipe-web/src/pages/versions/rebind.rs` builds `to_text` from the posted form when the form finds its group.
- Else it takes the name from the version view that `rebound` reads after the commit. The outdated entry whose `from` equals the sent `to` gives `<type_name>@<current>`.
- When neither source names the target, the handler passes `WebError::Internal { request_id }` (`E-WEB-010`) to `saved_notice` (ADR-0245 (b), (c)). The handler never formats a `PlcTypeId`.
- Red step: today the toast holds the UUID of the target, so the assertion on the name fails. The scenario names `ST_Motor`, and the route fixture uses `ST_Zone`.
- The test checks only the content of `#toast`. The success body also holds the next rebind form, whose hidden fields hold type UUIDs.
- The test sends valid member values and the unchanged `row_version`. It first checks the commit: the stored parameters use the sent target.
- The command accepts the stale form. `plan_rebind` requires only a higher revision than the source, not the newest (`crates/recipe-domain/src/recipe/rebind/target.rs`). `member_values` accepts the sent values when `form` is `None` (`rebind.rs`).
- Fixture of the red step: `recipe_world`, then `seed_zone_v4`, then the body of `body_v3` from `ST_Zone@2` to `ST_Zone@3`. The posted pair finds no group, and the toast must name `ST_Zone@3`.
- Missing name: `bounded_world(3)` sets `form.rebind_leaves` to 3, and the rebind of `ZONES` needs 4 new values. `posted_form` then gives `None`.
- A valid rebind to the newest `ST_Zone@3` leaves no outdated entry of that target. The answer is the saved notice with the new `rowVersion` and one `WARN` line with `E-WEB-010`.
- Today that toast holds the UUID of `ST_Zone@3`, so this test fails too. It needs no new hook.

### D6: Saved notice after a failed render of a definition save (W-24)

- ADR-0245 (a) and (e) give the rule. `saved` in `crates/recipe-web/src/pages/parameters/edit.rs` calls one new function `committed_answer` after the commit.
- `committed_answer` takes the result of the read. It runs `stored_shown` and `saved_body` and returns the response. Every error of these steps goes to `saved_notice`.
- Red step: the test calls `committed_answer` through a `Ctx` like `grid_builds_tests.rs`. It passes a `ParameterView` of `SPEED` whose `tree` is the tree of another type, so `stored_shown` fails with `E-WEB-010`.
- The test expects `200`, the notice in `#toast`, `HX-Trigger` with the committed `rowVersion`, and one `WARN` line with `E-WEB-010` and the `request_id`.
- The function does not exist, so the test does not compile today. Mutation proof: the test fails when `committed_answer` returns the error of `stored_shown` with `?`.
- `saved_body` (`edit.rs`) gives `WebError::Internal` on three paths. A template fails to count or to render its bytes. The sum of the lengths overflows. The form has no out-of-band attribute (`with_form`).
- `committed_answer` builds the form with `Place::OutOfBand` from the output of `stored_shown`. No input of a test reaches the three paths without a parameter for tests.
- Such a parameter is a new seam, so the code review checks the three paths of `saved_body` (owner decision 2).
- A route test of a render fault needs a `ParameterView` with a wrong tree from the store. `MemoryStore` has no such hook, so the code review also checks that route path.
- `MemoryStore` has only the read fault `fail_begin_after_commit`, which an existing test covers.
- The `WARN` line gets the common message of ADR-0245 (d). This task changes it in `saved_notice.rs` and in the two tests that count the old message.

### D7: Leaf path check of the preview (B-02)

- ADR-0244 gives the rule. `PreviewTypes` in `crates/recipe-app/src/recipe/queries/preview.rs` gets a count of the array rows that it adds.
- The count `added` that makes the preview ids counts every derived row, also a string row. It stays as it is.
- When the count of array rows is above 0, `preview_tree` runs `check_leaf_path_bytes` on the resolved tree. This equals the condition of `wrap_arrays` in `crates/recipe-app/src/plant/ensure_derived.rs`.
- A new string row alone runs no check. Its tree has no leaf path that can fail.
- `crates/recipe-app/src/recipe/queries/parameter_form.rs` returns the error like the other preview errors. The web layer already shows `E-PLT-018` under the field `type` (`type_error` in `crates/recipe-web/src/pages/parameters/reply.rs`). No web code changes.
- A refused preview falls back to the previous preview type of the form (`load_shown` in `reply.rs`). The route test covers both an empty form and a form with a previous grid.

### D8: Operation name of `ListDeletedRecipes` (W-17)

- `operation_key` in `crates/recipe-web/src/error/values.rs` returns `operation-list-deleted-recipes` for `Operation::ListDeletedRecipes`.
- `Operation::name` stays `ListRecipes`. The security event `forbidden` stores that name (`crates/recipe-app/src/auth/authorize.rs`), so no stored data changes.

### D9: Order of the value body permit and the body deadline (B-04)

- A route test holds every permit of `http.value_body_permits`. It uses the paused clock of `tokio`.
- The test starts one more `POST` to a value route while every permit is held. It polls that request until the poll gives `Pending` at the permit.
- Only then does the test advance the paused clock. Without that first poll, the request could pass the permit after the release, and the swapped layers would pass too.
- The test releases the permits after 6 s, below `http.body_read_timeout` (10 s). The permit wait has its own bound of that key (`reliability.md` §7.4).
- Then the test streams the body in parts over 6 s. The sum of 12 s is above `http.body_read_timeout` and below `http.request_timeout` (30 s).
- The request succeeds only when the body deadline starts after the permit, as `reliability.md` §7.4 row "Value body permit" says.
- The test passes today by design. Mutation proof: it fails when `value_body_permit` and `body_deadline` swap their places in `routes.rs`.

### D10: CSRF tests on the plain HTTP branch (identity-access)

- Both tests go to the new file `crates/recipe-web/src/csrf/http_branch_tests.rs`. `csrf/tests.rs` has 779 lines.
- Each test uses `session.secure=false`, a matching `Host` and `Origin` of plain HTTP, and no `Sec-Fetch-Site`.
- Test 1: a mutating request with a bad token gets `403 E-WEB-007`, and a request without a token too.
- Test 2 (owner decision Q7, the plain HTTP reading): `POST /login` with a valid `csrf_pre` and its cookie `recipe_csrf` passes the CSRF check.
- Test 2 also sends a valid `csrf_pre` with a cookie of another nonce. That request gets `403 E-WEB-007`.
- The tests pass today by design. Mutation proof: test 1 fails when the plain HTTP branch skips the token check. Test 2 fails when it skips the check of `csrf_pre`.

### D11: CI run of each push to main (W-09)

- The group of `ci.yml` and `playwright.yml` gets the commit for a push: `${{ github.event_name == 'push' && github.sha || github.ref }}` after the prefix (owner decision Q3).
- A pull request and a dispatch keep the group of their ref. `cancel-in-progress` keeps `${{ github.event_name == 'pull_request' }}`, so only a pull request cancels a run.
- The comment of `ci.yml` then states the true behavior. ADR-0128 (d) and ADR-0094 do not change.
- A new text test in `deploy/ci/` reads both workflow files. It evaluates the group for four events.
  - Two pushes with two commits get two groups.
  - Two commits on one pull request get one group, and `cancel-in-progress` gives `true`.
  - Two dispatches on one branch get one group, and `cancel-in-progress` gives `false`. A push also gives `false`.
- A group keyed by the commit for every event fails the second case. The current group fails the first case.
- The evaluator accepts only the two expression forms above and fails on another form, for example a literal `true`.

### D12: Bound of the session timeouts (W-22)

- `seconds` in `crates/recipe-server/src/config/serve.rs` also refuses a value above `i64::MAX / 1_000_000` seconds (9 223 372 036 854). The message names the key and the bound.
- The bound is the `bigint` limit of `micros` in `crates/recipe-db/src/interval.rs`. `reliability.md` §7.11 gets no maximum (owner decision Q1).
- PostgreSQL refuses a timestamp for a timeout above about 2.1e11 s. The CHANGELOG entry states this limit.
- The unit tests are in `crates/recipe-server/src/config/serve/tests.rs`. Each key passes at the bound and fails one second above it.
- A process test in `crates/recipe-server/tests/serve.rs` uses `run_failing_start`. It holds the ports, so it proves that `serve` opens no listener.

### D13: Wall-clock bounds of three tests (W-25)

- `crates/recipe-db/tests/storage/migrate.rs`, the test without a retry: the test counts the attempts of the migrator.
  - As superuser, it creates the sequence `public.migrate_attempts` and grants its use to the migrator. The broken migration first calls `nextval('public.migrate_attempts')`.
  - The schema name is needed, because the migrator can have a schema of its own role first in its path (`migrate.rs`).
  - A sequence keeps its value after a rollback. The test reads `CASE WHEN is_called THEN last_value ELSE 0 END`, like `counted_runs` of `support/identity.rs`, and expects 1.
  - A fresh sequence has `last_value` 1 before its first call. Without `is_called`, a run that fails before the migration would look like one attempt.
  - The test also checks the error of the broken migration, so a fault before the migration fails the test.
  - An outer `tokio::time::timeout` of 30 s only guards against a hang. The bound of 1 500 ms goes away.
  - Mutation proof: the test fails when the migrator retries once.
- The connect timeout test of the same file and `crates/recipe-server/tests/pg_env.rs` keep the lower bound.
  - Their upper bound only guards against a hang. It is a slack of at least 30 s in `migrate.rs` and `CHILD_LIMIT` in `pg_env.rs`.
  - The connect timeout test of `migrate.rs` also asserts a time below the default `connect_timeout`. A migrator that ignores the setting then fails.
  - These changes remove a bound and have no red step. The kept lower bound still fails when the connect timeout ends early.
- Other upper bounds, for example in `crates/recipe-server/src/probe/tests.rs`, are not part of W-25.

### D14: Index of each foreign key (W-26)

- The rule is ADR-0243 (d), as `data-model.md` §1 and `.claude/rules/sql.md` state it (owner decision 1). The test checks exactly that rule.
- A new test in `crates/recipe-db/tests/storage/` reads `pg_constraint` (`contype = 'f'`) of the schema `public` after all migrations.
- Only a valid index without a predicate and without an expression counts. The test skips each index with `indpred`, `indexprs`, or `NOT indisvalid`.
- Such an index covers a foreign key in one of two layouts.
  - Layout 1: its first key columns are the columns of the foreign key, in any order.
  - Layout 2: its first key column is a foreign key column whose referenced column alone is a unique key of the parent. One parent row then has one value of that column, so the index finds each child row of that parent.
- `UNIQUE (machine_id)` of migration 0012 is layout 2. Its comment states that it serves as the index of the foreign key `(machine_id, plc_platform)`.
- Order: first the test checks the shipped schema and expects no gap. Then it creates the test tables as superuser in its own test database.
- Gap cases: a foreign key that only a partial index covers. A foreign key column without an index.
- A third gap case: a parent with only `UNIQUE (a, b)`, and a child with the foreign key `(a, b)` and only the index `(a)`. Column `a` alone is no unique key of the parent.
- Covered case: a second child of that parent with the index `(b, a)`. Layout 1 covers it, so the order of the columns does not matter.
- The second check expects exactly the three gaps and no gap of the covered case.
- Mutation proofs: the partial case is no longer a gap when the test drops the `indpred` rule. The shipped schema has seven gaps when the test drops layout 2.
- The index `(a)` is no longer a gap when layout 2 accepts each first column of a foreign key. The covered case is a gap when layout 1 requires the column order of the foreign key.

Result of 2026-12-08 (owner decision Q6): a throwaway container of `postgres:16.15-bookworm` applied the 23 migrations of `97a47f3f`. One query with both layouts found 32 foreign keys and 8 composite foreign keys. No foreign key has a gap. The same query reported both negative tables as gaps.

| Foreign key | Layout | Index |
|---|---|---|
| 24 foreign keys of one column | 1 | an index on that column |
| `unit.unit_parent_exists` | 1 | `unit_parent_path_idx` |
| `recipe.recipe_machine_platform` | 2 | `recipe_machine_id_all_idx` |
| `recipe_version.recipe_version_recipe_platform` | 2 | `recipe_version_number_unique` |
| `recipe_version.recipe_version_based_on_same_recipe` | 2 | `recipe_version_based_on_idx` |
| `parameter.parameter_version_platform` | 2 | `parameter_tag_unique` |
| `parameter_limit.parameter_limit_parameter` | 2 | `parameter_limit_pkey` |
| `parameter_translation.parameter_translation_parameter` | 2 | `parameter_translation_pkey` |
| `plc_connection.plc_connection_machine_platform` | 2 | `plc_connection_machine_unique` |

- With layout 1 only, the last seven rows were gaps. Each of them is a consistency foreign key whose first indexed column references the primary key of the parent.
- If the test later finds a gap, the implementer stops and reports the table, the constraint, and the indexes. This change plans no migration.

### D15: Texts (W-07, W-14, W-18, W-19, W-20, W-23) and release notes

- W-07, W-14, and W-20 are done in the plan through ADR-0243 (a), (b), and (c). No code changes.
- W-18: `.claude/rules/web.md` says "every form that mutates the version", as `api.md` §4 step 1 and ADR-0213 (f) say.
- W-19: the ten index rows get the notes of the Status lines of their ADR files. The triage lists the rows.
- W-23: the doc comment of `Command::Serve` says what `serve` does.
- The check commands of tasks 1.1, 1.2, 7.3, 8.1, and 9.1 follow. Each one exits with a status other than 0 on the wrong text.

Check A compares the Status line of each ADR file with the status cell of its index row. Each ADR needs a row.

- ADR-0163, ADR-0166, ADR-0211, and ADR-0243 to ADR-0245: the full texts must be equal.
- The ten ADRs of W-19: the texts from the first "Amended by" or "Superseded by" must be equal.
- Every other ADR: the sets of ADR numbers in those parts must be equal. A full text comparison of every row is outside this change.
- Results of 2026-12-08: the plan files give the ten ADRs of W-19. A copy after tasks 1.1 and 1.2 passes.
- Wrong copies fail. One has `ADR-0163 (z)` in the row of ADR-0245. One has "never" in place of "also" in the row of ADR-0163. One has no row of ADR-0244.

```bash
python3 -I -c "import re,pathlib as p;d=p.Path('docs/adr');W={'0019','0031','0041','0050','0109','0154','0156','0202','0207','0227'};F={'0163','0166','0211','0243','0244','0245'};k=lambda t:t[min([i for i in (t.find('Amended by'),t.find('Superseded by')) if i>=0] or [len(t)]):].strip();n=lambda t:set(re.findall(r'ADR-(\d{4})',k(t)));rows={m[0]:m[1] for m in re.findall(r'^\| \[(\d{4})\]\([^)]*\) \|.*\| (.*) \| \d{4}-\d\d-\d\d \|$',(d/'README.md').read_text(),re.M)};st={f.name[:4]:re.search(r'^Status: (.*)$',f.read_text(),re.M)[1] for f in sorted(d.glob('[0-9]*.md'))};bad=[a for a,s in st.items() if a not in rows or (rows[a].strip()!=s.strip() if a in F else k(rows[a])!=k(s) if a in W else n(rows[a])!=n(s))];print(bad);raise SystemExit(bool(bad))"
```

Check B finds `Accepted. ` at the start of the Status line of each new ADR. The status cell of its index row must equal that line.

- Results of 2026-12-08: the plan files fail. A copy after tasks 1.1 and 1.2 passes. The copy with `ADR-0163 (z)` in the row of ADR-0245 fails.

```bash
python3 -I -c "import re,pathlib as p;d=p.Path('docs/adr');rows={m[0]:m[1] for m in re.findall(r'^\| \[(\d{4})\]\([^)]*\) \|.*\| (.*) \| \d{4}-\d\d-\d\d \|$',(d/'README.md').read_text(),re.M)};st={a:re.search(r'^Status: (.*)$',next(d.glob(a+'-*.md')).read_text(),re.M)[1].strip() for a in ('0243','0244','0245')};bad=[a for a,s in st.items() if not s.startswith('Accepted. ') or rows.get(a,'').strip()!=s];print(bad);raise SystemExit(bool(bad))"
```

Check C reads the bullets of the section `[Unreleased]` of `CHANGELOG.md`. An indented line belongs to the bullet above it.

- Each fixed text of the table is in exactly one bullet. The nine texts are in nine different bullets.
- The bullets of W-21, W-24, and B-02 also hold their ADR number.
- Results of 2026-12-08: the current file fails. A copy with the nine bullets of the table passes.
- These wrong copies fail: one bullet with all nine texts, and nine bullets where the W-24 bullet has no `ADR-0245`.

| Entry | Fixed text |
|---|---|
| W-05 | `claim of a load request` |
| W-06 | `E-WEB-011` |
| W-11 | `E-LNK-009` |
| W-16 | `E-EXP-004` |
| W-17 | `List deleted recipes` |
| W-21 | `rebind-done` and `ADR-0245` |
| W-22 | `2.1e11` |
| W-24 | `answer failed after a committed change` and `ADR-0245` |
| B-02 | `E-PLT-018` and `ADR-0244` |

```bash
python3 -I -c "import re,sys;s=open('CHANGELOG.md',encoding='utf-8').read();u=s.split('## [Unreleased]',1)[1].split('\n## [',1)[0];b=re.findall(r'^- .*(?:\n(?!- |#|\n).*)*',u,re.M);need=[('claim of a load request',''),('E-WEB-011',''),('E-LNK-009',''),('E-EXP-004',''),('List deleted recipes',''),('rebind-done','ADR-0245'),('2.1e11',''),('answer failed after a committed change','ADR-0245'),('E-PLT-018','ADR-0244')];hit=[[i for i,x in enumerate(b) if t in x] for t,_ in need];bad=[t for (t,a),h in zip(need,hit) if len(h)!=1 or a not in b[h[0]]];ids=[h[0] for h in hit if len(h)==1];bad+=['shared entry'] if len(set(ids))!=len(ids) else [];print(bad);sys.exit(bool(bad))"
```

Check D finds the new rule of W-18 and no old rule in `.claude/rules/web.md`.

```bash
grep -qF -e '- Every form that mutates the version has the hidden field `row_version` (`api.md` §4 step 1). Every mutating request on a draft sends it.' .claude/rules/web.md && ! grep -qF 'Every form on a draft page has the hidden field' .claude/rules/web.md
```

Check E finds the new doc comment of W-23 and no old text in `crates/recipe-server/src/config/args.rs`.

```bash
grep -qxF '    /// Start the web server and the background jobs.' crates/recipe-server/src/config/args.rs && ! grep -qF 'This build does not run it.' crates/recipe-server/src/config/args.rs
```

## Risks / Trade-offs

- [The `bigint` bound of W-22 does not close the finding] → A test on PostgreSQL 16 gave "timestamp out of range" for `now() - 2.2e11 s` and for `now() + 9 223 372 036 854 s`. `session_store.rs` runs `now() - $3 * interval '1 microsecond'` for `session.absolute_timeout`. A value from about 2.1e11 s up to the bound thus still breaks every session. The owner keeps the bound, and the CHANGELOG entry states the limit.
- [A group per commit runs several `main` runs at the same time] → Each run needs a GitHub-hosted runner. Merges to `main` are rare, so the queue stays short. Two runs can save the same cache key, which gives only a warning.
- [The race test of D1 changes the security of `load_request`] → The change stays in the test database of that test. Each storage test has its own database.
- [The extracted functions of D4 and D6 exist for a test] → Each is a step of the handler with one purpose. The doc comment names the problem that it solves (R43).
- [The function pointer of D2 exists for a test] → It is the smallest injection. The default is the production function, and only test code replaces it.
- [The common message of ADR-0245 (d) changes a log text] → A log search for the old text finds no new line. The CHANGELOG entry of W-24 names the new text.
- [A column without its own index, ADR-0243 (d)] → A query that filters only by that column scans the table. A search of `crates/recipe-db/src` on 2026-12-08 found no such query.

## Migration Plan

No migration. The change ships with the next release. No upgrade or rollback step changes.

## Open Questions

The owner answered Q1 to Q8 and the questions of the second plan review on 2026-12-08. D1, D2, D3, D5, D6, D10, D11, D12, and D14 hold the answers. No question is open.

- The index rule of `.claude/rules/sql.md` now applies to each foreign key (ADR-0243 (d)).
- The `saved_body` branch and a render fault at route level stay with the code review (D6). The missing target name of `rebind` gets a route test (D5).
