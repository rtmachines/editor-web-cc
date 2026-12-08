# ADR-0245: Saved notice after a render fault or a missing name

Status: Proposed. Amends ADR-0163 (c), `api.md` §5.4, and `reliability.md` §1.1
Date: 2026-12-08
Deciders: project owner

## Context

The review of 2026-12-02 (`docs/plan/review/2026-12-02-full-repo-review.md` §4) left the LOW findings W-21 and W-24 open. The owner selected them on 2026-12-08 for the change `fix-review-lows-2026-12-08`.

- ADR-0163 (c) gives the saved notice when the read after a committed command fails. It names no other fault after the commit.
- W-24: `save` in `crates/recipe-web/src/pages/parameters/edit.rs` reads the parameter after the commit. Then `stored_shown` and `saved_body` build the answer. Either step can fail with `WebError::Internal` (`E-WEB-010`). Today the person then gets an error answer for a saved change.
- W-21: `rebind` in `crates/recipe-web/src/pages/versions/rebind.rs` names the target of the toast `rebind-done`. When the posted form finds no group, the toast shows the id of a type row. The fix reads the name from the version view after the commit. That view can also hold no name of the target.

## Decision drivers

- An answer must not hide a change that is saved (R31, R35).
- A page never shows the id of a type row to a person (R36, R39).
- Each error is logged once (`reliability.md` §1.1).

## Considered options

### Option A: The saved notice of ADR-0163 also covers the two faults

- Pros: one answer for every fault after a commit of these two handlers. The shared function of ADR-0163 (j) already writes the `WARN` line.
- Cons: the person reloads the page to see the saved form.

### Option B: An error answer

- Pros: no change of ADR-0163.
- Cons: the person can think that the change failed and send it again.

### Option C: A toast with a placeholder text for a missing name

- Pros: the answer of W-21 keeps the list and the forms.
- Cons: a new text in both bundles for a case that a person cannot act on. The render fault of W-24 still needs an answer.

## Decision

The decision selects Option A. The owner decided it on 2026-12-08. Items (a) and (b) amend ADR-0163 (c) for two handlers only.

- (a) After a committed `UpdateParameterDefinition`, the handler `save` gives the saved notice when the read fails or the answer does not render. The render faults are `WebError::Internal` (`E-WEB-010`) of `stored_shown` and `saved_body`.
- (b) After a committed `RebindTypeRevision`, the handler `rebind` gives the saved notice when the read fails or no source names the target. The sources are the posted form and the version view of the answer.
- (c) For a missing name, the handler passes `WebError::Internal { request_id }` (`E-WEB-010`) to the shared function of ADR-0163 (j). The handler never formats a `PlcTypeId`.
- (d) The shared function writes the one `WARN` line of ADR-0163 (i) with `error_code`, `request_id`, and `chain`. No other place logs the fault.
  - The function cannot tell a failed read from a render fault. The line thus gets the message `answer failed after a committed change` for every caller.
  - The old message `read failed after a committed change` goes away.
- (e) Each handler builds its whole answer after the commit in one function. Every error of that function goes to the saved notice.
- (f) ADR-0163 (d) to (k) apply unchanged. Both answers set `HX-Trigger` with the new `rowVersion`, because `DraftOutput` holds it.
- (g) Other handlers keep their answers. ADR-0227 (bm) stays: a render fault after the commit of `RequestRecipeLoad` gives no saved notice.

## Consequences

### Positive

- A committed definition save or rebind never gives an error answer.
- No toast shows the id of a type row.

### Negative

- After a render fault, the person reloads the page to see the saved form.
- A log search for the old message `read failed after a committed change` finds no new line.

### Risks and mitigations

- Risk: a later step after the commit returns its error with `?` and skips the notice. Mitigation: item (e) puts every step into one function, and a test drives a fault of that function.

## Related

- ADR-0163 (c), (i), (j) (the success answer after a failed read)
- ADR-0043 (j), (l) (the rebind form), ADR-0227 (bm) (the load answer)
- ADR-0243 (documents follow the code 3)
- `api.md` §5.4, `reliability.md` §1.1, §1.2 row `E-WEB-010`
- Change `fix-review-lows-2026-12-08`
- `overview.md` §7: R31, R35, R36, R39
