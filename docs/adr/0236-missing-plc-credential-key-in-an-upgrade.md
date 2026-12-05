# ADR-0236: Missing PLC credential key in an upgrade

Status: Accepted. Amends ADR-0154 (ha) (the upgrade stops on a missing key file, and only a separate path creates a new key on purpose). Amended by ADR-0237 (item (c) 2: the list holds only live machines). Amended by ADR-0238 (item (a): the check also needs a regular file that is not a symbolic link and prints its exit status. Item (r): step 1 of item (c) writes the new key into a new private file and gives it the name `plc_credential_key` with `ln -T`. It never replaces a file. Item (r), review round 5: step 3 of item (c) goes back to the place where the check failed. After a stop in the block "Key file of step 6", that place is step 1 of the block. The operator then works in the directory `deploy/` of the new release. Item (e): item (c) then runs inside step 6 of the upgrade).
Date: 2026-12-03
Deciders: project owner

## Context

The full repository review of 2026-12-02 found that the runbook can hide a lost PLC credential key (finding W-04). These facts shape the decision:

- ADR-0154 (ha) says that the upgrade section of the runbook creates the key file `plc_credential_key` and checks it before `docker compose up`.
- ADR-0234 (e) says that the upgrade from 0.9.0 creates no secret file. The key file exists since the release of ADR-0154.
- The runbook block "Key file of step 6" still creates a new key when the file is missing. The new `app` then starts without an error.
- The key has no rotation (`reliability.md` §7.1). A new key makes every stored PLC password unreadable.
- The connection document of a machine with an unreadable password gives `500 E-WEB-014`. Its text tells the user to enter the password again.
- The file `plc_credential_key` is part of the secret backup (runbook section "Copy the backups off site").
- The upgrade changes `.env` in step 5. A stop after that step leaves `.env` with the new release tag.

## Decision drivers

- A lost key never stays hidden behind a new key (R31, A47).
- An upgrade stops before it changes a file or the database when a required secret is missing (R34).
- An operator who lost every copy of the key has one documented way back (R34).

## Considered options

- Option 1: the upgrade stops on a missing key file before step 1. A separate runbook section creates a new key on purpose. A person then enters the PLC password again for each machine that had one.
  Pros: the loss is visible, and the operator makes the decision. Cons: a lost key needs manual work on each machine.
- Option 2: the upgrade creates a new key when the file is missing, as the block does today. Pros: no stop. Cons: the loss stays hidden until a connection document fails.
- Option 3: the upgrade stops, and the runbook gives no path. Pros: no new text. Cons: an operator without a copy of the key has no documented way to continue.

## Decision

The project uses **Option 1**. The owner decided it on 2026-12-03.

- (a) Check before step 1. The upgrade section checks `test -s "$RECIPE_SECRETS_DIR/plc_credential_key"` before step 1, next to the check of the manifest key file.
  - A failed check stops the upgrade before step 1. No file and no row of the database changes.
  - The text sends the operator to the copies of the secret files (runbook section "Copy the backups off site").
- (b) Step 6 creates no key. The block "Key file of step 6" checks the owner, the mode, the size, and the form of the existing file. It holds no command that writes a key.
- (c) Lost key. A separate runbook section "Create a new PLC credential key" gives the path when no copy of the secret files holds the key.
  1. The operator creates a new key on purpose, with the commands of the section "Create the secret files" for this one file.
  2. The operator lists each machine whose connection record holds a stored password.
  3. The operator starts the upgrade again at the check of item (a). The new `app` reads the new key at its start.
  4. After the upgrade, a person with `MachineManage` enters the PLC password again in the connection form of each listed machine.
- (d) `serve` reads the key file only at its start. A password that a person enters before the new `app` starts gets the old key. Thus nobody enters a PLC password between step 1 and the end of the upgrade.
- (da) Until a person enters the password again, the connection document of a listed machine gives `500 E-WEB-014`.
- (e) The upgrade steps of ADR-0234 do not change. Item (c) is a recovery path outside the upgrade, so ADR-0234 (e) stays true.
- (f) A text test of `deploy/ci/test_runbook_text.py` keeps items (a) to (c) in the runbook.

## Consequences

### Positive

- A missing key file stops the upgrade before any change.
- A new key comes only from a decision of the operator.
- The operator knows which machines need the password again.

### Negative

- A lost key needs one save with the password for each machine with a stored password.
- The runbook gets one more section.

### Risks and mitigations

- Risk: an operator runs the new-key section while a copy of the key exists. Mitigation: the section starts with the search of every copy of the secret files.
- Risk: an adapter reads a connection document before a person enters the password again. Mitigation: the route gives `500 E-WEB-014` and sends no password.

## Related

- ADR-0154 (PLC connection settings), ADR-0155 (record of the key file path), ADR-0234 (upgrade path from 0.9.0)
- `overview.md` §7: R31, R34. §9: A47
- Change `openspec/changes/fix-review-2026-12-02`
