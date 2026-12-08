# ADR-0244: Leaf path check of the preview

Status: Proposed. Amends ADR-0211 (c) and `reliability.md` §4.4
Date: 2026-12-08
Deciders: project owner

## Context

The review of 2026-11-21 (`docs/plan/review/2026-11-21-fix-plan-closure.md`) left the LOW finding B-02 open. The owner selected it on 2026-12-08 for the change `fix-review-lows-2026-12-08`.

- The preview of the parameter form (`crates/recipe-app/src/recipe/queries/preview.rs`) adds the missing derived rows in memory. It does not run `check_leaf_path_bytes`.
- A save of the same type runs `EnsureDerivedType`. That operation runs the check when it creates an array row (`crates/recipe-app/src/plant/ensure_derived.rs`), so the save gives `E-PLT-018`.
- ADR-0211 (c) runs the check only where a command creates a type row. The preview is a query, so the ADR does not cover it.

## Decision drivers

- The preview of a type must show the same refusal as the save of that type (R39).
- A stored type with a longer leaf path stays readable (ADR-0211 (c)).

## Considered options

### Option A: The preview runs the check of the command

- Pros: a person sees `E-PLT-018` before the save.
- Cons: the preview runs one check more when it adds an array row.

### Option B: Keep the preview without the check

- Pros: no code change.
- Cons: the preview shows a tree that the save refuses. The person learns the fault only after the save.

## Decision

The decision selects Option A. The owner decided it on 2026-12-08.

- (a) The preview of the parameter form runs `check_leaf_path_bytes` on the resolved tree when it adds an array row in memory. This item amends ADR-0211 (c).
- (b) The condition equals the condition of `EnsureDerivedType`. The preview counts only the array rows that it adds. A new string row alone runs no check.
- (c) A failed check gives `E-PLT-018` with `TypeLimit::LeafPathBytes`, as the save does. The form shows the line under the field `type`.
- (d) A preview over stored rows only runs no check. A stored type with a longer leaf path stays readable in the preview.
- (e) `TypeTree::resolve` still does not apply the check.

## Consequences

### Positive

- A person sees `E-PLT-018` in the preview before a save that refuses the same type.

### Negative

- The preview runs one more check when it adds an array row.

### Risks and mitigations

- Risk: the preview and the command use different conditions after a later change. Mitigation: a test pins each condition. An added array row runs the check, and a stored type does not.

## Related

- ADR-0211 (b), (c) (the length of a leaf path)
- ADR-0243 (documents follow the code 3)
- `reliability.md` §4.4, `domain-model.md` §2.1
- Change `fix-review-lows-2026-12-08`
- `overview.md` §7: R13, R39. `overview.md` §9: A26
