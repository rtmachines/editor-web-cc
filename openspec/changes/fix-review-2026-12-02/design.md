# Design: fix-review-2026-12-02

## Context

The findings W-01, W-02, W-03, W-04, W-08, and W-10 are in section 4 of `docs/plan/review/2026-12-02-full-repo-review.md`. This design gives the approach of each fix.

- W-01 and W-02 change the command `SetPlcConnection` and its form. ADR-0235 records both decisions.
- The rules of the route are in `api.md` §2 (route rows and the list "PLC connection record"). The password plan and the connection target are in `domain-model.md` §2.1. The command row is in `domain-model.md` §5.1 and `data-model.md` §6.
- W-04 and the lost-key path follow ADR-0236.
- W-03, W-04, and W-08 change only text and the text tests in `deploy/ci/`. W-10 changes only one test of `recipe-db`.

The plan merges as its own docs pull request before the implementation, and that pull request must keep CI green. The registry tests read each row of `reliability.md` §1.2. Thus the rows of `E-PLT-057` and `E-PLT-058` come in tasks 2.1 and 3.1, together with their variants.

## Goals / Non-Goals

**Goals:**

- A connection form changes only the record of the machine that the server rendered.
- The stored PLC password goes only to the connection target that a person entered it for.
- An operator at an adapter site starts a production recovery from the adapter how-to.
- The upgrade never hides a lost key, and a lost key has one documented path.
- Each release gets the upgrade check from its previous release tag on the release commit before the merge.
- The midway-failure test of the adapter report proves that its fault fired after the first write.

**Non-Goals:**

- The rename form, the data block form, and the STRING encoding form of a machine. They also identify the machine by its code only. A follow-up change closes this gap (owner decision of 2026-12-03).
- A change of the adapter, of the connection documents, or of the export routes.
- The LOW findings of the review.

## Decisions

### D1: Machine identity of the connection form (W-01)

ADR-0235 (a) to (e) give the rule. The approach follows the link panel (ADR-0227, spec "End of the poll").

- `GetPlcConnectionForm` already returns the machine id in `PlcConnectionForm.machine`. The form view renders it as the hidden field `machine_id`. The saved form and the refused form render it too.
- `ConnectionRequest` gets the field `machine_id: Option<String>` with `#[serde(default)]`. A required field would fail `axum::Form`, and `From<FormRejection>` names the field `form` (`crates/recipe-web/src/error.rs`).
- The handler parses `machine_id` right after `row_version`. `None` and a malformed text each give `WebError::BadRequest` for the field `machine_id` with the reason reload.
- `SetPlcConnectionInput` gets the field `machine: MachineId`. `read_unlocked` compares it with the id of the live machine after the lookup by code. The compare comes before `PlcConnection::for_platform`, so a mismatch wins over every field fault.
- `refuse` in `connection.rs` gets the sent `MachineId`. It compares that id with `PlcConnectionForm.machine` before it renders the form. A mismatch returns `E-PLT-057` and no connection form.
- The answer of `E-PLT-057` uses the path of `E-PLT-010` (`api.md` §5). An HTMX request gets `error.html` in `#error-panel`. A request without `HX-Request` gets the error page.
- Alternatives: a route by id and the code `E-WEB-013`. ADR-0235 "Considered options" gives the reasons against them.

### D2: Stored password on a new connection target (W-02)

ADR-0235 (f) to (i) give the rule. The owner selected option A on 2026-12-03. ADR-0235 "Alternatives" keeps options B and C.

- `PlcConnection::for_platform` gets the connection target of the stored record with the stored password state. `domain-model.md` §2.1 gives the rule and its place in `password_plan`.
- `read_unlocked` keeps the stored record, its connection target, and its `row_version`. `connection_by_machine` already returns them in `StoredConnection`.
- `lock_for_write` compares the locked `row_version` with the sent value and with the value of the unlocked read (ADR-0235 (h)). The order of `data-model.md` §6 does not change.
- The readers of a stored row in `recipe-db` and in the in-memory store pass the connection target of their own row (ADR-0235 (i)).
- The hint `connection-password-stored` of both bundles names the rule. The new English text: "The system stores a password. Leave the field empty to keep it on the same mode, host, port, and address."
- No migration and no new column.

### D3: Adapter entry of the production recovery sections (W-03)

- Each of the two runbook sections "Restore into production" and "Recover from the WAL archive" gets one paragraph before step 1.
- At a site with an adapter, the paragraph tells the operator to start at `adapter-account.md#restore-the-database`. That section stops every adapter and every load in its steps 1 to 3.
- The paragraph also tells the operator who comes from step 4 of that section to continue at step 1. After the last step, the operator goes back to step 5 there.
- The paragraph is not a numbered step. Other sections and the tests cite the step numbers of both sections, for example `test_upgrade_runbook.py`.
- `test_runbook_text.py` gets one test class in the pattern of `RollbackCountRunbookTests`. It checks the link, the text "come from step 4", and the text "step 5 of that section" before step 1 of each section.
- The class has a checker, a positive synthetic case, a negative synthetic case for each missing text, and one check of the real runbook.

### D4: Key file of the upgrade from 0.9.0 (W-04)

ADR-0236 gives the rule.

- The upgrade section gets the check of `plc_credential_key` before step 1, next to the block "Manifest key file before step 1". A failed `test -s` stops the upgrade before step 1 changes `.env`.
- The stop text links to the runbook section "Copy the backups off site" and to the new section "Create a new PLC credential key".
- The block "Key file of step 6" loses its step 1 (`openssl rand`) and the text about a release without the file. It also loses the promise of a `SettingChanged` entry. ADR-0155 writes that entry only when the row is missing, and the row exists since 0.8.0.
- The other steps of the block stay. They set the owner and the mode and check the size, the form, the owner, and the mode.
- The new section follows ADR-0236 (c) and (d). The password entry comes after the upgrade, because `serve` reads the key only at its start. Its query lists each machine with `plc_connection.password_sealed IS NOT NULL`, in the form of the query of `adapter-account.md` step 10. The query lists only live machines (`machine.archived_at IS NULL`, ADR-0237).
- Tests in `test_runbook_text.py` read the check before step 1, the block of step 6, and the new section. Each test has a positive case and a negative case for each rule.

### D5: Release step of the upgrade check (W-08)

The owner decided the place on 2026-12-03. It is the release branch before the merge, as ADR-0234 (i) says. No new ADR item.

- Step 2 of the section "Release" of `CONTRIBUTING.md` gets the dispatch as sub-items before its merge sentence. The step numbers do not change, because ADR-0198 cites step 7.
- The step dispatches `ci.yml` on the release branch with `upgrade_from=v<previous>`. The run must use the head commit of the release pull request.
- The maintainer merges only after the job "Upgrade an older volume" of that run passes. A new commit on the release branch needs a new dispatch.
- A text test in `deploy/ci/test_upgrade_path_text.py` reads the section "Release". It checks that the dispatch comes before the merge and the merge before the tag. It also checks the texts "head commit" and "new dispatch".

### D6: Midway-failure test of the adapter report (W-10)

- The probe on the second lease raises the SQLSTATE `P0099` only when the first deadline already differs from its value before the report. Else the probe lets the write pass, and `expect_err` fails.
- Thus the test proves the fault, its position after the first lease, and the rollback.
- `support/fault.rs` gets a helper that asserts `StorageError::Other` with a given SQLSTATE. `MachineLinkStore::record` returns `StorageError`, so the helper `assert_statement_fault` of `AppError` does not fit.
- The test replaces `drop(error)` with that assertion. The three checks of "nothing changed" stay after it.
- The proof of the red step: the new assertion fails on the current probe, which raises `P0001`.

## Risks / Trade-offs

- [A form of a release before this change in an open tab has no `machine_id`] → It gets `422 E-WEB-008` for the field `machine_id`. The person reloads the page.
- [Option A asks for the password on each change of the connection target] → A person who changes the target usually knows the password. The form hint tells the rule.
- [A host name in other letter case counts as a new connection target] → The person enters the password again. No password moves.
- [The runbook paragraph is no numbered step and an operator can skip it] → The new runbook text test keeps the paragraph. The how-to also says to stop the adapters.

## Migration Plan

No migration. The change ships with the next release. No upgrade or rollback step changes.

## Open Questions

None. The owner decided the former questions 1 to 6 on 2026-12-03. ADR-0235, ADR-0236, the Status lines of ADR-0154 and ADR-0230, D4, D5, and the non-goals record the answers.
