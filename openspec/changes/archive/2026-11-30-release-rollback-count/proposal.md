# Proposal

## Why

Release 0.9.0 adds ADR-0229. Its items (g) and (h) permit the 0.8.0 `app` on the newer schema only when three counts are 0.
The third count is the count of the audit entries of the seven load actions of ADR-0227 (bq).
The requirement "Rollback on the newer schema after the upgrade" of `operations` still names only two counts.
With that text, the runbook can start 0.8.0 on a database with load entries, and 0.8.0 then reads these entries as corrupt.

The third count runs at each site as a safety check.
A user cannot request a load without a fresh link state from an adapter report. `RequestRecipeLoad` then refuses with `E-LNK-001`.
But a site can hold load entries of an earlier or a test adapter run, also when no adapter runs now.
A site can also hold the entries of an adapter that the site no longer has.

The change satisfies R31 (data safety over performance) and R34 (long-term operation, easy maintenance) of `overview.md` §7.
It uses no Assumption of `overview.md` §9.

## What Changes

- The requirement "Rollback on the newer schema after the upgrade" names the three counts of ADR-0229 (g).
- The requirement keeps the runbook query with its two counts (ADR-0229 (h)).
- The requirement keeps the roll forward and the `_premigrate` restore when a count is not 0 (ADR-0229 (j)).
- The new requirement "Third rollback count at each site" adds the link to the count of the load actions (ADR-0229 (h)).
- The new requirement "Stop of the adapters and the app before the rollback counts" states the stop before the counts (ADR-0229 (i)).
- Before the counts, the operator stops each adapter of the site and stops and deletes the `app` container at each site.
- One new scenario covers a load entry of an earlier adapter run at a site with no adapter now (ADR-0229 (i)).
- One new scenario covers the stop of the adapters and the delete of the `app` container before the counts.
- One test in `deploy/ci` checks the runbook text. One test in `recipe-db` runs the count query of `docs/ops/adapter-account.md`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `operations`: the requirement "Rollback on the newer schema after the upgrade" gets the third count.
- `operations`: the new requirement "Third rollback count at each site" holds the link to the query of the third count.
- `operations`: the new requirement "Stop of the adapters and the app before the rollback counts" holds the stop before the counts.

## Impact

- `openspec/specs/operations/spec.md`: the archive changes one requirement and adds two requirements.
- `deploy/ci/test_runbook_text.py`: one new test class.
- `crates/recipe-db/tests/storage/rollback_query.rs`: new tests of the third count. The two-column tests stay.
- No change of production code, migrations, Compose files, or grants.
- The runbook, `docs/ops/adapter-account.md`, and ADR-0229 already hold the text of release 0.9.0. This change does not edit them.

## Out of scope

- A new requirement for the start release of ADR-0229 (a). No requirement of `operations` or `machine-link` names a start release.
- A merge of the two count queries. ADR-0229 (h) keeps them separate.
- A change of `reliability.md` §7.10. ADR-0229 (l) keeps it.
- The release check of ADR-0229 (k) with `upgrade_from=v0.8.0`.
- Edits of `CHANGELOG.md`, `docs/ops/runbook.md`, `docs/ops/adapter-account.md`, and `docs/adr/0229-upgrade-path-from-release-0-8-0.md`.
