# SQL rules

Source: `docs/architecture/data-model.md` §1, §4 to §6, §8 and `reliability.md` §5, §6. Load the skill `postgresql-table-design` before you write DDL.

## Conventions (data-model §1)

- Identifiers are `snake_case`. No quoted identifiers.
- An entity table has `id UUID PRIMARY KEY DEFAULT gen_random_uuid()`. A log table has `BIGINT GENERATED ALWAYS AS IDENTITY`.
- Time columns are `TIMESTAMPTZ`. All rows of one transaction share the value of `now()`.
- A string column is `TEXT` with a `CHECK` on its length or pattern. No `VARCHAR(n)`.
- An enumerated column is `TEXT` with `CHECK (... IN (...))`. No `CREATE TYPE ... AS ENUM`.
- Every foreign key has an index that covers it (ADR-0243 (d)). Only a valid index without a predicate and without an expression counts. A primary key and a unique constraint count.
  - Layout 1: the first key columns of the index are the columns of the foreign key, in any order.
  - Layout 2: the first key column of the index is a column of the foreign key. Its referenced column alone is a unique key of the parent.
  - A composite foreign key that one of the two layouts covers needs no index on each of its columns. Examples are `plc_connection.plc_platform` and `unit.parent_path`.
- Soft delete uses a nullable `deleted_at` or `archived_at` column (ADR-0021).
- Every function sets `search_path = pg_catalog, public, pg_temp`. A `SECURITY DEFINER` function also schema-qualifies every table, function, operator, and type name. A type keyword such as `BIGINT` needs no schema (ADR-0098). The one exception is the event-trigger function `audit_guard.audit_objects_dropped()`, which the superuser owns and which sets `search_path = pg_catalog, pg_temp` (data-model §5.1, [ADR-0167](../../docs/adr/0167-search-path-of-the-audit-guard.md)).
- §1.1 lists the tables that are exceptions. §1.2 maps Rust names to SQL names. §1.3 gives the text limits.
- A trigger error message starts with its code from `reliability.md` §1.2. §4.11 maps each trigger code to its function.

## Migrations (reliability §5, data-model §8)

- A migration is `migrations/NNNN_description.sql`, applied by `sqlx::migrate!` as `recipe_migrator`.
- Migrations are forward-only. There is no down file. A rollback is a new forward migration or a restore.
- Never edit a migration that shipped. `sqlx` stops on a changed checksum.
- No migration rewrites a table or scans it under an exclusive lock. CI rejects such a migration.
- `CREATE INDEX CONCURRENTLY` goes in a file that starts with `-- no-transaction` and holds that one statement.
- A breaking change uses expand and contract across three releases.
- Each seed row keeps one UUID forever and uses `ON CONFLICT DO NOTHING`.
- A generated column or a column default calls only built-in functions of `pg_catalog`. The review checks this rule (ADR-0084 (d)).

## Roles and grants (data-model §5)

- A production cluster gets its roles only from `deploy/db/initdb/01-roles.sh` on an empty volume, or from the checked globals file of a backup set in `restore-volume` (ADR-0103). A migration never creates a role.
- A new role statement in `01-roles.sh` needs a form of the role grammar in `deploy/pgtools/lib/globals-grammar.sh` (ADR-0095).
- Each change of a role attribute or a role membership in `01-roles.sh` ships with an idempotent forward step for existing clusters (ADR-0103 (m)).
- `recipe_app` gets column-level `UPDATE` grants. Identifier columns, structure columns, and `row_version` get none.
- `recipe_app` deletes only rows that are not business history. Soft delete covers the rest.
- A row lock (`FOR UPDATE`, `FOR NO KEY UPDATE`, `FOR SHARE`, `FOR KEY SHARE`) needs an `UPDATE` grant on a column of the table.
- `recipe_app` cannot row-lock a table without that grant. `plc_type` therefore uses the class-2 advisory lock (ADR-0015, §1.4).
- `audit_log` and `security_event` are append-only for `recipe_app`. §5.2 names the two exceptions.
- Only a migration file runs `SET ROLE audit_owner`, and the same file runs `RESET ROLE`.
- A new grant goes into `crates/recipe-db/tests/grants.expected` in the same change.

## Locks and transactions (data-model §1.4, §6)

- One transaction per command, after `READ ONLY` pre-reads that take no lock (ADR-0168, ADR-0213 (a)), except `Login` and `ChangeOwnPassword` (T1 and T2, ADR-0035 (b)). The Basic check of the export routes and of the routes under `/adapter/v1/` also uses T1 and T2 (ADR-0109 (m), ADR-0227). Lock order: `machine` → `recipe` → `recipe_version` → `unit` → children. The child rows of the machine, `machine_link_state` and `load_request`, lock in that order (ADR-0227, `data-model.md` §6).
- A command takes only the locks that it needs, always in this order.
- An identity command locks in the order class-4 lock → `app_user` → `session` → `audit_chain_head`. Only `SetUserRole` and `DeactivateUser` take the class-4 lock (ADR-0096 (e)).
- A draft command locks `recipe_version` `FOR UPDATE`, requires a live draft, and compares `row_version`.
- Then the draft command runs the touch statement and writes `draft_editor`. Separation of duties (I16) reads `draft_editor`.
- The audit insert runs in the transaction of the command. §10 gives the state rule and the `aggregate_type` of each entity.
- A statement that locks several rows of one table orders them by `id`. `app_user` rows get `FOR NO KEY UPDATE`.
- Advisory locks use `pg_advisory_xact_lock(class, key)`. Class 1 is `Login` T1. Class 2 is the class of derived types. No code takes class 3. Class 4 with the key 0 is the guard lock of the last Administrator (ADR-0096).
- A command takes its class-2 locks in the ascending order of their key values (`hashtext`), each value once (ADR-0144). It takes them before its first `plc_type` insert.
- Only the `sqlx` migrator uses the one-key form `pg_advisory_lock(bigint)`.
- Isolation is `READ COMMITTED` with no retry. Only `create-admin` runs `SERIALIZABLE` and runs once more on `40001` (ADR-0035 (h), ADR-0096).
- A query reads in `READ COMMITTED READ ONLY`. A draft query of ADR-0042 and the preview and diff queries of ADR-0050 read in `REPEATABLE READ READ ONLY`. A query never retries.

## Tests (reliability §6)

- Every trigger has a positive test and a negative test. The negative test asserts the SQLSTATE and the trigger code.
- Every `CHECK`, `UNIQUE`, foreign key, and partial index has a test that violates it.
- Every operation of `data-model.md` §6 has a test that fails midway and finds no partial write.
- The grant test compares `role_table_grants`, `role_column_grants`, and `role_routine_grants` with `grants.expected` (ADR-0069 (q)).
