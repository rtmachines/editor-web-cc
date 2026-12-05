# Proposal: machine identity of the forms that name a machine

## Why

Release 0.10.1 lists a known gap: three machine forms identify the machine by its code only. An old tab can change a new machine with that code (R29, R38, R39, A32).

- Six more routes under `/machines/{code}` have the gap: the archive of a machine, three unit routes, and two UDT routes.
- The form of a new recipe also selects the machine by its code.
- ADR-0235 closed the same gap for the connection form.

## What Changes

- The forms of nine routes send the hidden field `machine_id` (ADR-0239 (a)).
- Each of the eight commands compares it with the live machine of the code. Another id gives `409 E-PLT-059` before every field check (ADR-0239 (b)).
- A refusal in the web layer compares the id before it renders the form again (ADR-0239 (d)).
- **BREAKING** A form without `machine_id` gets `422 E-WEB-008` for the field `machine_id`. An old tab needs a reload (ADR-0239 (c)).
- New error code `E-PLT-059` with texts in the bundles `pl` and `en`.
- **BREAKING** `POST /recipes` takes `machine_id` in place of `machine_code`. `E-PLT-019` gets a new text (ADR-0239 (i) to (k)).
- `CHANGELOG.md` gets entries under `[Unreleased]`. The released section `[0.10.1]` does not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `plant-model`: the eight commands compare the sent machine id with the live machine of the code.
- `recipe-management`: `CreateRecipe` locks the machine of the sent id and requires it live.
- `web-ui`: the forms of the nine routes hold the hidden field `machine_id`, and a refused form compares it first. The recipe form selects a machine id.

## Out of scope

- A `row_version` for the table `machine` (ADR-0239 (f)).
- `POST /adapter/v1/reports` (ADR-0227 Risks).
- The connection form (ADR-0235) and the forms of a load request.
- A migration, a new column, a new route, or a new audit action.

## Impact

- Code: `recipe-domain` (two variants), `recipe-app` (nine inputs and reads), `recipe-web` (forms, handlers, templates, bundles), and the tests of `recipe-db` and `recipe-server`.
- Docs: ADR-0239, the Status of ADR-0235, `api.md` §1, §2.2, §2.3, and §2.4, `domain-model.md` §5.1, `data-model.md` §6, and `reliability.md` §1.2 (tasks 2.1 and 10.1).
