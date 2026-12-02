# Full repository review: 2026-12-02

This page is a review record. It is not normative. The review changed no code, doc, spec, or test.

## 1. Scope and HEAD

- Repository: `editor-web-cc`, release `v0.10.0`.
- HEAD: `741d1e7891410015cb44530bb6c0f2299e96392e` (release 0.10.0). The review ran in a separate detached worktree. After the review, `git status --porcelain` showed only this record.
- Date: 2026-12-02.
- Delta since the last full review (`f6cbac9`, 2026-11-21): 939 files.
- The orchestrator rebuilt the code-review-graph in the worktree first: 2377 files, 33148 nodes, 353784 edges.
- Method: one Sonnet agent ran the gates. Fifteen agents read the code by aspect and wrote findings with locations, evidence, and coverage. Codex CLI made an independent second review of the delta. The agent VER merged the inputs, tried to refute each finding, and gave the verdict, the severity, and the status. The briefs of the review agents forbid cargo builds, so their claims rest on reads and scripts.
- Severity scale: `~/.claude/rules/common/code-review.md`. CRITICAL is a security vulnerability or a data loss risk. HIGH is a bug or a significant quality issue. MEDIUM is a maintainability concern. LOW is style or a minor issue.
- Verdicts: `CONFIRMED` means that the verifier saw the defect in the code, or the conflict in both documents. `PLAUSIBLE` means that the code matches the claim, but the failure needs a condition that the verifier did not check.
- Status: the verifier compared each finding with the earlier records and owner decisions. The values are `new`, `known`, `owner-decided`, and `regression`.

### 1.1 Agents, models, and effort

"default" means that the call set no effort. The REC brief gives no effort for REC.

| # | Agent | Aspect and scope | Model | Effort | Output |
|---|---|---|---|---|---|
| 1 | GAT | Gates (section 2) | Sonnet | high | `gates.md`, `gates/*.log` |
| 2 | SEC | Security: Basic layer, adapter routes, sessions, CSRF, gates, secrets, PLC password path, grants, `deploy/` | Opus | default | `findings/SEC.md` |
| 3 | RPA1 | Correctness: `recipe-app` modules `export` and `recipe` | Opus | default | `findings/RPA1.md` |
| 4 | RPA2 | Correctness: the other modules of `recipe-app` | Opus | default | `findings/RPA2.md` |
| 5 | RPA3 | Correctness: `recipe-domain` modules `plant`, `setting`, `text`, `timestamp` | Opus | default | `findings/RPA3.md` |
| 6 | RPA4 | Correctness: `recipe-domain` module `recipe` | Opus | default | `findings/RPA4.md` |
| 7 | RPA5 | Correctness: `recipe-domain` modules `identity`, `audit`, `export`, `machine_link`, error codes, and `recipe-export` | Opus | default | `findings/RPA5.md` |
| 8 | RPB | Correctness: `recipe-db` | Opus | default | `findings/RPB.md` |
| 9 | RPB2 | Completion pass of RPB: load-request flow, write paths, read paths, maintenance of `recipe-db` | Opus | default | `findings/RPB2.md` |
| 10 | RPC | Correctness: `recipe-web` and `recipe-server` (router, layers, `POST` handlers of the delta, start, accept loops, supervisor) | Opus | default | `findings/RPC.md` |
| 11 | RPC2 | Completion pass of RPC: the other command handlers of `recipe-web` and the rest of `recipe-server` | Opus | default | `findings/RPC2.md` |
| 12 | ARC | Architecture: dependency rule, code against ADRs and `docs/architecture/`, ADR index, `openspec/specs/` | Opus | default | `findings/ARC.md` |
| 13 | SQL | `migrations/`, SQL text of `recipe-db`, grants, triggers, lock order, upgrade SQL | Opus | default | `findings/SQL.md` |
| 14 | WEB | Templates, `static/`, i18n bundles, fragment and error contract of `api.md` §1 to §9 | Opus | default | `findings/WEB.md` |
| 15 | DEP | `deploy/`, `.github/`, `tools/`, shell scripts, release steps of `CONTRIBUTING.md`, parts of `docs/ops/` | Opus | default | `findings/DEP.md` |
| 16 | TST | Test quality: inline test modules, `crates/*/tests/`, `e2e/`, `deploy/ci/test_*.py` | Sonnet | high | `findings/TST.md` |
| 17 | VER | Merge and adversarial verification | Opus | default | `verified.md` (W-01 to W-26) |
| 18 | REC | This record | Opus | default | this file |
| 19 | STE | Form pass of this record | Sonnet | high | this file |
| – | CDX | Codex CLI, independent second review of the delta, sandbox read-only | gpt-6.2-astra | high | `codex/CDX.md` |

The agents OCR (open-code-review) and RRV (`rust-review`) did not run. Section 6 gives the reasons. Codex is an external worker. The briefs forbid subagents.

## 2. Gate results

The Sonnet agent GAT ran every gate at HEAD. Seven of the eight gates exited with 0. `cargo deny check` failed with exit code 1. Finding W-13 records this failure.

| Gate | Command | Exit | Result | Time (s) |
|---|---|---|---|---|
| fmt | `cargo fmt --check` | 0 | No formatting diff | 3 |
| clippy | `cargo clippy --all-targets --all-features -- -D warnings` | 0 | No warning. `recipe-server` checked, `dev` profile finished | 44 |
| test | `cargo test --workspace --all-features --locked` | 0 | 11348 passed, 0 failed, 41 ignored | 336 |
| deny | `cargo deny check` | 1 | `advisories FAILED` (yanked crate `pin-project-lite 0.2.17`), `bans ok, licenses ok, sources ok` | 13 |
| openspec | `openspec validate --all` | 0 | 8 passed, 0 failed (8 items) | 2 |
| ste-lint | `tools/ste-lint/ste-lint.py` on the scope of ADR-0023 and ADR-0135 | 0 | 0 hard violations (baseline 0), 385 advisory | 3 |
| deploy-ci | `bash deploy/ci/check.sh` (the command of `ci.yml`, runs each `deploy/ci/test_*.py`) | 0 | 1281 tests OK in 27 files | 123 |
| coverage | `cargo llvm-cov --workspace` | 0 | TOTAL lines 97.58 % (69362 lines, 1679 missed). No crate below 80 %. The lowest crate is `recipe-db` with 95.4 % | 275 |

Every crate is above the gate of 80 % lines of `CONTRIBUTING.md`. The DEP agent also ran `bash -n` on 80 shell scripts, with 0 failures.

## 3. Coverage matrix

Status values:

- **Full**: the agent read every production file of the unit for its aspect.
- **Partial**: the agent read a part of the unit. The note names the part.
- **Pattern**: a scripted search or a scan over the whole unit, without a full read.
- **Skipped**: the unit is in the scope of the aspect, but the agent did not review it. The note gives the reason.
- **N/A**: the unit is outside the aspect.

Column keys: Sec = SEC (Opus). Corr = RPA1 to RPA5, RPB, RPB2, RPC, RPC2 (Opus). Arc = ARC (Opus). SQL = SQL (Opus). Web = WEB (Opus). Dep = DEP (Opus). Tst = TST (Sonnet). Cdx = Codex (gpt-6.2-astra, high). OCR and `rust-review` did not run (section 6), so the table has no column for them.

| Unit | Sec | Corr | Arc | SQL | Web | Dep | Tst | Cdx |
|---|---|---|---|---|---|---|---|---|
| 1. `recipe-web` | Partial: sessions, CSRF, gates, client address, redirects in full. Basic layer, adapter routes, export routes, and the password path of the connection form in part. Other delta pages skipped (no security surface beyond the patterns, context budget) | Partial (RPC, RPC2): router, layers, extractors, error mapping, adapter, link, and export routes, every command handler. The GET page builders and view helpers were not read | Pattern: scans of `uow`, `Permission::`, `memory`, error variants, settings constants | N/A | Skipped (the WEB Coverage table names no file of `src/`. WEB read unit 9) | N/A | Pattern: scans of all inline test modules. Read: adapter error tests, timeout tests, XSS coverage registry | Partial: adapter reports, claims, load submission, connection writes, credential handling |
| 2. `recipe-server` | Partial: config, secrets, cipher. Webhook by grep only | Full (RPC, RPC2), except `watchdog.rs`: RPC read only its exit path. The test helper `supervisor/support.rs` was not read | Pattern: `Cargo.toml`, allocator, port adapter scan, `JobName` | N/A | N/A | N/A | Partial: `mimalloc_unwind.rs`, `healthcheck.rs`, `pg_env.rs`, webhook cancel test | Partial: selected paths |
| 3. `recipe-db` | Partial: session store, login attempts, part of `machine_link_store.rs`, grep for dynamic SQL | Partial (RPB, RPB2): most files in full. RPB read `migrator.rs` lines 1 to 160 and its diff. RPB2 read `window.rs` lines 27 to 53. `address.rs`, `interval.rs`, `options.rs`, and `settings.rs` got crate-wide greps only | Pattern: `migrator.rs`, symbol scans | Partial: SQL of the load-request, claim, report, and migrator paths in full. Delta diff of the other changed files. Unchanged files not read | N/A | N/A | Partial: about 14 test files read, about 120 scanned. Every trigger, `CHECK`, and `UNIQUE` name of `data-model.md` is named in a test | Partial: transactions, adapter flow, connection writes |
| 4. `recipe-app` | Partial: parts of `identity/`, `auth/`, `machine_link/`, and the export of the PLC connection | Full (RPA1, RPA2), except `ports/`: Partial (delta trait declarations read as diff hunks), and `memory/`: Pattern (four files compared with `recipe-db`) | Pattern: permission first statement, transactions, error variants of the link and export use cases | N/A | N/A | N/A | Pattern: inline test scans | Partial: adapter reports, claims, load submission, connection writes |
| 5. `recipe-export` | Skipped (the SEC Coverage table does not name it. RPA5 read it in full) | Full (RPA5) | Pattern: `Cargo.toml`, dependents | N/A | N/A | N/A | Pattern: inline test scans. `tests/golden*` not read in depth | Partial: selected paths |
| 6. `recipe-domain` | Partial: `plc_password.rs`, `role.rs`, `throttle.rs`, part of `shape.rs` | Full (RPA3, RPA4, RPA5) | Pattern: constructor and error enum scans, 161 error codes equal 161 rows of `reliability.md` §1.2 | N/A | N/A | N/A | Pattern: inline test scans | Partial: selected paths |
| 7. `migrations/` | Partial: `0020` lines 60 to 220, grep of grants, `SECURITY DEFINER`, `search_path` in `0019` to `0023` | N/A | N/A | Full for the delta `0019` to `0023`. Pattern for `0001` to `0018` | N/A | N/A | Pattern: constraint names checked against test text | Partial: changed migrations |
| 8. `deploy/` | Partial: diffs of `Caddyfile`, `Dockerfile`, `.env.example`. Compose, `pgtools`, and `deploy/ci` by grep | N/A | N/A | Skipped for `deploy/db/initdb/` (no change since `f6cbac9`, F-24 and F-25 cover it) | N/A | Partial: Compose and Dockerfiles in full. Caddy, `deploy/db`, `pgtools/bin`, `deploy/ci` in part. `pgtools/lib` by pattern. `pgtools/tests` skipped (test code, context budget) | Partial: scan of `deploy/ci/test_*.py`, six files by excerpt | Partial: selected paths of `pgtools`, `deploy/db`, `deploy/ci`, Docker |
| 9. Web assets | Pattern: grep of `\|safe`, `hx-*` with user data, `innerHTML`, `eval`, `location`. Three link and load templates read | N/A | N/A | N/A | Partial: delta templates and error templates (21 files) in full, the other templates by pattern. Scripts in full. i18n in full by script | N/A | N/A | Partial: selective inspection |
| 10. `.github/` | Pattern: grep of workflow triggers and expressions | N/A | N/A | N/A | N/A | Partial: `ci.yml` in part and its full delta. `audit.yml` and `playwright.yml` in full | N/A | Partial: CI configuration, selected paths |
| 11. `tools/` | N/A | N/A | N/A | N/A | N/A | Pattern: `breached-passwords/filter.py` in full, coverage gate exit codes. `ste-lint` and `coverage_inventory.py` not read | N/A | Partial: selective inspection |
| 12. `e2e/` | N/A | N/A | N/A | N/A | N/A | N/A | Partial: all specs scanned, `request-state.spec.ts` in part | Partial: selective inspection |
| 13. `docs/`, `openspec/` | Partial: runbook lines 612 to 633 and the key file steps | N/A | Full for the ADR index, the decision map, and the Status lines. Partial for `docs/architecture/` (rule scans). Pattern for `openspec/specs/` | Partial: Full for the SQL part of the upgrade 0.9.0 to 0.10.0 (ADR-0230, ADR-0231, ADR-0233, ADR-0234, runbook upgrade lines). Equality of `data-model.md` §3 and §4 with the migrations | Partial: `api.md` §4 and §9, `design-system.md` §7, §9, §10.15, §12, ADR-0227 | Partial: release steps of `CONTRIBUTING.md` in full. Runbook, `adapter-account.md`, `transfer-client.md` in part | N/A | Partial: rules, architecture sections, ADRs, OpenSpec changes, earlier records |

Known gaps of the coverage:

- Neither RPC nor RPC2 read the GET page builders and view helpers of `recipe-web` (for example `pages/audit/*`, `pages/parameters/grid/*`, `pages/versions/*`).
- `recipe-app` `ports/` is Partial: RPA2 read the delta trait declarations as diff hunks only.
- `recipe-app` `memory/` is Pattern only. RPA2 compared four files with `recipe-db` and did not compare the others.
- WEB read the delta templates and the error templates in full. The other templates got pattern scans only. The coverage is Partial, not Pattern only.
- DEP skipped `deploy/pgtools/tests/` and the `*.expected` files (test code, context budget).
- DEP did not read `check-identifier-rules.sql`, `check-s7-layout-rules.sql`, `Caddyfile.dev`, or all of `ci.yml`.
- SEC read most units in part or by pattern. It skipped the other delta pages of `recipe-web` and did not name `recipe-export`.
- TST is Partial or Pattern in every unit. It did not read `recipe-export/tests/golden*` and `adapter_conformance.rs` in depth.
- RPB2 skipped four files of `recipe-db` (`address.rs`, `interval.rs`, `options.rs`, `settings.rs`). RPB checked them by grep only.
- SQL read the migrations `0001` to `0018` by pattern only.
- ARC read its delta list of 745 files only in part.
- The briefs of the review agents forbid cargo builds. The SQL, shell, and concurrency claims rest on reads and scripts. Only GAT ran the cargo gates.

## 4. Findings

Totals after the merge and the verification. The `REJECTED` column counts by source severity.

| Severity | `CONFIRMED` | `PLAUSIBLE` | `REJECTED` |
|---|---|---|---|
| CRITICAL | 0 | 0 | 0 |
| HIGH | 1 | 0 | 0 |
| MEDIUM | 7 | 0 | 1 |
| LOW | 15 | 3 | 0 |

- The record holds 26 findings: 1 HIGH, 7 MEDIUM, and 18 LOW. No finding is CRITICAL.
- VER merged these inputs: W-04 (CDX-03, DEP-03), W-05 (CDX-04, RPB2-01), W-07 (RPA5-01, RPB-01, ARC-03), W-12 (CDX-07, SQL-01), W-15 (RPA5-03, RPA3-01, RPC-01, RPC2-02).
- VER rejected one input (section 5.1).
- VER changed these severities:
  - CDX-01 went from CRITICAL to HIGH (W-01).
  - CDX-02 went from HIGH to MEDIUM (W-03).
  - CDX-03 went from HIGH to MEDIUM (W-04).
  - CDX-04 went from HIGH to LOW (W-05).
  - CDX-05 went from HIGH to LOW (W-06).
  - CDX-06 went from MEDIUM to LOW (W-11).
  - DEP-02 went from MEDIUM to LOW (W-09).
  - DEP-03 went from LOW to MEDIUM (merged into W-04).
  - SQL-01 went from LOW to MEDIUM (merged into W-12).
- Status: W-12 is `owner-decided` (DB-07). Every other finding is `new`. Several status lines name an earlier class of the same kind.
- Each block has the extra line `kind`. Its values `doc-conflict` and `code-vs-doc` feed the table of section 5.2.
- The `sources` line of each finding names the original IDs, the tool, and the model.

### 4.1 HIGH

#### W-01: A connection form that the server rendered before an archive can overwrite the connection record of a new machine with the same code. The form can also clear or reuse the stored PLC password.
- severity: HIGH (was: CRITICAL. The defect is in the code. The trigger needs an archive, a reuse of the code, an equal record `row_version`, and an old open tab. The write is audited and the lost value is a password that the owner of the controller can enter again.)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-web/templates/machine-connection.html:12`, `crates/recipe-web/src/pages/machines/connection_save.rs:125`, `crates/recipe-app/src/plant/set_plc_connection.rs:189`, `crates/recipe-app/src/plant/set_plc_connection.rs:242`
- kind: `bug`
- rule: A32 (a code is reused after an archive). ADR-0154 (i) (`row_version` of the record, no record counts as 0). ADR-0154 (ja) ("a reused code never gives the controller of a new machine", applied only to the export route). The link panel guards the same reuse with the `machine_id` (`openspec/specs/web-ui/spec.md:3498` "Poll after a reuse of the code"). The connection form has no such guard.
- failure scenario: Engineer A opens `/machines/M1/connection` of the old `M1` (record `row_version` 1, mode `S7Comm`). Another user archives `M1`, creates a new `M1` on the same platform, and saves an `OpcUa` record with a password (`row_version` 1). A submits the old tab. `read_unlocked` resolves the code to the new machine, the compare `1 == 1` passes, and the command writes the old fields. Mode `S7Comm` gives `PasswordPlan::Clear` and deletes the new password. A credential mode with an empty password field gives `Keep` and pairs the new password with the old host and login.
- evidence:
  ```rust
  <input type="hidden" name="row_version" value="{{ form.row_version }}">   // no machine identity in the form
  let input = SetPlcConnectionInput { code, expected_row_version, fields: parsed };
  let actual = locked.as_ref().map_or(0, |held| held.state.row_version);
  if actual != expected_row_version {
  ```
- refutation tried: `lock_for_write` (`set_plc_connection.rs:222`) refuses only an archived or missing machine. It never compares the machine of the rendered form. The form `action` is `/machines/{code}/connection` (`connection.rs:165`), so the code is the only identity. A first save stores `row_version` 1 (`migrations/0012_plc_connection.sql:23`), so a record that each machine saved once matches. The domain refuses a field or a mode that the new platform lacks (`ConnectionFieldNotOnPlatform`, `CommModeNotOnPlatform`). So the case needs the same platform or a mode that both platforms permit. No test in `crates/*/tests` or `recipe-web` covers a code reuse on the connection route (`rg` of `reus` and `archiv` near `/connection`). The CHANGELOG 0.10.0 Known gap about a reused code covers only late adapter reports (`CHANGELOG.md:78`), not this form. ADR-0230 (f) and (k) define the password plan and the address echo, not the identity of the form. No test catches this: a test would archive `M1`, create a new `M1`, save its record once, and post the old form with `row_version` 1.
- sources: CDX-01 (Codex gpt-6.2-astra, effort high)


### 4.2 MEDIUM

#### W-02: A user with `MachineManage` can redirect the stored PLC password to a host of his choice. This works because a save with a new endpoint and an empty password field keeps the sealed password.
- severity: MEDIUM (was: MEDIUM)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-domain/src/plant/connection/shape.rs:261`, `crates/recipe-domain/src/plant/connection/shape.rs:274`, `crates/recipe-app/src/plant/set_plc_connection.rs:177`, `crates/recipe-web/src/pages/export_api/connection.rs:233`
- kind: `security`
- rule: ADR-0154 (h) and Risks line 89 (the password reaches no person, only an `ExportClient` account). ADR-0154 (h), `api.md` §2 line 122, and `domain-model.md` line 411 keep the password on an empty field with no condition on the endpoint. The documents and the code agree, so the gap is in the design.
- failure scenario: A machine has an `OpcUa` record with a login and a stored password. A ProcessEngineer posts `POST /machines/{code}/connection` with `comm_mode=RestApi`, `address=http://<own host>/`, the same login, and an empty `password`. `password_plan` gives `Keep`. The adapter pulls `GET /export/v2/machines/{code}/connection`, gets the new endpoint with the old password, and sends the credentials to the host of the engineer.
- evidence:
  ```rust
  match (uses_password, new, stored) {
      (true, Some(new), _) => PasswordPlan::Replace(new),
      (true, None, PasswordState::Stored) => PasswordPlan::Keep,
  ```
- refutation tried: `password_plan` reads only the mode, the login presence, the new password, and the stored state (`shape.rs:261` to `:276`). No code compares the stored host, port, address, mode, or login. ADR-0154 Risks names only the Operator path, not a changed endpoint. ADR-0230 (f) (lines 79 to 83) says that the password rules follow the mode. It says that an S7 record in `OpcUa` "reads, keeps, replaces, and clears" the password. The text gives no condition on the endpoint. ADR-0230 line 83 and Risks line 140 accept credentials over `http://` ("the adapter decides the transport"). But no text accepts a changed endpoint for a kept password. Owner decision W1 of the plc-comm-driver review (`plc-comm-driver/RESUME.md:152`, `:156`) is the echo of a refused `RestApi` address, not this path. No test sends a changed endpoint with an empty password and expects a refusal. The audit entry `PlcConnectionSet` records the change but does not stop it.
- sources: SEC-01 (Opus)


#### W-03: The two production recovery sections of the runbook never stop the adapters. They never link to the adapter restore how-to. So an operator who starts from the runbook can restore while an adapter still runs a load that the restored database lacks.
- severity: MEDIUM (was: HIGH. Only the doc entry point is missing. The how-to `adapter-account.md` "Restore the database" stops every adapter, checks the PLC, and blocks new requests. A restored `pending` request is expired, and `claim_lost` stops an unknown claim, so the restart order of that how-to is safe.)
- verdict: `CONFIRMED`
- status: new
- locations: `docs/ops/runbook.md:687`, `docs/ops/runbook.md:719`, `docs/ops/runbook.md:966`, `docs/ops/adapter-account.md:97`
- kind: `doc-conflict`
- rule: ADR-0227 Risks lines 753 and 754. The how-to stops the adapters before a restore. The operator compares adapter, machine, and database before the first claim.
- failure scenario: An adapter claims request L after the recovery point. The operator follows "Restore into production" from step 1. The section deletes only `app` and `backup` and has no adapter step. The restored page shows no active request while the PLC still runs L. A person then asks for a second load before anyone compares the PLC.
- evidence:
  ```text
  2. Delete the containers of `app` and `backup`. No write after this point reaches the restored cluster ...
  ```
  `rg -i adapter` over `runbook.md` lines 600 to 1100 finds no match. `rg adapter-account` over the whole runbook finds only the rollback steps (`runbook.md:1849` to `:2007`).
- refutation tried: `adapter-account.md:97` to `:140` has the full procedure. Steps 1 to 3 stop the adapters and the loads. Step 12 releases requests only after the compare. The CDX claim that step 6 ("Start every adapter again") comes too early does not hold. Line 131 says a restored `pending` request is always expired. Case 2 uses `claim_lost`. That how-to calls the runbook sections, but the runbook sections never call it, and the runbook "Known gaps" has no adapter item. No test catches it. `deploy/ci/test_runbook_text.py:369` to `:372` checks "stops every adapter" only for the rollback link. The tests that read "Restore into production" (`test_restore_switch.py`, `test_pitr_recovery.py`, `test_upgrade_runbook.py`) never check an adapter step.
- sources: CDX-02 (Codex gpt-6.2-astra, effort high)


#### W-04: The runbook text block "Key file of step 6" still creates `plc_credential_key` and promises a first `SettingChanged` entry. But ADR-0234 (e) says that the upgrade from 0.9.0 creates no secret file. So a missing key gets a silent new key instead of a stop.
- severity: MEDIUM (was: HIGH in CDX-03, LOW in DEP-03. A 0.9.0 `app` refuses to start without the file (ADR-0154, file exists since 0.8.0). So the create branch runs only after the file vanished on a live host. The old key is then already lost. The step hides that loss and skips the restore from the secret backup, but it does not cause the loss.)
- verdict: `CONFIRMED`
- status: new
- locations: `docs/ops/runbook.md:1599`, `docs/ops/runbook.md:1601`, `docs/ops/runbook.md:1603`, `docs/ops/runbook.md:1608`, `docs/adr/0234-upgrade-path-from-0-9-0-to-0-10-0.md:72`
- kind: `doc-conflict`
- rule: ADR-0234 (e) ("Their text blocks of the runbook section "Upgrade" therefore create no file"). ADR-0155 (c) records only the key path, so a new key at the same path writes no `SettingChanged` entry.
- failure scenario: (1) The key file is missing in `$RECIPE_SECRETS_DIR` on a 0.9.0 host. Step 1 of the block writes a new random key. Every check of form and owner passes, `app` starts, and a later `GET /export/v2/machines/{code}/connection` for a stored password fails with `E-WEB-014`. (2) In the normal case the file and the setting row exist. The operator expects the promised `SettingChanged` entry after the upgrade and reports its absence as a fault.
- evidence:
  ```text
  A release before this change has no such file. Run the steps before step 8, so `docker compose up` finds the file.
  The first start of the new `app` finds no row of `security.plc_credential_key_file` in `app_setting`. It writes one entry `SettingChanged` ...
  [ -e "$RECIPE_SECRETS_DIR/plc_credential_key" ] || ( umask 077 && openssl rand -hex 32 > "$RECIPE_SECRETS_DIR/plc_credential_key" )
  ```
- refutation tried: The change for ADR-0234 (e) reached the block above ("Manifest key file before step 1", `runbook.md:1596` and `:1597`). It did not reach this block. "Never replace an existing file" (`:1602`) protects only an existing file. The CHANGELOG Known gap "no rotation of `plc_credential_key`, a lost key makes every password unreadable" accepts the loss. It does not accept a runbook step that replaces a lost key without a stop. No test catches it: no file in `deploy/ci/test_*.py` reads `plc_credential_key` (`rg -c` finds it only in `deploy/ci/prepare.sh`).
- sources: CDX-03 (Codex gpt-6.2-astra, effort high), DEP-03 (Opus)


#### W-08: The release steps of `CONTRIBUTING.md` omit the dispatch of `ci.yml` with `upgrade_from=v<previous>`. So a maintainer who follows them can tag a release that no CI run upgraded from the previous release tag.
- severity: MEDIUM (was: MEDIUM)
- verdict: `CONFIRMED`
- status: new
- locations: `CONTRIBUTING.md:174`, `CONTRIBUTING.md:206`, `CONTRIBUTING.md:207`, `docs/adr/0234-upgrade-path-from-0-9-0-to-0-10-0.md:85`, `docs/adr/0229-upgrade-path-from-release-0-8-0.md:87`
- kind: `doc-conflict`
- rule: ADR-0234 (i) and ADR-0229 (k) (the release check is one `workflow_dispatch` run of `ci.yml` with `upgrade_from=v<previous>` before the tag)
- failure scenario: The maintainer of 0.11.0 follows the seven steps of "## Release". Step 3 checks only the job `load` on `main`, and step 4 tags. A push run upgrades from `github.event.before` (`deploy/ci/upgrade_checks.py:22`), not from `v0.10.0`, so the upgrade from the shipped tag stays untested.
- evidence:
  ```text
  3. Check that the job `load` is green on `main` for the merge commit that gets the tag (ADR-0128 (d)).
  4. Tag that commit `vX.Y.Z` and push the tag.
  ```
- refutation tried: Both release ADRs bind the check only to their own release. No document in `docs/architecture/` makes it a rule for every release (`rg upgrade_from|release check` finds nothing there). So the gap is the missing standing step, not a broken rule of 0.11.0. `CONTRIBUTING.md:174` describes the input `upgrade_from` but names no release step that uses it.
- sources: DEP-01 (Opus)


#### W-10: The midway-failure test of the adapter report drops the error without a check, so it passes when the injected fault never fires.
- severity: MEDIUM (was: MEDIUM)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-db/tests/storage/machine_link_store_lease.rs:267`, `crates/recipe-db/tests/storage/machine_link_store_lease.rs:272`
- kind: `missing-test`
- rule: `reliability.md` §6 (every operation of `data-model.md` §6 fails midway and leaves no partial write)
- failure scenario: A changed seed, a lock timeout, or a changed entry order makes `record` fail before the first lease. `expect_err` passes, `drop(error)` discards the cause, and the three "nothing changed" assertions pass without a partial write. The test then does not prove the rollback of the first lease.
- evidence:
  ```rust
      .expect_err("the lease fails");
  drop(error);
  assert_eq!(rows, 0, "no link state row");
  ```
- refutation tried: The probe raises `'injected fault'` only for `NEW.id = '{second_id}'` (line 255), but no assertion reads that text or the error code. No assertion shows that the first lease ran before the fault. TST reports that the sibling midway tests assert the exact error variant. `rg AuditWriteFailed crates/recipe-db/tests` finds it in `unit_of_work.rs`, `settings.rs`, and `support/fault.rs`, which supports that claim.
- sources: TST-01 (Sonnet)


#### W-12: `migrate` drops a recorded but INVALID symbol index and exits 0 without a log line. So the operator cannot see the state of runbook step 11. I29 loses its database backstop too.
- severity: MEDIUM (was: MEDIUM in CDX-07, LOW in SQL-01. The state needs a manual catalog change, but its result is a silent loss of the unique index of a data-safety rule.)
- verdict: `CONFIRMED`
- status: owner-decided (DB-07 of the plc-comm-driver review, owner decision 2026-12-01: "runbook note only"). The runbook note exists (step 11), but without a signal the operator cannot see when it applies.
- locations: `crates/recipe-db/src/migrator.rs:160`, `crates/recipe-db/src/migrator.rs:177`, `crates/recipe-db/src/migrator.rs:204`, `docs/ops/runbook.md:1532`, `docs/adr/0233-drop-of-an-invalid-leftover-concurrent-index.md:72`
- kind: `missing-check`
- rule: ADR-0233 (e) 1, I29 (`domain-model.md` line 469), ADR-0231 (e) (symbol uniqueness per version in the database), runbook "Upgrade" step 11
- failure scenario: `_sqlx_migrations` records version 23. An interrupted manual `DROP INDEX CONCURRENTLY` leaves `parameter_plc_symbol_ci_unique` INVALID. The next `migrate` drops it, `Migrator::run` applies nothing, and the job writes only "the migrations are applied" with exit 0. Step 11 tells the operator to rebuild "if the index is INVALID", but that state is gone. Two parameters of one version can then get the same symbol through a race.
- evidence:
  ```rust
  match is_valid {
      None => Ok(false),
      Some(false) => Ok(true),
      Some(true) => Ok(!is_recorded(connection, version).await?),
  ```
- refutation tried: The code follows ADR-0233 (e) 1 exactly, so this is a design gap, not a code bug. ADR-0233 Risks names only the drop of a VALID index and the wait of the drop. No log line, no exit code, and no readiness check reports a recorded index that the step dropped.
- sources: CDX-07 (Codex gpt-6.2-astra, effort high), SQL-01 (Opus)


#### W-13: `Cargo.lock` holds the yanked crate `pin-project-lite 0.2.17`, so `cargo deny --locked check` fails and the job `deny` of CI fails on its next run.
- severity: MEDIUM (was: gate failure, no severity. No runtime effect, because a yank is no advisory. The job `deny` has no `if` (`ci.yml:929`), so it runs on every pull request and push and fails until the lock file changes.)
- verdict: `CONFIRMED`
- status: new
- locations: `Cargo.lock:2354`, `Cargo.lock:2355`, `deny.toml:17`, `.github/workflows/ci.yml:945`
- kind: `design`
- rule: `deny.toml` (`yanked = "deny"`), `deny.toml:2` (CI runs `cargo deny --locked check`), `CLAUDE.md` Commands
- failure scenario: The gate agent ran `cargo deny check` at `741d1e78`: exit 1, "advisories FAILED (yanked crate pin-project-lite 0.2.17)". The next CI run of a branch with this lock file fails the job, unless the crate is un-yanked.
- evidence:
  ```toml
  name = "pin-project-lite"
  version = "0.2.17"
  ```
- refutation tried: `deny.toml:17` sets `yanked = "deny"` and CI runs `cargo deny --locked check` (`ci.yml:945`). `gh run list` shows the `ci.yml` push run of `741d1e78` with `success` at 2026-12-02T15:27Z, so the yank probably came after that run. That makes the failure new, not a regression of the code.
- sources: GAT-01 (gate agent, `cargo deny check`)


### 4.3 LOW

#### W-05: One adapter status report can return the same load request in `pending` and in `claimed`. This happens because the two reads of step 4 use two `READ COMMITTED` snapshots. A parallel claim of the same account does not wait for the report.
- severity: LOW (was: HIGH in CDX-04, LOW in RPB2-01. The answer is inconsistent, but no row changes. A second claim of the request is a repeat that writes nothing (rule 1 of `ClaimLoadRequest`). The adapter already holds the claim.)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-db/src/machine_link_store.rs:42`, `crates/recipe-db/src/machine_link_store.rs:296`, `crates/recipe-db/src/machine_link_store.rs:301`, `crates/recipe-app/src/machine_link/claim.rs:138`
- kind: `bug`
- rule: ADR-0227 (t) and `api.md` §10.4 (the two fields come from the request state). The port doc of `GetMachineLink` (`crates/recipe-app/src/ports/machine_link_reads.rs:43`) requires one snapshot for the same kind of read.
- failure scenario: Account A sends a report with `claim: null` while its claim call for the `pending` request R of machine M runs. The report locks `machine FOR SHARE` (statement 1), and the claim locks the same row `FOR SHARE` (`lock_machine_shared`), so neither waits. `PENDING_REQUEST` sees R `pending`, the claim commits, and `CLAIMED_REQUEST` sees R `claimed` by A. The answer holds R in both fields, a state that the database never had.
- evidence:
  ```rust
  let pending = sqlx::query_as::<_, OpenRecord>(PENDING_REQUEST)
  // ... second statement, new snapshot under READ COMMITTED
  let claimed = sqlx::query_as::<_, OpenRecord>(CLAIMED_REQUEST)
  let machine = require_machine(tx.plant().lock_machine_shared(known.machine).await?, known.machine)?;
  ```
- refutation tried: The two statements take no row lock on `load_request`. `CancelRecipeLoad`, `ReleaseRecipeLoad`, `RequestRecipeLoad`, and `ArchiveMachine` take `machine FOR NO KEY UPDATE` and wait, but the claim takes only `FOR SHARE`. No document forbids a report and a claim of one account in parallel (`api.md` §10.9 limits only executed loads). No test in `crates/recipe-db/tests/storage/machine_link_store_*.rs` puts a claim between the two reads. LOW holds because ADR-0227 (t) gives `pending` as a request to claim, and a second claim of the same account is `ClaimRuling::Repeated` with no write (`claim.rs:92`, `:189`). `claimed` lets a restarted adapter find its open claim. An adapter that executes each `claimed` entry without a check of its own in-flight claims could act twice. That is an adapter fault, not a server write. One statement with `(state = 'pending' AND now() < claim_deadline) OR (state = 'claimed' AND claimed_by = $2)` prevents the case.
- sources: CDX-04 (Codex gpt-6.2-astra, effort high), RPB2-01 (Opus)


#### W-06: A fault of the random source or of the render after the commit of `RequestRecipeLoad` answers an error for a stored load request.
- severity: LOW (was: HIGH. The only post-commit faults are a failed OS random source in `random_uuid` and a render fault. A retry of the same form is idempotent and returns the stored request (ADR-0227 (bk), item (ar)). ADR-0227 (bm) excludes this handler from ADR-0163 by design, because it runs no read after the commit.)
- verdict: `PLAUSIBLE`
- status: new (F63 of the machine-link triage was the old `GetRecipe` read and its untested fallback. The follow-up dropped that read, so F63 does not cover this fault.)
- locations: `crates/recipe-web/src/pages/versions/load.rs:119`, `crates/recipe-web/src/pages/versions/load.rs:127`, `crates/recipe-web/src/pages/versions/load_form.rs:74`, `crates/recipe-app/src/machine_link/fresh_id.rs:19`
- kind: `bug`
- rule: ADR-0227 (bk) (a success shows the request fragment and a fresh form), ADR-0227 (bm), compare ADR-0163 (c)
- failure scenario: The load request and its audit entry commit. `new_load_request_id()` then fails, or `render` fails. The operator gets an error page while the adapter can claim the request. A reload of the page renders a new `load_request_id`, and a second submit creates a second request after the first one ends.
- evidence:
  ```rust
  .execute(request.auth()?.user(), &request.meta(), input)
  .await?;
  let mut form = LoadForm::fresh(t, &request, target, code)?;
  load_request_id: new_load_request_id()?,
  ```
- refutation tried: `new_load_request_id` returns `Err` only when `random_uuid` fails (`fresh_id.rs:20`), so the trigger is rare and not proven. I24 (one active request per machine) refuses a second request while the first one is active. So a duplicate needs the first request to end first. ADR-0227 (bm) accepts "no read after the commit" but says nothing about the fresh id. Generating the next id before the command prevents the case. No test catches it: `load_route_tests.rs` has fault tests only for the first `begin` (lines 187 and 215), none after the commit.
- sources: CDX-05 (Codex gpt-6.2-astra, effort high)


#### W-07: `LoadFailureReason` has a second public constructor `from_stored(text)` without a `RuleSet`, a form that `reliability.md` §4.3 and ADR-0166 (a) do not permit.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new (same class as F-13 and V-16, which ADR-0166 and ADR-0214 closed for other types)
- locations: `crates/recipe-domain/src/machine_link/failure_reason.rs:53`, `crates/recipe-db/src/transaction/machine_link/rows.rs:223`, `docs/architecture/reliability.md:528`
- kind: `code-vs-doc`
- rule: `reliability.md` §4.3 (one `parse`, the one exception is `from_stored(stored, ..., rules)` with a `RuleSet` last), ADR-0166 (a), `CLAUDE.md` hard rule "A value object has one `parse` constructor"
- failure scenario: The column `load_request.reason` holds `hash_mismatch`, which `parse` refuses. `recipe-db` reads it through `from_stored(text)`. No document names this form, so a reviewer of §4.3 cannot tell an accepted exception from a slip.
- evidence:
  ```rust
  pub fn from_stored(text: &str) -> Result<Self, LinkParseReason> {
  ```
- refutation tried: `rg from_stored docs/` finds only ADR-0166 and its `RuleSet` form. `data-model.md` §1.2 explains why the stored set is wider, but it names no constructor.
- sources: RPA5-01 (Opus), RPB-01 (Opus), ARC-03 (Opus)


#### W-09: The concurrency group of `ci.yml` can cancel a queued push run of `main`. But its comment says that a push to main always gets a complete CI result.
- severity: LOW (was: MEDIUM. A later run of `main` contains the cancelled commit, so a regression still fails a run. Release step 3 needs a green `load` result for the tagged commit and so detects a missing run. Only the attribution of a failure to one merge is lost.)
- verdict: `CONFIRMED`
- status: new
- locations: `.github/workflows/ci.yml:17`, `.github/workflows/ci.yml:19`, `.github/workflows/ci.yml:20`, `.github/workflows/playwright.yml:11`
- kind: `code-vs-doc`
- rule: ADR-0128 (d), ADR-0094, comment of `ci.yml:19`
- failure scenario: Merge A starts a `main` run in group `ci-refs/heads/main`. Merges B and C follow while A runs. GitHub keeps at most one pending run per group, so the pending run of B is cancelled when C queues, also with `cancel-in-progress: false`. DEP reports one such cancelled push run (commit `6d1fa29f`).
- evidence:
  ```yaml
  group: ci-${{ github.ref }}
  # A push to main always gets a complete CI result.
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}
  ```
- refutation tried: `cancel-in-progress: false` stops only the cancel of a running run, not the replacement of a pending run. DEP notes that the run list cannot tell this cause from a manual cancel. But the comment is wrong for the documented GitHub behavior in either case.
- sources: DEP-02 (Opus)


#### W-11: The adapter report accepts the `serde_json` private number object as `seq`, so a body that breaks the schema `adapter-v1-report-request` gets no `422 E-LNK-009`.
- severity: LOW (was: MEDIUM. Only an authenticated `ExportClient` adapter sends the body, and it sets `seq` freely anyway, so the object gives no new power. The effect is a missing refusal of a schema violation.)
- verdict: `CONFIRMED`
- status: new
- locations: `Cargo.toml:63`, `crates/recipe-web/src/adapter/reports.rs:137`, `crates/recipe-web/src/adapter/reports.rs:145`, `crates/recipe-web/src/adapter_json_body.rs:141`, `crates/recipe-web/schema/adapter-v1-report-request.schema.json:13`
- kind: `missing-check`
- rule: `api.md` §10.2 to §10.4 and the report schema (`seq` is a JSON integer, a bad field gives `422 E-LNK-009`)
- failure scenario: A report sends `"seq": {"$serde_json::private::Number": "7"}`. With the feature `arbitrary_precision`, `Number::deserialize` calls `deserialize_any`, and the visitor `visit_map` accepts the private key and parses the text. The report applies as sequence 7.
- evidence:
  ```rust
  let number = serde_json::Number::deserialize(deserializer)?;
  number.to_string().parse::<i128>()
  ```
  `serde_json-1.0.154/src/number.rs:445` `fn visit_map<V>(self, mut visitor: V) -> Result<Number, V::Error>`
- refutation tried: The body goes through `serde_json::Deserializer::from_slice` and `serde_path_to_error` (`adapter_json_body.rs:141`). The JSON Schema validator runs only in tests (`reports_tests.rs:174`), not at runtime. No route test sends an object as `seq`. The token is `$serde_json::private::Number` (`serde_json-1.0.154/src/number.rs:18`).
- sources: CDX-06 (Codex gpt-6.2-astra, effort high)


#### W-14: The value-object table of `reliability.md` §4.3 gives `Password` the new-password policy, but the code type `Password` accepts one character, and the policy type `NewPassword` has no row.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-domain/src/identity/secret.rs:70`, `crates/recipe-domain/src/identity/secret.rs:114`, `docs/architecture/reliability.md:551`
- kind: `code-vs-doc`
- rule: `reliability.md` §4.3 row `Password` ("12 to 128 characters, not in the breached-password list"), A23
- failure scenario: `Password::parse("x")` gives `Ok`. The table expects `Err`. The policy lives in `NewPassword::parse`, which only `data-model.md` §6 row `ChangeOwnPassword` names.
- evidence:
  ```text
  | `Password` (input only) | 12 to 128 characters, not in the breached-password list. Hashed at once. ...
  ```
- refutation tried: The code is deliberate (an old password can be weak), and `data-model.md:2856` uses `NewPassword` correctly. The table row names the wrong type.
- sources: RPA5-02 (Opus)


#### W-15: Six production sites use `saturating_*` for a structural index, a limit sum, or a log number. But `reliability.md` §2.2 permits `saturating_*` only for a counter that the UI shows.
- severity: LOW (was: LOW at each source)
- verdict: `CONFIRMED`
- status: new (same rule as V-11, which `checked_add` closed in `type_tree.rs`)
- locations: `crates/recipe-domain/src/identity/key_ring.rs:85`, `crates/recipe-domain/src/identity/throttle.rs:296`, `crates/recipe-domain/src/plant/type_tree/leaf_path_bytes.rs:27`, `crates/recipe-domain/src/plant/type_tree/leaf_path_bytes.rs:28`, `crates/recipe-web/src/adapter_json_body.rs:161`, `crates/recipe-web/src/pages/parameters/fields.rs:157`, `crates/recipe-web/src/pages/types/form.rs:133`
- kind: `code-vs-doc`
- rule: `reliability.md` §2.2 row "Integer arithmetic", `.claude/rules/rust.md` "Use `saturating_*` only for a counter that the UI shows"
- failure scenario: No wrong output today at any site. The saturated leaf-path sum stays above `MAX_LEAF_PATH_BYTES` and is refused. But a later change that lets a value reach the bound keeps a silent clamp instead of an `Err`.
- evidence:
  ```rust
  let number = index.saturating_add(1);
  let rest = total.as_nanos().saturating_sub(elapsed);
  stack.push((child, prefix.saturating_add(segment)));
  segments.len().saturating_sub(1)
  let last = rows.len().saturating_sub(1);
  ```
- refutation tried: `types/form.rs:138` (shown row number) is a UI counter and is not in this list. The module doc of `leaf_path_bytes.rs` names the saturation as intended, but `rg -i saturat docs/adr docs/architecture` finds only the rule row `reliability.md:286`, so no document lists an exception.
- sources: RPA5-03 (Opus), RPA3-01 (Opus), RPC-01 (Opus), RPC2-02 (Opus)


#### W-16: `ApproveVersion` maps a failed build of the hashed body to `E-RCP-020`, but `data-model.md` §6 names `Serialize` (`E-EXP-004`) for that fault.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-app/src/recipe/approve_version/prepare.rs:159`, `crates/recipe-domain/src/export/body.rs:116`, `docs/architecture/data-model.md:2849`
- kind: `code-vs-doc`
- rule: `data-model.md` §6 row `ApproveVersion`, `reliability.md` §1.2 row `E-EXP-004`
- failure scenario: A parameter names a unit that `LiveUnits` lacks. `HashedBody::build` returns `E-RCP-020` (422), not `E-EXP-004` (500). `check_for_approval` (line 158) reports the same faults first, so the path is probably unreachable. The defect is the disagreement of row and code.
- evidence:
  ```rust
  let token = draft.check_for_approval(&units, &trees, allow_outdated)?;
  let body = HashedBody::build(&header, token.draft().parameters(), &units, &trees)?;
  /// Returns `E-RCP-020` when a parameter uses a unit that `units` does not know
  ```
- refutation tried: The CHANGELOG Known gap of ADR-0195 ("`ApproveVersion` keeps `E-RCP-020`") covers a stored part under an earlier rule set. It does not cover a failed body build. So it does not cover this row.
- sources: RPA1-01 (Opus)


#### W-17: The `E-WEB-002` answer of `GET /recipes?show_deleted=1` names the operation "List recipes", and the bundle key `operation-list-deleted-recipes` is never read.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-app/src/auth/operation/catalog.rs:169`, `crates/recipe-web/src/error/values.rs:162`, `crates/recipe-web/src/pages/recipes/list.rs:320`, `crates/recipe-web/i18n/en.ftl:595`
- kind: `bug`
- rule: `.claude/rules/web.md` (an error fragment shows its sentence in the UI language), `reliability.md` §1.2 row `E-WEB-002`
- failure scenario: An Operator without `RecipeRestore` opens `/recipes?show_deleted=1`. `ListDeletedRecipes` refuses, and the fragment says "Your role does not permit the operation List recipes", although the same role lists recipes.
- evidence:
  ```rust
  ListDeletedRecipes => { name: "ListRecipes", command: false, requires: Requirement::Permission(Permission::RecipeRestore) },
  ```
- refutation tried: `list.rs:320` runs `ListDeletedRecipes` directly for `show_deleted`, so the refusal is reachable by URL. `rg operation-list-deleted-recipes crates/recipe-web/src` finds only the presence test `recipe_texts_tests.rs:116`.
- sources: WEB-01 (Opus)


#### W-18: `.claude/rules/web.md` still requires `row_version` in every form of a draft page, but `api.md` §4 step 1 limits it to the forms that mutate the version.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new (a residue of the V-30 fix, which changed only `api.md`)
- locations: `.claude/rules/web.md:57`, `docs/architecture/api.md:471`
- kind: `doc-conflict`
- rule: ADR-0213 (f), `api.md` §4 step 1
- failure scenario: A reviewer or an agent who applies `web.md` flags the `GET` compare form and the header forms `/lang` and `/logout` of a draft page. These forms correctly have no `row_version`.
- evidence:
  ```text
  web.md:57  Every form on a draft page has the hidden field `row_version`.
  api.md:471 ... into a hidden field `row_version` of every form that mutates the version.
  ```
- refutation tried: The closure of V-30 (`2026-11-21-fix-plan-closure.md:97`) names only `api.md` §4. The rule file was not changed.
- sources: WEB-02 (Opus)


#### W-19: Ten rows of the ADR index omit the "Amended by ADR-0230 to ADR-0233" notes that the Status lines of their ADR files hold.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new (same class as V-25, new instances)
- locations: `docs/adr/README.md:31`, `docs/adr/README.md:43`, `docs/adr/README.md:53`, `docs/adr/README.md:166`, `docs/adr/0154-plc-connection-settings.md:3`
- kind: `doc-conflict`
- rule: `docs/adr/README.md` "How to add an ADR", `.claude/rules/docs.md` "ADRs"
- failure scenario: A reader checks the index row of ADR-0154 for the current items (c), (e), (ea). The row ends at "Amended by ADR-0227", but the file also says "Amended by ADR-0230" and "Amended by ADR-0232".
- evidence:
  ```text
  index row 0154: ... Amended by ADR-0227 (item (ch): the reading of R03 gets A55 next to A47) | 2026-11-10 |
  ```
- refutation tried: The Status block of `0154-plc-connection-settings.md` holds "Amended by ADR-0230" and "Amended by ADR-0232" (checked). ARC lists the same gap for 0019, 0031, 0041, 0050, 0109, 0156, 0202, 0207, and 0227. I checked only the 0154 row.
- sources: ARC-01 (Opus)


#### W-20: `overview.md` §4 shows five bounded contexts, but `domain-model.md` §1 and the code have a sixth context Machine Link.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new
- locations: `docs/architecture/overview.md:64`, `docs/architecture/overview.md:68`, `docs/architecture/domain-model.md:18`, `crates/recipe-domain/src/machine_link/mod.rs:18`
- kind: `doc-conflict`
- rule: `.claude/rules/docs.md` "Design documents", `CLAUDE.md` "Source of truth and change rule", ADR-0227
- failure scenario: A reader of the entry document sees the graph PM, RM, IA, AU, EX and no node Machine Link. So the relations of Machine Link to Plant Model, Recipe Management, Identity and Access, and Audit are missing.
- evidence:
  ```text
  PM[Plant Model] -->|MachineId, UnitId, PlcTypeId, TypeTree| RM[Recipe Management]
  RM -->|Approved version| EX[Export]
  ```
- refutation tried: `overview.md:68` to `:78` holds only the five nodes. `domain-model.md:18` names Machine Link as a context.
- sources: ARC-02 (Opus)


#### W-21: A rebind form that a newer revision of the type made stale commits. It then shows the raw UUID of the type row in the toast.
- severity: LOW (was: LOW)
- verdict: `PLAUSIBLE`
- status: new
- locations: `crates/recipe-web/src/pages/versions/rebind.rs:334`, `crates/recipe-web/src/pages/versions/rebind_form.rs:232`
- kind: `bug`
- rule: design D7 of the rebind (the toast `rebind-done` names the target as `<type>@<revision>`)
- failure scenario: The page shows a rebind from `ST_Motor@3` to `@4`. Another user defines `@5`, which does not change the draft `row_version`. The posted pair finds no group, `form` is `None`, the command commits the move to `@4`, and the toast shows the UUID of the `@4` row.
- evidence:
  ```rust
  let to_text = form.map_or_else(|| hidden.to.to_string(), |form| form.to_text);
  ```
- refutation tried: The fallback to `hidden.to.to_string()` is visible. I did not trace `posted_form` to prove that the filter uses the newest revision, so the trigger stays unproven. The use case refuses a plan mismatch, so the stored data is right.
- sources: RPC2-01 (Opus)


#### W-22: `serve` accepts a session timeout that `micros()` cannot bind, so every authenticated request then fails with `500 E-WEB-010`.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-server/src/config/serve.rs:454`, `crates/recipe-db/src/session_store.rs:105`, `crates/recipe-db/src/interval.rs:17`
- kind: `missing-check`
- rule: `.claude/rules/rust.md` (a failed startup check writes one `ERROR` line and exits with code 1), `reliability.md` §7.11 rows `session.idle_timeout` and `session.absolute_timeout`
- failure scenario: `RECIPE_SESSION__ABSOLUTE_TIMEOUT=10000000000000` passes `seconds()`, which refuses only 0. The value has more microseconds than `i64` holds, so each session statement returns `StorageError`, and every logged-in request answers `500`.
- evidence:
  ```rust
  fn seconds(key: &str, value: u64) -> Result<Duration> {
      if value == 0 {
          bail!("the value of {key} must be at least 1 second");
  ```
- refutation tried: `serve.rs:450` to `:458` has no upper bound. The operator must set an absurd value, so the severity stays LOW.
- sources: RPC2-03 (Opus)


#### W-23: The doc comment of `Command::Serve` says that this build does not run `serve`, but `main` runs it.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-server/src/config/args.rs:29`
- kind: `code-vs-doc`
- rule: `.claude/rules/rust.md` (every public item of a library crate has a doc comment that states what it does)
- failure scenario: A reader of `cargo doc` learns that `serve` is a stub, while the binary runs the full start of `serve/start.rs`.
- evidence:
  ```rust
  /// Start the web server. This build does not run it.
  Serve,
  ```
- refutation tried: none needed, the text contradicts the binary.
- sources: RPC2-04 (Opus)


#### W-24: A render fault after the commit of `UpdateParameterDefinition` answers `500 E-WEB-010` for a saved definition, while `set_value` and `replace_limits` answer the saved notice.
- severity: LOW (was: LOW)
- verdict: `PLAUSIBLE`
- status: new (same class as F-01 and V-23. ADR-0163 names only a failed read, so this render fault is outside its rule.)
- locations: `crates/recipe-web/src/pages/parameters/edit.rs:182`, `crates/recipe-web/src/pages/parameters/edit.rs:195`, `crates/recipe-web/src/pages/parameters/value.rs:74`
- kind: `bug`
- rule: ADR-0163 (a), (c)
- failure scenario: The command commits. `stored_shown` or `saved_body` then fails. The user gets `500` and may save again, while the value page of the same parameter answers "The change is saved" for the same fault.
- evidence:
  ```rust
  let mut clean = stored_shown(ctx, &stored)?;
  let body = saved_body((&summary, &form, &base), request_id)?;
  ```
- refutation tried: `edit.rs:179` uses `saved_notice` only for the failed read. A render fault of these two calls was not shown to occur, so the trigger stays unproven.
- sources: RPC-02 (Opus)


#### W-25: Two storage tests bound a real elapsed time from above, so a slow CI host can fail them without a defect.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new (same class as F-30, F-31, and V-32, other tests)
- locations: `crates/recipe-db/tests/storage/migrate.rs:177`, `crates/recipe-db/tests/storage/migrate.rs:209`, `crates/recipe-server/tests/pg_env.rs:158`
- kind: `missing-test`
- rule: `reliability.md` §6
- failure scenario: A loaded host needs more than 1.5 s for the connect and the failed statement. `migrate_does_not_retry_an_error_that_is_not_a_lock_timeout` then fails, although no retry ran.
- evidence:
  ```rust
  assert!(started.elapsed() < Duration::from_millis(1_500));
  assert!(elapsed < Duration::from_secs(5), "{elapsed:?}");
  ```
- refutation tried: The lower bounds (`>=`) of the same tests are safe. A count of attempts would prove the same without a wall clock.
- sources: TST-02 (Sonnet)


#### W-26: No test enforces the rule of `sql.md` that every foreign key column has an index.
- severity: LOW (was: LOW)
- verdict: `CONFIRMED`
- status: new
- locations: `crates/recipe-db/tests/storage/schema.rs`
- kind: `missing-test`
- rule: `.claude/rules/sql.md` Conventions, `reliability.md` §6
- failure scenario: A later migration adds a foreign key column without an index. No test fails, and a `DELETE` of the parent then scans the child table.
- evidence: `rg 'confrelid|indkey' crates/recipe-db/tests` finds no file.
- refutation tried: TST checked the current schema by hand and found no missing index. The gap is the guard, not a present defect.
- sources: TST-03 (Sonnet)

## 5. Rejected inputs and doc conflicts

### 5.1 Rejected inputs

| source id | reason (one sentence, with file:line) |
|---|---|
| RPA3-02 | PostgreSQL hard-wires the regex class `[[:cntrl:]]` to U+0000 to U+001F and U+007F to U+009F (`src/backend/regex/regc_locale.c`, `case CC_CNTRL: /* hard-wired meaning */`, on `master` and `REL_17_STABLE`). This range equals `char::is_control` of `crates/recipe-domain/src/plant/connection/text.rs:37`. So U+2028 and U+2029 pass both checks of `migrations/0012_plc_connection.sql:82` and no `E-DB-003` occurs. |

### 5.2 Doc conflicts

Each row is a finding of section 4 with a conflict between two documents, or between a document and the code.

| W-nn | document A § | document B § |
|---|---|---|
| W-03 | ADR-0227 Risks (lines 753, 754: the how-to stops the adapters before a restore) | `docs/ops/runbook.md` "Restore into production" (line 687) and "Recover from the WAL archive" (line 966): no adapter step, no link to `adapter-account.md` |
| W-04 | ADR-0234 (e) (the upgrade creates no secret file) | `docs/ops/runbook.md` "Upgrade", text block "Key file of step 6" (lines 1599 to 1608) |
| W-07 | `reliability.md` §4.3 and ADR-0166 (a) (`from_stored` needs a `RuleSet`) | code `crates/recipe-domain/src/machine_link/failure_reason.rs:53` |
| W-08 | ADR-0234 (i) and ADR-0229 (k) (release check by `workflow_dispatch` with `upgrade_from`) | `CONTRIBUTING.md` "Release" steps 3 and 4 (lines 206, 207) |
| W-09 | comment `.github/workflows/ci.yml:19` and ADR-0128 (d) | GitHub concurrency behavior of `ci.yml:17` to `:20` (a pending run is replaced) |
| W-14 | `reliability.md` §4.3 row `Password` | code `crates/recipe-domain/src/identity/secret.rs:70` and `data-model.md` §6 row `ChangeOwnPassword` (`NewPassword`) |
| W-15 | `reliability.md` §2.2 row "Integer arithmetic" | code at the seven lines of W-15 |
| W-16 | `data-model.md` §6 row `ApproveVersion` (`E-EXP-004`) | code `crates/recipe-domain/src/export/body.rs:116` (`E-RCP-020`) |
| W-18 | `api.md` §4 step 1 (line 471) | `.claude/rules/web.md` line 57 |
| W-19 | ADR Status lines (for example `0154-plc-connection-settings.md:3`) | `docs/adr/README.md` index rows (lines 31, 43, 53, 166) |
| W-20 | `domain-model.md` §1 (line 18, context Machine Link) | `overview.md` §4 (lines 64 to 78) |
| W-23 | doc comment `crates/recipe-server/src/config/args.rs:29` | `reliability.md` §7.1 and the binary start of `serve/start.rs` |

### 5.3 Specific checks

Catch places of a panic. The worktree is consistent. `reliability.md:330` §2.4 rule 6 names nine places, and `.claude/rules/rust.md:20` to `:25` of the worktree also names nine, with the `JoinSet` of the detached identity tasks as the ninth (ADR-0172). `CLAUDE.md` of the worktree gives no count. The text "eight places" exists only in the stale main checkout, which the session loaded as its rules. No finding.

Capabilities. `openspec/specs/` holds eight capabilities with `machine-link`. `.claude/rules/openspec.md:7` and `:20` of the worktree say "eight capabilities" and record the owner approval of 2026-11-25. ADR-0227 decision 2, `openspec/changes/archive/2026-11-29-machine-link/proposal.md:26`, and `openspec/config.yaml:23` and `:25` agree. The rules file of the worktree is current. The "seven capabilities" text is again only in the stale checkout. No finding.

Notes of RPA4. Note 1 (the Expected text of a string leaf in `Mode::Stored`) shows only for request values, so no user sees a wrong text. Note 2: `Draft::load` refuses a discarded row with `E-RCP-002`, which is the right refusal after `lock_draft` (`crates/recipe-app/src/recipe/draft_session.rs:141`). Note 3: the approval snapshot check still reports a parameter whose tree does not resolve. Note 4: `PRIMARY KEY (parameter_id, lang)` (`migrations/0001_schema.sql:484`) prevents a duplicate language. Note 5: the use case refuses a rebind plan that does not match (`PlanMismatch`, see W-21). No note is promoted.

Notes of ARC. ARC-04 (note 2): the entity `LoadRequest` is the port record `LoadRequestRow` with public fields, and `LoadRequestState::can_move_to` runs only in the memory adapter. `domain-model.md` I25 gives the rules to the use cases and the table to the trigger `load_request_transition`, so no document is broken. It stays a note without a source id. Notes 3 to 5 cover port adapters `Clock` and `CredentialCipher` not named in `overview.md`, a plan step id in `design-system.md`, and small text items. They break no rule. No note is promoted.

Notes of RPA2. The READ ONLY pre-read of `live_machine_id` before the command transaction is the V-08 and F-15 pattern. ADR-0213 (a) closed V-08 by naming that pre-read in `data-model.md` §6, `CLAUDE.md`, and `.claude/rules/sql.md` (`2026-11-21-fix-plan-closure.md:88`). The machine-link commands follow that permitted pattern. No finding.

## 6. Tools that ran, failed, or were skipped

These tools and scripts ran:

- GAT ran the eight gates of section 2.
- The orchestrator rebuilt the code-review-graph in the worktree.
- DEP ran `bash -n` on 80 shell scripts, with 0 failures.
- ARC ran `cargo metadata --offline` and `cargo tree --offline -e normal` for the dependency rule.
- RPA5 and ARC compared the 161 error codes of `error_codes.rs` with the rows of `reliability.md` §1.2 by script.
- WEB compared the key sets of the i18n bundles by script and ran ste-lint over every English value.
- SQL compared the function bodies and tables of the migrations with `data-model.md` by `diff -w`.
- Codex ran its documentation lint, which completed.

The review continued with the other tools after each failure.

| Tool or step | What happened | Effect |
|---|---|---|
| OCR (open-code-review) | `ocr llm test` failed: no LLM endpoint. | The OCR agent did not run. The other aspects cover its units (section 3). |
| RRV (`rust-review` skill) | The owner chose two completion passes instead. | RPB2 and RPC2 ran in its place. No bug-class pass over `crates/` ran. |
| `cargo deny check` | It failed on the yanked crate `pin-project-lite 0.2.17`. | W-13 records the failure. |
| `shellcheck` | It is not installed on this host. | DEP ran only `bash -n` on 80 shell scripts. No agent ran a shell lint. |
| `hadolint`, `actionlint`, `yamllint` | They are not installed on this host. | No linter checked the Dockerfiles and the workflows. |
| `serena`, `pdf-viewer` | The MCP servers failed to connect. | No agent needed them. |
| context-mode hook | The hook cut or indexed each tool result above about 4 KB to 6 KB. | Every agent read files in chunks. SEC and DEP name this cost as one cause of their Partial units. |
| RPB context budget | The context budget of RPB ran out before RPB read every read path. | RPB marked those units Partial or Pattern. RPB2 read them. |
| Auto-mode classifier | One Bash call of SEC and one of VER got no verdict, because the hook `rtk` rewrote the input. | SEC used an earlier grep result. VER ran the rewritten call again. |
| WebFetch | The context-mode hook blocked it during VER. | VER read the PostgreSQL source with `curl` inside `ctx_execute` (RPA3-02, section 5.1). |
| `code-review-graph` CLI | ARC, RPA1, RPA3, RPA4, RPC2, and VER did not use it. | `rg`, `grep`, and `cargo metadata` gave the callers, importers, and tests. |
| Skill `rust-pr-review` | Its gate scripts and the rust-lsp check did not run, because the briefs forbid cargo. RPA3, RPB2, and RPC2 did not load the skill. | RPA2, RPA5, and VER used only its review and verification rules. RPA4 loaded the skill and reports no failure. |
| Skills `rust-errors`, `rust-database`, `test-audit`, `rust-testing` | RPA3, RPB2, and TST did not load them. | The agents used the checklists of their briefs and the project rules. |
| Skill `htmx:htmx` | It is not installed. | WEB used `api.md` §9, ADR-0227, and the vendored `htmx.min.js` as the HTMX rules. |
| Skill `security-review` | It is a diff review of the current branch that starts subagents. The brief forbids subagents. | SEC used only its exclusion and false-positive criteria. |
| Skill `ddd-model-review` | The repository has no context catalog or aggregate catalog. | ARC skipped its scoring step and applied its boundary and coupling checks to `domain-model.md` §1. |
| Skill `tailrocks-axum-best-practices` | It is a build skill. Its review sibling is not installed. | RPC used its policy text as a checklist only. |
| Skill `web-design-guidelines` | WEB got its rule list from GitHub with `curl`. | Its rules are not project norms, so no finding cites them. |
| Codex CLI | Static read-only review. No cargo command, test suite, migration, or recovery drill ran. | The Codex findings rest on reads only. VER verified each of them. |

## 7. Open questions

1. **Fix scope.** The record has one HIGH finding (W-01) and seven MEDIUM findings (W-02, W-03, W-04, W-08, W-10, W-12, W-13). Does the owner want one change for all of them, or several changes? Item 2 covers W-12.
2. **W-12 (`migrate` and an INVALID symbol index).** The owner decided DB-07 on 2026-12-01: "runbook note only". W-12 needs no action unless the owner reopens that decision.
3. **LOW findings.** The record has 18 LOW findings (W-05, W-06, W-07, W-09, W-11, W-14 to W-26). Three of them are `PLAUSIBLE` (W-06, W-21, W-24). Which LOW findings does the owner want fixed?
4. **Stale rules.** VER found the rules of the worktree current: nine catch places of a panic and eight capabilities. The old texts "eight places" and "seven capabilities" exist only in the stale main checkout. Does the owner want that checkout updated? W-18 is one stale rule in the worktree: `.claude/rules/web.md` line 57.
5. **Doc conflicts of section 5.2.** Each row needs a decision about which document wins. A change of `docs/architecture/` needs a new ADR in the same change.
6. **Required check `release-toolchain`.** The owner action of 2026-11-14 is still open: add the CI job `release-toolchain` to the required checks of `main`. This is not a code finding.
7. **Coverage gaps of section 3.** The GET page builders of `recipe-web`, `deploy/pgtools/tests/`, two `check-*.sql` files, and parts of `ci.yml` got no full read. Does the owner want one more pass over these units?
