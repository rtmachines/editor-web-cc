# ADR-0233: Drop of an invalid or unrecorded leftover concurrent index

Status: Proposed. Amends ADR-0031 (the migrator drops an invalid leftover index, or a valid one with no success row, before a concurrent index file)
Date: 2026-11-30
Deciders: project owner

## Context

The change `plc-comm-driver` adds the unique index `parameter_plc_symbol_ci_unique` on `(recipe_version_id, lower(plc_symbol)) WHERE plc_symbol IS NOT NULL` (ADR-0231).

- `parameter` can be a large table. The file `0023_parameter_plc_symbol_unique.sql` therefore builds the index with `CREATE UNIQUE INDEX CONCURRENTLY`.
- The file starts with `-- no-transaction` and holds that one statement (`reliability.md` §5, `data-model.md` §8). It is the first `-- no-transaction` file of `migrations/`.
- The migrator sets a session `lock_timeout` and retries an attempt that fails on `55P03` (`reliability.md` §5, §7.11).

The facts of `sqlx` 0.8.6 and PostgreSQL:

1. `sqlx` reads `-- no-transaction` at the start of a file. For such a file, `PgConnection::apply` runs the text of the file outside a transaction.
2. Then `apply` inserts the row of the version into `_sqlx_migrations` in a separate statement. A failed file therefore leaves no row, and the next attempt runs the file again.
3. `Migrator::run` takes the session advisory lock of `sqlx` with `Migrate::lock` first. It releases the lock with `Migrate::unlock` only after the last file. A failed file returns before the release.
4. `crates/recipe-db/src/migrator.rs` opens a new connection for each attempt and closes it at the end. The close releases the advisory lock of a failed attempt.
5. `CREATE INDEX CONCURRENTLY` writes the catalog row of the index first and builds the index after it. A lock timeout `55P03` in a wait of the build leaves an INVALID index.
6. The next attempt runs the same statement again. It stops on `42P07`, because an index of that name exists. Each later attempt stops in the same way.
7. An attempt can also stop after the build and before the insert into `_sqlx_migrations`. Then the index is VALID, but no row records the file. The next attempt also stops on `42P07`.

Without a repair, the operator must drop the index by hand before the migrator can pass. The owner decided that the index repairs itself (owner decision 13 of the change `plc-comm-driver`).

## Decision drivers

- A failed attempt of the migrator must not need a manual step before the next attempt.
- Each migration file follows `.claude/rules/sql.md`. A `-- no-transaction` file holds one statement only.
- No shipped migration changes. `sqlx` stops on a changed checksum.
- Two migrators never run at the same time (`reliability.md` §5). A repair must never drop the build of another migrator.
- Only the `sqlx` migrator uses the one-key form `pg_advisory_lock(bigint)` (`data-model.md` §1.4).
- `migrate.lock_timeout`, `migrate.retries`, and `migrate.retry_pause` stay as they are (`reliability.md` §7.11).

## Considered options

### Option A: A repair step in the migrator under the lock of `sqlx`

- Pros: each attempt starts from a clean state. The file `0023` keeps one statement. The step uses the lock of `sqlx` through its own API.
- Cons: the migrator holds a list of index names. A test must keep that list equal to the `-- no-transaction` files.

### Option B: A second statement in the `-- no-transaction` file

The file runs `DROP INDEX CONCURRENTLY IF EXISTS` before `CREATE UNIQUE INDEX CONCURRENTLY`.

- Pros: the repair is in SQL next to the build.
- Cons: `sqlx` sends the text of the file as one simple query. PostgreSQL runs the statements of a simple query with more than one statement in one implicit transaction block. `CREATE INDEX CONCURRENTLY` and `DROP INDEX CONCURRENTLY` refuse such a block.
- Cons: the file breaks the rule of one statement in a `-- no-transaction` file (`reliability.md` §5).

### Option C: Two migration files

One `-- no-transaction` file drops the index. The next `-- no-transaction` file builds it.

- Pros: each file holds one statement.
- Cons: `sqlx` records the drop file after its first success and never runs it again. A failed build then leaves an INVALID index, and each later attempt stops on `42P07`. The problem stays.

### Option D: `CREATE UNIQUE INDEX CONCURRENTLY IF NOT EXISTS`

- Pros: one statement and no Rust code.
- Cons: with an INVALID index of an earlier attempt, the statement does nothing and succeeds. `sqlx` then records the file as applied.
- Cons: the INVALID index stays. The planner does not use it, and it may not hold every row. The database then does not hold the rule of I29 for every row. No later attempt builds the index again.

## Decision

The project uses **Option A**. The owner accepted it on 2026-11-30 (owner decision 15 of the change `plc-comm-driver`). The file `0023` does not change.

- (a) `crates/recipe-db/src/migrator.rs` holds the list `CONCURRENT_INDEXES` of pairs of a migration version and an index name. Its one entry is `(23, "parameter_plc_symbol_ci_unique")`.
- (b) Each attempt of the migrator runs the repair step on its connection, after it sets `lock_timeout` and before `Migrator::run`.
- (c) First, the step takes the advisory lock of `sqlx` with `Migrate::lock`. The step does not call `pg_advisory_lock` itself.
- (d) Under that lock, the step reads each listed index in schema `public`. When the index does not exist, the step does nothing more for it.
- (e) The step drops an existing index in two cases:
  1. `pg_index.indisvalid` of the index is false.
  2. `_sqlx_migrations` has no row of its version with `success` true.
- (f) The step reads `_sqlx_migrations` only when the index exists. On an empty database, the table does not exist before `Migrator::run` creates it, and no listed index exists either.
- (g) The second case of item (e) covers a stop after the build and before the insert of `sqlx`. The owner saw the drop of such a VALID index and kept it (owner decision 17).
- (h) The step drops with `DROP INDEX CONCURRENTLY IF EXISTS public.<name>`. The statement runs outside a transaction and does not block reads or writes of `parameter`.
- (i) Then `Migrator::run` takes the same advisory lock again. A session advisory lock of PostgreSQL stacks, so no other migrator can run between the repair and the migration.
- (j) `Migrator::run` releases one level of the lock after a successful run. The close of the connection at the end of the attempt releases the rest.
- (k) A `55P03` of the repair step is a failure of the attempt. The retry loop of the migrator handles it as a `55P03` of a migration, with the same `migrate.retries` and `migrate.retry_pause`.
- (l) A test compares `CONCURRENT_INDEXES` with the `-- no-transaction` files of `migrations/`. Each such file creates exactly one listed index of its version, and each listed index has its file.
- (m) A later `-- no-transaction` file that builds an index adds its pair to `CONCURRENT_INDEXES` in the same change.
- (n) `deploy/ci/migration_rewrite.py` reads only `migrations/*.sql`. The step is Rust code, so the script does not change.
- (o) `reliability.md` §5 states the repair step next to the rule on `-- no-transaction` files.
- (p) This ADR amends ADR-0031. The migrator of ADR-0031 runs the repair step before each attempt.

## Consequences

### Positive

- A lock timeout in the build of the index needs no manual step. The next attempt drops the INVALID index and builds it again.
- A stop between the build and the insert of `sqlx` needs no manual step either.
- A build can also fail for another cause, for example `23505`. That failure gets no retry. After the operator removes the cause, the next run of the migrator drops the INVALID index and builds it again.
- The file `0023` keeps one statement, and no shipped migration changes.
- The advisory lock keeps one migrator at a time. No migrator drops the build of another migrator.

### Negative

- The migrator holds a list of index names next to the migration files. The test of item (l) keeps the two equal.
- Each attempt takes the advisory lock twice and reads the catalog once for each listed index.

### Risks and mitigations

- Risk: the step drops a VALID index whose file has no row. The next statement then builds the index again, which can take time on a large table. Mitigation: only a stop between the build and the insert of `sqlx` causes this, and that gap is short.
- Risk: `DROP INDEX CONCURRENTLY` waits for transactions that use the table. Mitigation: the session `lock_timeout` ends the wait with `55P03`, and the retry loop starts the attempt again.
- Risk: a later version of `sqlx` changes the order of the run and the insert. Mitigation: the storage tests of `crates/recipe-db/tests/storage/migrate.rs` run a retry after a failed build and an attempt without the row of the version. An update of `sqlx` must pass them.

## Related

- `reliability.md` §5 and §7.11
- `data-model.md` §1.4 and §8
- ADR-0020 (deployment and migrations)
- ADR-0031 (configuration of the migrator)
- ADR-0231 (PLC symbol of a parameter and its unique index)
- `.claude/rules/sql.md`
