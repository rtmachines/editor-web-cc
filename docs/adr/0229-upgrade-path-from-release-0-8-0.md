# ADR-0229: Upgrade path from release 0.8.0 to release 0.9.0

Status: Accepted. Amends ADR-0197 (the runbook of tag `v0.8.0` holds the steps for 0.7.1). Amends ADR-0227 (bq) (a count above 0 also permits the `_premigrate` restore). Amended by ADR-0230 (items (g) to (j): its three counts apply only to a rollback to 0.8.0). Amended by ADR-0234 (the runbook of tag `v0.9.0` holds the upgrade steps from 0.8.0).
Date: 2026-11-30
Deciders: project owner

## Context

Release 0.9.0 adds the STRING encoding of a machine (ADR-0202), the member trigger of ADR-0212, and the adapter link (ADR-0227). These facts shape the upgrade from 0.8.0:

- Tag `v0.8.0` holds the migrations `0001` to `0016`. Release 0.9.0 adds the files `0017` to `0020` and changes no older file.
- `migrations/0017_machine_string_encoding.sql` line 7 adds `machine.string_encoding` with the literal default `'Latin1'`. Lines 9 to 14 add two checks as `NOT VALID`. The header says that the file rewrites and scans no table (ADR-0084 (d)).
- `migrations/0018_machine_string_encoding_validate.sql` lines 4 and 5 run `VALIDATE CONSTRAINT` on the two checks. Each stored machine holds `Latin1` after `0017`, so both checks pass.
- `migrations/0019_struct_member_transaction.sql` replaces only the function `plc_type_immutable()`. Its header says that it scans and rewrites no table (ADR-0212).
- `migrations/0020_machine_link.sql` creates the new tables `machine_link_state` and `load_request`, their indexes, grants, and triggers. It changes no existing table. Its header says that it rewrites and scans no existing table.
- The four files hold no `SET ROLE`, no `DROP`, no `RENAME`, and no `CREATE INDEX CONCURRENTLY`.
- `git diff v0.8.0` shows no change of `deploy/compose.yaml`, `deploy/compose.previous.yaml`, `deploy/.env.example` (except `RECIPE_VERSION`), `deploy/db/initdb/01-roles.sh`, and `deploy/pgtools/Dockerfile`.
- The line `FUNCTION|audit_guard audit_objects_dropped()` of `deploy/pgtools/restore-code.expected` has no change since `v0.8.0`. The guard step therefore expects the hash of 0.8.0.
- The adapter uses an account with the app role `ExportClient` (`docs/ops/adapter-account.md`, section "Create the account"). It needs no new database role.
- `deploy/Caddyfile` lines 47 to 57 answer each path under `/export/` and `/adapter/` on the HTTP site with `403` and no redirect (ADR-0109 (ae), ADR-0227 (c), (ce)).
- The adapter reaches the editor over TCP port 443 (`docs/ops/adapter-account.md`, section "Open TCP port 443"). The stack already opens that port.
- At `v0.8.0`, `deploy/pgtools/Dockerfile` line 25 copies `lib/manifest-tag.pl` to `/etc/pgtools/`. The probe of the previous image then prints `check` (ADR-0174 (aa)).
- At `v0.8.0`, readiness accepts a migration row that the binary does not know (ADR-0059 (h), (i)). `crates/recipe-db/src/operations/readiness.rs` has no change since `v0.8.0`.
- The struct insert path of `crates/recipe-db/src/transaction/type_rows.rs` has no change since `v0.8.0`, except a test module. The trigger of `0019` therefore accepts the member inserts of 0.8.0 (ADR-0212 (e)).
- Since `v0.8.0`, `AuditAction` has eight new actions: `MachineStringEncodingSet` and the seven load actions of ADR-0227. Release 0.8.0 reads an unknown audit action as corrupt (ADR-0202 (q2)).
- ADR-0202 (q) permits a rollback of the image only with 0 `Utf8` machines and 0 entries of `MachineStringEncodingSet`. ADR-0227 (bq) adds 0 entries of the seven load actions.
- The runbook section "Roll back on the newer schema" counts the first two values in one query. `crates/recipe-db/tests/storage/rollback_query.rs` reads that query and expects exactly two columns.
- `docs/ops/adapter-account.md`, section "Roll back the code", gives the count of the seven load actions.
- `reliability.md` §7.10 step 6 starts the previous `app` on the newer schema. It names the `_premigrate` restore for a migration that did not follow the expand pattern. The step names no release.
- At commit `7f6cb223`, no run of the CI job "Upgrade an older volume" upgraded a volume of 0.8.0 to the schema of `0020`. Each push to `main` tested one step only.
- The runbook section "Upgrade" names 0.7.1 as its start release (ADR-0197). The steps for 0.7.1 apply only to the upgrade to 0.8.0.
- The runbook of tag `v0.8.0` does not hold the later text corrections of the section "Check the live S7 machines for a PLC connection record".
- That section at `v0.8.0` still holds the old steps 1 to 5 with a query of `plc_connection`. It tells the operator of 0.7.1 to skip them and to do the steps for 0.7.1.

## Decision drivers

- The operator gets one supported start release of the upgrade to 0.9.0.
- The upgrade has no manual step beyond the standing steps of the runbook section "Upgrade".
- A rollback never runs an image that misreads a stored value.
- No code or migration changes. The change `release-rollback-count` adds tests of the runbook text and of the rollback counts. Each migration file keeps its text.

## Considered options

### Option A: Upgrade only from 0.8.0

- Pros: the runbook of 0.9.0 holds one path. Migration `0013` already ran on each database of 0.8.0. The steps for 0.7.1 stay in the runbook of tag `v0.8.0`.
- Cons: an installation of 0.7.1 does two upgrades.

### Option B: Upgrade from 0.8.0 and also from 0.7.1

- Pros: an installation of 0.7.1 does one upgrade.
- Cons: the runbook of 0.9.0 keeps the steps of ADR-0197 and adds the migrations `0011` to `0020` in one run. No CI run tests that jump. A rollback to 0.7.1 then needs its own rules.

## Decision

The project uses **Option A**. The owner decided the items below on 2026-11-30. They are the rules.

- (a) Release 0.8.0 is the only supported start release of the upgrade to 0.9.0. An older installation first upgrades to 0.8.0.
  - An installation of 0.7.1 upgrades to 0.8.0 under ADR-0197. It uses the directory `deploy/` and the runbook of tag `v0.8.0` for that upgrade.
  - An installation before 0.7.1 first upgrades to 0.7.1 (ADR-0197 (a)).
- (b) The runbook sections "Upgrade" and "Rollback" of 0.9.0 hold no steps for 0.7.1. The runbook section "Check the live S7 machines for a PLC connection record" stays as the reference of ADR-0197. It does not apply to the upgrade to 0.9.0.
- (c) The migrations `0017` to `0020` follow the expand pattern as one release. The Context gives the facts of each file. The release notes say so.
- (d) The upgrade has no manual superuser step beyond the guard step of the runbook section "Upgrade", steps 13 to 17. That step runs in every upgrade (`reliability.md` §7.10 step 3, commands 4 and 5).
  - The guard function does not change, so its hash equals the value of 0.8.0.
  - The release notes name steps 13 to 17 as the "manual superuser step" (ADR-0097 (h3)).
- (e) The upgrade adds no Compose variable, no secret file, no database role, no role attribute, and no port.
  - The secret files `backup_manifest_key` and `plc_credential_key` exist since 0.8.0. Their text blocks of the runbook section "Upgrade" therefore create no file.
  - The probe of the previous image prints `check` for `recipe-pgtools:0.8.0`. No step of the upgrade from 0.8.0 adds `compose.previous.yaml`.
- (f) The Caddy route `/adapter/*` is HTTPS-only, like `/export/*` (ADR-0227 (c), (ce)). Only a site with an adapter must open its path.
  - The plant firewall permits TCP port 443 from the adapter host (`docs/ops/adapter-account.md`, section "Open TCP port 443").
  - The same section of `docs/ops/adapter-account.md` covers a plant device in front of Caddy. It links to the runbook section "A plant device in front of Caddy".
  - A site without an adapter changes no firewall rule and no device.
- (g) A rollback from 0.9.0 to 0.8.0 uses the runbook path "Roll back on the newer schema", as `reliability.md` §7.10 step 6 says.
  - Only `app` gets the image of 0.8.0. The other services keep the new image (ADR-0083 (c)).
  - The path starts that `app` on the newer schema only when three counts are 0:
    1. The count of the `Utf8` machines (ADR-0202 (q3)).
    2. The count of the audit entries `MachineStringEncodingSet` (ADR-0202 (q3)).
    3. The count of the audit entries of the seven load actions of ADR-0227 (ADR-0227 (bq)).
- (h) The runbook query of "Roll back on the newer schema" keeps its two counts. The runbook links to the count of the load actions in `docs/ops/adapter-account.md`, section "Roll back the code". The project does not merge the two queries.
- (i) The third count applies at each site, also at a site without an adapter. This count is a safety check.
  - `RequestRecipeLoad` refuses a request with `E-LNK-001` when the machine has no fresh link state in `ready_for_changeover`. Only a status report of an adapter on `/adapter/v1/` writes that state.
  - An entry can remain from an earlier or a test adapter run, or from an adapter that the site no longer uses.
  - Before the counts, the operator stops every adapter and deletes the container of `app`. The delete of `app` applies at each site.
- (j) When a count is not 0, the operator rolls forward or restores the `_premigrate` set (ADR-0083, ADR-0202 (q4)). The runbook path "Roll back with the _premigrate set" gives the restore.
  - The restore loses every write since the `_premigrate` dump. This includes the rows of `load_request` and `machine_link_state`.
  - This item amends ADR-0227 (bq). There, a count above 0 permits only the roll forward.
- (k) The release check of this ADR is one run of `.github/workflows/ci.yml` by `workflow_dispatch` with `upgrade_from=v0.8.0`. It runs before the tag `v0.9.0`. Its job "Upgrade an older volume" upgrades a volume of 0.8.0 to the release commit.
- (l) `reliability.md` §7.10 does not change. It names no release. Its step 6 gives both paths: the previous `app` on the newer schema and the `_premigrate` restore.
  - Step 6 names the restore for a migration that did not follow the expand pattern. It does not exclude the restore in other cases.
  - This release reads step 6 so: when a count of item (g) is not 0, item (j) applies. The operator rolls forward or restores the `_premigrate` set.
- (m) ADR-0197 gets only a note "Amended by ADR-0229" on its Status line. Its runbook steps for 0.7.1 apply with the runbook of tag `v0.8.0`. ADR-0227 gets the same note for item (j).

## Consequences

### Positive

- The upgrade to 0.9.0 has one start release and one runbook path.
- The upgrade needs no new secret, no new variable, and no `compose.previous.yaml`.
- A rollback to 0.8.0 keeps every write when the three counts are 0.
- No code or migration changes. The change `release-rollback-count` adds tests of the runbook text and of the rollback counts.

### Negative

- An installation of 0.7.1 does two upgrades, first to 0.8.0 and then to 0.9.0.
- For the first upgrade, the operator reads the runbook of tag `v0.8.0`. That runbook does not hold the later text corrections of the steps for 0.7.1.
- The operator runs two count queries in a rollback. The two queries stay in two documents.
- After a load request or a `Utf8` machine, a rollback to 0.8.0 loses every write since the `_premigrate` dump.

### Risks and mitigations

- Risk: an operator runs only the two counts of the runbook query and starts 0.8.0 with load entries. Then 0.8.0 reads these entries as corrupt. Mitigation: the rollback steps of the runbook require all three counts and link to the third query.
- Risk: no CI run upgraded a volume of 0.8.0 to the schema of `0020` in one run. Mitigation: the release check of item (k) runs before the tag.
- Risk: after a rollback, the trigger of `0019` refuses a member insert of 0.8.0. Mitigation: 0.8.0 inserts the members in the transaction of the struct, without a savepoint (ADR-0212 (e)).
- Risk: the new `Caddyfile` replaces the trusted-proxy entries of the site. Mitigation: step 7 of the runbook section "Upgrade" writes the entries again. The runbook section "Known gaps" keeps this limit open.

## Related

- ADR-0059 (readiness on a newer schema), ADR-0083 (forward fix or `_premigrate` restore), ADR-0097 (guard step)
- ADR-0174 (tag check of the previous image), ADR-0197 (upgrade path from 0.7.1)
- ADR-0202 (STRING encoding, rollback counts), ADR-0212 (member trigger), ADR-0227 (adapter link, rollback count)
- `reliability.md` §7.10
- `docs/ops/runbook.md`, sections "Upgrade" and "Rollback"
- `docs/ops/adapter-account.md`, sections "Open TCP port 443" and "Roll back the code"
- `overview.md` §7: R31, R34
