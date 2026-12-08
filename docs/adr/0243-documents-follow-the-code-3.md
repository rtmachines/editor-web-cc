# ADR-0243: Documents follow the code 3

Status: Accepted. Amends ADR-0166 (aa), `overview.md` §4, `reliability.md` §4.3, and `data-model.md` §1
Date: 2026-12-08
Deciders: project owner

## Context

The review of 2026-12-02 (`docs/plan/review/2026-12-02-full-repo-review.md` §4) left LOW findings open. The owner selected some of them on 2026-12-08 for the change `fix-review-lows-2026-12-08`. Four of them change `docs/architecture/` or widen an accepted ADR.

- W-07: `LoadFailureReason::from_stored(text)` in `crates/recipe-domain/src/machine_link/failure_reason.rs` has no `RuleSet`. `reliability.md` §4.3 permits a second constructor `from_stored` only with a `RuleSet` as its last parameter. The one named exception is `VersionState::from_stored` (ADR-0166 (aa)).
- W-14: the row `Password` of `reliability.md` §4.3 gives the policy of 12 to 128 characters. The code type `Password` (`crates/recipe-domain/src/identity/secret.rs`) accepts 1 to 128 characters. The policy type `NewPassword` has no row.
- W-20: the graph of `overview.md` §4 shows five contexts. `domain-model.md` §1 lists Machine Link as the sixth context.
- W-26: `data-model.md` §1 and `.claude/rules/sql.md` require an index for each foreign key column. Eight foreign keys have two columns. For some of them, no index starts with each column, for example `plc_connection.plc_platform` and `unit.parent_path`.

`CLAUDE.md` ("Source of truth and change rule") lets a change of `docs/architecture/` go only with an ADR. ADR-0168, ADR-0191, and ADR-0213 recorded corrections of the text to the code in the same way. ADR-0244 and ADR-0245 record the two other decisions of the same change.

## Decision drivers

- The normative text must state the behavior of the shipped code and of the accepted decisions (R34).
- A reviewer of `reliability.md` §4.3 must tell an accepted exception from a slip (R38).

## Considered options

### Option A: The texts follow the code

- Pros: no code change. The texts then state what the system does.
- Cons: `reliability.md` §4.3 names a second exception to the `RuleSet` form.

### Option B: Change the code to the texts

- Pros: the texts stay.
- Cons: `LoadFailureReason` gets a `RuleSet` that selects no rule, because the stored set differs only by one value that the server writes. `Password` refuses a short old password at the login, so a user with such a password cannot log in.

## Decision

The decision selects Option A. The owner decided the exception of W-07 on 2026-12-08.

Items (b) and (c) only align a text with the code and with current decisions. Items (a) and (d) make a decision. The owner approved on 2026-12-08 that this ADR groups items (a) to (d) as documents that follow the code.

- (a) `LoadFailureReason::from_stored(text)` is outside the exception of `reliability.md` §4.3, like `VersionState::from_stored`. This item amends ADR-0166 (aa).
  - The constructor reads the column `load_request.reason`. That column also holds `hash_mismatch`, which only the server writes (`data-model.md` §1.2, §3.20).
  - `parse` refuses `hash_mismatch`, because an adapter must not send it. Both constructors share one match.
  - No rule set changes the stored set, so the constructor has no `RuleSet` parameter. No code changes.
- (b) The row `Password` of `reliability.md` §4.3 gives 1 to 128 characters and no policy. A new row `NewPassword` gives the policy of A23: 12 to 128 characters, not in the breached-password list.
  - This item restates `crates/recipe-domain/src/identity/secret.rs` and the row `ChangeOwnPassword` of `data-model.md` §6.
  - The login, the Basic check, and the current password of `ChangeOwnPassword` read a `Password`, because an old password can be weak.
- (c) The graph of `overview.md` §4 gets the node Machine Link and five relations. This item restates `domain-model.md` §1, §2.5, ADR-0227, and `api.md` §2.5.
  - Plant Model gives `MachineId` and `MachineCode`. The link state and the load request are child rows of a machine (`domain-model.md` §2.5).
  - Recipe Management gives the `Approved` version and its `content_sha256`. A load request names an approved version (`domain-model.md` §1).
  - Export gives the v1 `loadable` result. `RequestRecipeLoad` reads it before its transaction (ADR-0227 (ao), `api.md` §2.5).
  - Identity and Access gives `CurrentUser` and `Role`. A load command checks a permission, and an adapter route checks an `ExportClient` account (ADR-0227).
  - Machine Link gives `AuditEntry` to Audit for the load actions. A status report writes no audit entry (`domain-model.md` §2.5).
- (d) The index rule of `data-model.md` §1 applies to each foreign key and not to each column. The owner decided it on 2026-12-08.
  - Only a valid index without a predicate and without an expression counts. A primary key and a unique constraint count.
  - Layout 1: the first key columns of the index are the columns of the foreign key, in any order.
  - Layout 2: the first key column of the index is a column of the foreign key. Its referenced column alone is a unique key of the parent. One parent row then has one value of that column.
  - A composite foreign key that one of the two layouts covers needs no index on each of its columns, for example `plc_connection.plc_platform` and `unit.parent_path`.
  - `.claude/rules/sql.md` holds the same text. A storage test checks every foreign key of the shipped schema against this rule.

## Consequences

### Positive

- `reliability.md` §4.3 and `overview.md` §4 state the shipped code and the accepted decisions.
- No code change follows from items (a) to (c). Item (d) adds one storage test and no migration.
- Each foreign key of the 23 shipped migrations has an index of layout 1 or layout 2.

### Negative

- `reliability.md` §4.3 names two exceptions to the `RuleSet` form.
- A query that filters a child table only by the second column of a composite foreign key finds no index of its own.

### Risks and mitigations

- Risk: a later constructor `from_stored` without a `RuleSet` cites item (a) as a precedent. Mitigation: item (a) names one type. A review rejects every other form.

## Related

- ADR-0166 (a), (aa) (the constructor for stored data), ADR-0227 (ao) (the pre-check of a load request)
- ADR-0168, ADR-0191, ADR-0213 (corrections of the text to the code)
- ADR-0244 (the leaf path check of the preview), ADR-0245 (the saved notice after a render fault or a missing name)
- `overview.md` §4, `reliability.md` §4.3, `domain-model.md` §1, §2.5, `data-model.md` §1, §1.2, §3.20, §6, `api.md` §2.5, `.claude/rules/sql.md`
- Change `fix-review-lows-2026-12-08`
- `overview.md` §7: R34, R38. `overview.md` §9: A23, A55
