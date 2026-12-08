# Proposal: fix the selected LOW findings of the reviews of 2026-11-21 and 2026-12-02

## Why

On 2026-12-08 the owner selected these LOW findings for one change.

- Adapter answers can hold a wrong state or accept a bad body (W-05, W-06, W-11: R29, R31, R38, A55).
- Recipe pages can show a UUID, a wrong code, or an error after a save (W-16, W-17, W-21, W-24: R28, R31, R35, R36, R39).
- The preview shows a type that the save refuses (B-02: R13, R39, A26).
- `serve` accepts a session timeout that breaks every session (W-22: R30).
- Tests miss a guard or depend on a wall clock (B-04, W-25, W-26, two CSRF tests: R30, R34).
- Texts disagree with the code (W-07, W-09, W-14, W-18, W-19, W-20, W-23: R34, A23).

## What Changes

- ADR-0243 records W-07, W-14, and W-20. It amends ADR-0166 (aa). Its item (d) applies the index rule of `data-model.md` §1 to each foreign key (W-26).
- ADR-0244 records B-02. It amends ADR-0211 (c).
- ADR-0245 records the saved notice of W-21 and W-24. It amends ADR-0163 (c). The log line of the notice gets one message for every fault after the commit.
- The report reads `pending` and `claimed` in one statement. A failed random source of the next load form stops the HTMX load request before the command.
- The adapter integer fields accept only a JSON number of digits and an optional minus sign, in the range of the field.
- `ApproveVersion` gives `E-EXP-004` for a failed hashed body. The rebind toast names `<type>@<revision>`. A failed render after a definition save gives the saved notice.
- When the rebind answer finds no name of its target, it gives the saved notice.
- The preview runs the leaf path check. `E-WEB-002` of `show_deleted=1` names "List deleted recipes".
- `serve` refuses a session timeout above the `bigint` microsecond limit.
- Each new commit on `main` gets its own CI runs. A pull request keeps one group for its commits. A manual run cancels no run in progress.
- New tests pin the permit order, two CSRF cases, and foreign key indexes. Three tests drop a tight time bound, and one of them counts the attempts.
- Texts: `Command::Serve`, `.claude/rules/web.md`, `.claude/rules/sql.md`, and ten ADR index rows.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `machine-link`: open requests, next load request id, integer fields.
- `plant-model`: leaf path check of the preview.
- `web-ui`: operation name, rebind toast, notice after a failed render.
- `operations`: session timeout bound, CI run of each push.

## Impact

- Code: four crates, two workflows, `deploy/ci/`.
- Docs: three new ADRs, the amend notes of ADR-0163, ADR-0166, and ADR-0211, the ADR index, `overview.md`, `reliability.md`, `api.md`, `data-model.md`, `.claude/rules/sql.md`, `CHANGELOG.md`.
- No migration, no new route, and no new error code.

## Out of scope

Non-goals of the owner decision:

- F4: the timeline of `pitr-volume` (ADR-0217 (b), ADR-0106 (g)).
- W-15: the `saturating_*` sites of `reliability.md` §2.2.
- The upper-case scheme `HTTP://` of ADR-0220 (d).
- The render fault after the commit of `RequestRecipeLoad` (W-06, ADR-0227 (bm)).
