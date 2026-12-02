# Proposal

## Why

Release 0.10.0 adds ADR-0234. Item (a) makes 0.9.0 the only start release of the upgrade to 0.10.0.
Item (g) gives one adapter step for each rollback to 0.9.0. Release 0.9.0 has no v2 connection route (ADR-0232).
The capability `operations` has no requirement for these two items. No test pins the runbook text of these items.
A later edit can then remove this text, and no check fails.
An adapter on the v2 connection route then gets no connection document from the image 0.9.0.

The change satisfies R31 (data safety over performance) and R34 (long-term operation, easy maintenance) of `overview.md` §7.
It uses A55 (the external adapter) of `overview.md` §9.

## What Changes

- The new requirement "Start release of the upgrade to 0.10.0" states ADR-0234 (a).
- The runbook stops the upgrade when the running release is not 0.9.0. After a rollback on the newer schema, the runbook tells the operator to roll forward.
- An installation of 0.8.0 first upgrades to 0.9.0 with the runbook of tag `v0.9.0`. An installation of 0.7.1 first upgrades to 0.8.0.
- The new requirement "Adapter step of a rollback to 0.9.0" states ADR-0234 (g) for each rollback to 0.9.0.
- The paths are the path with both counts at 0 and each `_premigrate` restore to 0.9.0. A `_premigrate` restore can follow a count that is not 0 or a failed upgrade step.
- Each adapter stays stopped until `app` of 0.9.0 runs. Before an adapter starts again, the operator sets it back to the v1 connection route.
- The adapter step is no condition of the rollback. The two counts of the requirement "Rollback counts of the modes and the PLC symbols" stay the only conditions.
- One test class in the new file `deploy/ci/test_upgrade_path_text.py` pins this text in `docs/ops/runbook.md` and `docs/ops/adapter-account.md`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `operations`: two new requirements. No existing requirement changes.

## Impact

- `openspec/specs/operations/spec.md`: the archive adds two requirements.
- `deploy/ci/test_upgrade_path_text.py`: a new file with one new test class.
- `deploy/ci/test_upgrade_runbook.py`: `runbook_heading_section` gets an optional argument `path`. The default stays `docs/ops/runbook.md`.
- No change of production code, migrations, grants, or Rust tests.
- The other edits of release 0.10.0 write the runbook, `docs/ops/adapter-account.md`, and ADR-0234. This change does not edit them.

## Out of scope

- A change of the requirement "Rollback on the newer schema after the upgrade". Its three counts apply only to a rollback to 0.8.0.
- A change of the requirement "Rollback counts of the modes and the PLC symbols". The adapter step is no count and no condition.
- The release check of ADR-0234 (i) with `upgrade_from=v0.9.0`.
- Edits of `CHANGELOG.md`, `README.md`, `docs/ops/runbook.md`, `docs/ops/adapter-account.md`, `docs/adr/README.md`, and ADR-0234.
