# ADR-0234: Upgrade path from release 0.9.0 to release 0.10.0

Status: Accepted. Amends ADR-0229 (the runbook of tag `v0.9.0` holds the upgrade steps from 0.8.0. The runbook of 0.10.0 keeps the rollback text to 0.8.0 as a reference). Amended by ADR-0238 (the runbook of tag `v0.10.0` holds the upgrade steps from 0.9.0. The runbook of 0.10.1 keeps the rollback text to 0.9.0 as a reference. Item (j): the examples name 0.10.1).
Date: 2026-12-02
Deciders: project owner

## Context

Release 0.10.0 adds the communication modes of a PLC connection (ADR-0230) and the PLC symbol of a parameter (ADR-0231). It also adds the connection document v2 (ADR-0232) and the drop step of the migrator (ADR-0233). These facts shape the upgrade from 0.9.0:

- Tag `v0.9.0` holds the migrations `0001` to `0020`. Release 0.10.0 adds the files `0021` to `0023` and changes no older file.
- `migrations/0021_plc_comm_driver.sql` adds `parameter.plc_symbol` without a default. Its header says that the file is the expand step and rewrites no table.
  - The file replaces three checks of `plc_connection` and adds two new checks. Each check is `NOT VALID`, so the file scans no table.
  - The file grants `UPDATE (plc_symbol)` on `parameter` to `recipe_app`. It creates no role.
- `migrations/0022_plc_comm_driver_validate.sql` runs `VALIDATE CONSTRAINT` on the five checks. Its header says that reads and writes continue.
- `migrations/0023_parameter_plc_symbol_unique.sql` is a `-- no-transaction` file. It builds the partial index `parameter_plc_symbol_ci_unique` with `CREATE UNIQUE INDEX CONCURRENTLY`.
- The three files hold no `UPDATE`, no `SET ROLE`, and no `RENAME`. The only `DROP` statements are the three `DROP CONSTRAINT` statements of `0021`.
- `git diff v0.9.0` shows no change of `deploy/compose.yaml`, `deploy/compose.previous.yaml`, `deploy/db/initdb/01-roles.sh`, and `deploy/pgtools/Dockerfile`.
- The line `FUNCTION|audit_guard audit_objects_dropped()` of `deploy/pgtools/restore-code.expected` has no change since `v0.8.0`. The guard step therefore expects the hash of 0.9.0.
- At `v0.9.0`, `deploy/pgtools/Dockerfile` line 25 copies `lib/manifest-tag.pl` to `/etc/pgtools/`. The probe of the previous image then prints `check` (ADR-0174 (aa)).
- At `v0.9.0`, readiness accepts a migration row that the binary does not know (ADR-0059 (h), (i)).
- ADR-0230 (l) and ADR-0231 (x) permit the image 0.9.0 on the new schema only when the counts `driver_records` and `symbol_parameters` are 0.
- ADR-0230 (m) limits the three counts of ADR-0229 (g) to a rollback from 0.9.0 to 0.8.0. Release 0.10.0 adds no audit action and no aggregate type.
- Release 0.9.0 has the routes under `/adapter/v1/` and the v1 connection route. It has no route `/export/v2/machines/{code}/connection` (ADR-0232).
- An adapter that reads the v2 connection route therefore gets no connection document from the image 0.9.0.
- `docs/ops/adapter-account.md`, section "Roll back the code", names only the rollback to 0.8.0. It says that the previous release has no routes under `/adapter/v1/`. This sentence is false for 0.9.0.
- The runbook section "Rollback" says that the migrations `0017` to `0023` of 0.9.0 follow the expand pattern (ADR-0229 (c)). ADR-0229 (c) names `0017` to `0020`, and tag `v0.9.0` holds no file `0021`.
- The runbook section "Upgrade" names 0.8.0 as its start release (ADR-0229 (a)). Its step 2 stops the upgrade at each site of 0.9.0.
- A push run of the CI job "Upgrade an older volume" upgraded a volume through `0021` to `0023`. Its start commit has the runtime files of 0.9.0. That run did not use the tag `v0.9.0` and did not test the release commit.
- `crates/recipe-db/tests/storage/rollback_query.rs` and `deploy/ci/test_runbook_text.py` read the rollback text to 0.8.0 and the subsection "Counts of a rollback to 0.9.0".

## Decision drivers

- The operator gets one supported start release of the upgrade to 0.10.0.
- The upgrade has no manual step beyond the standing steps of the runbook section "Upgrade".
- A rollback never runs an image that misreads a stored value.
- A rollback never starts an adapter on a route that the previous release does not have.
- No code or migration changes. The release changes the constant `ROLL_FORWARD_COMMAND` of `deploy/ci/test_runbook_text.py`. The change `release-upgrade-path-0-10-0` adds tests of the runbook text.

## Considered options

### Option A: Upgrade only from 0.9.0

- Pros: the runbook of 0.10.0 holds one path. The rollback rules of ADR-0230 and ADR-0231 apply without a change. The steps from 0.8.0 stay in the runbook of tag `v0.9.0`.
- Cons: an installation of 0.8.0 does two upgrades.

### Option B: Upgrade from 0.9.0 and also from 0.8.0

- Pros: an installation of 0.8.0 does one upgrade.
- Cons: the runbook of 0.10.0 adds the migrations `0017` to `0023` in one run. No CI run tests that jump. A rollback to 0.8.0 then needs its own rules.

### Option C: No ADR, a runbook change only

- Pros: no new document.
- Cons: the runbook then cites ADR-0229 (a) for a start release that ADR-0229 does not name. An accepted ADR changes only by its Status line.

## Decision

The project uses **Option A**. The owner decided the items below on 2026-12-02. They are the rules.

- (a) Release 0.9.0 is the only supported start release of the upgrade to 0.10.0. An older installation first upgrades to 0.9.0.
  - An installation of 0.8.0 upgrades to 0.9.0 under ADR-0229. It uses the directory `deploy/` and the runbook of tag `v0.9.0` for that upgrade.
  - An installation of 0.7.1 first upgrades to 0.8.0 under ADR-0197 with the runbook of tag `v0.8.0` (ADR-0229 (a)).
- (b) The runbook section "Upgrade" of 0.10.0 holds no steps for 0.8.0. The runbook section "Check the live S7 machines for a PLC connection record" stays as the reference of ADR-0197. It does not apply to the upgrade to 0.10.0.
- (c) The migrations `0021` to `0023` follow the expand pattern as one release. The Context gives the facts of each file. The release notes say so.
  - The runbook text of ADR-0229 (c) names `0017` to `0020` again. One separate sentence names `0021` to `0023` of 0.10.0 and cites this item.
- (d) The upgrade has no manual superuser step beyond the guard step of the runbook section "Upgrade", steps 13 to 17. That step runs in every upgrade (`reliability.md` §7.10 step 3, commands 4 and 5).
  - The guard function does not change, so its hash equals the value of 0.9.0.
  - The release notes name steps 13 to 17 as the "manual superuser step" (ADR-0097 (h3)).
  - The manual index of step 11 (ADR-0233) applies only after a manual catalog change or an interrupted manual drop. A normal upgrade does not use it.
- (e) The upgrade adds no Compose variable, no secret file, no database role, no role attribute, and no port.
  - The secret files `backup_manifest_key` and `plc_credential_key` exist since 0.8.0. Their text blocks of the runbook section "Upgrade" therefore create no file.
  - The probe of the previous image prints `check` for `recipe-pgtools:0.9.0`. No step of the upgrade from 0.9.0 adds `compose.previous.yaml`.
- (f) A rollback from 0.10.0 to 0.9.0 uses the runbook path "Roll back on the newer schema", as `reliability.md` §7.10 step 6 says.
  - Only `app` gets the image of 0.9.0. The other services keep the new image (ADR-0083 (c)).
  - The path starts that `app` on the newer schema only when the counts `driver_records` and `symbol_parameters` are 0 (ADR-0230 (l), ADR-0231 (x)).
  - The three counts of ADR-0229 (g) do not apply to this rollback (ADR-0230 (m)).
  - Before the counts, the operator stops each adapter and deletes the container of `app` (ADR-0230 (l)).
  - When a count is not 0, the operator rolls forward or restores the `_premigrate` set (ADR-0229 (j)).
- (g) The rollback to 0.9.0 has one adapter step after the counts. This step is no condition of the rollback. The two counts of item (f) stay the only conditions.
  - Before an adapter starts again on the image 0.9.0, the operator sets it back to the v1 connection route. Else the adapter stays stopped until a release with the v2 connection route runs.
  - The operator starts an adapter again only after `app` of 0.9.0 runs.
  - `docs/ops/adapter-account.md`, section "Roll back the code", gives these steps. Its sentence on the routes under `/adapter/v1/` names release 0.8.0.
- (h) The runbook keeps the rollback text from 0.9.0 to 0.8.0 as the reference of ADR-0229 (g) to (j). It does not apply to a rollback from 0.10.0. The tests read that text.
- (i) The release check of this ADR is one run of `.github/workflows/ci.yml` by `workflow_dispatch` with `upgrade_from=v0.9.0`. It runs on the branch `release/0.10.0` before the tag `v0.10.0`. Its job "Upgrade an older volume" upgrades a volume of 0.9.0 to the release commit.
- (j) The examples of a release tag in the runbook name 0.10.0 as the new release and 0.9.0 as the previous release.
- (k) `reliability.md` §7.10 does not change. It names no release.
- (l) ADR-0229 gets only a note "Amended by ADR-0234" on its Status line. Its steps for 0.8.0 apply with the runbook of tag `v0.9.0`.

## Consequences

### Positive

- The upgrade to 0.10.0 has one start release and one runbook path.
- The upgrade needs no new secret, no new variable, and no `compose.previous.yaml`.
- A rollback to 0.9.0 keeps every write when the two counts are 0.
- No adapter asks the image 0.9.0 for a route that it does not have.
- No code or migration changes. The release changes the constant `ROLL_FORWARD_COMMAND` of `deploy/ci/test_runbook_text.py`. The change `release-upgrade-path-0-10-0` adds tests of the runbook text.

### Negative

- An installation of 0.8.0 does two upgrades, first to 0.9.0 and then to 0.10.0.
- The runbook of 0.10.0 holds the rollback text of two releases. The operator selects the text of the rollback that applies.
- After a rollback to 0.9.0, an updated adapter needs a change of its route before it starts again.

### Risks and mitigations

- Risk: the operator of a rollback to 0.9.0 uses the three counts of the rollback to 0.8.0. Mitigation: the runbook tells that operator to skip that list and to use the subsection "Counts of a rollback to 0.9.0".
- Risk: an adapter on the v2 connection route starts on the image 0.9.0 and gets no document. Mitigation: the adapter step of item (g) comes before the start of each adapter.
- Risk: no CI run upgraded a volume of the tag `v0.9.0` to the release commit. Mitigation: the release check of item (i) runs before the tag.
- Risk: a lock timeout leaves an INVALID index of `0023`. Mitigation: the drop step of ADR-0233 drops it before the next attempt.

## Related

- ADR-0059 (readiness on a newer schema), ADR-0083 (forward fix or `_premigrate` restore), ADR-0097 (guard step)
- ADR-0174 (tag check of the previous image), ADR-0197 (upgrade path from 0.7.1), ADR-0229 (upgrade path from 0.8.0)
- ADR-0230 (communication modes, count `driver_records`), ADR-0231 (PLC symbol, count `symbol_parameters`)
- ADR-0232 (connection document v2), ADR-0233 (drop of an invalid leftover concurrent index)
- `reliability.md` §7.10
- `docs/ops/runbook.md`, sections "Upgrade" and "Rollback"
- `docs/ops/adapter-account.md`, section "Roll back the code"
- `overview.md` §7: R31, R34
