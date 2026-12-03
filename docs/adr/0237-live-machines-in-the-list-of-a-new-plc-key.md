# ADR-0237: Live machines in the list of a new PLC key

Status: Accepted. Amends ADR-0236 (c) 2 (the list of the new-key section holds only live machines).
Date: 2026-12-03
Deciders: project owner

## Context

The code review of the change `fix-review-2026-12-02` found that the list of ADR-0236 (c) 2 can name the wrong machine (finding CX01). These facts shape the decision:

- ADR-0236 (c) 2 lists each machine whose connection record holds a stored password. That list also holds archived machines.
- A machine code is unique only among live machines (A32, index `machine_code_live_unique`). A new machine can use the code of an archived machine.
- `/machines/{code}` and every route under it resolve to the live machine with that code (`api.md` §2.2).
- After a reuse of the code, a person opens the connection form of the live machine. That person can then enter the password of the archived machine.
- No command makes an archived machine live again. No route opens the connection form of an archived machine, so ADR-0236 (c) 4 is impossible for it.
- The connection save of an archived machine gives `409 E-PLT-010` (`api.md` §2.2).
- The export routes check the archive state (`E-PLT-010`) before `CredentialCipher::open` of the password (`api.md` §2.7). Thus no route opens the sealed password of an archived machine.

## Decision drivers

- The recovery list names only machines that need a new password entry (R31, A47).
- A person never enters the PLC password of one machine into the form of another machine (A32, A47).

## Considered options

- Option 1: the list holds only live machines (`machine.archived_at IS NULL`). Pros: each row names a form that a person can open. Cons: none known.
- Option 2: the list holds every machine, and the runbook tells the operator to skip archived rows. Pros: a full view of the stored passwords. Cons: the operator must find the archived rows, and a wrong row leads to the form of another machine.

## Decision

The project uses **Option 1**. The owner decided it on 2026-12-03.

- (a) The list of ADR-0236 (c) 2 holds each live machine (`machine.archived_at IS NULL`) whose connection record holds a stored password.
- (b) Items (c) 4 and (da) of ADR-0236 apply to the machines of this list.
- (c) The sealed password of an archived machine stays sealed with the old key. No route opens it, so it needs no new entry.

## Consequences

### Positive

- Each listed code names exactly one live machine.
- The list names no machine without a connection form.

### Negative

- The list does not show the archived machines that hold a stored password.

### Risks and mitigations

- Risk: a later change makes an archived machine live again. Mitigation: that change needs a new ADR, and the ADR must decide the stored password of the machine.

## Related

- ADR-0021 (soft delete and unique keys), ADR-0236 (missing PLC credential key in an upgrade)
