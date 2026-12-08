# Data Model

Status: Accepted (design stage, revised after review 2026-10-12)
Source of requirements: `general-draft.txt`
Related: `domain-model.md`, `overview.md`, `reliability.md`, `api.md`, ADR-0005 to ADR-0022

This document defines the PostgreSQL 16 schema. SQL names come from this document. Rust names come from `domain-model.md`. Section 1.2 maps one to the other.

## 1. Conventions

### 1.1 Rules

- Identifiers are `snake_case`. No quoted identifiers.
- Entity tables use `id UUID PRIMARY KEY DEFAULT gen_random_uuid()`. The domain uses UUID identity types.
- Log tables (`audit_log`, `security_event`, `login_attempt`) use `BIGINT GENERATED ALWAYS AS IDENTITY`. Gaps in the sequence are normal.
- Time columns are `TIMESTAMPTZ`. `now()` is the transaction start time. All rows of one transaction get the same timestamp.
- Strings are `TEXT` with a `CHECK` on length or pattern. No `VARCHAR(n)`.
- Enumerated values are `TEXT` with a `CHECK (... IN (...))`. No `CREATE TYPE ... AS ENUM`.
- Every foreign key has an index that covers it (ADR-0243 (d)). Only a valid index without a predicate and without an expression counts. A primary key and a unique constraint count.
  - Layout 1: the first key columns of the index are the columns of the foreign key, in any order.
  - Layout 2: the first key column of the index is a column of the foreign key. Its referenced column alone is a unique key of the parent.
  - A composite foreign key that one of the two layouts covers needs no index on each of its columns. Examples are `plc_connection.plc_platform` and `unit.parent_path`.
- Entity tables have `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`. Tables that the application updates in place also have `updated_at`, set by trigger.
- Soft delete uses a nullable `deleted_at` or `archived_at` column (ADR-0021).
- Every function sets `search_path = pg_catalog, public, pg_temp`. A `SECURITY DEFINER` function also schema-qualifies every table, function, operator, and type name. A type keyword of the SQL standard, such as `BIGINT` or `INTERVAL`, needs no schema (ADR-0022, ADR-0098). The one exception is the event-trigger function `audit_guard.audit_objects_dropped()`, which the superuser owns and which sets `search_path = pg_catalog, pg_temp` (section 5.1, [ADR-0167](../adr/0167-search-path-of-the-audit-guard.md)).
- Isolation is `READ COMMITTED`. Commands lock rows in one order: `machine` → `recipe` → `recipe_version` → `unit` → children. Section 6 gives the sequence per command.
- Expected scale is Assumption A19. Size budgets are Assumption A26. No table is partitioned.
- The schema is `public`. Roles are in section 5.

Allowed `plc_platform` values: `CodesysIec`, `TwinCat3`, `S7_1200`, `S7_1500`, `S7_300`.

Exceptions to the rules above:

| Table | Exception | Reason |
|---|---|---|
| `security_event`, `audit_log` | `occurred_at` instead of `created_at`. No `updated_at`, although an aggregated `security_event` row gets a new `count` | Append-only event rows. The only update is `security_event.count` (section 3.8). The trigger of section 5.4 allows only `count + 1` |
| `login_attempt` | `attempted_at` instead of `created_at`. No `updated_at`, although `Login` T2 updates the row | Counter row. The only update sets `succeeded` once (section 6) |
| `session` | `id` is the SHA-256 of the cookie token, not a UUID. No `updated_at`, although the application updates the row | The raw token never reaches the database. `last_seen_at` records the last request |
| `parameter` | No `updated_at`, although draft commands update the row | Every draft command sets `recipe_version.updated_at` through the touch statement (section 6). The version row records the last change |
| `parameter_limit`, `parameter_translation` | Composite primary key, no `id`. No `updated_at`, although `ReplaceLimits` and `UpsertTranslation` change the rows | Child rows of one parameter. The touch statement of section 6 records the last change on the version row |
| `plc_type` | `created_at` cannot be set by `recipe_app` (column-level INSERT grant) | Trigger 4.6 uses `created_at = now()` to detect the creating transaction |
| `audit_chain_head` | One row with the key `singleton BOOLEAN`. No `id`, no `created_at` | The row holds the end of the audit hash chain (4.9) |
| `plc_type_member` | Composite primary key `(struct_type_id, ordinal)`. No `id`. No `updated_at`, and `recipe_app` has no `UPDATE` grant | Child rows of one struct type. `recipe_app` inserts and reads the rows, and never changes them (section 5.2) |
| `draft_editor` | Composite primary key `(recipe_version_id, user_id)`. No `id`. `first_edit_at` instead of `created_at`. No `updated_at` | Set of users who changed one draft. The row records the first edit only (section 3.11) |
| `machine_link_state` | Primary key `machine_id`. No `id`, no `created_at`, and no `updated_at`. `received_at` serves as `updated_at`, and no trigger sets it | One state row per machine. Each applied status report replaces the row and writes `received_at` (section 3.19, ADR-0227) |
| `load_request` | `id` has no default | The load form gives the `load_request_id`, and `RequestRecipeLoad` inserts it as the primary key. A retry of a lost answer thus finds the stored request (section 3.20, ADR-0227) |

### 1.2 Name mapping (Rust ↔ SQL)

| Rust (`domain-model.md`) | SQL (this document) |
|---|---|
| `Machine.code` | `machine.code` |
| `Unit.parent: Option<UnitId>` | derived from `unit.parent_path` (no `parent_id` column) |
| `PlcType.supersedes` | `plc_type.supersedes_type_id` |
| `PlcType.element_type` | `plc_type.element_type_id` |
| `PlcType.dimensions[i].lower / upper` | `plc_type.dim_lower[i] / dim_upper[i]` |
| `PlcType.leaf_class` (`Numeric`, `String`, `Bool`, `Char`, `Duration`, `Instant`) | `plc_type.leaf_class` (`numeric`, `string`, `bool`, `char`, `duration`, `instant`) |
| `TypeMember.type_id` | `plc_type_member.member_type_id` |
| `Parameter.key` | `parameter.parameter_key` |
| `Parameter.plc_type` | `parameter.plc_type_id` |
| `Parameter.unit` | `parameter.unit_id` |
| `RecipeVersion.number` | `recipe_version.number` |
| `RecipeVersion.content_sha256` | `recipe_version.content_sha256` |
| `AuditEntry.actor` | `audit_log.actor_user_id` |
| `AuditEntry.before / after` | `audit_log.before_state / after_state` |
| `AuditEntry.aggregate_type / aggregate_id` | `audit_log.aggregate_type / aggregate_id` |
| `AuditEntry.chain_seq` | `audit_log.chain_seq` |
| `User.login` | `app_user.login` |
| `User.role` (`Administrator`, `ProcessEngineer`, `Operator`, `ExportClient`) | `app_user.role` (`administrator`, `process_engineer`, `operator`, `export_client`) |
| `VersionStatus` (`Draft`, `Approved`, `Retired`) | `recipe_version.status` (`draft`, `approved`, `retired`) |
| `SecurityEventKind` variants | `security_event.kind` values in snake_case |
| `u32` fields: `RecipeVersion.number`, `PlcType.revision`, `PlcType.size_bytes`, `Parameter.ordinal` | `INTEGER` (`i32`). The adapter converts with `i32::try_from` and `u32::try_from` and returns an error for a value outside the `INTEGER` range. It never uses `as` |
| `u16` fields: `PlcType.string_length`, `ProcessLimit.max_length` | `SMALLINT` (`i16`). The adapter converts with `i16::try_from` and `u16::try_from` and returns an error for a value outside the `SMALLINT` range. It never uses `as` |
| `Machine.db_number: Option<DataBlockNumber>` | `machine.db_number` as `INTEGER`, because 65 535 is outside the `SMALLINT` range. `plc_connection.db_number` holds a copy (3.18). The adapter converts with `try_from` and never uses `as` |
| `Machine.string_encoding` (`StringEncoding`: `Latin1`, `Utf8`) | `machine.string_encoding` (`Latin1`, `Utf8`), with the same spelling as `machine.plc_platform` (ADR-0202) |
| `Rack`, `Slot`, `TcpPort` of `PlcConnection` | `plc_connection.rack` and `slot` as `SMALLINT`. `plc_connection.port` as `INTEGER`, because 65 535 is outside the `SMALLINT` range. The adapter converts with `try_from` and never uses `as` |
| `PlcConnection::Endpoint.mode` (`CommMode`) | `plc_connection.comm_mode` (`Ads`, `OpcUa`, `CodesysV3`, `ModbusTcp`, `RestApi`). The mode `S7Comm` has no value. A row of an S7 platform with `comm_mode IS NULL` means `S7Comm` (ADR-0230 (c)) |
| `PlcConnection::S7Comm { host, rack, slot }` | The row of an S7 platform with `comm_mode IS NULL`. The columns are `host`, `rack`, and `slot` (ADR-0230 (d)) |
| `PlcConnection::Endpoint { host, port, address, mode, login }` | The row with a non-null `comm_mode`: the columns `host`, `port`, `address`, `comm_mode`, and `login`. `Endpoint` never holds `S7Comm` (ADR-0230 (d)) |
| `Parameter.plc_symbol: Option<PlcSymbol>` | `parameter.plc_symbol` as `TEXT NULL`. `NULL` means no symbol (ADR-0231) |
| `SealedSecret` of the PLC password | `plc_connection.password_sealed` |
| `MachineState` variants | `machine_link_state.state` values in snake_case (`ready_for_changeover`, `running`, `stopped`, `fault`). The effective link state `no_link` has no stored value (section 3.19) |
| `AdapterRunId` | `machine_link_state.run_id` |
| `ReportSeq` | `machine_link_state.seq` as `BIGINT` (`i64`). The range 0 to `i64::MAX` fits the column |
| Loaded recipe of a status report (`ReferenceNumber`, version number, `Sha256`) | `machine_link_state.loaded_reference`, `loaded_version` as `INTEGER`, and `loaded_sha256`. All three are `NULL` when the adapter does not know the loaded recipe. The version number follows the `u32` row above |
| `LoadRequestId` | `load_request.id` |
| `LoadRequestState` variants | `load_request.state` values in snake_case. Only queries and use cases compute the effective states. No write stores `unknown` (section 3.20) |
| `LoadFailureReason` variants | `load_request.reason` and `load_request.received_reason` values in snake_case. Only `reason` permits `hash_mismatch` |
| `WrittenExtent` variants | `load_request.written` and `load_request.received_written` (`none`, `partial`, `all`, `unknown`) |
| `VendorCode` (`u32`) | `load_request.vendor_code` as `BIGINT` (`i64`), because 4 294 967 295 is outside the `INTEGER` range. The adapter converts with `try_from` and never uses `as` |

### 1.3 Text limits

| Column | Limit |
|---|---|
| `machine.name`, `unit.name`, `recipe.name`, `parameter.name_en`, `parameter_translation.name` | 1 to 200 characters |
| `parameter.description_en`, `parameter_translation.description`, `recipe_version.change_note` | `description_en` and `change_note`: 1 to 4 000. `parameter_translation.description`: 0 to 4 000 |
| `parameter.tag` | 1 to 64, pattern `^[A-Z][A-Z0-9_]{0,63}$` |
| `parameter.plc_symbol` | 1 to 255 characters of printable ASCII (0x20 to 0x7E). The first and the last character are not a space. `NULL` means no symbol (ADR-0231) |
| `app_user.login`, `login_attempt.login` | 3 to 64 for a valid login. `login_attempt.login` accepts 1 to 64 characters. The value object `TypedLogin` refuses a control character. The database checks only the length of `login_attempt.login` (ADR-0168) |
| `parameter.value` | `pg_column_size` at most 1 048 576 bytes |
| `security_event.user_agent` | at most 256 characters (`http.user_agent_max`, `reliability.md` 7.11) |
| `plc_connection.host` | 1 to 253 characters. An IPv4 address or an RFC 1123 host name (ADR-0154 (f), section 3.18) |
| `plc_connection.address` | 1 to 200 characters. The value object also refuses a control character |
| `plc_connection.login` | 1 to 64 characters. The value object also refuses a control character |
| `plc_connection.password_sealed` | `BYTEA` with no text limit. The password has 1 to 128 characters before `CredentialCipher::seal` (`domain-model.md` 2) |
| `audit_log.session_ref` | 16 hex characters (`log.session_ref_length`, `reliability.md` 7.11) |

### 1.4 Advisory locks

Every advisory lock of the application uses the two-key form `pg_advisory_xact_lock(class, key)`. The class keeps the key spaces apart.

| Class | Use | Key |
|---|---|---|
| 1 | `Login` T1 (section 6) | `hashtext($login)` of the normalized login |
| 2 | `DefineUdt` and the other callers of `EnsureDerivedType` (`domain-model.md` 5.1) | `hashtext(machine_id::text \|\| ':' \|\| name)`. `name` is the struct name, `STRING`, `WSTRING`, or `ARRAY` |
| 3 | Reserved for the audit head. No code takes it now | - |
| 4 | `SetUserRole` and `DeactivateUser` (section 6), the guard lock of the last Administrator (ADR-0096) | `0` |

Order of the class-2 keys. A command that can insert `plc_type` rows first parses every `TypeExpr` that it carries. `RebindTypeRevision` computes the new array type of every moved parameter instead.

The command collects the key texts that the resolution needs and keeps each text once. The adapter computes the key value of each text in one statement, keeps each value once, and sorts the values in ascending order. Then it takes one lock for each value in that order, before the first `plc_type` insert (ADR-0144).

Two commands therefore never take two class-2 keys in opposite orders. Two texts with one key value take one lock. The commands are `DefineUdt`, `AddParameter`, `UpdateParameterDefinition`, and `RebindTypeRevision` (section 6).

The one-key form `pg_advisory_lock(bigint)` is a different key space. Only the `sqlx` migrator uses it (`reliability.md` 5).

## 2. Entity relationship diagram

```mermaid
erDiagram
    machine ||--|{ unit : "has"
    unit |o--o{ unit : "parent of (parent_path)"
    machine |o--o{ plc_type : "owns UDT, array, STRING(n)"
    plc_type ||--o{ plc_type_member : "has member"
    plc_type |o--o{ plc_type_member : "member type"
    plc_type |o--o{ plc_type : "element type / supersedes"
    machine ||--o{ recipe : "has"
    recipe ||--|{ recipe_version : "has"
    recipe_version |o--o{ recipe_version : "based on"
    recipe_version ||--o{ parameter : "snapshot of"
    recipe_version ||--o{ draft_editor : "edited by"
    unit ||--o{ parameter : "attached to"
    plc_type ||--o{ parameter : "typed by"
    parameter ||--o{ parameter_limit : "has"
    parameter ||--o{ parameter_translation : "has"
    app_user ||--o{ recipe : "created_by"
    app_user ||--o{ recipe_version : "created_by / approved_by"
    app_user ||--o{ draft_editor : "user"
    app_user |o--o{ audit_log : "actor (nullable)"
    app_user ||--o{ session : "owns"
    app_user |o--o{ security_event : "user (nullable)"
    app_user |o--o{ app_setting : "updated_by (nullable)"
    machine ||--o| plc_connection : "connection settings"
    machine ||--o| machine_link_state : "link state"
    app_user ||--o{ machine_link_state : "reported_by"
    machine ||--o{ load_request : "has"
    recipe_version ||--o{ load_request : "version to load"
    app_user ||--o{ load_request : "requested_by"
    app_user |o--o{ load_request : "claimed_by / released_by (nullable)"

    machine {
        uuid id PK
        text code "unique among live machines"
        text name
        text plc_platform
        timestamptz archived_at
    }
    unit {
        uuid id PK
        uuid machine_id FK
        text path
        text parent_path "generated, FK"
        smallint depth "generated"
        text name
        timestamptz archived_at
    }
    plc_type {
        uuid id PK
        text kind
        text name "NULL for array"
        text[] platforms
        integer size_bytes
        smallint string_length
        text leaf_class "primitives only"
        uuid element_type_id FK
        integer[] dim_lower
        integer[] dim_upper
        uuid machine_id FK
        integer revision
        uuid supersedes_type_id FK
    }
    plc_type_member {
        uuid struct_type_id PK, FK
        smallint ordinal PK
        text member_name
        uuid member_type_id FK
    }
    app_user {
        uuid id PK
        text login UK
        text password_hash
        text role
        boolean is_active
        bigint session_epoch
        boolean must_change_password
    }
    session {
        text id PK "sha256 of token"
        uuid user_id FK
        bigint epoch
        text csrf_token
        timestamptz last_seen_at
        timestamptz expires_at
    }
    login_attempt {
        bigint id PK
        text login
        inet client_ip
        timestamptz attempted_at
        boolean succeeded
    }
    security_event {
        bigint id PK
        text kind
        bytea login_hmac
        uuid user_id FK
        inet client_ip
        uuid request_id
        integer count
    }
    recipe {
        uuid id PK
        uuid machine_id FK
        text plc_platform
        text reference_number UK
        text name
        uuid created_by FK
        timestamptz deleted_at
    }
    recipe_version {
        uuid id PK
        uuid recipe_id FK
        text plc_platform
        integer number
        text status
        bigint row_version
        uuid based_on_version_id FK
        text change_note
        text content_sha256
        uuid created_by FK
        uuid approved_by FK
    }
    draft_editor {
        uuid recipe_version_id PK, FK
        uuid user_id PK, FK
        timestamptz first_edit_at
    }
    parameter {
        uuid id PK
        uuid recipe_version_id FK
        text plc_platform
        uuid parameter_key
        uuid unit_id FK
        text tag
        text name_en
        text description_en
        uuid plc_type_id FK
        text s7_address
        jsonb value
        integer ordinal
    }
    parameter_limit {
        uuid parameter_id PK, FK
        uuid recipe_version_id FK
        text leaf_path PK
        numeric min_value
        numeric max_value
        smallint max_length
    }
    parameter_translation {
        uuid parameter_id PK, FK
        uuid recipe_version_id FK
        text lang PK
        text name
        text description
    }
    audit_log {
        bigint id PK
        bigint chain_seq UK
        timestamptz occurred_at
        uuid actor_user_id FK
        text action
        text entity_type
        uuid entity_id
        text aggregate_type
        uuid aggregate_id
        jsonb before_state
        jsonb after_state
        uuid request_id
        inet client_ip
        text session_ref
        bytea prev_hash
        bytea entry_hash
    }
    audit_chain_head {
        boolean singleton PK
        bigint last_seq
        bytea last_hash
    }
    app_setting {
        uuid id PK
        text key UK
        text value
        uuid updated_by FK
    }
    plc_connection {
        uuid id PK
        uuid machine_id FK "unique"
        text plc_platform
        text host
        smallint rack
        smallint slot
        integer db_number
        integer port
        text address
        text comm_mode
        text login
        bytea password_sealed
        bigint row_version
    }
    machine_link_state {
        uuid machine_id PK, FK
        text state
        uuid run_id
        bigint seq
        text loaded_reference
        integer loaded_version
        text loaded_sha256
        uuid reported_by FK
        timestamptz received_at
    }
    load_request {
        uuid id PK "no default"
        uuid machine_id FK
        uuid recipe_version_id FK
        text content_sha256
        uuid requested_by FK
        timestamptz requested_at
        timestamptz claim_deadline
        text state
        uuid claimed_by FK
        timestamptz claimed_at
        timestamptz result_deadline
        timestamptz ended_at
        uuid released_by FK
        timestamptz released_at
        timestamptz reported_at
        text received_outcome
        text received_sha256
        text received_reason
        text received_written
        bigint vendor_code
        text reason
        text written
    }
```

## 3. Tables (DDL)

The DDL is in dependency order. Each block belongs to `0001_schema.sql`. Comments explain the constraint that is not obvious.

### 3.0 Shared functions

```sql
CREATE FUNCTION set_updated_at() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END;
$$;
```

### 3.1 `machine`

```sql
CREATE TABLE machine (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code          TEXT NOT NULL,
    name          TEXT NOT NULL,
    plc_platform  TEXT NOT NULL,
    -- Data block number of an S7 machine (ADR-0156). NULL on CodesysIec and TwinCat3.
    db_number     INTEGER,
    -- STRING encoding of the PLC project (ADR-0202). Latin1 on every S7 machine.
    string_encoding TEXT NOT NULL DEFAULT 'Latin1',
    archived_at   TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT machine_code_format CHECK (code ~ '^M[1-9][0-9]{0,6}$'),
    CONSTRAINT machine_name_length CHECK (length(name) BETWEEN 1 AND 200),
    CONSTRAINT machine_platform_value CHECK (
        plc_platform IN ('CodesysIec', 'TwinCat3', 'S7_1200', 'S7_1500', 'S7_300')
    ),
    -- A live S7 machine has a data block number. An IEC machine has none (ADR-0156 (a)).
    -- An archived S7 machine from before ADR-0156 may have none.
    CONSTRAINT machine_db_number_shape CHECK (
        (plc_platform NOT IN ('CodesysIec', 'TwinCat3') OR db_number IS NULL)
        AND (plc_platform NOT IN ('S7_300', 'S7_1200', 'S7_1500')
            OR db_number IS NOT NULL OR archived_at IS NOT NULL)
    ),
    -- The data block limit of the platform (ADR-0116 (c), ADR-0140 (a), ADR-0156 (b)).
    CONSTRAINT machine_db_number_range CHECK (
        db_number IS NULL
        OR plc_platform NOT IN ('S7_300', 'S7_1200', 'S7_1500')
        OR (plc_platform = 'S7_300' AND db_number BETWEEN 1 AND 16000)
        OR (plc_platform IN ('S7_1200', 'S7_1500') AND db_number BETWEEN 1 AND 59999)
    ),
    CONSTRAINT machine_string_encoding_value CHECK (string_encoding IN ('Latin1', 'Utf8')),
    -- Utf8 only on CodesysIec and TwinCat3 (ADR-0202 (b)).
    CONSTRAINT machine_string_encoding_platform CHECK (
        string_encoding = 'Latin1' OR plc_platform IN ('CodesysIec', 'TwinCat3')
    ),
    -- Target for the composite FK that propagates the platform (I5).
    CONSTRAINT machine_id_platform_unique UNIQUE (id, plc_platform)
);
-- I11, Assumption A32: a code is unique among live machines. An archived machine frees its code.
CREATE UNIQUE INDEX machine_code_live_unique ON machine (code) WHERE archived_at IS NULL;
CREATE TRIGGER machine_set_updated_at
    BEFORE UPDATE ON machine FOR EACH ROW EXECUTE FUNCTION set_updated_at();
```

`machine_code_live_unique` is a partial unique index. A code is unique among live machines. An archived machine frees its code, and a new machine can use it (Assumption A32, ADR-0021). `/machines/{code}` resolves to the live machine. The history of an archived machine stays reachable at `/machines/by-id/{uuid}` (`api.md` 2.2). Trigger 4.8 still freezes the code of a machine that a non-draft version references.

The column `db_number` holds the data block number of an S7 machine (ADR-0156 (a), (b)). Migration `0013_machine_db_number.sql` adds the column and both checks as `NOT VALID`. Migration `0014_machine_db_number_copy.sql` copies the number of each `plc_connection` row with a number into its machine (ADR-0156 (i), ADR-0157 (h)). Migration `0015_machine_db_number_validate.sql` runs `VALIDATE CONSTRAINT` on both checks. The domain refuses a bad number first, and `recipe-db` maps a check violation to `E-DB-003` (`reliability.md` 1.2).

The column `string_encoding` holds the `STRING` encoding of the machine (ADR-0202). Migration `0017_machine_string_encoding.sql` adds the column with a constant default, so every stored machine gets `Latin1`. It adds both checks as `NOT VALID`. Migration `0018_machine_string_encoding_validate.sql` runs `VALIDATE CONSTRAINT` on them. `SetMachineStringEncoding` changes the column only while no recipe of the machine has a version row (section 6).

### 3.2 `unit`

```sql
CREATE TABLE unit (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    machine_id   UUID NOT NULL REFERENCES machine (id),
    path         TEXT NOT NULL,
    -- Parent path. NULL for a main unit. Generated, so it can never disagree with path.
    parent_path  TEXT GENERATED ALWAYS AS (substring(path FROM '^(.*)\.[0-9]+$')) STORED,
    -- Number of segments. Generated.
    depth        SMALLINT GENERATED ALWAYS AS
                     (array_length(string_to_array(path, '.'), 1)) STORED,
    name         TEXT NOT NULL,
    archived_at  TIMESTAMPTZ,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- 1 to 5 segments. Each segment is 1..64 (I9, Assumptions A6 and A30, ADR-0022).
    CONSTRAINT unit_path_format CHECK (
        path ~ '^U([1-9]|[1-5][0-9]|6[0-4])(\.([1-9]|[1-5][0-9]|6[0-4])){0,4}$'
    ),
    CONSTRAINT unit_depth_range CHECK (depth BETWEEN 1 AND 5),
    CONSTRAINT unit_name_length CHECK (length(name) BETWEEN 1 AND 200),
    CONSTRAINT unit_path_unique UNIQUE (machine_id, path),
    -- Target for parameter scope checks.
    CONSTRAINT unit_machine_id_unique UNIQUE (machine_id, id),
    -- The parent exists in the same machine (I10). A unit cannot exist without its parent.
    CONSTRAINT unit_parent_exists
        FOREIGN KEY (machine_id, parent_path) REFERENCES unit (machine_id, path)
);
CREATE INDEX unit_parent_path_idx ON unit (machine_id, parent_path);
CREATE TRIGGER unit_set_updated_at
    BEFORE UPDATE ON unit FOR EACH ROW EXECUTE FUNCTION set_updated_at();
```

`unit_path_unique` starts with `machine_id`, so no separate index on `machine_id` is needed. The parent of `U1.2.4` is `U1.2`. The database enforces this through `parent_path`.

### 3.3 `plc_type`

```sql
-- NULL-safe. A NULL input or a NULL element gives false, not NULL.
CREATE FUNCTION dims_valid(lower_b INTEGER[], upper_b INTEGER[]) RETURNS BOOLEAN
LANGUAGE sql IMMUTABLE SET search_path = pg_catalog, public, pg_temp AS $$
    SELECT COALESCE(
        array_ndims(lower_b) = 1 AND array_ndims(upper_b) = 1
        AND cardinality(lower_b) = cardinality(upper_b)
        -- At most 3 dimensions (Assumption A38).
        AND cardinality(lower_b) BETWEEN 1 AND 3
        -- Both arrays start at the subscript 1 (ADR-0145).
        AND array_lower(lower_b, 1) = 1 AND array_lower(upper_b, 1) = 1
        AND array_position(lower_b, NULL) IS NULL
        AND array_position(upper_b, NULL) IS NULL
        AND NOT EXISTS (
            SELECT 1 FROM generate_subscripts(lower_b, 1) AS i
            WHERE lower_b[i] > upper_b[i]
               OR upper_b[i]::bigint - lower_b[i] >= 65536
        ),
        false);
$$;

CREATE TABLE plc_type (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    kind                TEXT NOT NULL,
    -- Primitive and struct rows have a name. Array rows have no name.
    -- The domain renders an array as 'ARRAY[1..3] OF INT'.
    name                TEXT,
    platforms           TEXT[] NOT NULL,
    -- S7 size of one primitive element in bytes. BOOL is 1, its storage unit. NULL for
    -- arrays and structs: the domain computes their layout size and does not store it.
    size_bytes          INTEGER,
    -- Only for STRING and WSTRING. Number of characters. The range per platform is the
    -- StringLength table of domain-model.md 2.1. This CHECK is the widest range.
    string_length       SMALLINT,
    -- LeafClass of domain-model.md 2.1. Set on every primitive row, NULL on every other row.
    -- Section 7 gives the class of each primitive.
    leaf_class          TEXT,
    element_type_id     UUID REFERENCES plc_type (id),
    dim_lower           INTEGER[],
    dim_upper           INTEGER[],
    -- NULL for the global primitive catalog. Set for a UDT, an array type,
    -- and a machine-specific STRING(n) / WSTRING(n).
    machine_id          UUID REFERENCES machine (id),
    revision            INTEGER NOT NULL DEFAULT 1,
    supersedes_type_id  UUID REFERENCES plc_type (id),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT plc_type_kind_value CHECK (kind IN ('primitive', 'array', 'struct')),
    CONSTRAINT plc_type_name_present CHECK ((kind = 'array') = (name IS NULL)),
    CONSTRAINT plc_type_name_format CHECK (name IS NULL OR name ~ '^[A-Za-z_][A-Za-z0-9_]{0,63}$'),
    CONSTRAINT plc_type_platforms_value CHECK (
        cardinality(platforms) >= 1
        AND platforms <@ ARRAY['CodesysIec', 'TwinCat3', 'S7_1200', 'S7_1500', 'S7_300']
    ),
    CONSTRAINT plc_type_revision_positive CHECK (revision >= 1),
    -- STRING and WSTRING always carry a length. No other type does.
    CONSTRAINT plc_type_string_length_required CHECK (
        (kind = 'primitive' AND name IN ('STRING', 'WSTRING')) = (string_length IS NOT NULL)
    ),
    CONSTRAINT plc_type_string_length_range CHECK (
        string_length IS NULL OR string_length BETWEEN 1 AND 16382
    ),
    -- A primitive has a leaf class. A struct and an array have none.
    CONSTRAINT plc_type_leaf_class_present CHECK ((kind = 'primitive') = (leaf_class IS NOT NULL)),
    CONSTRAINT plc_type_leaf_class_value CHECK (
        leaf_class IS NULL
        OR leaf_class IN ('numeric', 'string', 'bool', 'char', 'duration', 'instant')
    ),
    -- The class 'string' and a string length always come together.
    CONSTRAINT plc_type_leaf_class_string CHECK (
        COALESCE(leaf_class = 'string', false) = (string_length IS NOT NULL)
    ),
    -- Shape per kind.
    CONSTRAINT plc_type_primitive_shape CHECK (
        kind <> 'primitive'
        OR (element_type_id IS NULL AND dim_lower IS NULL AND dim_upper IS NULL
            AND size_bytes IS NOT NULL AND size_bytes >= 1
            AND (machine_id IS NULL OR name IN ('STRING', 'WSTRING')))
    ),
    CONSTRAINT plc_type_array_shape CHECK (
        kind <> 'array'
        OR (element_type_id IS NOT NULL AND dims_valid(dim_lower, dim_upper)
            AND size_bytes IS NULL AND string_length IS NULL AND machine_id IS NOT NULL)
    ),
    CONSTRAINT plc_type_struct_shape CHECK (
        kind <> 'struct'
        OR (element_type_id IS NULL AND dim_lower IS NULL AND dim_upper IS NULL
            AND size_bytes IS NULL AND string_length IS NULL AND machine_id IS NOT NULL)
    ),
    CONSTRAINT plc_type_supersedes_only_struct CHECK (
        supersedes_type_id IS NULL OR kind = 'struct'
    )
);

-- Identity of named types: UDT (machine, name, revision) and global primitives
-- (NULL machine counts as one value). STRING(n) rows are excluded.
CREATE UNIQUE INDEX plc_type_named_unique
    ON plc_type (machine_id, name, revision) NULLS NOT DISTINCT
    WHERE kind <> 'array' AND string_length IS NULL;
-- Identity of STRING(n) and WSTRING(n): one row per machine, name, and length.
CREATE UNIQUE INDEX plc_type_string_unique
    ON plc_type (machine_id, name, string_length) NULLS NOT DISTINCT
    WHERE string_length IS NOT NULL;
-- Identity of array types: one row per machine, element type, and bounds.
CREATE UNIQUE INDEX plc_type_array_unique
    ON plc_type (machine_id, element_type_id, dim_lower, dim_upper)
    WHERE kind = 'array';
-- A struct name compares without case on one machine (ADR-0143). Migration 0011 builds it.
CREATE UNIQUE INDEX plc_type_struct_name_ci_unique
    ON plc_type (machine_id, lower(name), revision) WHERE kind = 'struct';

CREATE INDEX plc_type_element_type_id_idx ON plc_type (element_type_id);
CREATE INDEX plc_type_machine_id_idx ON plc_type (machine_id);
CREATE INDEX plc_type_supersedes_type_id_idx ON plc_type (supersedes_type_id);
```

`EnsureDerivedType` (internal operation, `domain-model.md` 5.1) resolves a `TypeExpr` of `domain-model.md` 2.1, the innermost element first. It creates a missing `STRING(n)`, `WSTRING(n)`, or array row with `INSERT ... ON CONFLICT DO NOTHING` on the matching unique index, then re-selects the row. Two concurrent calls get the same row. A new `STRING(n)` or `WSTRING(n)` row has `leaf_class = 'string'`. A new struct, array, `STRING(n)`, or `WSTRING(n)` row has `platforms = ARRAY[machine.plc_platform]`, the one platform of its machine.

Before the first insert, the calling command takes every class-2 advisory lock that it needs, in the order of section 1.4. `DefineUdt` also takes the key of its struct name. No command takes a row lock on `plc_type`, because `recipe_app` has no `UPDATE` grant on it.

The domain checks the absence of cycles (I8), the platform of all members, and the string length per platform (the `StringLength` table of `domain-model.md` 2.1). The database does not check these rules.

### 3.4 `plc_type_member`

```sql
CREATE TABLE plc_type_member (
    struct_type_id  UUID NOT NULL REFERENCES plc_type (id),
    ordinal         SMALLINT NOT NULL,
    member_name     TEXT NOT NULL,
    member_type_id  UUID NOT NULL REFERENCES plc_type (id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (struct_type_id, ordinal),
    -- At most 1024 members (type.max_members, reliability.md 7.11).
    CONSTRAINT plc_type_member_ordinal_range CHECK (ordinal BETWEEN 1 AND 1024),
    CONSTRAINT plc_type_member_name_format CHECK (member_name ~ '^[A-Za-z_][A-Za-z0-9_]{0,63}$'),
    CONSTRAINT plc_type_member_name_unique UNIQUE (struct_type_id, member_name),
    CONSTRAINT plc_type_member_no_self CHECK (struct_type_id <> member_type_id)
);
CREATE INDEX plc_type_member_member_type_id_idx ON plc_type_member (member_type_id);
-- A member name compares without case in one struct (ADR-0143). Migration 0011 builds it.
CREATE UNIQUE INDEX plc_type_member_name_ci_unique
    ON plc_type_member (struct_type_id, lower(member_name));
```

Migration `0001` creates the two exact-case constraints of the names. Migration `0011` adds the two unique indexes `plc_type_struct_name_ci_unique` and `plc_type_member_name_ci_unique` on `lower` of the name, without `CONCURRENTLY` (section 8, ADR-0143 (j)). The struct index holds `revision`, so it refuses a case pair only within one revision. The domain checks both rules first. For a struct name case pair from a parallel command, the struct index is the only guard. The member index is the second line behind the domain check. `recipe-app` maps `plc_type_struct_name_ci_unique` to `DuplicateTypeName` and `plc_type_member_name_ci_unique` to `DuplicateMemberName`.

### 3.5 `app_user`

```sql
CREATE TABLE app_user (
    id                    UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    login                 TEXT NOT NULL,
    -- Argon2id PHC string. Never returned to the UI. Never logged.
    password_hash         TEXT NOT NULL,
    role                  TEXT NOT NULL,
    is_active             BOOLEAN NOT NULL DEFAULT true,
    -- Incremented on deactivate, password reset, own password change, and role change.
    -- A session with an older epoch is invalid (ADR-0014).
    session_epoch         BIGINT NOT NULL DEFAULT 0,
    -- Set by create-admin, CreateUser, and ResetPassword, except for the role
    -- export_client. Until cleared, the session can reach only the routes
    -- listed in api.md 7.4.
    must_change_password  BOOLEAN NOT NULL DEFAULT false,
    deactivated_at        TIMESTAMPTZ,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT app_user_login_format CHECK (login ~ '^[a-z0-9._-]{3,64}$'),
    CONSTRAINT app_user_login_unique UNIQUE (login),
    CONSTRAINT app_user_role_value CHECK (
        role IN ('administrator', 'process_engineer', 'operator', 'export_client')
    ),
    -- The account of a transfer client has no one-time password (ADR-0109 (e)).
    CONSTRAINT app_user_export_client_password CHECK (
        role <> 'export_client' OR NOT must_change_password
    ),
    CONSTRAINT app_user_hash_format CHECK (password_hash LIKE '$argon2id$%'),
    CONSTRAINT app_user_active_consistent CHECK (is_active = (deactivated_at IS NULL)),
    CONSTRAINT app_user_epoch_nonnegative CHECK (session_epoch >= 0)
);
CREATE TRIGGER app_user_set_updated_at
    BEFORE UPDATE ON app_user FOR EACH ROW EXECUTE FUNCTION set_updated_at();
```

The application lowercases the login before every query. The `CHECK` rejects uppercase, so the unique constraint is case-insensitive.

The role `export_client` is the role of a technical account for a transfer client (Assumption A45, ADR-0109). The three other roles are roles of persons. The constraint `app_user_export_client_password` refuses `must_change_password = true` for the role `export_client`. Migration `0009_export_client_role.sql` adds both constraints as `NOT VALID`. Migration `0010_validate_export_client_checks.sql` runs `VALIDATE CONSTRAINT` on them.

### 3.6 `session`

The application owns this table. `recipe-db` implements the session store. No session library writes to this table. `recipe-web` sets the cookie from the result of the use case (ADR-0014).

```sql
CREATE TABLE session (
    -- SHA-256 of the cookie token, lower-case hex. The raw token exists only in the cookie.
    id             TEXT PRIMARY KEY,
    user_id        UUID NOT NULL REFERENCES app_user (id),
    -- Copy of app_user.session_epoch at login. Compared on every request.
    epoch          BIGINT NOT NULL,
    csrf_token     TEXT NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- Idle deadline. The absolute deadline is created_at + session.absolute_timeout
    -- (reliability.md 7.11), computed by the application.
    expires_at     TIMESTAMPTZ NOT NULL,
    CONSTRAINT session_id_format CHECK (id ~ '^[0-9a-f]{64}$'),
    CONSTRAINT session_csrf_format CHECK (csrf_token ~ '^[0-9a-f]{64}$')
);
CREATE INDEX session_user_id_idx ON session (user_id);
CREATE INDEX session_expires_at_idx ON session (expires_at);
```

On every request the application runs one statement: `UPDATE session s SET last_seen_at = now(), expires_at = now() + $idle_timeout FROM app_user u WHERE s.id = $1 AND u.id = s.user_id AND s.expires_at > now() AND s.created_at > now() - $absolute_timeout AND u.is_active AND s.epoch = u.session_epoch RETURNING ...`. `$idle_timeout` is `session.idle_timeout`, and `$absolute_timeout` is `session.absolute_timeout`. The statement returns the user, the role, `must_change_password`, and the CSRF token.

The request is unauthenticated when no row returns: the session is missing or expired, the user is inactive, or the epoch differs. A concurrent `DELETE` of the session therefore also gives no row (ADR-0035).

A passive request of `api.md` 7.2 runs a second statement of the port `SessionStore` instead (ADR-0227). The statement writes no column, so it moves neither `last_seen_at` nor `expires_at`:

`SELECT ... FROM session s JOIN app_user u ON u.id = s.user_id WHERE s.id = $1 AND s.expires_at > now() AND s.created_at > now() - $absolute_timeout AND u.is_active AND s.epoch = u.session_epoch FOR KEY SHARE OF s`

- The statement checks the expiry, the epoch, and the account with the same conditions as the statement above. It returns the same columns.
- A session that gets only passive requests therefore ends after `session.idle_timeout`, and the next request gets `E-WEB-004`.
- `FOR KEY SHARE` waits for a concurrent `DELETE` of the session row. Such a `DELETE` therefore also gives no row, as in the statement above.
- `FOR KEY SHARE` does not wait for the statement above, because that `UPDATE` changes no key column.
- The `UPDATE` grant of `recipe_app` on `session` permits the row lock (5.2). The statement runs in its own short transaction, also in read-only mode (Assumption A24).

The supervised job `cleanup` deletes rows with `expires_at < now()` or `created_at < now() - session.absolute_timeout` through the port `MaintenanceStore`. It runs every `session.cleanup_interval` (`reliability.md` 7.11).

### 3.7 `login_attempt`

Counter for the login throttle (`api.md` section 7.4, Assumption A22, ADR-0014). The counter lives in the database so that a restart of the application does not reset it.

```sql
CREATE TABLE login_attempt (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- Normalized login value as typed. It may not match an account.
    login         TEXT NOT NULL,
    client_ip     INET NOT NULL,
    attempted_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    succeeded     BOOLEAN NOT NULL,
    CONSTRAINT login_attempt_login_length CHECK (length(login) BETWEEN 1 AND 64)
);
CREATE INDEX login_attempt_login_ip_idx ON login_attempt (login, client_ip, attempted_at);
CREATE INDEX login_attempt_ip_idx ON login_attempt (client_ip, attempted_at);
-- The batched delete of the job cleanup reads the oldest rows first.
CREATE INDEX login_attempt_attempted_at_idx ON login_attempt (attempted_at);
```

The `Login` use case counts the failures and inserts its attempt row with `succeeded = false` in T1. T1 runs under `SELECT pg_advisory_xact_lock(1, hashtext($login))` (section 1.4) and commits before the password check. T1 inserts no row when the per-IP budget is already reached. The 429 response then comes from the count alone, so a flood from one address adds no rows. The class-1 lock covers one login, not one address. Parallel attempts with other logins from one address can therefore add at most `argon2.permits − 1` rows above the budget (ADR-0035).

T2 sets `succeeded = true` after a correct password (section 6). In read-only mode (Assumption A24), T1 and T2 run in the same way. The port `LoginAttemptStore` runs T1 and the attempt statement of T2. `recipe_app` can update the column `succeeded` only (section 5.2).

The supervised job `cleanup` deletes rows older than `login.attempt_retention` every `login.attempt_cleanup_interval` through the port `MaintenanceStore` (`reliability.md` 7.11). It deletes at most `login_attempt.purge_batch` rows per statement, the oldest first, and repeats the statement while it deletes a full batch (section 6). `UnlockLogin` deletes the rows of one login.

### 3.8 `security_event`

Security events that are not changes of business data. They are written in their own short transaction, also when the request fails.

```sql
CREATE TABLE security_event (
    id           BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    occurred_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    kind         TEXT NOT NULL,
    -- HMAC-SHA256 of the login value with the key of the Docker secret login_hmac_key
    -- (security.login_hmac_key_file, reliability.md 7.11). Set when no account matches,
    -- and always for login_throttled.
    login_hmac   BYTEA,
    -- Set when an account matches.
    user_id      UUID REFERENCES app_user (id),
    -- NULL only for an event without a request: audit_chain_broken.
    client_ip    INET,
    -- First characters of the User-Agent header (http.user_agent_max, reliability.md 7.11).
    user_agent   TEXT,
    request_id   UUID NOT NULL,
    detail       JSONB,
    -- Number of events in the row. Rows of login_failed, login_throttled, and csrf_rejected
    -- aggregate per (client_ip, kind, minute). Every other row holds one event.
    count        INTEGER NOT NULL DEFAULT 1,
    CONSTRAINT security_event_kind_value CHECK (kind IN (
        'login_failed', 'login_rejected_inactive', 'login_throttled',
        'csrf_rejected', 'forbidden', 'unlock', 'audit_chain_broken'
    )),
    CONSTRAINT security_event_subject CHECK (login_hmac IS NOT NULL OR user_id IS NOT NULL
        OR kind IN ('csrf_rejected', 'audit_chain_broken')),
    CONSTRAINT security_event_client_ip_present CHECK (client_ip IS NOT NULL
        OR kind = 'audit_chain_broken'),
    CONSTRAINT security_event_user_agent_length CHECK (user_agent IS NULL OR length(user_agent) <= 256),
    CONSTRAINT security_event_count_positive CHECK (count >= 1),
    CONSTRAINT security_event_count_aggregated CHECK (
        count = 1 OR kind IN ('login_failed', 'login_throttled', 'csrf_rejected')
    )
);
CREATE INDEX security_event_user_id_idx ON security_event (user_id, id);
CREATE INDEX security_event_kind_idx ON security_event (kind, id);
CREATE INDEX security_event_client_ip_idx ON security_event (client_ip, id);
-- One aggregated row per (client_ip, kind, minute in UTC). The writer upserts on this index.
CREATE UNIQUE INDEX security_event_aggregate_unique
    ON security_event (client_ip, kind, date_trunc('minute', occurred_at AT TIME ZONE 'UTC'))
    WHERE kind IN ('login_failed', 'login_throttled', 'csrf_rejected');
```

`audit_owner` owns this table. `recipe_app` has SELECT, the column grant `UPDATE (count)`, and `INSERT` on every column except `id`, `occurred_at`, and `count` (section 5.4, ADR-0035). The database therefore sets the time and the first count of each row. The trigger `security_event_guard` of section 5.4 allows an update only when `count` grows by 1 and no other column changes.

Rows of the kinds `login_failed`, `login_throttled`, and `csrf_rejected` aggregate per `(client_ip, kind, minute)`. The port `SecurityEventSink` writes them with `INSERT ... ON CONFLICT ... DO UPDATE SET count = security_event.count + 1` on `security_event_aggregate_unique`. The row keeps the `login_hmac`, `user_id`, `user_agent`, and `request_id` of the first event of the minute. A flood from one address therefore adds at most one row per kind and minute. Apart from `count`, the table is append-only for `recipe_app`.

Rows are kept 400 days (ADR-0022). The function `security_event_purge()` (section 4.12), owned by `audit_owner`, deletes older rows in batches. The supervised job `cleanup` calls it (`reliability.md` 2.4).

The migration `0006_operations.sql` adds the index `security_event_occurred_at_idx` on `occurred_at` (section 5.5, ADR-0069 (k)). The index serves `security_event_purge()` and the two alert sums of `reliability.md` 3.7. A row of the kind `audit_chain_broken` holds the `request_id` of the run of the job `audit_chain_check` (ADR-0060 (s)).

### 3.9 `recipe`

```sql
CREATE TABLE recipe (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    machine_id        UUID NOT NULL,
    -- Copy of machine.plc_platform. Kept correct by the composite FK.
    plc_platform      TEXT NOT NULL,
    reference_number  TEXT NOT NULL,
    name              TEXT NOT NULL,
    deleted_at        TIMESTAMPTZ,
    created_by        UUID NOT NULL REFERENCES app_user (id),
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT recipe_machine_platform
        FOREIGN KEY (machine_id, plc_platform) REFERENCES machine (id, plc_platform),
    CONSTRAINT recipe_reference_format CHECK (reference_number ~ '^[A-Z0-9][A-Z0-9_-]{0,49}$'),
    -- Plain unique. A reference number is never reused (ADR-0021).
    CONSTRAINT recipe_reference_unique UNIQUE (reference_number),
    CONSTRAINT recipe_name_length CHECK (length(name) BETWEEN 1 AND 200),
    CONSTRAINT recipe_id_platform_unique UNIQUE (id, plc_platform)
);
CREATE INDEX recipe_machine_id_idx ON recipe (machine_id, name) WHERE deleted_at IS NULL;
CREATE INDEX recipe_machine_id_all_idx ON recipe (machine_id);
CREATE INDEX recipe_created_by_idx ON recipe (created_by);
CREATE TRIGGER recipe_set_updated_at
    BEFORE UPDATE ON recipe FOR EACH ROW EXECUTE FUNCTION set_updated_at();
```

### 3.10 `recipe_version`

```sql
CREATE TABLE recipe_version (
    id                   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    recipe_id            UUID NOT NULL,
    plc_platform         TEXT NOT NULL,
    number               INTEGER NOT NULL,
    status               TEXT NOT NULL DEFAULT 'draft',
    -- Optimistic lock token (I12, ADR-0008). Bumped by trigger 4.4 on every UPDATE.
    row_version          BIGINT NOT NULL DEFAULT 1,
    based_on_version_id  UUID,
    change_note          TEXT NOT NULL,
    -- SHA-256 (hex) of the canonical export body. Set at approval. Frozen (ADR-0019).
    content_sha256       TEXT,
    created_by           UUID NOT NULL REFERENCES app_user (id),
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    approved_by          UUID REFERENCES app_user (id),
    approved_at          TIMESTAMPTZ,
    retired_at           TIMESTAMPTZ,
    deleted_at           TIMESTAMPTZ,
    CONSTRAINT recipe_version_recipe_platform
        FOREIGN KEY (recipe_id, plc_platform) REFERENCES recipe (id, plc_platform),
    CONSTRAINT recipe_version_number_positive CHECK (number >= 1),
    CONSTRAINT recipe_version_number_unique UNIQUE (recipe_id, number),
    -- Target for based_on: a version can be based only on a version of the same recipe.
    CONSTRAINT recipe_version_recipe_id_id_unique UNIQUE (recipe_id, id),
    CONSTRAINT recipe_version_based_on_same_recipe
        FOREIGN KEY (recipe_id, based_on_version_id) REFERENCES recipe_version (recipe_id, id),
    CONSTRAINT recipe_version_status_value CHECK (status IN ('draft', 'approved', 'retired')),
    CONSTRAINT recipe_version_change_note_length CHECK (length(change_note) BETWEEN 1 AND 4000),
    CONSTRAINT recipe_version_row_version_positive CHECK (row_version >= 1),
    CONSTRAINT recipe_version_hash_format CHECK (content_sha256 IS NULL OR content_sha256 ~ '^[0-9a-f]{64}$'),
    -- Status, timestamps, and hash agree.
    CONSTRAINT recipe_version_status_fields CHECK (
        (status = 'draft' AND approved_at IS NULL AND approved_by IS NULL
            AND retired_at IS NULL AND content_sha256 IS NULL)
        OR (status = 'approved' AND approved_at IS NOT NULL AND approved_by IS NOT NULL
            AND retired_at IS NULL AND content_sha256 IS NOT NULL)
        OR (status = 'retired' AND approved_at IS NOT NULL AND approved_by IS NOT NULL
            AND retired_at IS NOT NULL AND content_sha256 IS NOT NULL)
    ),
    -- Only a draft can be discarded.
    CONSTRAINT recipe_version_deleted_only_draft CHECK (deleted_at IS NULL OR status = 'draft'),
    CONSTRAINT recipe_version_id_platform_unique UNIQUE (id, plc_platform)
) WITH (fillfactor = 70);
CREATE INDEX recipe_version_based_on_idx ON recipe_version (based_on_version_id);
CREATE INDEX recipe_version_created_by_idx ON recipe_version (created_by);
CREATE INDEX recipe_version_approved_by_idx ON recipe_version (approved_by);
-- I1: at most one approved version per recipe.
CREATE UNIQUE INDEX recipe_version_one_approved
    ON recipe_version (recipe_id) WHERE status = 'approved';
-- Assumption A7: at most one live draft per recipe.
CREATE UNIQUE INDEX recipe_version_one_live_draft
    ON recipe_version (recipe_id) WHERE status = 'draft' AND deleted_at IS NULL;
```

`recipe_version_number_unique` starts with `recipe_id`, so no separate index on `recipe_id` is needed. `fillfactor = 70` leaves room for in-place updates of the hot token row.

### 3.11 `draft_editor`

Users who changed a draft. Used by the separation-of-duties rule at approval (ADR-0022, section 6).

```sql
CREATE TABLE draft_editor (
    recipe_version_id  UUID NOT NULL REFERENCES recipe_version (id),
    user_id            UUID NOT NULL REFERENCES app_user (id),
    first_edit_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (recipe_version_id, user_id)
);
CREATE INDEX draft_editor_user_id_idx ON draft_editor (user_id);
```

A draft command is one of the eight parameter commands of `domain-model.md` 2.2. Every draft command runs `INSERT INTO draft_editor (recipe_version_id, user_id) VALUES ($v, $u) ON CONFLICT DO NOTHING`. No other command writes `draft_editor`.

### 3.12 `parameter`

```sql
CREATE TABLE parameter (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    recipe_version_id  UUID NOT NULL,
    plc_platform       TEXT NOT NULL,
    -- Stable identity across versions (Assumption A40). AddParameter generates it on the server.
    -- CreateVersion copies it.
    parameter_key      UUID NOT NULL DEFAULT gen_random_uuid(),
    unit_id            UUID NOT NULL REFERENCES unit (id),
    tag                TEXT NOT NULL,
    name_en            TEXT NOT NULL,
    description_en     TEXT NOT NULL,
    plc_type_id        UUID NOT NULL REFERENCES plc_type (id),
    s7_address         TEXT,
    -- Name of the PLC variable (ADR-0231). NULL means no symbol.
    plc_symbol         TEXT,
    -- JSON tree with the shape of the type tree. Numeric, duration, and instant leaves are
    -- canonical decimals (domain-model.md 2.2). See section 9.
    value              JSONB COMPRESSION lz4 NOT NULL,
    -- Sort order of the UI inside the unit. Not unique. UI only, not exported
    -- (api.md 6.3). At most parameter.ordinal_max (reliability.md 7.11).
    ordinal            INTEGER NOT NULL DEFAULT 0,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT parameter_version_platform
        FOREIGN KEY (recipe_version_id, plc_platform)
        REFERENCES recipe_version (id, plc_platform),
    -- Target for the child tables. A child row always names its version.
    CONSTRAINT parameter_id_version_unique UNIQUE (id, recipe_version_id),
    CONSTRAINT parameter_tag_format CHECK (tag ~ '^[A-Z][A-Z0-9_]{0,63}$'),
    CONSTRAINT parameter_tag_unique UNIQUE (recipe_version_id, tag),
    CONSTRAINT parameter_key_unique UNIQUE (recipe_version_id, parameter_key),
    CONSTRAINT parameter_name_length CHECK (length(name_en) BETWEEN 1 AND 200),
    -- The description is required (Assumption A36, ADR-0022).
    CONSTRAINT parameter_description_length CHECK (length(description_en) BETWEEN 1 AND 4000),
    -- DB<n>.DBX<off>.<bit> or DB<n>.DB{B,W,D}<off>. Bit only with X.
    CONSTRAINT parameter_s7_address_format CHECK (
        s7_address IS NULL
        OR s7_address ~ '^DB[1-9][0-9]{0,4}\.DB(X[0-9]{1,5}\.[0-7]|[BWD][0-9]{1,5})$'
    ),
    -- I5, Assumption A31: required on S7_300, optional on S7_1200 and S7_1500,
    -- not allowed on CodesysIec and TwinCat3.
    CONSTRAINT parameter_s7_address_platform CHECK (
        (plc_platform = 'S7_300' AND s7_address IS NOT NULL)
        OR plc_platform IN ('S7_1200', 'S7_1500')
        OR (plc_platform IN ('CodesysIec', 'TwinCat3') AND s7_address IS NULL)
    ),
    -- PlcSymbol (ADR-0231): 1 to 255 printable ASCII characters, no space at either end.
    CONSTRAINT parameter_plc_symbol_format CHECK (
        plc_symbol IS NULL OR plc_symbol ~ '^[!-~](?:[ -~]{0,253}[!-~])?$'
    ),
    CONSTRAINT parameter_ordinal_range CHECK (ordinal BETWEEN 0 AND 100000),
    CONSTRAINT parameter_value_size CHECK (pg_column_size(value) <= 1048576)
);
CREATE INDEX parameter_version_unit_ordinal_idx ON parameter (recipe_version_id, unit_id, ordinal);
CREATE INDEX parameter_unit_id_idx ON parameter (unit_id);
CREATE INDEX parameter_plc_type_id_idx ON parameter (plc_type_id);
CREATE INDEX parameter_key_idx ON parameter (parameter_key);
-- Two parameters of one version never share a symbol when case does not count (ADR-0231).
CREATE UNIQUE INDEX parameter_plc_symbol_ci_unique ON parameter (recipe_version_id, lower(plc_symbol)) WHERE plc_symbol IS NOT NULL;
```

The domain checks the numeric range of `db` and `offset` (both at most 65535) and the width letter against the type size. It also checks the alignment and overlap rules of `S7Address` in `domain-model.md` 2.1. The regular expression checks the shape only. `parameter_s7_address_platform` enforces the platform rule (I5). The end rule and the data block rule of ADR-0116 are in `domain-model.md` 2.1.

The column `plc_symbol` holds the name of the PLC variable of the parameter (ADR-0231). `NULL` means no symbol. The regular expression of `parameter_plc_symbol_format` is the grammar of `PlcSymbol` in `domain-model.md` 2.1. It also gives the length limit of section 1.3. Migration `0021_plc_comm_driver.sql` adds the column without a default and adds the check as `NOT VALID`. Migration `0022_plc_comm_driver_validate.sql` runs `VALIDATE CONSTRAINT` on it.

The unique index `parameter_plc_symbol_ci_unique` is the last line of the rule that a symbol is unique in one version when case does not count. The domain check gives `E-RCP-059`. The index uses `lower()` with `LC_CTYPE` `C.UTF-8`, and the grammar of `PlcSymbol` is ASCII, so the case rule of the domain equals the case rule of the index. A `NULL` symbol is outside the index. Migration `0023_parameter_plc_symbol_unique.sql` creates the index.

### 3.13 `parameter_limit`

```sql
CREATE TABLE parameter_limit (
    parameter_id       UUID NOT NULL,
    recipe_version_id  UUID NOT NULL,
    -- '' means the parameter itself (primitive type). '[*]' means every element
    -- of an array at that level. The LeafPath grammar of domain-model.md 2.1 is the
    -- definition. An index segment has 1 to 3 indices and never contains '*'. An index
    -- has at most 10 digits. The domain bounds its value to the INTEGER range.
    leaf_path          TEXT NOT NULL DEFAULT '',
    min_value          NUMERIC,
    max_value          NUMERIC,
    max_length         SMALLINT,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (parameter_id, leaf_path),
    CONSTRAINT parameter_limit_parameter
        FOREIGN KEY (parameter_id, recipe_version_id)
        REFERENCES parameter (id, recipe_version_id) ON DELETE CASCADE,
    CONSTRAINT parameter_limit_path_format CHECK (
        leaf_path ~ '^(\.[A-Za-z_][A-Za-z0-9_]{0,63}|\[(\*|-?[0-9]{1,10}(,-?[0-9]{1,10}){0,2})\])*$'
    ),
    CONSTRAINT parameter_limit_min_le_max CHECK (
        min_value IS NULL OR max_value IS NULL OR min_value <= max_value
    ),
    CONSTRAINT parameter_limit_not_empty CHECK (
        min_value IS NOT NULL OR max_value IS NOT NULL OR max_length IS NOT NULL
    ),
    -- The leaf class sets the kind: min and max for numeric, duration, and instant leaves,
    -- max_length for string leaves. Never both. Duration and instant limits are counts of
    -- the base unit (domain-model.md 2.1).
    CONSTRAINT parameter_limit_one_kind CHECK (
        max_length IS NULL OR (min_value IS NULL AND max_value IS NULL)
    ),
    CONSTRAINT parameter_limit_max_length_range CHECK (
        max_length IS NULL OR max_length BETWEEN 1 AND 16382
    )
);
CREATE INDEX parameter_limit_version_idx ON parameter_limit (recipe_version_id);
```

`ON DELETE CASCADE` is safe. Trigger 4.1 allows a `DELETE` on `parameter` only in a live draft, and it returns `OLD` for a cascaded child row whose parent is already gone. The domain rejects a `[*]` row and an indexed row for the same array level.

### 3.14 `parameter_translation`

```sql
CREATE TABLE parameter_translation (
    parameter_id       UUID NOT NULL,
    recipe_version_id  UUID NOT NULL,
    lang               TEXT NOT NULL,
    name               TEXT NOT NULL,
    description        TEXT NOT NULL DEFAULT '',
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (parameter_id, lang),
    CONSTRAINT parameter_translation_parameter
        FOREIGN KEY (parameter_id, recipe_version_id)
        REFERENCES parameter (id, recipe_version_id) ON DELETE CASCADE,
    -- One LangCode grammar for the whole system: language subtag, optional region.
    -- English is the base text in parameter.name_en, so 'en' is not a translation.
    CONSTRAINT parameter_translation_lang_format CHECK (
        lang ~ '^[a-z]{2,3}(-[A-Z]{2})?$' AND lang <> 'en'
    ),
    CONSTRAINT parameter_translation_name_length CHECK (length(name) BETWEEN 1 AND 200),
    CONSTRAINT parameter_translation_description_length CHECK (length(description) <= 4000)
);
CREATE INDEX parameter_translation_version_idx ON parameter_translation (recipe_version_id);
```

### 3.15 `audit_log`

```sql
CREATE TABLE audit_log (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- Position in the hash chain. Set by trigger 4.9 from audit_chain_head. No gaps.
    chain_seq      BIGINT NOT NULL,
    occurred_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- NULL only for create-admin, the startup settings comparison, and a data migration
    -- that changes catalog rows (section 10).
    actor_user_id  UUID REFERENCES app_user (id),
    action         TEXT NOT NULL,
    entity_type    TEXT NOT NULL,
    entity_id      UUID NOT NULL,
    -- Root of the aggregate (section 10): recipe for parameters and versions, machine for
    -- units and types, app_user for users, app_setting for settings, plc_type for a global
    -- primitive row that a data migration changes.
    aggregate_type TEXT NOT NULL,
    -- Gives "history of recipe R" in one index scan.
    aggregate_id   UUID NOT NULL,
    -- A diff object or the full row, by action (state rule of section 10).
    before_state   JSONB COMPRESSION lz4,
    after_state    JSONB COMPRESSION lz4,
    request_id     UUID NOT NULL,
    client_ip      INET,
    -- First 16 hex characters of session.id. Never the full id.
    session_ref    TEXT,
    -- Hash chain (ADR-0022). Set by trigger 4.9. prev_hash is NULL for the first row.
    prev_hash      BYTEA,
    entry_hash     BYTEA NOT NULL,
    CONSTRAINT audit_log_action_format CHECK (action ~ '^[A-Z][A-Za-z]{2,63}$'),
    CONSTRAINT audit_log_entity_type_format CHECK (entity_type ~ '^[a-z_]{2,64}$'),
    CONSTRAINT audit_log_aggregate_type_value CHECK (
        aggregate_type IN ('machine', 'recipe', 'app_user', 'app_setting', 'plc_type')
    ),
    CONSTRAINT audit_log_chain_seq_unique UNIQUE (chain_seq),
    CONSTRAINT audit_log_has_state CHECK (before_state IS NOT NULL OR after_state IS NOT NULL),
    CONSTRAINT audit_log_session_ref_format CHECK (session_ref IS NULL OR session_ref ~ '^[0-9a-f]{16}$'),
    CONSTRAINT audit_log_hash_length CHECK (length(entry_hash) = 32 AND (prev_hash IS NULL OR length(prev_hash) = 32))
);
CREATE INDEX audit_log_aggregate_idx ON audit_log (aggregate_id, id);
CREATE INDEX audit_log_entity_idx ON audit_log (entity_type, entity_id, id);
CREATE INDEX audit_log_actor_idx ON audit_log (actor_user_id, id);
-- The /audit filters action, from, and to (api.md 2.9).
CREATE INDEX audit_log_action_idx ON audit_log (action, id);
CREATE INDEX audit_log_occurred_at_brin ON audit_log USING brin (occurred_at);
```

`action` values are the `AuditAction` names of section 10. `aggregate_type` and `entity_type` follow the rules of section 10. Every entry has a state object. Section 10 gives the state rule per action. Paging uses the primary key: `WHERE id < $cursor ORDER BY id DESC LIMIT $n`. `audit_owner` owns this table.

### 3.16 `audit_chain_head`

The end of the audit hash chain (ADR-0022). The table has exactly one row. Trigger function 4.9 locks the row with `FOR UPDATE` and moves it forward on every audit insert. `audit_owner` owns the table (section 5.2). `0001_schema.sql` inserts the row.

```sql
CREATE TABLE audit_chain_head (
    -- Always true. With the primary key, the table can hold one row only.
    singleton  BOOLEAN PRIMARY KEY DEFAULT true,
    -- chain_seq of the last audit_log row. 0 before the first row.
    last_seq   BIGINT NOT NULL DEFAULT 0,
    -- entry_hash of the last audit_log row. NULL before the first row.
    last_hash  BYTEA,
    CONSTRAINT audit_chain_head_one_row CHECK (singleton),
    CONSTRAINT audit_chain_head_seq_nonnegative CHECK (last_seq >= 0),
    CONSTRAINT audit_chain_head_hash_length CHECK (last_hash IS NULL OR length(last_hash) = 32)
);
INSERT INTO audit_chain_head (singleton, last_seq, last_hash) VALUES (true, 0, NULL);
```

### 3.17 `app_setting`

The effective value of each configuration key of `serve` (`reliability.md` 7.12). Of the configuration keys, the table holds only the 19 keys of `serve` of ADR-0062 (a) and ADR-0155. For a key file, the table holds the path and never the key. The keys of `migrate` and `create-admin` stay out of it (ADR-0062 (c)). The three state keys below are also rows of the table. At startup the server compares its configuration with these rows. For each difference it writes the audit action `SettingChanged` and updates the row (ADR-0022).

For the derived key `alerts.webhook_url`, the stored value is the fingerprint and not the effective value. The fingerprint is `sha256:` and 64 lower-case hex characters of the URL in the secret file. With no webhook, the row holds the empty text (ADR-0063 (c), (d)).

```sql
CREATE TABLE app_setting (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    -- Key of reliability.md section 7.11, for example 'approval.separation_of_duties'.
    key         TEXT NOT NULL,
    -- Canonical text of the effective value, or the text form of a state key (ADR-0073 (i)).
    -- At most setting.value_max characters (reliability.md 7.11).
    value       TEXT NOT NULL,
    -- NULL when the startup comparison writes the row.
    updated_by  UUID REFERENCES app_user (id),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT app_setting_key_unique UNIQUE (key),
    CONSTRAINT app_setting_key_format CHECK (key ~ '^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+$'),
    CONSTRAINT app_setting_value_length CHECK (length(value) <= 1000)
);
CREATE INDEX app_setting_updated_by_idx ON app_setting (updated_by);
CREATE TRIGGER app_setting_set_updated_at
    BEFORE UPDATE ON app_setting FOR EACH ROW EXECUTE FUNCTION set_updated_at();
```

The table has an `id` column, because `audit_log.entity_id` and `audit_log.aggregate_id` are UUIDs. A `SettingChanged` entry has `aggregate_type = 'app_setting'` and `entity_type = 'app_setting'`. Its `before_state` and `after_state` hold the full row with the old and the new value (section 10).

Three keys are state, not configuration: `audit.last_check_seq`, `audit.last_check_at`, and `heartbeat.last_at` (`reliability.md` 7.11). The job `audit_chain_check` writes the first two through the port `MaintenanceStore` after each completed check (4.9). The job `heartbeat` writes `heartbeat.last_at` every `heartbeat.interval`, so the WAL stream never stays idle for long (`reliability.md` 7.7). Both jobs write with `updated_by = NULL` and no audit entry. The startup comparison skips the three keys.

`audit.last_check_seq` holds the decimal text of the `chain_seq`, with no sign and no leading zero. `audit.last_check_at` and `heartbeat.last_at` hold an instant in RFC 3339 form in UTC, with the suffix `Z` and six fraction digits, for example `2026-10-23T02:00:00.000000Z`. A reader that finds another form returns a `StorageError`, not "no value" (ADR-0073 (i)).

The oldest `created_at` of the table is the first start of the installation. The job `alerts` reads it for the start grace of `reliability.md` 3.7 (ADR-0060 (x), (y)).

### 3.18 `plc_connection`

The PLC connection record of a machine (ADR-0154). An external adapter reads it through the transfer route of `api.md` 2.7. The block belongs to `0012_plc_connection.sql`, not to `0001_schema.sql` (section 8). Migration `0021_plc_comm_driver.sql` changes the three checks `plc_connection_shape`, `plc_connection_credentials`, and `plc_connection_mode_value` and adds `plc_connection_rest_address` (ADR-0230). All four are `NOT VALID` there. Migration `0022_plc_comm_driver_validate.sql` runs `VALIDATE CONSTRAINT` on them. The block below shows the state after `0021`. `0012` holds the old text of the three changed checks.

```sql
CREATE TABLE plc_connection (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    machine_id       UUID NOT NULL,
    -- Copy of machine.plc_platform. Kept correct by the composite FK.
    plc_platform     TEXT NOT NULL,
    host             TEXT NOT NULL,
    -- S7 columns. NULL on CodesysIec and TwinCat3. NULL on an S7 row in the mode OpcUa.
    rack             SMALLINT,
    slot             SMALLINT,
    -- Default data block for a parameter without s7_address (ADR-0154 (d)).
    db_number        INTEGER,
    -- Endpoint columns. NULL on an S7 row in the mode S7Comm. S7Comm is stored as NULL (ADR-0230 (c)).
    port             INTEGER,
    address          TEXT,
    comm_mode        TEXT,
    login            TEXT,
    -- Sealed form of ADR-0154 (g): version byte 0x01, nonce, ciphertext, and tag.
    password_sealed  BYTEA,
    -- Optimistic lock token (ADR-0008). Bumped by trigger plc_connection_a_bump on every UPDATE.
    row_version      BIGINT NOT NULL DEFAULT 1,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- One record per machine. The constraint also serves as the index of the FK.
    CONSTRAINT plc_connection_machine_unique UNIQUE (machine_id),
    CONSTRAINT plc_connection_machine_platform
        FOREIGN KEY (machine_id, plc_platform) REFERENCES machine (id, plc_platform),
    -- An S7 row in S7Comm has the rack and the slot and no endpoint column. An S7 row in OpcUa has
    -- the endpoint columns and no rack and no slot. Both S7 forms keep db_number (ADR-0230 (g)).
    -- An IEC row has the endpoint columns and no S7 column.
    CONSTRAINT plc_connection_shape CHECK (
        (plc_platform IN ('S7_300', 'S7_1200', 'S7_1500')
            AND rack IS NOT NULL AND slot IS NOT NULL AND db_number IS NOT NULL
            AND port IS NULL AND address IS NULL AND comm_mode IS NULL)
        OR (plc_platform IN ('S7_300', 'S7_1200', 'S7_1500')
            AND comm_mode IS NOT NULL AND port IS NOT NULL AND address IS NOT NULL
            AND db_number IS NOT NULL AND rack IS NULL AND slot IS NULL)
        OR (plc_platform IN ('CodesysIec', 'TwinCat3')
            AND port IS NOT NULL AND address IS NOT NULL AND comm_mode IS NOT NULL
            AND rack IS NULL AND slot IS NULL AND db_number IS NULL)
    ),
    -- Login and ciphertext come as a pair. The mode decides the pair (ADR-0154 (ea)).
    -- OpcUa and CodesysV3 need it. Ads and RestApi permit it. ModbusTcp and S7Comm refuse it.
    CONSTRAINT plc_connection_credentials CHECK (
        (login IS NULL) = (password_sealed IS NULL)
        AND CASE
            WHEN comm_mode IN ('OpcUa', 'CodesysV3') THEN login IS NOT NULL
            WHEN comm_mode IN ('Ads', 'RestApi') THEN true
            ELSE login IS NULL
        END
    ),
    CONSTRAINT plc_connection_rack_range CHECK (rack BETWEEN 0 AND 7),
    CONSTRAINT plc_connection_slot_range CHECK (slot BETWEEN 0 AND 31),
    -- The limit of the platform (ADR-0116 (c), ADR-0140 (a)).
    CONSTRAINT plc_connection_db_number_range CHECK (
        db_number IS NULL
        OR (plc_platform = 'S7_300' AND db_number BETWEEN 1 AND 16000)
        OR (plc_platform IN ('S7_1200', 'S7_1500') AND db_number BETWEEN 1 AND 59999)
    ),
    CONSTRAINT plc_connection_port_range CHECK (port BETWEEN 1 AND 65535),
    -- The modes of the platform (ADR-0154 (e), ADR-0230 (b)). NULL is S7Comm on an S7 row.
    CONSTRAINT plc_connection_mode_value CHECK (
        comm_mode IS NULL
        OR (plc_platform IN ('S7_300', 'S7_1200', 'S7_1500') AND comm_mode = 'OpcUa')
        OR (plc_platform = 'CodesysIec'
            AND comm_mode IN ('OpcUa', 'CodesysV3', 'ModbusTcp', 'RestApi'))
        OR (plc_platform = 'TwinCat3' AND comm_mode IN ('Ads', 'OpcUa', 'ModbusTcp', 'RestApi'))
    ),
    CONSTRAINT plc_connection_host_length CHECK (length(host) BETWEEN 1 AND 253),
    -- IPv4 without a leading zero, or an RFC 1123 host name without a trailing dot.
    -- A text of digits and dots only must be IPv4 (ADR-0154 (f)).
    CONSTRAINT plc_connection_host_format CHECK (
        host ~ '^((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])\.){3}(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])$'
        OR (host !~ '^[0-9.]+$'
            AND host ~ '^[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?(\.[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?)*$')
    ),
    CONSTRAINT plc_connection_address_length CHECK (length(address) BETWEEN 1 AND 200),
    CONSTRAINT plc_connection_login_length CHECK (length(login) BETWEEN 1 AND 64),
    -- No control character in address and login. The value objects of domain-model.md 2 refuse the same.
    CONSTRAINT plc_connection_text_no_control CHECK (
        address !~ '[[:cntrl:]]' AND login !~ '[[:cntrl:]]'
    ),
    -- The mode Ads takes an AMS Net ID: six numbers 0 to 255 with five dots.
    CONSTRAINT plc_connection_ams_net_id CHECK (
        comm_mode IS DISTINCT FROM 'Ads'
        OR address ~ '^((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])\.){5}(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])$'
    ),
    -- The mode RestApi takes the base URL of the API (ADR-0230 (i)). The check is a conjunction:
    -- the form pattern and the rule of plc_connection_host_format on the host part of the URL.
    CONSTRAINT plc_connection_rest_address CHECK (
        comm_mode IS DISTINCT FROM 'RestApi'
        OR (address ~ '^https?://([^:/]+)(:(6553[0-5]|655[0-2][0-9]|65[0-4][0-9]{2}|6[0-4][0-9]{3}|[1-5][0-9]{4}|[1-9][0-9]{0,3}))?(/([A-Za-z0-9._~/-]|%[0-9A-Fa-f]{2})*)?$'
            AND (substring(address from '^https?://([^:/]+)') ~ '^((25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])\.){3}(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])$'
                OR (substring(address from '^https?://([^:/]+)') !~ '^[0-9.]+$'
                    AND substring(address from '^https?://([^:/]+)') ~ '^[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?(\.[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?)*$')))
    ),
    CONSTRAINT plc_connection_row_version_positive CHECK (row_version >= 1)
);
CREATE TRIGGER plc_connection_a_bump
    BEFORE UPDATE ON plc_connection
    FOR EACH ROW EXECUTE FUNCTION bump_row_version();
```

- The composite foreign key copies the platform of the machine, as in `recipe` (3.9). A record therefore cannot hold the fields of another platform. No command changes `machine.plc_platform` (ADR-0154 (m)).
- The range checks and the host checks mirror the value objects of `domain-model.md` 2. A storage test sends each boundary value through both. The value object `AmsNetId` checks the address of the mode `Ads`. The table checks it too, in `plc_connection_ams_net_id`.
- The domain refuses a bad value first. A check therefore fires only when the domain check was bypassed. `recipe-db` maps a check violation to `E-DB-003` (`reliability.md` 1.2). The table adds no trigger code.
- `plc_connection_rest_address` applies the address grammar of ADR-0230 (i) to the mode `RestApi`. The form pattern is the text of ADR-0230 (ia). The host part is the first group of that pattern, which `substring` reads. The domain, the in-memory store, and the check give the same answer for each case of one table.
- `plc_connection_a_bump` runs `bump_row_version` of 4.4, which also sets `updated_at`. The application never sets `row_version`. A machine without a record counts as `row_version` 0 for `SetPlcConnection` (section 6).
- A page query and `SetPlcConnection` read only `password_sealed IS NOT NULL`. Only `ExportPlcConnection` reads the ciphertext (section 6).
- The record is not part of the export documents v1 and v2 or of `content_sha256` (ADR-0154 (k)).
- `machine.db_number` of 3.1 holds the data block number (ADR-0156). `plc_connection.db_number` is a copy of it for a rollback (ADR-0156 (j)). Each command keeps the copy equal to `machine.db_number`. `recipe-db` writes the copy in SQL, and the domain never reads it. The copy writes no audit entry.
- This copy is the expand step. The rollback of the previous release follows the counts of ADR-0230 (l) and (m), because the shape of an S7 row with a mode changes. The trigger `plc_connection_sync_db_number` of 4.13 writes each number that the previous release saves into `machine.db_number` (ADR-0157). No release up to 0.8.0 saves its own number in the copy, because 0.7.1 has no `plc_connection` and 0.8.0 copies `machine.db_number` (ADR-0197 (d), (e)).
- A later contract change drops the trigger of 4.13 and its function, then drops `plc_connection.db_number` and relaxes `plc_connection_shape` (ADR-0156 (k), ADR-0157 (k)).

### 3.19 `machine_link_state`

The link state of a machine (ADR-0227). The row holds the last applied status report of the adapter for that machine. The table keeps no history of the reported states. The block belongs to `0020_machine_link.sql`, not to `0001_schema.sql` (section 8).

```sql
CREATE TABLE machine_link_state (
    -- One row per machine. The primary key also serves as the index of the foreign key.
    machine_id       UUID PRIMARY KEY REFERENCES machine (id),
    state            TEXT NOT NULL,
    -- The run of the adapter and the number of the report in that run.
    run_id           UUID NOT NULL,
    seq              BIGINT NOT NULL,
    -- The loaded recipe of the report. All three columns are NULL when the adapter does not know it.
    loaded_reference TEXT,
    loaded_version   INTEGER,
    loaded_sha256    TEXT,
    reported_by      UUID NOT NULL REFERENCES app_user (id),
    -- Time of the last applied report. It also serves as updated_at (section 1.1).
    received_at      TIMESTAMPTZ NOT NULL,
    CONSTRAINT machine_link_state_state_value
        CHECK (state IN ('ready_for_changeover', 'running', 'stopped', 'fault')),
    CONSTRAINT machine_link_state_seq_nonnegative CHECK (seq >= 0),
    CONSTRAINT machine_link_state_loaded_all_or_none CHECK (
        (loaded_reference IS NULL AND loaded_version IS NULL AND loaded_sha256 IS NULL)
        OR (loaded_reference IS NOT NULL AND loaded_version IS NOT NULL AND loaded_sha256 IS NOT NULL)
    ),
    -- Same pattern as recipe_reference_format (3.9).
    CONSTRAINT machine_link_state_loaded_reference_format
        CHECK (loaded_reference ~ '^[A-Z0-9][A-Z0-9_-]{0,49}$'),
    CONSTRAINT machine_link_state_loaded_version_positive CHECK (loaded_version >= 1),
    -- Same grammar as recipe_version_hash_format (3.10).
    CONSTRAINT machine_link_state_loaded_sha256_format CHECK (loaded_sha256 ~ '^[0-9a-f]{64}$')
);
CREATE INDEX machine_link_state_reported_by_idx ON machine_link_state (reported_by);
```

Columns and checks:

- `machine_id` is the primary key and the foreign key to `machine`. The primary key also serves as the index of the foreign key. No write changes `machine_id`.
- A `CHECK` limits `state` to `ready_for_changeover`, `running`, `stopped`, and `fault`.
- `run_id` identifies the run of the adapter. The adapter makes a new value at each start. `seq` is the number of the report in that run.
- A `CHECK` requires `seq >= 0`.
- `loaded_reference`, `loaded_version`, and `loaded_sha256` hold the loaded recipe that the adapter reports. A `CHECK` requires all three columns or none of them.
- A `CHECK` gives `loaded_reference` the pattern of `recipe_reference_format` (3.9). A `CHECK` requires `loaded_version >= 1`.
- A `CHECK` limits `loaded_sha256` to 64 lower-case hexadecimal digits, as `recipe_version_hash_format` does (3.10).
- The three loaded columns have no foreign key. The adapter can report a recipe that the editor does not know. The panel then shows "unknown recipe".
- `reported_by` is the foreign key to the `app_user` row of the account that sent the report. It has an index.
- `received_at` is the time of the last applied report. It also serves as `updated_at` (1.1).

Rules of the writes:

- `ReportMachineState` is an adapter report, not a command. It writes through the port `MachineLinkStore::record` in its own short transaction, with no audit entry (ADR-0227).
- The write is an upsert. It sets `received_at = GREATEST(received_at, now())`. A report that waits for a lock thus never moves the time back.
- A report of the stored `run_id` and the stored account replaces the row only with a higher `seq`.
- A report of another `run_id` or another account replaces the row only when the stored row is stale.
- A row is stale when `now()` is equal to or later than `received_at + machine_link.stale_after` (`reliability.md` 7.11). Otherwise the row is fresh.
- The effective link state is `no_link` when the machine has no row or a stale row. Otherwise it is the stored `state`. Only queries compute it, and no job writes it.
- `recipe_app` gets `INSERT`, `SELECT`, and `UPDATE` on every column except `machine_id` (5.2). It gets no `DELETE`.
- The table has no trigger. The domain refuses a bad value first. `recipe-db` maps a check violation to `E-DB-003` (`reliability.md` 1.2).
- A report of the stored account changes no indexed column. PostgreSQL can therefore make the update a HOT update.

### 3.20 `load_request`

A load request asks the adapter to load one approved version into the PLC of one machine (ADR-0227). A person makes the request with `RequestRecipeLoad`. The adapter claims the request and reports its result. A request is business history. The block belongs to `0020_machine_link.sql`, not to `0001_schema.sql` (section 8).

```sql
CREATE TABLE load_request (
    -- The load form gives the id, so the table has no default (section 1.1).
    id                UUID PRIMARY KEY,
    machine_id        UUID NOT NULL REFERENCES machine (id),
    recipe_version_id UUID NOT NULL REFERENCES recipe_version (id),
    -- The content_sha256 of the approved version at the time of the request.
    content_sha256    TEXT NOT NULL,
    requested_by      UUID NOT NULL REFERENCES app_user (id),
    requested_at      TIMESTAMPTZ NOT NULL,
    -- requested_at + machine_link.claim_timeout (reliability.md 7.11).
    claim_deadline    TIMESTAMPTZ NOT NULL,
    -- The seven stored states. The triggers 4.15 and 4.16 check the pairs and the columns of each state.
    state             TEXT NOT NULL,
    claimed_by        UUID REFERENCES app_user (id),
    claimed_at        TIMESTAMPTZ,
    result_deadline   TIMESTAMPTZ,
    ended_at          TIMESTAMPTZ,
    released_by       UUID REFERENCES app_user (id),
    released_at       TIMESTAMPTZ,
    reported_at       TIMESTAMPTZ,
    -- The received body: the parsed body of the first result, never the raw text.
    received_outcome  TEXT,
    received_sha256   TEXT,
    received_reason   TEXT,
    received_written  TEXT,
    vendor_code       BIGINT,
    -- The stored outcome of failed.
    reason            TEXT,
    written           TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT load_request_state_value CHECK (
        state IN ('pending', 'claimed', 'succeeded', 'failed', 'cancelled', 'expired', 'released')
    ),
    -- Same grammar as recipe_version_hash_format (3.10).
    CONSTRAINT load_request_content_sha256_format CHECK (content_sha256 ~ '^[0-9a-f]{64}$'),
    CONSTRAINT load_request_received_sha256_format CHECK (received_sha256 ~ '^[0-9a-f]{64}$'),
    CONSTRAINT load_request_received_outcome_value CHECK (received_outcome IN ('succeeded', 'failed')),
    -- The eight reasons of the adapter (ADR-0227).
    CONSTRAINT load_request_received_reason_value CHECK (
        received_reason IN ('machine_not_ready', 'interlock_refused', 'plc_unreachable', 'write_failed',
                            'verify_failed', 'document_changed', 'adapter_restarted', 'other')
    ),
    -- The same reasons and hash_mismatch. Only the editor sets hash_mismatch.
    CONSTRAINT load_request_reason_value CHECK (
        reason IN ('machine_not_ready', 'interlock_refused', 'plc_unreachable', 'write_failed',
                   'verify_failed', 'document_changed', 'adapter_restarted', 'other', 'hash_mismatch')
    ),
    CONSTRAINT load_request_written_value CHECK (written IN ('none', 'partial', 'all', 'unknown')),
    CONSTRAINT load_request_received_written_value
        CHECK (received_written IN ('none', 'partial', 'all', 'unknown')),
    -- The range of u32.
    CONSTRAINT load_request_vendor_code_range CHECK (vendor_code BETWEEN 0 AND 4294967295)
);
CREATE INDEX load_request_machine_id_requested_at_idx ON load_request (machine_id, requested_at);
-- The last finished request of a machine. The expression is the finish time of a stored final state.
-- A request in the stored state pending or claimed has no finish time here. The read GetMachineLink
-- adds the overdue pending request from the partial unique index below (section 3.20).
CREATE INDEX load_request_machine_id_finished_at_idx ON load_request (
    machine_id,
    (CASE state
         WHEN 'succeeded' THEN reported_at
         WHEN 'failed' THEN reported_at
         WHEN 'cancelled' THEN ended_at
         WHEN 'expired' THEN ended_at
         WHEN 'released' THEN released_at
     END) DESC,
    requested_at DESC,
    id DESC
) WHERE state IN ('succeeded', 'failed', 'cancelled', 'expired', 'released');
CREATE INDEX load_request_recipe_version_id_idx ON load_request (recipe_version_id);
CREATE INDEX load_request_requested_by_idx ON load_request (requested_by);
CREATE INDEX load_request_claimed_by_idx ON load_request (claimed_by);
CREATE INDEX load_request_released_by_idx ON load_request (released_by);
-- One active request per machine. A claimed request that the adapter lost is still active.
CREATE UNIQUE INDEX load_request_machine_id_active_unique ON load_request (machine_id)
    WHERE state IN ('pending', 'claimed');
CREATE TRIGGER load_request_set_updated_at
    BEFORE UPDATE ON load_request FOR EACH ROW EXECUTE FUNCTION set_updated_at();
```

Identity columns:

- The identity columns are `id`, `machine_id`, `recipe_version_id`, `content_sha256`, `requested_by`, `requested_at`, and `claim_deadline`. The insert sets them, and no write changes them after that.
- `id` has no default (1.1). `RequestRecipeLoad` inserts the `load_request_id` of the load form as `id`.
- `machine_id` is the foreign key to `machine`. `recipe_version_id` is the foreign key to `recipe_version`. `requested_by` is the foreign key to `app_user`.
- `content_sha256` holds the `content_sha256` of the approved version at the time of the request.
- `claim_deadline` is `requested_at + machine_link.claim_timeout` (`reliability.md` 7.11).

Columns of the state:

- A `CHECK` limits `state` to the seven stored states `pending`, `claimed`, `succeeded`, `failed`, `cancelled`, `expired`, and `released`.
- The claimant columns are `claimed_by` and `claimed_at`. The claim sets both columns, and no write changes them after that. `claimed_by` is a foreign key to `app_user`.
- The claim sets `result_deadline` to `claimed_at + machine_link.result_timeout`.
- A lease is a status report of the claimant that names the claim. Each lease sets `result_deadline = GREATEST(result_deadline, now() + machine_link.result_timeout)`.
- `ended_at` records the move to `cancelled` or to a stored `expired`.
- The release columns are `released_by` and `released_at`. Only the transition `claimed` to `released` sets them, both together. After the release, no write changes them. A late result keeps them.
- `released_by` is a foreign key to `app_user`.
- The result columns are `reported_at`, the received body, `reason`, and `written`. The first result sets them.
- The received body is `received_outcome`, `received_sha256`, `received_reason`, `received_written`, and `vendor_code`. It holds the parsed body of the result, never the raw text.
- A repeated result compares its parsed body with the received body, not with the stored outcome.
- `reason` and `written` hold the stored outcome of `failed`. A `succeeded` result with a hash other than `content_sha256` gets `failed`, `hash_mismatch`, and `written` `all`.
- The trigger with the function `set_updated_at` of 3.0 sets `updated_at` at each update.

Checks of the values:

- A `CHECK` limits `content_sha256` and `received_sha256` to 64 lower-case hexadecimal digits.
- A `CHECK` limits `received_outcome` to `succeeded` and `failed`.
- A `CHECK` limits `received_reason` to the eight reasons of the adapter. These are `machine_not_ready`, `interlock_refused`, `plc_unreachable`, `write_failed`, `verify_failed`, `document_changed`, `adapter_restarted`, and `other`.
- A `CHECK` limits `reason` to the same eight reasons and `hash_mismatch`. Only the editor sets `hash_mismatch`.
- A `CHECK` limits `written` and `received_written` to `none`, `partial`, `all`, and `unknown`.
- A `CHECK` limits `vendor_code` to the range 0 to 4 294 967 295.

Indexes:

- An index on `(machine_id, requested_at)` serves the foreign key of `machine_id` and the reads of `GetMachineLink`.
- A partial index on `(machine_id, finish time, requested_at, id)` serves the last finished request of `GetMachineLink`. The finish time is the expression of the stored final states in the index definition. The read finds an overdue `pending` request through the partial unique index below.
- `recipe_version_id`, `requested_by`, `claimed_by`, and `released_by` each have an index.
- A partial unique index permits one row per machine in the stored state `pending` or `claimed`. A second such row gives `23505`.

Effective states and deadlines:

- `domain-model.md` section 2.5 defines the effective states and the active request. No write stores `unknown`.
- The partial unique index covers an active request in the effective state `unknown`, because `unknown` is a stored `claimed`.
- The use cases compare each deadline with `now()` of their transaction. The triggers check no deadline.

Triggers and grants:

- The insert trigger `load_request_insert` and the update trigger `load_request_transition` of sections 4.15 and 4.16 check the transition table of ADR-0227 and the columns of each state.
- `recipe_app` gets no `UPDATE` grant on an identity column, on `created_at`, or on `updated_at` (5.2). It gets no `DELETE`.
- An update of an identity column by `recipe_app` therefore gives `42501`. The trigger code covers a writer with the grant.

## 4. Triggers and functions

All trigger functions are `LANGUAGE plpgsql` with `SET search_path = pg_catalog, public, pg_temp`. The `SECURITY DEFINER` functions of 4.9 and 4.12 also schema-qualify every name. Each one raises with `ERRCODE = 'check_violation'` (SQLSTATE 23514) and a message that starts with an error code from the trigger ranges of `reliability.md` section 1.2. `recipe-db` maps the code to `StorageError::Constraint { code, message }` of `recipe-app`. A trigger fires only when the domain check was bypassed. It is a defence in depth, not the first line.

### 4.1 `enforce_version_mutable` (I3)

Rows of `parameter`, `parameter_limit`, and `parameter_translation` can change only while the version is a live draft. The function locks the version row with `FOR SHARE`, so a concurrent `ApproveVersion` (which holds `FOR UPDATE`) and a parameter write cannot interleave. A cascaded child delete whose parent is already gone returns `OLD`.

```sql
CREATE FUNCTION enforce_version_mutable() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_old UUID;
    v_new UUID;
    v     UUID;
BEGIN
    IF TG_TABLE_NAME = 'parameter' THEN
        IF TG_OP <> 'INSERT' THEN v_old := OLD.recipe_version_id; END IF;
        IF TG_OP <> 'DELETE' THEN v_new := NEW.recipe_version_id; END IF;
    ELSE
        -- Child tables carry recipe_version_id. No parent lookup is needed.
        IF TG_OP <> 'INSERT' THEN
            v_old := OLD.recipe_version_id;
            IF TG_OP = 'DELETE'
               AND NOT EXISTS (SELECT 1 FROM parameter p WHERE p.id = OLD.parameter_id) THEN
                RETURN OLD;   -- cascade from a parent DELETE that already passed this check
            END IF;
        END IF;
        IF TG_OP <> 'DELETE' THEN v_new := NEW.recipe_version_id; END IF;
    END IF;

    IF TG_OP = 'UPDATE' AND v_old IS DISTINCT FROM v_new THEN
        RAISE EXCEPTION 'E-RCP-030 row cannot move to another version'
            USING ERRCODE = 'check_violation';
    END IF;

    FOREACH v IN ARRAY ARRAY[v_old, v_new] LOOP
        CONTINUE WHEN v IS NULL;
        PERFORM 1 FROM recipe_version
        WHERE id = v AND status = 'draft' AND deleted_at IS NULL
        FOR SHARE;
        IF NOT FOUND THEN
            RAISE EXCEPTION 'E-RCP-031 version % is not a live draft', v
                USING ERRCODE = 'check_violation';
        END IF;
    END LOOP;
    RETURN COALESCE(NEW, OLD);
END;
$$;

CREATE TRIGGER parameter_mutable
    BEFORE INSERT OR UPDATE OR DELETE ON parameter
    FOR EACH ROW EXECUTE FUNCTION enforce_version_mutable();
CREATE TRIGGER parameter_limit_mutable
    BEFORE INSERT OR UPDATE OR DELETE ON parameter_limit
    FOR EACH ROW EXECUTE FUNCTION enforce_version_mutable();
CREATE TRIGGER parameter_translation_mutable
    BEFORE INSERT OR UPDATE OR DELETE ON parameter_translation
    FOR EACH ROW EXECUTE FUNCTION enforce_version_mutable();
```

### 4.2 `enforce_type_platform` (I6)

```sql
CREATE FUNCTION enforce_type_platform() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_platforms      TEXT[];
    v_type_machine   UUID;
    v_recipe_machine UUID;
BEGIN
    SELECT t.platforms, t.machine_id INTO v_platforms, v_type_machine
    FROM plc_type t WHERE t.id = NEW.plc_type_id;

    IF NOT (NEW.plc_platform = ANY (v_platforms)) THEN
        RAISE EXCEPTION 'E-PLT-031 type % does not exist on platform %',
            NEW.plc_type_id, NEW.plc_platform USING ERRCODE = 'check_violation';
    END IF;

    SELECT r.machine_id INTO v_recipe_machine
    FROM recipe_version v JOIN recipe r ON r.id = v.recipe_id
    WHERE v.id = NEW.recipe_version_id;

    IF v_type_machine IS NOT NULL AND v_type_machine <> v_recipe_machine THEN
        RAISE EXCEPTION 'E-PLT-032 type % belongs to another machine', NEW.plc_type_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER parameter_type_platform
    BEFORE INSERT OR UPDATE OF plc_type_id, plc_platform ON parameter
    FOR EACH ROW EXECUTE FUNCTION enforce_type_platform();
```

### 4.3 `enforce_unit_machine` (I15)

```sql
CREATE FUNCTION enforce_unit_machine() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_unit_machine   UUID;
    v_recipe_machine UUID;
BEGIN
    SELECT u.machine_id INTO v_unit_machine FROM unit u WHERE u.id = NEW.unit_id;
    SELECT r.machine_id INTO v_recipe_machine
    FROM recipe_version v JOIN recipe r ON r.id = v.recipe_id
    WHERE v.id = NEW.recipe_version_id;

    IF v_unit_machine IS DISTINCT FROM v_recipe_machine THEN
        RAISE EXCEPTION 'E-RCP-032 unit % is not in the machine of the recipe', NEW.unit_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER parameter_unit_machine
    BEFORE INSERT OR UPDATE OF unit_id, recipe_version_id ON parameter
    FOR EACH ROW EXECUTE FUNCTION enforce_unit_machine();
```

### 4.4 `bump_row_version` (I12)

```sql
CREATE FUNCTION bump_row_version() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    NEW.row_version := OLD.row_version + 1;
    NEW.updated_at := now();
    RETURN NEW;
END;
$$;

CREATE TRIGGER recipe_version_a_bump
    BEFORE UPDATE ON recipe_version
    FOR EACH ROW EXECUTE FUNCTION bump_row_version();
```

The application never sets `row_version`. The use case locks the version row `FOR UPDATE` and compares `row_version` with the expected value. A mismatch is `ConcurrentEdit`. Then the touch statement of section 6 updates the row, and this trigger increments `row_version`. Triggers of one event fire in name order. `recipe_version_a_bump` therefore fires before `recipe_version_b_transition`, because `a_bump` sorts before `b_transition`.

### 4.5 `machine_platform_frozen`

The composite FK of 3.9 already blocks a platform change when a recipe exists. This trigger gives a clear error code instead of a generic FK violation.

```sql
CREATE FUNCTION machine_platform_frozen() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    IF NEW.plc_platform <> OLD.plc_platform
       AND EXISTS (SELECT 1 FROM recipe WHERE machine_id = OLD.id) THEN
        RAISE EXCEPTION 'E-PLT-030 machine % has recipes, platform is frozen', OLD.code
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER machine_platform_frozen
    BEFORE UPDATE OF plc_platform ON machine
    FOR EACH ROW EXECUTE FUNCTION machine_platform_frozen();
```

### 4.6 `plc_type_immutable` (ADR-0006)

A type row and its members never change. Members can be inserted only in the transaction that created the struct row. A member insert passes only when `xmin` of the struct row equals `pg_current_xact_id()::xid` and `created_at` equals `now()` (ADR-0212). The column-level INSERT grant of section 5 excludes `created_at`, so the application cannot set it. A deferred constraint trigger requires at least one member at commit.

```sql
CREATE OR REPLACE FUNCTION plc_type_immutable() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_kind    TEXT;
    v_created TIMESTAMPTZ;
    v_xmin    xid;
BEGIN
    IF TG_OP IN ('UPDATE', 'DELETE') THEN
        RAISE EXCEPTION 'E-PLT-033 % rows are immutable', TG_TABLE_NAME
            USING ERRCODE = 'check_violation';
    END IF;
    -- INSERT on plc_type_member only.
    SELECT kind, created_at, xmin INTO v_kind, v_created, v_xmin
    FROM plc_type WHERE id = NEW.struct_type_id;
    -- E-PLT-035 fits a missing row: a type that is not visible is not a struct.
    IF NOT FOUND OR v_kind IS DISTINCT FROM 'struct' THEN
        RAISE EXCEPTION 'E-PLT-035 type % is not a struct', NEW.struct_type_id
            USING ERRCODE = 'check_violation';
    END IF;
    -- The xmin test refuses a second transaction with the same start time.
    -- The created_at test refuses an old struct whose 32-bit xmin matches after a wraparound.
    IF v_xmin IS DISTINCT FROM pg_current_xact_id()::xid
       OR v_created IS DISTINCT FROM now()
    THEN
        RAISE EXCEPTION 'E-PLT-034 members of type % are closed', NEW.struct_type_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER plc_type_immutable
    BEFORE UPDATE OR DELETE ON plc_type
    FOR EACH ROW EXECUTE FUNCTION plc_type_immutable();
CREATE TRIGGER plc_type_member_immutable
    BEFORE INSERT OR UPDATE OR DELETE ON plc_type_member
    FOR EACH ROW EXECUTE FUNCTION plc_type_immutable();

-- A struct has at least one member at commit.
CREATE FUNCTION plc_type_struct_has_member() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    IF NEW.kind = 'struct'
       AND NOT EXISTS (SELECT 1 FROM plc_type_member WHERE struct_type_id = NEW.id) THEN
        RAISE EXCEPTION 'E-PLT-036 struct % has no member', NEW.id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;

CREATE CONSTRAINT TRIGGER plc_type_struct_has_member
    AFTER INSERT ON plc_type
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION plc_type_struct_has_member();
```

### 4.7 `recipe_version_transition` (I4, state machine of `domain-model.md` section 4)

Allowed updates: `draft → draft` (edits, token bump), `draft → approved`, `approved → retired`, and `deleted_at` set on a draft. Identity columns and approval columns are frozen once set. A discarded draft and a retired version never change.

```sql
CREATE FUNCTION recipe_version_transition() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    IF OLD.deleted_at IS NOT NULL
       OR OLD.status = 'retired'
       OR (NEW.id, NEW.recipe_id, NEW.plc_platform, NEW.number, NEW.based_on_version_id,
           NEW.created_by, NEW.created_at)
          IS DISTINCT FROM
          (OLD.id, OLD.recipe_id, OLD.plc_platform, OLD.number, OLD.based_on_version_id,
           OLD.created_by, OLD.created_at)
       OR NOT (   (OLD.status = 'draft'    AND NEW.status IN ('draft', 'approved'))
               OR (OLD.status = 'approved' AND NEW.status = 'retired'))
       OR (OLD.status <> 'draft'
           AND (NEW.approved_by, NEW.approved_at, NEW.change_note, NEW.content_sha256)
               IS DISTINCT FROM
               (OLD.approved_by, OLD.approved_at, OLD.change_note, OLD.content_sha256))
       OR (OLD.status = 'approved' AND NEW.deleted_at IS NOT NULL)
    THEN
        RAISE EXCEPTION 'E-RCP-033 illegal change of version %', OLD.id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER recipe_version_b_transition
    BEFORE UPDATE ON recipe_version
    FOR EACH ROW EXECUTE FUNCTION recipe_version_transition();
```

### 4.8 `freeze_identifiers`

Identifiers that appear in an export document cannot change while a non-draft version references the row. The column grants of section 5 already withhold `UPDATE` on these columns from `recipe_app`. This trigger protects against every other role.

```sql
CREATE FUNCTION freeze_identifiers() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_referenced BOOLEAN;
BEGIN
    IF TG_TABLE_NAME = 'machine' THEN
        IF NEW.code <> OLD.code THEN
            SELECT EXISTS (
                SELECT 1 FROM recipe r JOIN recipe_version v ON v.recipe_id = r.id
                WHERE r.machine_id = OLD.id AND v.status <> 'draft'
            ) INTO v_referenced;
            IF v_referenced THEN
                RAISE EXCEPTION 'E-PLT-037 code of machine % is frozen', OLD.code
                    USING ERRCODE = 'check_violation';
            END IF;
        END IF;
    ELSIF TG_TABLE_NAME = 'unit' THEN
        IF NEW.path <> OLD.path OR NEW.machine_id <> OLD.machine_id THEN
            SELECT EXISTS (
                SELECT 1 FROM parameter p JOIN recipe_version v ON v.id = p.recipe_version_id
                WHERE p.unit_id = OLD.id AND v.status <> 'draft'
            ) INTO v_referenced;
            IF v_referenced THEN
                RAISE EXCEPTION 'E-PLT-038 path of unit % is frozen', OLD.path
                    USING ERRCODE = 'check_violation';
            END IF;
        END IF;
    ELSIF TG_TABLE_NAME = 'recipe' THEN
        IF NEW.reference_number <> OLD.reference_number OR NEW.machine_id <> OLD.machine_id THEN
            SELECT EXISTS (
                SELECT 1 FROM recipe_version v WHERE v.recipe_id = OLD.id AND v.status <> 'draft'
            ) INTO v_referenced;
            IF v_referenced THEN
                RAISE EXCEPTION 'E-RCP-034 reference of recipe % is frozen', OLD.reference_number
                    USING ERRCODE = 'check_violation';
            END IF;
        END IF;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER machine_freeze_identifiers
    BEFORE UPDATE OF code ON machine FOR EACH ROW EXECUTE FUNCTION freeze_identifiers();
CREATE TRIGGER unit_freeze_identifiers
    BEFORE UPDATE OF path, machine_id ON unit FOR EACH ROW EXECUTE FUNCTION freeze_identifiers();
CREATE TRIGGER recipe_freeze_identifiers
    BEFORE UPDATE OF reference_number, machine_id ON recipe FOR EACH ROW EXECUTE FUNCTION freeze_identifiers();
```

### 4.9 `audit_hash_chain` (ADR-0022)

Every `audit_log` row carries `chain_seq`, `prev_hash`, and `entry_hash`. The trigger function locks the single row of `audit_chain_head` (3.16) with `FOR UPDATE`. This row lock serializes every insert into `audit_log`. A second writer waits for the commit of the first writer and then reads the committed head.

The function sets `chain_seq = last_seq + 1` and `entry_hash = sha256(prev_hash || canonical)`. Then it moves the head to the new row. A rollback also rolls back the head, so `chain_seq` has no gaps.

`canonical` is the text of a JSON object with a constant list of columns. Timestamps are epoch microseconds, so the text does not depend on the session `TimeZone`. The function `audit_canonical` builds the text. The trigger and the nightly check both call it.

`audit_owner` owns both functions and `audit_chain_head` (section 5.2). `SECURITY DEFINER` lets `recipe_app` run the trigger without a grant on `audit_chain_head`.

```sql
-- Canonical text of one audit row. The trigger and the check call the same function.
-- Timestamps are epoch microseconds. The text does not depend on TimeZone or DateStyle.
CREATE FUNCTION audit_canonical(a public.audit_log) RETURNS TEXT
LANGUAGE sql STABLE SET search_path = pg_catalog, public, pg_temp AS $$
    SELECT pg_catalog.jsonb_build_object(
        'chain_seq',      a.chain_seq,
        'occurred_at_us', (pg_catalog.extract('epoch', a.occurred_at)
                           OPERATOR(pg_catalog.*) 1000000::pg_catalog.numeric)::bigint,
        'actor_user_id',  a.actor_user_id,
        'action',         a.action,
        'aggregate_type', a.aggregate_type,
        'aggregate_id',   a.aggregate_id,
        'entity_type',    a.entity_type,
        'entity_id',      a.entity_id,
        'before_state',   a.before_state,
        'after_state',    a.after_state,
        'request_id',     a.request_id,
        'client_ip',      a.client_ip,
        'session_ref',    a.session_ref
    )::text;
$$;

CREATE FUNCTION audit_hash_chain() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_seq  BIGINT;
    v_prev BYTEA;
BEGIN
    -- The row lock serializes all audit inserts. It waits for the commit of the previous writer.
    SELECT h.last_seq, h.last_hash INTO STRICT v_seq, v_prev
    FROM public.audit_chain_head AS h
    WHERE h.singleton
    FOR UPDATE;

    NEW.chain_seq  := v_seq + 1;
    NEW.prev_hash  := v_prev;
    NEW.entry_hash := pg_catalog.sha256(
        COALESCE(v_prev, '\x'::bytea)
        || pg_catalog.convert_to(public.audit_canonical(NEW), 'UTF8'));

    UPDATE public.audit_chain_head
    SET last_seq = NEW.chain_seq, last_hash = NEW.entry_hash
    WHERE singleton;
    RETURN NEW;
END;
$$;
REVOKE EXECUTE ON FUNCTION audit_hash_chain() FROM PUBLIC;

CREATE TRIGGER audit_log_hash_chain
    BEFORE INSERT ON audit_log
    FOR EACH ROW EXECUTE FUNCTION audit_hash_chain();
```

The application sends `chain_seq`, `prev_hash`, and `entry_hash` as NULL. The trigger sets all three.

No login role holds `UPDATE` or `DELETE` on `audit_log` (section 5). After `0003_grants.sql`, `recipe_migrator` holds no privilege on the audit objects. It can get them only through `SET ROLE audit_owner` (section 5.1). The chain can therefore break only through the superuser or through a migration.

The nightly check finds such a break. ADR-0086 names the changes that it cannot find.

The supervised job `audit_chain_check` runs the check every night at `audit.check_time` (`reliability.md` 7.11). It also runs one catch-up check after a start (ADR-0060 (v), (w)):

- At the start, `audit.last_check_at` can be missing or older than `audit.catchup_age`. Then the job runs one more check after `audit.catchup_delay`.
- The nightly run and the catch-up share one loop and never overlap.
- The catch-up reads `audit.last_check_at` again before it starts. It skips the check when a newer check completed.
- The supervisor gives each run its `RunKind`. Only a run of kind `CatchUp` can skip. The nightly run never skips (ADR-0088 (b)).

Each check keeps no long snapshot, so it does not hold back VACUUM:

1. In one short `READ ONLY` transaction the job reads the head (`last_seq`, `last_hash`), the bounds of `audit_log`, and the anchor `audit.last_check_seq` (ADR-0086). `SET LOCAL statement_timeout` sets `audit.check_statement_timeout`. This run checks only the rows with `chain_seq <= $head_seq`. Later rows wait for the next run.
2. The job reads these rows in `chain_seq` order in batches. A batch ends at `audit.check_batch` rows or at `audit.check_batch_bytes` of `before_state` and `after_state`, whichever comes first. A batch holds at least one row.
3. Each batch is one statement in its own short `READ ONLY` transaction. `SET LOCAL statement_timeout` sets `audit.check_statement_timeout` for each batch.
4. The job carries the last `chain_seq` and the last `entry_hash` of a batch forward into the next batch.

```sql
-- Step 1, one short transaction: the end of the range of this run, the bounds of audit_log,
-- and the anchor (ADR-0086). The unique index audit_log_chain_seq_unique serves min and max.
-- An empty table gives NULL bounds. A missing anchor row gives NULL, which counts as 0.
BEGIN ISOLATION LEVEL READ COMMITTED READ ONLY;
SET LOCAL statement_timeout = '60s';   -- audit.check_statement_timeout
SELECT h.last_seq, h.last_hash,
       (SELECT min(a.chain_seq) FROM public.audit_log AS a)   AS min_seq,
       (SELECT max(a.chain_seq) FROM public.audit_log AS a)   AS max_seq,
       (SELECT s.value FROM public.app_setting AS s
        WHERE s.key = 'audit.last_check_seq')                 AS anchor
FROM public.audit_chain_head AS h WHERE h.singleton;
COMMIT;

-- Step 2, one short transaction per batch.
-- $after_seq and $after_hash are the last chain_seq and entry_hash of the previous batch
-- (0 and NULL for the first batch). $head_seq is last_seq of step 1.
-- $batch is audit.check_batch. $batch_bytes is audit.check_batch_bytes.
-- first_break is the first row that breaks the chain (E-AUD-002), or NULL.
-- last_clean is the chain_seq before first_break: the row before it, or $after_seq (ADR-0086 (e)).
BEGIN ISOLATION LEVEL READ COMMITTED READ ONLY;
SET LOCAL TimeZone = 'UTC';
SET LOCAL statement_timeout = '60s';   -- audit.check_statement_timeout
WITH sized AS (
    -- pg_column_size reads the stored size. It does not decompress the value.
    SELECT a.chain_seq,
           sum(COALESCE(pg_catalog.pg_column_size(a.before_state), 0)
               + COALESCE(pg_catalog.pg_column_size(a.after_state), 0))
               OVER (ORDER BY a.chain_seq) AS running_bytes
    FROM public.audit_log AS a
    WHERE a.chain_seq > $after_seq AND a.chain_seq <= $head_seq
    ORDER BY a.chain_seq
    LIMIT $batch
), bounds AS (
    -- The last row inside the byte bound. The first row always belongs to the batch.
    SELECT COALESCE(max(s.chain_seq) FILTER (WHERE s.running_bytes <= $batch_bytes),
                    min(s.chain_seq)) AS last_in_batch
    FROM sized AS s
), batch AS (
    SELECT a.chain_seq, a.prev_hash, a.entry_hash,
           pg_catalog.sha256(COALESCE(a.prev_hash, '\x'::bytea)
               || pg_catalog.convert_to(public.audit_canonical(a), 'UTF8')) AS recomputed
    FROM public.audit_log AS a CROSS JOIN bounds AS b
    WHERE a.chain_seq > $after_seq AND a.chain_seq <= b.last_in_batch
), chain AS (
    SELECT b.*,
           lag(b.chain_seq, 1, $after_seq)          OVER w AS previous_seq,
           lag(b.entry_hash, 1, $after_hash::bytea) OVER w AS previous_hash
    FROM batch AS b
    WINDOW w AS (ORDER BY b.chain_seq)
), checked AS (
    SELECT c.chain_seq, c.previous_seq, c.entry_hash,
           (c.chain_seq IS DISTINCT FROM c.previous_seq + 1
            OR c.prev_hash IS DISTINCT FROM c.previous_hash
            OR c.entry_hash IS DISTINCT FROM c.recomputed)  AS broken
    FROM chain AS c
)
-- previous_seq grows with chain_seq, so its minimum over the broken rows is the value at first_break.
SELECT min(chain_seq)    FILTER (WHERE broken)             AS first_break,
       min(previous_seq) FILTER (WHERE broken)             AS last_clean,
       count(*)                                            AS row_count,
       max(chain_seq)                                      AS last_seq,
       (array_agg(entry_hash ORDER BY chain_seq DESC))[1]  AS last_hash
FROM checked;
COMMIT;
```

Step 1 applies the rules of ADR-0086 (c) in this order. `H` is `last_seq`, and `A` is the anchor. The first rule that applies is the break and names its `chain_seq`:

1. `min_seq` is below 1. The break names `min_seq`.
2. `max_seq` is above `H`. The break names `max_seq`.
3. `H` is below `A`. The break names `H` + 1.
4. `H` is above 0, and `min_seq` is NULL or above 1. The break names 1.
5. `max_seq` is below `H`. The break names `max_seq` + 1.

An empty table with `H` = 0 has no break. After a break in step 1 the job reads no batch. A head with `H` above 0 and a NULL `last_hash` is no storage fault. The end check below names it as a break (ADR-0086 (d)).

The job repeats the batch statement while `first_break` is NULL, `row_count` is above 0, and `last_seq` is below `$head_seq`. The unique index `audit_log_chain_seq_unique` serves each batch as a range scan. A clean batch does not prove that the rows up to the head exist. After the last batch the job therefore compares the last `chain_seq` and `entry_hash` with `last_seq` and `last_hash` of step 1. For an empty table both pairs are 0 and NULL. A difference is a break:

- An end below `H` names the last `chain_seq` of the check + 1. With no checked row, that value is 1.
- An end equal to `H` with another hash names `H`. A head with `H` above 0 and a NULL `last_hash` gives this break, because every row has an `entry_hash`.
- A break inside a batch names `first_break`.

On a break the job stops and writes a `security_event` row of kind `audit_chain_broken` through `SecurityEventSink`. It records the state keys of the next paragraph. Then it returns `E-AUD-002` as `AppError::Audit(AuditError::ChainBroken)`, and the supervisor logs it (ADR-0089 (a)). The alerts job raises the alert (`reliability.md` 3.7).

A check is completed when it reaches the head of step 1 or a break. Then the job records `audit.last_check_seq` first and `audit.last_check_at` second, in `app_setting` through the port `MaintenanceStore` (3.17). A completed check is thus never announced before its anchor persists. The alerts job raises an alert when `audit.last_check_at` is older than `audit.max_check_age` (`reliability.md` 3.7).

The value of `audit.last_check_seq` is the end of a clean prefix: the last `chain_seq` up to which a completed check read the chain without a break. The value never decreases (ADR-0086 (e)):

- After a check without a break, the value is `H`.
- After a break inside a batch, the value is the larger value of `A` and `last_clean` of that batch.
- After a break at the end check with an end below `H`, the value is the larger value of `A` and the end. With no checked row, the end is 0.
- After a break at the end check with an end equal to `H`, the value is the larger value of `A` and `H` - 1.
- After a break in step 1, the value is `A`.

For example, the rows 1, 2, and 100 with the head 100 and the anchor 0 give a break at 100 with `last_clean` 2. The job records 2.

The anchor is not a start position. Each check starts at the first row, so no check skips a broken row (ADR-0073 (a)).

Note: `0007_audit_definer_operators.sql` replaces the body of this function (ADR-0098 (a)). The SQL block above is the text of `0002_triggers.sql`, which shipped and stays as it is. The new body gives the same results, so no existing hash changes.

### 4.10 `version_size_budget` (Assumption A26)

Statement-level triggers that count rows per version after an `INSERT`. Leaves per parameter are counted in the domain, because the count needs the resolved type tree.

```sql
CREATE FUNCTION version_size_budget() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_version UUID;
    v_count   BIGINT;
BEGIN
    FOR v_version IN SELECT DISTINCT recipe_version_id FROM inserted LOOP
        IF TG_TABLE_NAME = 'parameter' THEN
            SELECT count(*) INTO v_count FROM parameter WHERE recipe_version_id = v_version;
            IF v_count > 4000 THEN
                RAISE EXCEPTION 'E-RCP-035 version % has more than 4000 parameters', v_version
                    USING ERRCODE = 'check_violation';
            END IF;
        ELSE
            SELECT count(*) INTO v_count FROM parameter_limit WHERE recipe_version_id = v_version;
            IF v_count > 32768 THEN
                RAISE EXCEPTION 'E-RCP-036 version % has more than 32768 limit rows', v_version
                    USING ERRCODE = 'check_violation';
            END IF;
        END IF;
    END LOOP;
    RETURN NULL;
END;
$$;

CREATE TRIGGER parameter_size_budget
    AFTER INSERT ON parameter
    REFERENCING NEW TABLE AS inserted
    FOR EACH STATEMENT EXECUTE FUNCTION version_size_budget();
CREATE TRIGGER parameter_limit_size_budget
    AFTER INSERT ON parameter_limit
    REFERENCING NEW TABLE AS inserted
    FOR EACH STATEMENT EXECUTE FUNCTION version_size_budget();
```

### 4.11 Trigger error codes

`reliability.md` section 1.2 is the registry of every error code. This table maps each trigger code to its function. The `E-LNK` rows follow the check order of each function (4.15, 4.16). The first rule that fails gives the code.

| Code | Function | Condition | HTTP |
|---|---|---|---|
| `E-PLT-030` | 4.5 | Platform change on a machine with recipes | 409 |
| `E-PLT-031` | 4.2 | Type does not exist on the platform of the version | 422 |
| `E-PLT-032` | 4.2 | Type belongs to another machine | 422 |
| `E-PLT-033` | 4.6 | UPDATE or DELETE on `plc_type` or `plc_type_member` | 409 |
| `E-PLT-034` | 4.6 | Member insert outside the creating transaction | 409 |
| `E-PLT-035` | 4.6 | Member insert on a non-struct type | 422 |
| `E-PLT-036` | 4.6 | Struct committed without a member | 422 |
| `E-PLT-037` | 4.8 | Machine code change while referenced by a non-draft version | 409 |
| `E-PLT-038` | 4.8 | Unit path or machine change while referenced | 409 |
| `E-RCP-030` | 4.1 | Row moved to another version | 409 |
| `E-RCP-031` | 4.1 | Write to a version that is not a live draft | 409 |
| `E-RCP-032` | 4.3 | Unit is not in the machine of the recipe | 422 |
| `E-RCP-033` | 4.7 | Illegal version transition or frozen column changed | 409 |
| `E-RCP-034` | 4.8 | Reference number or machine change while referenced | 409 |
| `E-RCP-035` | 4.10 | More than 4 000 parameters in a version | 422 |
| `E-RCP-036` | 4.10 | More than 32 768 limit rows in a version | 422 |
| `E-RCP-037` | 4.14 | Insert of a version that is not a live draft with `row_version` 1 | 409 |
| `E-LNK-031` | 4.15 | A new row is not `pending`, or it has a column of a later state | 422 |
| `E-LNK-032` | 4.15 | The version does not exist or belongs to a recipe of another machine | 422 |
| `E-LNK-033` | 4.16 | A change of an identity column | 409 |
| `E-LNK-030` | 4.16 | A pair of states outside the transition table | 409 |
| `E-LNK-037` | 4.16 | A change of a set claimant column or of a set release column | 409 |
| `E-LNK-034` | 4.16 | Claimant columns, `result_deadline`, or release columns that do not fit the state | 422 |
| `E-LNK-035` | 4.16 | Result columns or `ended_at` that do not fit the state | 422 |
| `E-LNK-036` | 4.16 | A change of `result_deadline` outside the claim and the lease, or an earlier `result_deadline` | 409 |
| `E-AUD-002` | check of 4.9 | Hash chain break | 500. Raised by the nightly job `audit_chain_check`. Never returned to a user request |
| `E-AUD-003` | `security_event_guard` of 5.4 | An update of `security_event` that changes another column than `count`, or changes `count` by another value than 1 | 500. No command of the application causes it |

### 4.12 `security_event_purge` (ADR-0022)

`recipe_app` cannot delete `security_event` rows (section 3.8). The rows are kept 400 days (`security_event.retention`, `reliability.md` 7.11). This function deletes older rows, at most 5 000 rows per call (`security_event.purge_batch`). `audit_owner` owns it, and `recipe_app` can only execute it. The retention and the batch size are constants inside the function, so `recipe_app` cannot delete a recent row. A change of either value needs a migration.

The supervised job `cleanup` calls the function every `security_event.purge_interval` (`reliability.md` 2.4). Each call is one statement in its own transaction. The job calls the function again while it returns 5 000. No single statement therefore runs into `db.statement_timeout`.

```sql
CREATE FUNCTION security_event_purge() RETURNS BIGINT
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_deleted BIGINT;
BEGIN
    -- One batch: security_event.retention 400 days, security_event.purge_batch 5000 rows.
    -- The primary key gives the oldest rows first.
    DELETE FROM public.security_event
    WHERE id IN (
        SELECT e.id FROM public.security_event AS e
        WHERE e.occurred_at < pg_catalog.now() - INTERVAL '400 days'
        ORDER BY e.id
        LIMIT 5000);
    GET DIAGNOSTICS v_deleted = ROW_COUNT;
    RETURN v_deleted;
END;
$$;
REVOKE EXECUTE ON FUNCTION security_event_purge() FROM PUBLIC;
```

Note: `0007_audit_definer_operators.sql` replaces the body of this function (ADR-0098 (a)). The SQL block above is the text of `0002_triggers.sql`, which shipped and stays as it is. The new body gives the same results.


### 4.13 `plc_connection_sync_db_number` (ADR-0157)

This trigger exists only in the expand period of ADR-0156. `SetPlcConnection` of the previous release writes the data block number into `plc_connection` only. The trigger writes that number into `machine.db_number` in the same transaction. The new release writes the copy from `machine.db_number` (3.18), so the trigger changes no row on its writes. `SetPlcConnection` of 0.8.0 copies `machine.db_number`, so up to 0.8.0 only a direct write of `plc_connection.db_number` makes the trigger change a row (ADR-0197 (d), (e)).

```sql
CREATE FUNCTION plc_connection_sync_db_number() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    IF NEW.db_number IS NOT NULL THEN
        UPDATE machine SET db_number = NEW.db_number
        WHERE id = NEW.machine_id AND db_number IS DISTINCT FROM NEW.db_number;
    END IF;
    RETURN NULL;
END;
$$;

CREATE TRIGGER plc_connection_sync_db_number
    AFTER INSERT OR UPDATE OF db_number ON plc_connection
    FOR EACH ROW EXECUTE FUNCTION plc_connection_sync_db_number();
```

- The function runs as the role of the command. `recipe_app` has `UPDATE (db_number)` on `machine` (5.2). The trigger `machine_set_updated_at` of 3.1 sets `updated_at`.
- The function raises no error of its own, so 4.11 has no row for it. A number outside the platform range fails a range `CHECK` with SQLSTATE `23514`. `recipe-db` maps it to `E-DB-003`, and the transaction writes nothing.
- The command already holds `machine FOR NO KEY UPDATE` (section 6), so the `UPDATE` takes no new lock. The entry `PlcConnectionSet` holds the number, so the machine write adds no audit entry.

### 4.14 `recipe_version_insert_draft` (I4, ADR-0169)

A new row of `recipe_version` is a live draft with `row_version` 1. The trigger refuses every other new row, for every role. The `CHECK recipe_version_status_fields` of 3.10 then covers the approval columns and the hash of the new draft.

```sql
CREATE FUNCTION recipe_version_insert_draft() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    IF NEW.status IS DISTINCT FROM 'draft'
       OR NEW.row_version IS DISTINCT FROM 1
       OR NEW.deleted_at IS NOT NULL
    THEN
        RAISE EXCEPTION 'E-RCP-037 new version % is not a live draft', NEW.id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER recipe_version_insert_draft
    BEFORE INSERT ON recipe_version
    FOR EACH ROW EXECUTE FUNCTION recipe_version_insert_draft();
```

- The insert of `CreateVersion` (section 6) names none of the three columns. The column defaults of 3.10 therefore give a live draft with `row_version` 1.
- The trigger fires before the `CHECK` constraints of 3.10. A new row that is not a live draft therefore gets `E-RCP-037` and not the name of a `CHECK`.
- ADR-0169 (k) to (p) gives the `EXECUTE` grant of the function and its lines in the restore test.

### 4.15 `load_request_insert` (ADR-0227)

A new row of `load_request` (3.20) is a `pending` request for a version of a recipe of its own machine. The trigger fires `BEFORE INSERT ON load_request FOR EACH ROW` and refuses every other new row, for every role.

The trigger checks two rules in this order:

1. `E-LNK-031`: `state` is not `pending`, or a column outside the identity columns, `state`, `created_at`, and `updated_at` is not `NULL`.
2. `E-LNK-032`: the recipe of `recipe_version_id` belongs to a machine other than `machine_id`.

```sql
CREATE FUNCTION load_request_insert() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_machine UUID;
BEGIN
    IF NEW.state IS DISTINCT FROM 'pending'
       OR NEW.claimed_by IS NOT NULL
       OR NEW.claimed_at IS NOT NULL
       OR NEW.result_deadline IS NOT NULL
       OR NEW.ended_at IS NOT NULL
       OR NEW.released_by IS NOT NULL
       OR NEW.released_at IS NOT NULL
       OR NEW.reported_at IS NOT NULL
       OR NEW.received_outcome IS NOT NULL
       OR NEW.received_sha256 IS NOT NULL
       OR NEW.received_reason IS NOT NULL
       OR NEW.received_written IS NOT NULL
       OR NEW.vendor_code IS NOT NULL
       OR NEW.reason IS NOT NULL
       OR NEW.written IS NOT NULL
    THEN
        RAISE EXCEPTION 'E-LNK-031 new load request % is not a pending request without a later column', NEW.id
            USING ERRCODE = 'check_violation';
    END IF;

    SELECT r.machine_id INTO v_machine
    FROM recipe_version v JOIN recipe r ON r.id = v.recipe_id
    WHERE v.id = NEW.recipe_version_id;

    IF v_machine IS DISTINCT FROM NEW.machine_id THEN
        RAISE EXCEPTION 'E-LNK-032 version % is not a version of machine %', NEW.recipe_version_id, NEW.machine_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER load_request_insert
    BEFORE INSERT ON load_request
    FOR EACH ROW EXECUTE FUNCTION load_request_insert();
```

- Rule 1 covers the claimant columns, `result_deadline`, `ended_at`, the release columns, and the result columns. A `pending` row has none of them (4.16).
- Rule 2 reads `recipe_version.recipe_id` and `recipe.machine_id`. `recipe_app` has no `UPDATE` grant on either column (5.2), so the trigger takes no row lock.
- The trigger fires before the foreign key check. A `recipe_version_id` that does not exist therefore also gives `E-LNK-032`.
- The trigger also fires for the insert `ON CONFLICT (id) DO NOTHING` of `RequestRecipeLoad` (section 6). A new row that breaks a rule thus gives its code, also when its `id` exists.
- The trigger checks no deadline, no state of the version, and no state of the machine. The use case checks them first (ADR-0227).

### 4.16 `load_request_transition` (ADR-0227)

The trigger fires `BEFORE UPDATE ON load_request FOR EACH ROW`. It checks the pairs of stored states, the columns of each state, and the lease. It checks no deadline, because the deadlines are rules of the use cases (ADR-0227). A result after `result_deadline` therefore passes.

The transition table of ADR-0227 permits these pairs of `OLD.state` and `NEW.state`:

| `OLD.state` | `NEW.state` |
|---|---|
| `pending` | `claimed`, `cancelled`, `expired` |
| `claimed` | `claimed` (the lease), `succeeded`, `failed`, `released` |
| `released` | `succeeded`, `failed` |

Each stored state permits these columns. "Set" means `NOT NULL`, and "empty" means `NULL`:

| State | `claimed_by`, `claimed_at`, `result_deadline` | `released_by`, `released_at` | Result columns | `ended_at` |
|---|---|---|---|---|
| `pending` | empty | empty | empty | empty |
| `claimed` | set | empty | empty | empty |
| `released` | set | set | empty | empty |
| `succeeded`, `failed` | set | set after a release, otherwise empty | set as below | empty |
| `cancelled`, `expired` | empty | empty | empty | set |

The result columns of a stored outcome:

- `succeeded`: `reported_at` is set, `received_outcome` is `succeeded`, and `received_sha256` equals `content_sha256`. `received_reason`, `received_written`, `vendor_code`, `reason`, and `written` are empty.
- `failed` after a received failure: `received_outcome` is `failed`. `reported_at`, `received_reason`, and `received_written` are set. `received_sha256` is empty, and `vendor_code` can be set or empty.
- In that case `reason` equals `received_reason`, and `written` equals `received_written`.
- `failed` after a received success with another hash: `received_outcome` is `succeeded`, and `received_sha256` differs from `content_sha256`. `reported_at` is set.
- In that case `received_reason`, `received_written`, and `vendor_code` are empty, `reason` is `hash_mismatch`, and `written` is `all`.

The trigger checks six rules in this order. The first rule that fails gives the code:

1. `E-LNK-033`: `NEW` changes an identity column (3.20).
2. `E-LNK-030`: the pair of `OLD.state` and `NEW.state` is not in the transition table.
3. `E-LNK-037`: `OLD` holds a claimant column or a release column, and `NEW` changes that column.
4. `E-LNK-034`: the claimant columns, `result_deadline`, or the release columns of `NEW` do not fit the table of `NEW.state`. The rule also fails when a pair other than `claimed` to `released` sets a release column.
5. `E-LNK-035`: the result columns or `ended_at` of `NEW` do not fit the table of `NEW.state`, or the result columns do not fit the stored outcome.
6. `E-LNK-036`: `NEW` changes `result_deadline` outside the pairs `pending` to `claimed` and `claimed` to `claimed`. The rule also fails when a lease makes `result_deadline` earlier.

```sql
CREATE FUNCTION load_request_transition() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_claimant_set   BOOLEAN;
    v_claimant_empty BOOLEAN;
    v_release_set    BOOLEAN;
    v_release_empty  BOOLEAN;
    v_result_empty   BOOLEAN;
BEGIN
    IF NEW.id IS DISTINCT FROM OLD.id
       OR NEW.machine_id IS DISTINCT FROM OLD.machine_id
       OR NEW.recipe_version_id IS DISTINCT FROM OLD.recipe_version_id
       OR NEW.content_sha256 IS DISTINCT FROM OLD.content_sha256
       OR NEW.requested_by IS DISTINCT FROM OLD.requested_by
       OR NEW.requested_at IS DISTINCT FROM OLD.requested_at
       OR NEW.claim_deadline IS DISTINCT FROM OLD.claim_deadline
    THEN
        RAISE EXCEPTION 'E-LNK-033 identity of load request % cannot change', OLD.id
            USING ERRCODE = 'check_violation';
    END IF;

    IF (   (OLD.state = 'pending'  AND NEW.state IN ('claimed', 'cancelled', 'expired'))
        OR (OLD.state = 'claimed'  AND NEW.state IN ('claimed', 'succeeded', 'failed', 'released'))
        OR (OLD.state = 'released' AND NEW.state IN ('succeeded', 'failed'))) IS NOT TRUE
    THEN
        RAISE EXCEPTION 'E-LNK-030 load request % cannot change from % to %', OLD.id, OLD.state, NEW.state
            USING ERRCODE = 'check_violation';
    END IF;

    IF (OLD.claimed_by IS NOT NULL AND NEW.claimed_by IS DISTINCT FROM OLD.claimed_by)
       OR (OLD.claimed_at IS NOT NULL AND NEW.claimed_at IS DISTINCT FROM OLD.claimed_at)
       OR (OLD.released_by IS NOT NULL AND NEW.released_by IS DISTINCT FROM OLD.released_by)
       OR (OLD.released_at IS NOT NULL AND NEW.released_at IS DISTINCT FROM OLD.released_at)
    THEN
        RAISE EXCEPTION 'E-LNK-037 claim or release of load request % cannot change after it is set', OLD.id
            USING ERRCODE = 'check_violation';
    END IF;

    v_claimant_set := NEW.claimed_by IS NOT NULL AND NEW.claimed_at IS NOT NULL
                      AND NEW.result_deadline IS NOT NULL;
    v_claimant_empty := NEW.claimed_by IS NULL AND NEW.claimed_at IS NULL AND NEW.result_deadline IS NULL;
    v_release_set := NEW.released_by IS NOT NULL AND NEW.released_at IS NOT NULL;
    v_release_empty := NEW.released_by IS NULL AND NEW.released_at IS NULL;

    IF (CASE NEW.state
            WHEN 'claimed' THEN v_claimant_set AND v_release_empty
            WHEN 'released' THEN v_claimant_set AND v_release_set
            WHEN 'succeeded' THEN v_claimant_set AND (v_release_set OR v_release_empty)
            WHEN 'failed' THEN v_claimant_set AND (v_release_set OR v_release_empty)
            ELSE v_claimant_empty AND v_release_empty
        END
        AND (OLD.state = 'claimed' AND NEW.state = 'released'
             OR (NEW.released_by IS NOT DISTINCT FROM OLD.released_by
                 AND NEW.released_at IS NOT DISTINCT FROM OLD.released_at))) IS NOT TRUE
    THEN
        RAISE EXCEPTION 'E-LNK-034 claim, result deadline, or release of load request % does not fit state %',
            OLD.id, NEW.state
            USING ERRCODE = 'check_violation';
    END IF;

    v_result_empty := NEW.reported_at IS NULL AND NEW.received_outcome IS NULL
                      AND NEW.received_sha256 IS NULL AND NEW.received_reason IS NULL
                      AND NEW.received_written IS NULL AND NEW.vendor_code IS NULL
                      AND NEW.reason IS NULL AND NEW.written IS NULL;

    IF (CASE NEW.state
            WHEN 'pending' THEN v_result_empty AND NEW.ended_at IS NULL
            WHEN 'claimed' THEN v_result_empty AND NEW.ended_at IS NULL
            WHEN 'released' THEN v_result_empty AND NEW.ended_at IS NULL
            WHEN 'cancelled' THEN v_result_empty AND NEW.ended_at IS NOT NULL
            WHEN 'expired' THEN v_result_empty AND NEW.ended_at IS NOT NULL
            WHEN 'succeeded' THEN
                NEW.ended_at IS NULL
                AND NEW.reported_at IS NOT NULL
                AND NEW.received_outcome = 'succeeded'
                AND NEW.received_sha256 = NEW.content_sha256
                AND NEW.received_reason IS NULL AND NEW.received_written IS NULL
                AND NEW.vendor_code IS NULL AND NEW.reason IS NULL AND NEW.written IS NULL
            WHEN 'failed' THEN
                NEW.ended_at IS NULL
                AND NEW.reported_at IS NOT NULL
                AND ((NEW.received_outcome = 'failed'
                      AND NEW.received_sha256 IS NULL
                      AND NEW.received_reason IS NOT NULL
                      AND NEW.received_written IS NOT NULL
                      AND NEW.reason = NEW.received_reason
                      AND NEW.written = NEW.received_written)
                     OR (NEW.received_outcome = 'succeeded'
                         AND NEW.received_sha256 IS NOT NULL
                         AND NEW.received_sha256 <> NEW.content_sha256
                         AND NEW.received_reason IS NULL AND NEW.received_written IS NULL
                         AND NEW.vendor_code IS NULL
                         AND NEW.reason = 'hash_mismatch' AND NEW.written = 'all'))
            ELSE FALSE
        END) IS NOT TRUE
    THEN
        RAISE EXCEPTION 'E-LNK-035 result or end time of load request % does not fit state %',
            OLD.id, NEW.state
            USING ERRCODE = 'check_violation';
    END IF;

    IF (NEW.result_deadline IS DISTINCT FROM OLD.result_deadline
        AND NOT (OLD.state IN ('pending', 'claimed') AND NEW.state = 'claimed'))
       OR (OLD.state = 'claimed' AND NEW.state = 'claimed'
           AND NEW.result_deadline < OLD.result_deadline)
    THEN
        RAISE EXCEPTION 'E-LNK-036 result deadline of load request % cannot change in this way', OLD.id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER load_request_transition
    BEFORE UPDATE ON load_request
    FOR EACH ROW EXECUTE FUNCTION load_request_transition();
```

- Rule 1 covers a writer with an `UPDATE` grant on an identity column. `recipe_app` has no such grant (5.2), so its update of such a column gives `42501` before the trigger fires.
- Rule 2 refuses every update of a row in `succeeded`, `failed`, `cancelled`, or `expired`. A final row therefore never changes.
- Rule 3 keeps the claimant after the claim and the release columns after the release. A late result after a release keeps both release columns.
- Rule 4 refuses a claim without `claimed_by`, and a release with only one release column. It also refuses an update that sets `released_at` and keeps the state `claimed`.
- In rule 6, a lease is the pair `claimed` to `claimed`. Rule 6 permits a lease that keeps the old `result_deadline`. The rule of the lease in 3.20 uses `GREATEST`, so a report with a lock wait can write the same value.
- The function compares with `IS DISTINCT FROM`, so a change to or from `NULL` counts as a change.
- The function does not check `created_at` or `updated_at`. The trigger with the function `set_updated_at` of 3.0 sets `updated_at` (3.20).

## 5. Roles and grants

### 5.1 Roles

Roles are cluster-wide. Migrations never create roles. A production cluster gets its roles from one of two sources (ADR-0103 (k)). The first source is `deploy/db/initdb/01-roles.sh` on an empty volume. The second source is the checked globals file of a backup set in `restore-volume` (`reliability.md` 7.7). On an empty volume, the `db` container creates the roles once at first start from Docker secrets through `01-roles.sh`, which runs as the PostgreSQL superuser:

```sql
-- deploy/db/initdb/01-roles.sh (SQL body; passwords come from /run/secrets/*)
-- ADR-0031: a failed statement writes no password into the server log.
SET log_statement = 'none';
SET log_min_error_statement = 'panic';
SET log_min_duration_statement = -1;
SET log_transaction_sample_rate = 0;
SET log_min_duration_sample = -1;
CREATE ROLE recipe_migrator   LOGIN PASSWORD :'migrator_password';     -- owner of the schema
CREATE ROLE recipe_app        LOGIN PASSWORD :'app_password';          -- runtime, least privilege
CREATE ROLE recipe_backup     LOGIN PASSWORD :'backup_password';       -- pg_dump only
CREATE ROLE recipe_replicator LOGIN REPLICATION
                              PASSWORD :'replicator_password';         -- walarchive only
CREATE ROLE audit_owner       NOLOGIN;                                  -- owner of audit tables
GRANT pg_read_all_data TO recipe_backup;
-- ADR-0069: the function replication_state() of audit_owner reads pg_stat_replication
-- (section 5.5). recipe_app holds no pg_read_all_stats and reads no statement text.
GRANT pg_read_all_stats TO audit_owner WITH INHERIT TRUE;
-- ADR-0035: the server log holds no DETAIL with row values of a failed statement of recipe_app,
-- and no bind value of a slow statement.
ALTER ROLE recipe_app SET log_error_verbosity = 'terse';
ALTER ROLE recipe_app SET log_parameter_max_length = 0;
-- 0003 transfers the audit objects to audit_owner. ALTER ... OWNER TO needs membership
-- in the new owner. INHERIT FALSE: the migrator inherits no privilege of audit_owner.
GRANT audit_owner TO recipe_migrator WITH INHERIT FALSE;
CREATE DATABASE recipe OWNER recipe_migrator;
REVOKE TEMPORARY ON DATABASE recipe FROM PUBLIC;
REVOKE CONNECT ON DATABASE recipe FROM PUBLIC;
GRANT CONNECT ON DATABASE recipe TO recipe_migrator, recipe_app, recipe_backup;
-- ADR-0032: a normal session of a login role reaches no default database.
REVOKE CONNECT, TEMPORARY ON DATABASE postgres FROM PUBLIC;
REVOKE CONNECT, TEMPORARY ON DATABASE template1 FROM PUBLIC;
-- ADR-0034: only audit_owner can drop an audit object, also through the owner of public.
\connect recipe
CREATE SCHEMA audit_guard;
REVOKE ALL ON SCHEMA audit_guard FROM PUBLIC;
CREATE FUNCTION audit_guard.audit_objects_dropped() RETURNS event_trigger
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    v_object RECORD;
BEGIN
    FOR v_object IN SELECT * FROM pg_catalog.pg_event_trigger_dropped_objects() LOOP
        IF v_object.object_type IN ('table', 'function')
           AND v_object.address_names[pg_catalog.array_upper(v_object.address_names, 1)] IN (
               'audit_log', 'audit_chain_head', 'security_event',
               'audit_canonical', 'audit_hash_chain',
               'security_event_purge', 'security_event_guard',
               'replication_state')
           AND current_user <> 'audit_owner' THEN
            RAISE EXCEPTION 'audit object % can be dropped only by audit_owner',
                v_object.object_identity USING ERRCODE = 'insufficient_privilege';
        END IF;
    END LOOP;
END;
$$;
REVOKE EXECUTE ON FUNCTION audit_guard.audit_objects_dropped() FROM PUBLIC;
CREATE EVENT TRIGGER audit_objects_dropped ON sql_drop
    EXECUTE FUNCTION audit_guard.audit_objects_dropped();
```

The same script then writes a new `pg_hba.conf` in place of the catch-all line of the image (ADR-0069 (r) to (t)). One shared file in `deploy/db/` holds the lines and the function that writes them. It also holds the function that prints the two `REVOKE` statements of ADR-0032 above. `01-roles.sh` and `restore-volume` both source it, so no second copy exists (ADR-0103 (l), (m)). `COMPOSE_SUBNET` is the subnet of the network `backend`, set in `deploy/.env`. The file holds these lines in this order:

1. The socket line admits `postgres` only, with the method `peer`. Only a process of the system user `postgres` can log in through the socket.
2. The `host` lines admit `recipe_migrator`, `recipe_app`, and `recipe_backup` to the database `recipe`. Each line admits only `${COMPOSE_SUBNET}` with `scram-sha-256`.
3. One `host` line admits `recipe_replicator` to `replication` from `${COMPOSE_SUBNET}` with `scram-sha-256`.
4. The probe line `host recipe pg_isready 127.0.0.1/32 scram-sha-256` serves the healthcheck of `db` (ADR-0070 (q)).
5. A final line rejects every other connection.

No role `pg_isready` exists, and `01-roles.sh` never creates one. The probe ends at the password request of the server, so `db` writes no `FATAL` line. The superuser has no TCP login. The production script holds no test switch. The storage harness mounts a test-only init script that puts the host lines of the harness at the top of `pg_hba.conf` (ADR-0069 (u)).

`recipe_replicator` reads the Docker secret `replicator_password` (`secrets.replicator_password_file`, `reliability.md` 7.11). It has the `REPLICATION` attribute, no `CONNECT` grant on the database, and no grant on any table. The service `walarchive` uses it for `pg_receivewal` and for the weekly `pg_basebackup`. The `pg_hba.conf` line accepts it only for replication connections from the Compose subnet.

`01-roles.sh` runs only on an empty volume. For an older volume, the runbook gives the grant statements, the new guard function, and the new `pg_hba.conf` as the superuser (ADR-0069 (v)).

A cluster that `restore-volume` fills never runs `01-roles.sh` (ADR-0103 (h) to (n)). The roles, the database `recipe`, and the schema `audit_guard` with its event trigger come from the backup set. The roles are the roles of the set, not of the current script. `reliability.md` 7.7, "Restore into production", gives the `pg_hba.conf`, the `REVOKE` statements, and the passwords of such a cluster.

`recipe_migrator` is a member of `audit_owner` with `INHERIT FALSE`. The membership exists because PostgreSQL 16 allows `ALTER ... OWNER TO audit_owner` only to a member of `audit_owner`. The migrator does not inherit the privileges of `audit_owner`.

`0003_grants.sql` runs every grant on the audit objects first, while `recipe_migrator` still owns them. Then it transfers the ownership. The implicit privileges of the old owner move to the new owner, and `audit_owner` becomes the grantor of the earlier grants. After the transfer, `recipe_migrator` holds no privilege on the audit objects. `0003_grants.sql` does not use `SET ROLE`.

A later migration runs `SET ROLE audit_owner` for three purposes only. It creates an object that `audit_owner` owns, or it changes an audit object (section 5.5, ADR-0069 (m)). It can also write the audit rows of a data migration that changes catalog rows (sections 8 and 10). Only a migration file runs `SET ROLE`, and the same file runs `RESET ROLE`.

`audit_owner` holds no `CREATE` on `public` after `0003`. A statement such as `CREATE INDEX` or `CREATE OR REPLACE FUNCTION` on an audit object needs it. A new object of `audit_owner` needs it too (section 5.5). A migration with such a change runs five steps in one file:

1. `GRANT CREATE ON SCHEMA public TO audit_owner` (as `recipe_migrator`, the owner of the schema).
2. `SET ROLE audit_owner`.
3. The change.
4. `RESET ROLE`.
5. `REVOKE CREATE ON SCHEMA public FROM audit_owner`.

A concurrent index on an audit object is a runbook procedure, not a migration. A migration with `CREATE INDEX CONCURRENTLY` holds that one statement only (section 8), so it cannot run the five steps. The operator connects as `recipe_migrator` and runs the five steps in one `psql` session, with `CREATE INDEX CONCURRENTLY` as step 3 (`reliability.md` 7.10). The next migration records the index with `CREATE INDEX IF NOT EXISTS` as step 3 of the five steps. That migration needs an entry in the list `EXEMPT` of `deploy/ci/migration_rewrite.py` with the ADR that adds the index (ADR-0136).

Residual risk: the migrator credential can still run `SET ROLE audit_owner`. With that role it also gets the read rights of `pg_read_all_stats` (ADR-0069). The credential exists only inside the one-shot `migrate` container (ADR-0020).

The hash chain of 4.9 and the nightly check expose a changed row when the later hashes and the head stay unchanged. They do not expose every rewrite, and ADR-0022 and ADR-0086 name the limits. A full rewrite with recomputed hashes and a new head stays undetectable without an off-host copy.

A restore from backup also re-creates the roles from the globals dump of `reliability.md` section 7.7. That dump holds no password, so the restore sets the passwords from the secret files (ADR-0033).

The event trigger `audit_objects_dropped` stops a drop of an audit object by every role except `audit_owner`. It compares the object type and the bare name, so a rename of `public` no longer bypasses it (ADR-0034, ADR-0097).

A rename of `public` stays possible for `recipe_migrator`. After the rename, the migrator can create a new schema `public` with a look-alike `audit_log` that has no trigger. The application then writes new entries to that table, and the nightly check reads it. The real history stays in the renamed schema. This path adds no authority beyond `SET ROLE audit_owner`, which the migrator already has (ADR-0097).

### 5.2 Grants (`0003_grants.sql`, runs as `recipe_migrator`)

```sql
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO recipe_app, recipe_backup, audit_owner;

-- Step 1. Every GRANT on the audit objects runs first, while recipe_migrator owns them.
-- Read everything, now and for tables added by later migrations.
-- audit_chain_head gets SELECT only, through this statement.
GRANT SELECT ON ALL TABLES IN SCHEMA public TO recipe_app;
ALTER DEFAULT PRIVILEGES FOR ROLE recipe_migrator IN SCHEMA public
    GRANT SELECT ON TABLES TO recipe_app;
-- Audit tables: INSERT only. The identity columns need no sequence grant.
GRANT INSERT ON audit_log, security_event TO recipe_app;
-- The only path that deletes security_event rows (4.12).
GRANT EXECUTE ON FUNCTION security_event_purge() TO recipe_app;
-- The aggregated security_event rows increment count (3.8). No other column.
GRANT UPDATE (count) ON security_event TO recipe_app;

-- Step 2. Ownership transfer to audit_owner. No SET ROLE. ALTER ... OWNER TO needs
-- CREATE on the schema for the new owner. audit_owner holds CREATE only for these
-- statements. The grants of step 1 stay, and audit_owner becomes their grantor.
GRANT CREATE ON SCHEMA public TO audit_owner;
ALTER TABLE audit_log        OWNER TO audit_owner;
ALTER TABLE audit_chain_head OWNER TO audit_owner;
ALTER TABLE security_event   OWNER TO audit_owner;
ALTER FUNCTION audit_canonical(audit_log) OWNER TO audit_owner;
ALTER FUNCTION audit_hash_chain()         OWNER TO audit_owner;
ALTER FUNCTION security_event_purge()     OWNER TO audit_owner;
REVOKE CREATE ON SCHEMA public FROM audit_owner;
-- No REVOKE from recipe_migrator follows. The implicit privileges of the old owner
-- moved to audit_owner with the ownership.

-- Step 3. Grants on the tables that recipe_migrator keeps.
-- Inserts. Identity columns need no sequence grant.
GRANT INSERT ON machine, unit, plc_type_member, app_user, session, login_attempt,
                recipe, recipe_version, draft_editor, parameter, parameter_limit,
                parameter_translation, app_setting
    TO recipe_app;
-- plc_type: created_at is excluded so that trigger 4.6 can trust it.
GRANT INSERT (id, kind, name, platforms, size_bytes, string_length, leaf_class,
              element_type_id, dim_lower, dim_upper, machine_id, revision, supersedes_type_id)
    ON plc_type TO recipe_app;

-- Updates: column-level. Identifier and structure columns are not updatable.
GRANT UPDATE (name, archived_at, updated_at) ON machine TO recipe_app;
GRANT UPDATE (name, archived_at, updated_at) ON unit TO recipe_app;
GRANT UPDATE (name, deleted_at, updated_at) ON recipe TO recipe_app;
GRANT UPDATE (status, change_note, content_sha256, updated_at, approved_by, approved_at,
              retired_at, deleted_at) ON recipe_version TO recipe_app;
GRANT UPDATE (unit_id, tag, name_en, description_en, plc_type_id, s7_address, value, ordinal)
    ON parameter TO recipe_app;
GRANT UPDATE (min_value, max_value, max_length) ON parameter_limit TO recipe_app;
GRANT UPDATE (name, description) ON parameter_translation TO recipe_app;
GRANT UPDATE (role, password_hash, is_active, deactivated_at, session_epoch,
              must_change_password, updated_at) ON app_user TO recipe_app;
GRANT UPDATE (last_seen_at, expires_at, csrf_token) ON session TO recipe_app;
-- Login T2 marks its attempt as a success (section 6). No other column.
GRANT UPDATE (succeeded) ON login_attempt TO recipe_app;
GRANT UPDATE (value, updated_by, updated_at) ON app_setting TO recipe_app;

-- Deletes: only rows that are not business history.
GRANT DELETE ON session, login_attempt, draft_editor, parameter, parameter_limit,
                parameter_translation
    TO recipe_app;

-- No grant means denied:
--   audit_log, security_event : no UPDATE, no DELETE, no TRUNCATE (append-only for
--                               recipe_app, I13). Exception: UPDATE of security_event.count.
--                               security_event_purge() deletes old security_event rows
--                               as audit_owner (4.12)
--   audit_chain_head          : SELECT only. Trigger function 4.9 updates it as audit_owner
--   app_setting               : no DELETE
--   login_attempt             : UPDATE of succeeded only (Login T2)
--   plc_type, plc_type_member : no UPDATE, no DELETE (immutable)
--   machine, unit             : no DELETE (soft delete via archived_at)
--   app_user                  : no DELETE (soft delete via deactivated_at)
--   recipe, recipe_version    : no DELETE (soft delete via deleted_at, I14)
--   machine.plc_platform      : no UPDATE. No command changes it (I21, trigger 4.5)
--   machine.code, unit.path, recipe.reference_number, recipe.machine_id,
--   recipe_version.number, recipe_version.recipe_id, parameter.recipe_version_id,
--   parameter.parameter_key   : no UPDATE (frozen identifiers)
--   draft_editor              : no UPDATE
```

`recipe_app` has no `CREATE`, `TRUNCATE`, or `REFERENCES` privilege. `DELETE` on `parameter` and its children is allowed because trigger 4.1 limits it to a live draft. `row_version` is not in the UPDATE grant of `recipe_version`. Trigger 4.4 sets it. Trigger 4.14 limits the `INSERT` grant of `recipe_app` on `recipe_version` to a new draft (ADR-0169).

`0003_grants.sql` shipped, so the SQL block above stays as it is. Section 5.4 narrows the `INSERT` grant of `recipe_app` on `security_event` to columns and adds a guard trigger (ADR-0035). `0008_audit_log_insert_columns.sql` revokes the table-level `INSERT` on `audit_log` from `recipe_app`. It then grants `INSERT` on eleven columns only (ADR-0098 (b), (c)).

`0012_plc_connection.sql` grants the rights of `recipe_app` on `plc_connection` (section 3.18, ADR-0154). The default privilege of step 1 already gives `SELECT`, and the file states it again.

```sql
GRANT SELECT, INSERT ON plc_connection TO recipe_app;
-- Updates: the value columns and updated_at. id, machine_id, plc_platform, row_version,
-- and created_at get no UPDATE grant. Trigger plc_connection_a_bump sets row_version.
GRANT UPDATE (host, rack, slot, db_number, port, address, comm_mode, login,
              password_sealed, updated_at) ON plc_connection TO recipe_app;
-- No grant means denied:
--   plc_connection : no DELETE, no TRUNCATE
```

The `UPDATE` grant lets `recipe_app` lock a record `FOR UPDATE` and `FOR SHARE` (section 6).

`0013_machine_db_number.sql` adds the column `db_number` to the `UPDATE` grant of `recipe_app` on `machine` (section 3.1, ADR-0156). The updatable columns of `machine` are then `name`, `db_number`, `archived_at`, and `updated_at`.

```sql
GRANT UPDATE (db_number) ON machine TO recipe_app;
```

`0017_machine_string_encoding.sql` adds the column `string_encoding` to the `UPDATE` grant of `recipe_app` on `machine` (section 3.1, ADR-0202). The updatable columns of `machine` are then `name`, `db_number`, `string_encoding`, `archived_at`, and `updated_at`. `crates/recipe-db/tests/grants.expected` gets the row `machine.string_encoding|UPDATE`.

```sql
GRANT UPDATE (string_encoding) ON machine TO recipe_app;
```

The migration of ADR-0227 grants the rights of `recipe_app` on the two link tables (sections 3.19 and 3.20). The default privilege of step 1 already gives `SELECT`.

| Table | `INSERT` | `UPDATE` columns | No grant |
|---|---|---|---|
| `machine_link_state` | the table | `state`, `run_id`, `seq`, `loaded_reference`, `loaded_version`, `loaded_sha256`, `reported_by`, `received_at` | `UPDATE` of `machine_id`. `DELETE`, `TRUNCATE` |
| `load_request` | the table | `state`, `claimed_by`, `claimed_at`, `result_deadline`, `ended_at`, `released_by`, `released_at`, `reported_at`, `received_outcome`, `received_sha256`, `received_reason`, `received_written`, `vendor_code`, `reason`, `written` | `UPDATE` of the seven identity columns of 3.20, `created_at`, and `updated_at`. `DELETE`, `TRUNCATE` |

The migration `0020_machine_link.sql` runs these grants for `machine_link_state` (ADR-0227).

```sql
GRANT SELECT, INSERT ON machine_link_state TO recipe_app;
GRANT UPDATE (state, run_id, seq, loaded_reference, loaded_version, loaded_sha256, reported_by,
              received_at) ON machine_link_state TO recipe_app;
```

The migration `0020_machine_link.sql` runs these grants for `load_request` (ADR-0227).

```sql
GRANT SELECT, INSERT ON load_request TO recipe_app;
GRANT UPDATE (state, claimed_by, claimed_at, result_deadline, ended_at, released_by, released_at,
              reported_at, received_outcome, received_sha256, received_reason, received_written,
              vendor_code, reason, written) ON load_request TO recipe_app;
```

- No identity column gets an `UPDATE` grant. The identity column of `machine_link_state` is `machine_id`. The identity columns of `load_request` are the seven columns of 3.20.
- An update of an identity column by `recipe_app` therefore gives `42501`. The trigger of 4.16 covers a writer with the grant.
- The upsert of `ReportMachineState` sets every column of `machine_link_state` except `machine_id`. `ON CONFLICT DO UPDATE` needs the `UPDATE` grant on each column that it sets.
- The trigger with the function `set_updated_at` writes `load_request.updated_at`. A change of `NEW` in a trigger needs no column grant, so `updated_at` gets none.
- The `UPDATE` grant lets `recipe_app` lock a `load_request` row `FOR UPDATE` (section 6).
- `load_request` is business history, so `recipe_app` gets no `DELETE` on it (ADR-0227). `recipe_app` gets no `DELETE` on `machine_link_state` either (3.19).
- `crates/recipe-db/tests/grants.expected` gets one row for each grant of the table above (5.3).

The migration `0021_plc_comm_driver.sql` adds the column `plc_symbol` to the `UPDATE` grant of `recipe_app` on `parameter` (section 3.12, ADR-0231). The updatable columns of `parameter` are then `unit_id`, `tag`, `name_en`, `description_en`, `plc_type_id`, `s7_address`, `plc_symbol`, `value`, and `ordinal`. `crates/recipe-db/tests/grants.expected` gets the row `parameter.plc_symbol|UPDATE`.

```sql
GRANT UPDATE (plc_symbol) ON parameter TO recipe_app;
```

### 5.3 Grant test

CI starts a fresh cluster, runs `01-roles.sh`, and applies every migration of `migrations/` as `recipe_migrator`. A failed statement in `0003_grants.sql` therefore fails the job. Then a storage test (`reliability.md` section 6) runs as `recipe_app`. It compares `information_schema.role_table_grants`, `information_schema.role_column_grants`, and `information_schema.role_routine_grants` with a checked-in list in `crates/recipe-db/tests/grants.expected`.

The list holds every grant of 5.2, 5.4, and 5.5. It also holds the column grants `UPDATE (succeeded)` on `login_attempt`, `UPDATE (count)` on `security_event`, and the column `INSERT` grants of 5.4 on `security_event`. It holds the column `INSERT` grants of `audit_log` from 5.2 and no table-level `INSERT` on `audit_log` (ADR-0098 (d)). It holds the routine rows of `security_event_purge()` and `replication_state()` (ADR-0069 (q)). It holds no sequence grant.

The test checks with `has_function_privilege` that `PUBLIC`, `recipe_backup`, and `recipe_migrator` cannot run `replication_state()` (ADR-0069 (i)). It checks that `recipe_app` holds no `pg_read_all_stats` and that `audit_owner` holds it. A difference fails the test.

The test also reads `pg_auth_members` and checks that `recipe_migrator` is a member of `audit_owner` with `inherit_option = false`. It checks that `audit_owner` owns the audit objects and that `recipe_migrator` holds no privilege on them. It checks that `recipe_app` is not a superuser, owns no table, and cannot `SET ROLE` to any other role. It checks that `audit_owner` holds no `CREATE` on `public`. It checks that the guard list of the event trigger `audit_objects_dropped` names every table and function that `audit_owner` owns, and that a drop by `recipe_migrator` fails (ADR-0034). CI applies a test migration with the five steps of 5.1 and then runs the same check again.

The test also compares the rights of `PUBLIC` in the schema `public`. It reads four sources: the schema, the tables and sequences, the columns, and the functions and procedures. A default right counts as a right of `PUBLIC` unless a `REVOKE` changes it. Each `PUBLIC` line of `grants.expected` starts with `PUBLIC:`, for example `PUBLIC:set_updated_at()|EXECUTE`. The queries follow ADR-0127 (j) to (m).

### 5.4 Guard of `security_event` (`0005_security_event_guard.sql`)

The migration changes an audit object, so it runs the five steps of section 5.1 (ADR-0035). `recipe_app` then inserts only the columns that have no database default. The database sets `occurred_at` and the first `count` of each row. The trigger allows an update only when `count` grows by 1 and no other column changes. Any other update raises `E-AUD-003` with SQLSTATE `23514`. No command of the application causes it.

```sql
-- Step 1.
GRANT CREATE ON SCHEMA public TO audit_owner;
-- Step 2.
SET ROLE audit_owner;
-- Step 3. The REVOKE comes first, because it also revokes the column privileges of the table privilege.
REVOKE INSERT ON security_event FROM recipe_app;
GRANT INSERT (kind, login_hmac, user_id, client_ip, user_agent, request_id, detail)
    ON security_event TO recipe_app;
CREATE FUNCTION security_event_guard() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    IF NEW.count IS DISTINCT FROM (OLD.count OPERATOR(pg_catalog.+) 1)
       OR (pg_catalog.to_jsonb(NEW) OPERATOR(pg_catalog.-) 'count'::pg_catalog.text)
          IS DISTINCT FROM
          (pg_catalog.to_jsonb(OLD) OPERATOR(pg_catalog.-) 'count'::pg_catalog.text) THEN
        RAISE EXCEPTION 'E-AUD-003 security event % allows only count + 1', OLD.id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
REVOKE EXECUTE ON FUNCTION security_event_guard() FROM PUBLIC;
CREATE TRIGGER security_event_guard BEFORE UPDATE ON security_event
    FOR EACH ROW EXECUTE FUNCTION security_event_guard();
-- Step 4.
RESET ROLE;
-- Step 5.
REVOKE CREATE ON SCHEMA public FROM audit_owner;
```

The function is `SECURITY INVOKER`. A trigger runs its function without an `EXECUTE` check, as `audit_hash_chain` shows. `0007_audit_definer_operators.sql` replaces the body with the same results (section 5.6). The upsert of the aggregated kinds of section 3.8 still works: the arbiter columns need only `SELECT`, and the `SET` needs only `UPDATE (count)`. The guard list of the event trigger `audit_objects_dropped` (section 5.1) names the function.

### 5.5 Operations objects (`0006_operations.sql`)

The migration creates two objects that `audit_owner` owns, so it runs the five steps of section 5.1 (ADR-0069 (m)). Step 3 creates the index `security_event_occurred_at_idx` of section 3.8 and the function `replication_state()`.

- The index serves `security_event_purge()` and the two alert sums of `reliability.md` 3.7 (ADR-0069 (k)).
- A plain `CREATE INDEX` is permitted, because `security_event` is small at this release (ADR-0069 (l)). A storage test with 50 000 rows checks with `EXPLAIN` that the three statements use the index.
- The job `alerts` reads the replication condition of `reliability.md` 3.7 through the function (ADR-0068 (p), ADR-0069 (j)).
- The function reads only the row of `recipe_replicator` with `application_name = 'walarchive'`. The weekly base backup adds a second row of `recipe_replicator`, which the function ignores.
- `audit_owner` inherits `pg_read_all_stats` (section 5.1). The function is `SECURITY DEFINER`, so it reads `sent_lsn` as `audit_owner`.

```sql
-- Step 1.
GRANT CREATE ON SCHEMA public TO audit_owner;
-- Step 2.
SET ROLE audit_owner;
-- Step 3.
CREATE INDEX security_event_occurred_at_idx ON security_event (occurred_at);
-- One row. connected is false and lag_bytes is NULL when no row of walarchive exists.
-- A row without sent_lsn gives connected true and lag_bytes NULL (ADR-0090 (a)).
-- The lag is pg_current_wal_lsn() - sent_lsn (reliability.md 3.7, wal.max_lag_bytes).
CREATE FUNCTION replication_state(OUT connected BOOLEAN, OUT lag_bytes NUMERIC)
LANGUAGE sql SECURITY DEFINER
SET search_path = pg_catalog, public, pg_temp AS $$
    SELECT pg_catalog.count(r.pid) OPERATOR(pg_catalog.>) 0,
           pg_catalog.max(pg_catalog.pg_wal_lsn_diff(pg_catalog.pg_current_wal_lsn(), r.sent_lsn))
    FROM pg_catalog.pg_stat_replication AS r
    WHERE r.usename OPERATOR(pg_catalog.=) 'recipe_replicator'::pg_catalog.name
      AND r.application_name OPERATOR(pg_catalog.=) 'walarchive'::pg_catalog.text;
$$;
REVOKE EXECUTE ON FUNCTION replication_state() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION replication_state() TO recipe_app;
-- Step 4.
RESET ROLE;
-- Step 5.
REVOKE CREATE ON SCHEMA public FROM audit_owner;
```

After `0006`, `audit_owner` owns 8 tables and functions. The guard list of the event trigger `audit_objects_dropped` (section 5.1) names each of them, also the function (ADR-0069 (o)). Only the superuser can replace the guard function (ADR-0069 (p)).

### 5.6 Qualified operators of three audit functions (`0007_audit_definer_operators.sql`)

The migration replaces the bodies of `audit_hash_chain()` (section 4.9), `security_event_purge()` (section 4.12), and `security_event_guard()` (section 5.4). It runs the five steps of section 5.1 (ADR-0098 (a)). `0002_triggers.sql` shipped, so its text stays.

- Each operator becomes `OPERATOR(pg_catalog.<op>)`. `IN (subquery)` becomes `OPERATOR(pg_catalog.=) ANY (subquery)`.
- `a IS DISTINCT FROM b` also looks up the operator `=` in the `search_path`. The guard therefore uses `(a IS NULL) OPERATOR(pg_catalog.<>) (b IS NULL) OR COALESCE(a OPERATOR(pg_catalog.<>) b, false)`. The result is the same, also for `NULL`.
- A type with a normal name gets the schema `pg_catalog`. A type keyword of the SQL standard, such as `BIGINT`, needs no schema.
- Every `OPERATOR(...)` form has one precedence and groups from left to right. The migration therefore keeps the old grouping with parentheses.
- The two definer functions repeat `SECURITY DEFINER` and `SET search_path = pg_catalog, public, pg_temp`. Without them, `CREATE OR REPLACE FUNCTION` resets both.
- `security_event_guard()` stays `SECURITY INVOKER` and repeats the `search_path`.
- `CREATE OR REPLACE FUNCTION` keeps the owner and the ACL. The results do not change, so no hash of an existing entry changes. The trigger `security_event_guard` keeps its binding.
- A storage test scans the body of every function that `audit_owner` owns and finds no bare operator (ADR-0098 (f)). A second test reads `pg_proc` of the three functions and finds the same attributes, owner, and ACL (ADR-0098 (g)). A third test shows on a table of values that the `IS DISTINCT FROM` form gives the same result as the old text, also for `NULL`.

```sql
-- Step 1.
GRANT CREATE ON SCHEMA public TO audit_owner;
-- Step 2.
SET ROLE audit_owner;
-- Step 3. CREATE OR REPLACE keeps the owner and the ACL. SECURITY DEFINER and the search_path repeat.
CREATE OR REPLACE FUNCTION audit_hash_chain() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_seq  BIGINT;
    v_prev pg_catalog.bytea;
BEGIN
    -- The row lock serializes all audit inserts. It waits for the commit of the previous writer.
    SELECT h.last_seq, h.last_hash INTO STRICT v_seq, v_prev
    FROM public.audit_chain_head AS h
    WHERE h.singleton
    FOR UPDATE;

    NEW.chain_seq  := v_seq OPERATOR(pg_catalog.+) 1;
    NEW.prev_hash  := v_prev;
    NEW.entry_hash := pg_catalog.sha256(
        COALESCE(v_prev, '\x'::pg_catalog.bytea)
        OPERATOR(pg_catalog.||) pg_catalog.convert_to(public.audit_canonical(NEW), 'UTF8'));

    UPDATE public.audit_chain_head
    SET last_seq = NEW.chain_seq, last_hash = NEW.entry_hash
    WHERE singleton;
    RETURN NEW;
END;
$$;
CREATE OR REPLACE FUNCTION security_event_purge() RETURNS BIGINT
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    v_deleted BIGINT;
BEGIN
    -- One batch: security_event.retention 400 days, security_event.purge_batch 5000 rows.
    -- The primary key gives the oldest rows first.
    -- Every OPERATOR form groups from left to right, so the parentheses keep the old grouping.
    DELETE FROM public.security_event
    WHERE id OPERATOR(pg_catalog.=) ANY (
        SELECT e.id FROM public.security_event AS e
        WHERE e.occurred_at OPERATOR(pg_catalog.<)
              (pg_catalog.now() OPERATOR(pg_catalog.-) '400 days'::pg_catalog.interval)
        ORDER BY e.id
        LIMIT 5000);
    GET DIAGNOSTICS v_deleted = ROW_COUNT;
    RETURN v_deleted;
END;
$$;
CREATE OR REPLACE FUNCTION security_event_guard() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    -- The old text used IS DISTINCT FROM, which looks up the operator = in the search_path.
    -- The form (a IS NULL) <> (b IS NULL) OR COALESCE(a <> b, false) gives the same result,
    -- also for NULL. It uses the operator <> of pg_catalog only.
    IF ((NEW.count IS NULL) OPERATOR(pg_catalog.<>) ((OLD.count OPERATOR(pg_catalog.+) 1) IS NULL))
       OR COALESCE(NEW.count OPERATOR(pg_catalog.<>) (OLD.count OPERATOR(pg_catalog.+) 1), false)
       OR (((pg_catalog.to_jsonb(NEW) OPERATOR(pg_catalog.-) 'count'::pg_catalog.text) IS NULL)
           OPERATOR(pg_catalog.<>)
           ((pg_catalog.to_jsonb(OLD) OPERATOR(pg_catalog.-) 'count'::pg_catalog.text) IS NULL))
       OR COALESCE((pg_catalog.to_jsonb(NEW) OPERATOR(pg_catalog.-) 'count'::pg_catalog.text)
                   OPERATOR(pg_catalog.<>)
                   (pg_catalog.to_jsonb(OLD) OPERATOR(pg_catalog.-) 'count'::pg_catalog.text),
                   false) THEN
        RAISE EXCEPTION 'E-AUD-003 security event % allows only count + 1', OLD.id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
-- Step 4.
RESET ROLE;
-- Step 5.
REVOKE CREATE ON SCHEMA public FROM audit_owner;
```

### 5.7 Insert columns of `audit_log` (`0008_audit_log_insert_columns.sql`)

The migration changes an audit object, so it runs the five steps of section 5.1 (ADR-0098 (b), (c)). `0003_grants.sql` shipped, so its text stays. `recipe_app` then inserts only the eleven columns that the application writes.

- The database sets `id` and `occurred_at`. Trigger 4.9 sets `chain_seq`, `prev_hash`, and `entry_hash`.
- An insert of `recipe_app` that names one of these five columns fails with SQLSTATE `42501`. This holds for `id` with `OVERRIDING SYSTEM VALUE` too.
- The eleven columns are the columns of the insert in `crates/recipe-db/src/audit_insert.rs`.
- The `REVOKE` comes first. It also revokes the column privileges that the table privilege held.
- A holder of the `recipe_app` credential can still choose `actor_user_id`, `request_id`, `client_ip`, and `session_ref` (ADR-0098 (j)).

```sql
-- Step 1.
GRANT CREATE ON SCHEMA public TO audit_owner;
-- Step 2.
SET ROLE audit_owner;
-- Step 3. The REVOKE comes first, because it also revokes the column privileges of the table privilege.
-- The grant holds no id, occurred_at, chain_seq, prev_hash, or entry_hash.
REVOKE INSERT ON audit_log FROM recipe_app;
GRANT INSERT (actor_user_id, action, entity_type, entity_id, aggregate_type, aggregate_id,
              before_state, after_state, request_id, client_ip, session_ref)
    ON audit_log TO recipe_app;
-- Step 4.
RESET ROLE;
-- Step 5.
REVOKE CREATE ON SCHEMA public FROM audit_owner;
```

## 6. Transactional operations

Every command writes in exactly one transaction, except `Login` and `ChangeOwnPassword`, which use the two short transactions T1 and T2 (see the rows, ADR-0035 (b)). The Basic check of the export routes and of the adapter routes also uses T1 and T2. It is not a command (ADR-0109 (m), ADR-0227). Before that transaction, a command can read in one `READ ONLY` transaction that takes no lock. The command transaction then locks the rows and checks them again (ADR-0168 (e), ADR-0213 (a)). A row below that names a step "Before the transaction" keeps that step. An error path of `ApproveVersion` can read once more and then ends without a command transaction (ADR-0213 (a)).

A `security_event` row has its own short transaction through the port `SecurityEventSink`. The commit path of each operation is in `domain-model.md` section 5. `EnsureDerivedType` is an internal operation and runs inside the transaction of its caller. The use case opens the transaction through `UnitOfWork`. The audit `INSERT` is part of the same transaction. The `COMMIT` either persists everything or nothing (R29). The status report `ReportMachineState` is an adapter report, not a command. It writes its link state rows and its leases through the port `MachineLinkStore::record` in its own short transaction, with no audit entry (ADR-0227).

Rules:

- Isolation is `READ COMMITTED` for every command. `SetUserRole` and `DeactivateUser` take the guard lock of the last Administrator first. They have no retry (ADR-0096 (a), (b)).
- Lock order: `machine` → `recipe` → `recipe_version` → `unit` → children (ADR-0015). A command takes only the locks that it needs, always in this order. The identity commands use this order: the class-4 guard lock, then `app_user`, then `session`, then `audit_chain_head` (ADR-0096 (e)). `machine_link_state` and `load_request` are child rows of the machine, and `machine_link_state` comes before `load_request` (ADR-0227).
- `RenameMachine`, `SetMachineDataBlock`, `SetMachineStringEncoding`, `ArchiveMachine`, `RenameUnit`, `ArchiveUnit`, and `SetPlcConnection` start with `SELECT archived_at FROM machine WHERE id = $m FOR NO KEY UPDATE`. `RequestRecipeLoad`, `CancelRecipeLoad`, and `ReleaseRecipeLoad` take the same machine lock (ADR-0227).
- `AddUnit`, `CreateRecipe`, `RestoreRecipe`, `CreateVersion`, `AddParameter`, `UpdateParameterDefinition`, `RebindTypeRevision`, and `DefineUdt` start with `SELECT archived_at FROM machine WHERE id = $m FOR SHARE`. A recipe command other than `CreateRecipe` reads `recipe.machine_id` without a lock before this statement. `recipe.machine_id` never changes. `CreateRecipe` has no recipe row yet and locks the machine of the sent `machine_id` (ADR-0239 (i)). `ClaimLoadRequest` takes the same machine lock. It reads `load_request.machine_id` without a lock before the lock, because the identity columns never change (3.20).
- Every recipe command then runs `SELECT deleted_at, machine_id FROM recipe WHERE id = $r FOR UPDATE` and requires `deleted_at IS NULL` (`RecipeDeleted`, `E-RCP-012`). A recipe command without a machine lock starts with this statement. There are three exceptions. `CreateRecipe` has no recipe row yet. `RestoreRecipe` takes the same lock and requires `deleted_at IS NOT NULL`. `RequestRecipeLoad` takes `recipe FOR KEY SHARE`, not `FOR UPDATE`, because it changes no recipe row (ADR-0227).
- An insert into `plc_type` checks the foreign key `machine_id` with `FOR KEY SHARE` on the machine row. Every caller of `EnsureDerivedType` and `DefineUdt` already holds `FOR SHARE` on that row. The insert therefore waits for no other transaction.
- A statement that locks several rows of one table orders them by `id`. This applies to the units of `CreateVersion` and `ArchiveUnit`, the recipes of `ArchiveMachine`, and the versions of `DeleteRecipe`. It also applies to the machines of the status report `ReportMachineState` (ADR-0227). It also applies to four multi-row deletes. Four commands delete the sessions of one user (`SetUserRole`, `DeactivateUser`, `ResetPassword`, `ChangeOwnPassword`). `UnlockLogin` deletes the attempts of one login. `cleanup` deletes expired sessions and old attempts. Each delete first locks its rows in a CTE. The form is `WITH locked AS (SELECT id FROM <table> WHERE ... ORDER BY id FOR UPDATE) DELETE FROM <table> WHERE id IN (SELECT id FROM locked)`. `app_user` rows are locked `FOR NO KEY UPDATE`. The foreign-key check of an audit or session insert takes `FOR KEY SHARE` on `app_user`, which does not conflict with `FOR NO KEY UPDATE`. The lock order and these rules prevent the four deadlock cycles of ADR-0015.
- `CreateRecipe`, `RestoreRecipe`, and `CreateVersion` also require `machine.archived_at IS NULL` (`MachineArchived`). They read it under the machine lock.
- Every draft command then runs `SELECT ... FROM recipe_version WHERE id = $v FOR UPDATE` and requires `status = 'draft' AND deleted_at IS NULL` (`VersionNotEditable`). It compares `row_version` with the expected value (`ConcurrentEdit` on mismatch). It runs the "touch" statement, which bumps the token through trigger 4.4: `UPDATE recipe_version SET updated_at = now() WHERE id = $v`. It also writes `draft_editor`. The touch and `INSERT draft_editor` run after the domain check and before the first write of a `parameter`, `parameter_limit`, or `parameter_translation` row. Only `EnsureDerivedType` can write before the touch: `AddParameter`, `UpdateParameterDefinition`, and `RebindTypeRevision` can insert a new derived type first (ADR-0137 (c)).
- A draft command with `{key}` in the URL selects the parameter by `parameter_key` in the draft and requires the row (`ParameterNotFound`, `E-RCP-051`). `RemoveTranslation` also requires the translation row (`TranslationNotFound`, `E-RCP-050`).
- `AddParameter` and `UpdateParameterDefinition` then run `SELECT ... FROM unit WHERE machine_id = $m AND path = $unit_path FOR SHARE`. No row gives `UnitNotFound` (`E-PLT-020`). They require a live unit (`UnitArchived`). `CreateVersion` runs `SELECT id, archived_at FROM unit WHERE id IN (SELECT unit_id FROM parameter WHERE recipe_version_id = $based_on) ORDER BY id FOR SHARE` after the recipe lock. It requires `archived_at IS NULL` for every row (`ValidationFailed`). `ArchiveUnit` takes `machine FOR NO KEY UPDATE` and then `FOR UPDATE` on the unit rows. These commands hold `machine FOR SHARE`, so they cannot interleave with it (I19). `AddUnit` takes `machine FOR SHARE` before its check of `archived_at`.
- Every draft command can return `NotFound` (`E-WEB-005`) for a malformed `{ref}`, `{n}`, or `{key}` (`api.md` 1). It can also return `NotFound` when the recipe or the version of the URL does not exist. It can return `VersionNotEditable`, `RecipeDeleted`, and `ConcurrentEdit` from these steps. The touch, the `SELECT` of the parameter identifier, and a write of a `parameter` or `parameter_translation` row give `E-DB-008` when they find no row. The locks of the machine, the recipe, and the version, and the read of the live units, also give `E-DB-008` when they find no row (ADR-0195). `INSERT parameter` without a version row gives `E-DB-007` instead.
- The guard column of a draft command lists its other errors. A draft command can read a stored part that it does not write. When that part fails the earlier rule set, it is a storage defect (ADR-0120 (j)). The command then gives `E-DB-008` and writes nothing (ADR-0195). The part of the request keeps the code of its rule.
- Every command except `Login` returns `Forbidden` (`E-WEB-002`) when the matrix of `api.md` 3.3 denies the role of the user. Every command can return `AuditWriteFailed` (`E-AUD-001`) from the audit insert at the commit, except on a path that writes no audit entry (`domain-model.md` 5). A command can read random bytes for an identifier, a session token, a CSRF token, or a one-time password. A failed read gives `TaskFailed` (`E-WEB-011`). The identifier includes the identifier of `EnsureDerivedType` (ADR-0195).
- A path value or a request field that fails its parse gives its error before the use case (`reliability.md` 4.3). `api.md` 1 gives the code of each path value. The field `unit_path` gives `E-PLT-017` for a malformed text and `E-PLT-002` for more than five segments.
- `SetUserRole` and `DeactivateUser` take the class-4 guard lock first and run READ COMMITTED with no retry (ADR-0096). The bootstrap of `create-admin` runs SERIALIZABLE and retries once on `40001`. Every other command runs READ COMMITTED with no retry. SQLSTATE `40P01` (deadlock) maps to `E-DB-001`, HTTP 503, and is logged at ERROR, because the single lock order makes it a bug.
- Snapshot validation (I7, I8, limit completeness, S7 layout) runs in `spawn_blocking` before the transaction. Inside the transaction the use case checks `row_version` again. It also repeats two checks that can change after the snapshot. `CreateVersion` checks the `archived_at` of the locked units. `ApproveVersion` checks the limit count and the outdated types.
- The audit `before_state` and `after_state` follow the state rule of section 10.

| Command | Isolation | Lock sequence | Statements | Audit action | Guard / errors |
|---|---|---|---|---|---|
| `CreateMachine` | RC | none | Before the transaction: run `check_data_block` on `plc_platform` and the `db_number` of the request (`reliability.md` 7.4). Check the `string_encoding` of the request against `plc_platform` (ADR-0202 (b)). In the transaction: `INSERT machine` with `code`, `name`, `plc_platform`, `db_number`, and `string_encoding`. `INSERT unit` with path `U1` and the `main_unit_name` of the request as `name` | `MachineCreated` (`after_state` holds `db_number` and `string_encoding`), `UnitAdded` | `machine_code_live_unique` → `DuplicateMachineCode`. A number fault → `DataBlockOutOfRange` (`E-PLT-024`), `DataBlockMissing` (`E-PLT-050`), or `DataBlockNotOnPlatform` (`E-PLT-051`) before the transaction. `Utf8` on an S7 platform → `StringEncodingNotOnPlatform` (`E-PLT-053`) before the transaction. `machine_db_number_shape`, `machine_db_number_range`, and the two checks of `string_encoding` are the last line |
| `RenameMachine` | RC | `machine FOR NO KEY UPDATE` | Before the transaction: read `machine.id` of the live machine without a lock. Compare it with the sent `machine_id` (ADR-0239 (b)). In the transaction: `UPDATE machine SET name` | `MachineRenamed` | Another id of the live machine → `MachineFormMismatch` (`E-PLT-059`) before the transaction. `archived_at IS NOT NULL` → `MachineArchived` |
| `SetMachineDataBlock` | RC | `machine FOR NO KEY UPDATE` | Before the transaction: read `machine.id` and `machine.plc_platform` of the live machine without a lock. The platform never changes. Compare `machine.id` with the sent `machine_id` (ADR-0239 (b)). Run `check_data_block` on the platform and the `db_number` of the request (`reliability.md` 7.4). In the transaction: `UPDATE machine SET db_number`. Then `UPDATE plc_connection SET db_number = $n WHERE machine_id = $m AND db_number IS DISTINCT FROM $n` writes the copy of ADR-0156 (j) when the record exists. A new number bumps `plc_connection.row_version` through `plc_connection_a_bump`. An open connection form then gets `ConnectionConcurrentEdit` on save. The current number changes no record (ADR-0157 (j)). The command compares no `row_version`, as `RenameMachine` | `MachineDataBlockSet` with the full `machine` row before and after (section 10). The copy writes no entry | Another id of the live machine → `MachineFormMismatch` (`E-PLT-059`) before the transaction. `archived_at IS NOT NULL` → `MachineArchived` (`E-PLT-010`). A number fault → `DataBlockOutOfRange` (`E-PLT-024`), `DataBlockMissing` (`E-PLT-050`), or `DataBlockNotOnPlatform` (`E-PLT-051`) before the transaction. `machine_db_number_shape` and `machine_db_number_range` are the last line |
| `SetMachineStringEncoding` | RC | `machine FOR NO KEY UPDATE` | Before the transaction: read `machine.id` and `machine.plc_platform` of the live machine without a lock. The platform never changes. Compare `machine.id` with the sent `machine_id` (ADR-0239 (b)). Check the `string_encoding` of the request against the platform (ADR-0202 (b)). In the transaction: `SELECT EXISTS (SELECT 1 FROM recipe_version v JOIN recipe r ON r.id = v.recipe_id WHERE r.machine_id = $m)`. Every row counts, also a discarded draft and a version of a deleted recipe. Then `UPDATE machine SET string_encoding`. The lock conflicts with the `FOR SHARE` lock of `CreateRecipe`, `RestoreRecipe`, and `CreateVersion`, so no version row appears before the commit (ADR-0202 (d3)). The command compares no `row_version`, as `RenameMachine` | `MachineStringEncodingSet` with the full `machine` row before and after (section 10) | Another id of the live machine → `MachineFormMismatch` (`E-PLT-059`) before the transaction. `archived_at IS NOT NULL` → `MachineArchived` (`E-PLT-010`). A version row → `StringEncodingFrozen` (`E-PLT-054`). `Utf8` on an S7 platform → `StringEncodingNotOnPlatform` (`E-PLT-053`) before the transaction. The two checks of `string_encoding` are the last line |
| `ArchiveMachine` | RC | `machine FOR NO KEY UPDATE`, then every recipe of the machine `FOR UPDATE` (`SELECT id FROM recipe WHERE machine_id = $m ORDER BY id FOR UPDATE`), then the active load request `FOR UPDATE` (`SELECT ... FROM load_request WHERE machine_id = $m AND state IN ('pending', 'claimed') FOR UPDATE`, ADR-0227) | Before the transaction: read `machine.id` of the live machine without a lock. Compare it with the sent `machine_id` (ADR-0239 (b)). In the transaction: require no live draft (`SELECT 1 FROM recipe_version v JOIN recipe r ... WHERE status='draft' AND v.deleted_at IS NULL`). Require no load request in the effective state `claimed` or `unknown` (3.20). A live `pending` request becomes `cancelled`, and an overdue `pending` request becomes `expired`. Each of the two writes sets `ended_at = now()`. `UPDATE machine SET archived_at = now()`. Recipes stay readable. A `released` request is not active, so it does not block the archive | `MachineArchived`. Also `RecipeLoadCancelled` for a live `pending` request, or `RecipeLoadExpired` for an overdue one. The person who runs `ArchiveMachine` is the actor of each entry (ADR-0227) | Another id of the live machine → `MachineFormMismatch` (`E-PLT-059`) before the transaction. Draft found → `MachineHasDraft`. A load request in the effective state `claimed` or `unknown` → `E-LNK-003` (409), and the command writes nothing |
| `AddUnit` | RC | `machine FOR SHARE`, then parent `unit FOR SHARE` | Before the transaction: read `machine.id` of the live machine without a lock. Compare it with the sent `machine_id` (ADR-0239 (b)). In the transaction: `INSERT unit` with the path from `parent_path` and `segment`, and `name` | `UnitAdded` | Another id of the live machine → `MachineFormMismatch` (`E-PLT-059`) before the transaction. `unit_path_unique` → `DuplicateUnitPath`. `UnitPath::parse` of `parent_path` and `segment` → `InvalidUnitPath` (`E-PLT-017`, a malformed text or segment) or `UnitDepthExceeded` (`E-PLT-002`, more than 5 segments). `unit_path_format` and `unit_depth_range` are the last line. No unit with `parent_path` on the machine → `ParentNotFound` (`E-PLT-003`). `unit_parent_exists` → `ParentNotFound` (second line). Parent archived → `UnitArchived`. Machine archived → `MachineArchived` |
| `RenameUnit` | RC | `machine FOR NO KEY UPDATE`, then `unit FOR UPDATE` | Before the transaction: read `machine.id` of the live machine without a lock. Compare it with the sent `machine_id` (ADR-0239 (b)). In the transaction: `UPDATE unit SET name` | `UnitRenamed` | Another id of the live machine → `MachineFormMismatch` (`E-PLT-059`) before the transaction. `UnitArchived` |
| `ArchiveUnit` | RC | `machine FOR NO KEY UPDATE`, then `unit FOR UPDATE` on the unit and its descendants (`WHERE machine_id = $m AND (path = $p OR path LIKE $p \|\| '.%') ORDER BY id`) | Before the transaction: read `machine.id` of the live machine without a lock. Compare it with the sent `machine_id` (ADR-0239 (b)). In the transaction: require no parameter of an approved version or a live draft on these units. `UPDATE unit SET archived_at = now()` for the set | `UnitArchived` (one entry per unit) | Another id of the live machine → `MachineFormMismatch` (`E-PLT-059`) before the transaction. Draft reference found → `UnitReferencedByDraft`. Approved reference found → `UnitReferencedByApproved`. Last live main unit → `LastMainUnit` |
| `SetPlcConnection` | RC | `machine FOR NO KEY UPDATE`, then `plc_connection FOR UPDATE` | Before the transaction: read `machine.id` and `machine.plc_platform` of the live machine without a lock. The platform never changes. Compare `machine.id` with the sent `machine_id` (ADR-0235 (b)). Also read the connection target, the `row_version`, and `password_sealed IS NOT NULL` of the record. No row counts as `row_version` 0 (ADR-0235 (h)). The mode of the request decides which fields and which password rule apply (ADR-0230 (f)). Run `PlcConnection::for_platform` and seal a new password (`reliability.md` 7.4). In the transaction: `SELECT ... FROM plc_connection WHERE machine_id = $m FOR UPDATE`. Compare `row_version` with the expected value and with the value of the unlocked read. No row counts as 0. No row: `INSERT plc_connection`, which starts at `row_version` 1. Else `UPDATE plc_connection SET` the value columns. The request has no `db_number` (ADR-0156 (f)). On an S7 record, the statement writes `db_number` from `SELECT db_number FROM machine WHERE id = $m`. The command reads it under the machine lock that it already holds (ADR-0156 (j)). The `PasswordPlan` keeps `password_sealed`, writes the new ciphertext, or sets it to `NULL`. The command reads and writes `password_sealed` by the mode, not by the platform. A record in `OpcUa` on S7 acts like an IEC record. A record in `S7Comm` or `ModbusTcp` gives the plan `Clear` and so sets `password_sealed` to `NULL` (ADR-0230 (f)). The machine lock serializes two first saves and a save with `ArchiveMachine` (ADR-0154 (i)) | `PlcConnectionSet` | Another id of the live machine → `ConnectionMachineMismatch` (`E-PLT-057`) before the transaction. `archived_at IS NOT NULL` → `MachineArchived` (`E-PLT-010`). `row_version` mismatch → `ConnectionConcurrentEdit` (`E-WEB-013`). A second first save reads the new row and gets `E-WEB-013`. A field fault → `PlantErrors` (`E-PLT-022`, `E-PLT-023`, `E-PLT-025`, `E-PLT-026`, `E-PLT-028`, `E-PLT-055`, `E-PLT-058`) before the transaction. A failed `seal` → `TaskFailed` (`E-WEB-011`) |
| `DefineUdt` | RC | `machine FOR SHARE`, then the class-2 advisory locks `pg_advisory_xact_lock(2, hashtext(machine_id::text \|\| ':' \|\| name))` in the order of section 1.4. The keys are the struct name and the `STRING`, `WSTRING`, and `ARRAY` keys that the member types need. All before the first insert. No row lock on `plc_type` | Before the transaction: read `machine.id` of the live machine without a lock. Compare it with the sent `machine_id` (ADR-0239 (b)). Parse every `members[i].type` first. `EnsureDerivedType` resolves the `TypeExpr` of each `members[i].type`. In the mode `Revision`, the command compares the resolved members with the latest revision and refuses equal members (ADR-0159). `INSERT plc_type` (struct `name`, `revision = previous + 1`, `supersedes_type_id`, `platforms = ARRAY[machine.plc_platform]`). The server sets `supersedes_type_id` (the domain field `supersedes`) for a new revision. `INSERT plc_type_member` per entry of `members[]`: `members[i].name` into `member_name`, the resolved type into `member_type_id`. Trigger 4.6 checks at commit | `UdtDefined` | Another id of the live machine → `MachineFormMismatch` (`E-PLT-059`) before the transaction. `plc_type_named_unique` and `plc_type_struct_name_ci_unique` → `DuplicateTypeName`. The class-2 advisory key holds the exact name. For two names that differ only in case, the index is the only guard (ADR-0143). A parallel command can commit first, so the domain check without case can miss it. `plc_type_member_name_unique` and `plc_type_member_name_ci_unique` → `DuplicateMemberName` (second line). Domain: `TypeCycle`, `MemberTypeNotOnPlatform`, `DerivedTypeInvalid`, `StructHasNoMembers`, `RevisionUnchanged`, `DuplicateMemberName`, `TypeTooLarge` (more than 1024 members, more than 16 384 leaves, or more than `json.max_depth` levels). A member type that is not on the platform is `MemberTypeNotOnPlatform`, not `DerivedTypeInvalid`. Then the domain marks parameters that use the old revision as outdated (`RebindTypeRevision` is a separate draft command) |
| `EnsureDerivedType` (internal, called inside the transaction of the caller) | of the caller | The locks of the caller, which include `machine FOR SHARE` and every class-2 advisory lock with the name `STRING`, `WSTRING`, or `ARRAY` that the resolution needs. The caller takes them in the order of section 1.4 before the first insert. `EnsureDerivedType` takes no lock of its own. The foreign key `plc_type.machine_id` takes `FOR KEY SHARE` on the machine row that the caller holds | Parse the `TypeExpr` (`domain-model.md` 2.1). Resolve it, the innermost element first, against the type rows that the caller read. A primitive or a struct must be in these rows. A `STRING(n)`, `WSTRING(n)`, or array can match no row of the machine in these rows. Then `INSERT plc_type ... ON CONFLICT DO NOTHING RETURNING` writes it with the platform of the machine in `platforms`. When the insert writes no row, `SELECT` the existing row | `DerivedTypeCreated` (one entry per inserted row) | Domain: `DerivedTypeInvalid` (parse error, unknown struct or revision, type not on the platform, more than 3 dimensions). `TypeTooLarge` (more than 16 384 leaves or more than `json.max_depth` levels). A failed read of the random bytes for the identifier of a `STRING(n)`, `WSTRING(n)`, or array row → `TaskFailed` (`E-WEB-011`). The read runs also when the row exists |
| `CreateRecipe` | RC | `machine FOR SHARE` on the machine of `machine_id` | No read before the transaction (ADR-0239 (i)). The transaction locks the machine of `machine_id` and requires it live under its lock. `INSERT recipe` with `reference_number` and `name`. `INSERT recipe_version` (number 1, draft, `change_note` from the user) | `RecipeCreated`, `VersionCreated` | `recipe_reference_unique` → `DuplicateReference`. No machine with `machine_id` → `MachineNotFound` (`E-PLT-019`). An archived machine → `MachineArchived` (`E-PLT-010`) with the code of that machine |
| `RenameRecipe` | RC | `recipe FOR UPDATE` | `UPDATE recipe SET name` | `RecipeRenamed` | `RecipeDeleted` |
| `DeleteRecipe` | RC | `recipe FOR UPDATE`, then its versions `FOR UPDATE` (`SELECT id FROM recipe_version WHERE recipe_id = $r ORDER BY id FOR UPDATE`) | Require no approved version. For `ProcessEngineer` also require no retired version. `UPDATE recipe_version SET deleted_at = now()` for the live draft. `UPDATE recipe SET deleted_at = now()` | `DraftDiscarded` (when a draft existed), `RecipeDeleted` | Approved found → `RecipeHasApprovedVersion`. Retired found and role is ProcessEngineer → `RecipeHasRetiredVersion` |
| `RestoreRecipe` | RC | `machine FOR SHARE` on the machine of the recipe, then `recipe FOR UPDATE` | Require `deleted_at IS NOT NULL` and `machine.archived_at IS NULL`. `UPDATE recipe SET deleted_at = NULL` | `RecipeRestored` | Not deleted → `RecipeNotDeleted`. Machine archived → `MachineArchived`.|
| `CreateVersion` | RC | `machine FOR SHARE`, `recipe FOR UPDATE`, then `unit FOR SHARE` on the units that the parameters of `based_on` use, ordered by `id` | Check `archived_at IS NULL` on these units again. `SELECT max(number)`. `INSERT recipe_version` (draft, `based_on_version_id`, `change_note`). `INSERT parameter SELECT ... FROM parameter WHERE recipe_version_id = $based_on` (new `id`, same `parameter_key`). The statement names its columns, `plc_symbol` included (ADR-0231). `INSERT parameter_limit SELECT ...` and `INSERT parameter_translation SELECT ...` with the new `recipe_version_id`. Before the transaction: check the snapshot (live units, live machine, types on platform, size budgets). A failed check returns `ValidationFailed` with the items and creates no draft. The check of `based_on` uses the earlier rule set. ADR-0120 (g) and (h), ADR-0139 (f), and ADR-0140 (e) name the faults that do not stop the copy. A successful result lists only the outdated parameters | `VersionCreated` | `recipe_version_one_live_draft` → `DraftAlreadyExists`. Snapshot not valid, or a locked unit archived → `ValidationFailed` with the items. No draft is created. Budget exceeded → `SizeBudgetExceeded`. `RecipeDeleted`. Machine archived → `MachineArchived`. Validation timeout → `Timeout` (`E-WEB-009`) |
| `DiscardDraft` | RC | `recipe FOR UPDATE`, `recipe_version FOR UPDATE` | After the lock, the domain compares `row_version` with the expected value and checks the state (ADR-0028). `UPDATE recipe_version SET deleted_at = now() WHERE id = $v AND row_version = $locked`. `$locked` is the row version that the lock statement read (ADR-0030) | `DraftDiscarded` | `VersionNotDraft` or `ConcurrentEdit` before the write. `RecipeDeleted`. Trigger 4.7 → `E-RCP-033`. 0 rows → `E-DB-008` (ADR-0030) |
| `AddParameter` | RC | `machine FOR SHARE`, `recipe FOR UPDATE`, `recipe_version FOR UPDATE` with the `row_version` compare, `unit FOR SHARE` on the unit of `unit_path`. Then the class-2 advisory locks that the `TypeExpr` of `type` needs, in the order of section 1.4, before the first `plc_type` insert | Parse the `TypeExpr` of `type` and collect its class-2 keys. Before the unit lock, the command checks the type that it writes: current revision, no nested array, and the S7 nesting count of ADR-0179 (e). `EnsureDerivedType` resolves it to `plc_type_id`. The domain checks the new parameter. Then the touch and `INSERT draft_editor` run. `INSERT parameter` with `unit_id`, `tag`, `name_en`, `description_en`, `plc_type_id`, `s7_address`, `plc_symbol`, `ordinal`, the `value` of the request, and a new `parameter_key` generated on the server (A40). One `INSERT parameter_limit ... SELECT ... FROM unnest(...)` writes all entries of `limits[]`: `leaf_path`, `min` into `min_value`, `max` into `max_value`, `max_length`. An empty `limits[]` runs no insert. Triggers 4.1, 4.2, 4.3, 4.10 | `ParameterAdded` | `DuplicateTag` from the domain check. `parameter_tag_unique` → `DuplicateTag` as the second line. `DuplicatePlcSymbol` (`E-RCP-059`) from the domain check. The unique index `parameter_plc_symbol_ci_unique` → `DuplicatePlcSymbol` as the second line (ADR-0231). No unit with `unit_path` on the machine → `UnitNotFound` (`E-PLT-020`). Unit archived → `UnitArchived`. Domain: `S7AddressRequired`, `S7AddressNotAllowed`, `S7AddressWidthMismatch`, `S7AddressOverlap`, `S7AddressMisaligned`, `DerivedTypeInvalid`, `TypeTooLarge`, `ValueShapeMismatch`, `ValueOutOfLimit`, `LimitOutsideTypeRange`, `LeafPathNotFound`, `MinGreaterThanMax`, `LimitNotApplicable`, `SizeBudgetExceeded`, `PrecisionExceeded` (`E-RCP-055`), `S7AddressPastBlockEnd` (`E-RCP-056`), `S7DataBlockOutOfRange` (`E-RCP-057`), and `S7TypeNotAddressable` (`E-RCP-058`, ADR-0178) |
| `UpdateParameterDefinition` | RC | same as `AddParameter`: `machine FOR SHARE`, `recipe FOR UPDATE`, `recipe_version FOR UPDATE` with the `row_version` compare, then `unit FOR SHARE` on the unit of `unit_path`. Then the class-2 advisory locks that the `TypeExpr` of `type` needs, in the order of section 1.4, before the first `plc_type` insert | Parse the `TypeExpr` of `type` and collect its class-2 keys. Before the unit lock, the command checks a changed type: current revision, no nested array, and the S7 nesting count of ADR-0179 (e). `EnsureDerivedType` resolves it to `plc_type_id`. The domain checks the changed parameter. Then the touch and `INSERT draft_editor` run. `UPDATE parameter SET unit_id, tag, name_en, description_en, plc_type_id, s7_address, plc_symbol, ordinal WHERE recipe_version_id = $v AND parameter_key = $k`. When `plc_type_id` changed, the request carries `value` and `limits[]`. Then `UPDATE parameter SET value` writes the `value` of the request with the same predicate. The limit statements of `ReplaceLimits` follow and write `limits[]`: the `SELECT` of `$p`, the `DELETE`, and, for a non-empty `limits[]`, the `unnest` insert. When the type did not change and the request carries `value` and `limits[]`, the same statements replace the value and the limits. Without them, the limits and the value stay unchanged (ADR-0029) | `ParameterDefinitionUpdated` | Same as `AddParameter`, with `DuplicatePlcSymbol` (`E-RCP-059`). Missing value fields after a type change → `ValueShapeMismatch` |
| `SetParameterValue` | RC | `recipe FOR UPDATE`, `recipe_version FOR UPDATE` with the `row_version` compare. No machine lock and no unit lock | The domain checks the new value. Then the touch and `INSERT draft_editor` run. `UPDATE parameter SET value WHERE recipe_version_id = $v AND parameter_key = $k`. The command writes no limit row and no translation row | `ParameterValueSet` | `ValueShapeMismatch`, `ValueOutOfLimit`, `SizeBudgetExceeded`, `S7AddressOverlap` (`E-RCP-022`, ADR-0149) and `PrecisionExceeded` (`E-RCP-055`). A parameter type, or a type in its tree, that is not on the platform of the draft → `DerivedTypeInvalid` (`E-PLT-013`, ADR-0028) |
| `ReplaceLimits` | RC | same | The domain checks the new limits. Then the touch and `INSERT draft_editor` run. `SELECT id FROM parameter WHERE recipe_version_id = $v AND parameter_key = $k` gives `$p`. `DELETE parameter_limit WHERE parameter_id = $p`. One `INSERT parameter_limit ... SELECT ... FROM unnest(...)` writes all entries of `limits[]`: `leaf_path`, `min` into `min_value`, `max` into `max_value`, `max_length`. An empty `limits[]` runs no insert. Trigger 4.10 | `LimitsReplaced` | `LeafPathNotFound`, `LimitOutsideTypeRange`, `MinGreaterThanMax`, `LimitNotApplicable`, `ValueOutOfLimit` (the current value is outside the new limit), `SizeBudgetExceeded`, `S7AddressOverlap` (`E-RCP-022`, ADR-0149) and `PrecisionExceeded` (`E-RCP-055`). A parameter type, or a type in its tree, that is not on the platform of the draft → `DerivedTypeInvalid` (`E-PLT-013`, ADR-0028) |
| `UpsertTranslation` | RC | same | The domain checks the parameter. Then the touch and `INSERT draft_editor` run. `INSERT parameter_translation ... ON CONFLICT (parameter_id, lang) DO UPDATE SET name, description` | `TranslationUpserted` | `InvalidLangCode` |
| `RemoveTranslation` | RC | same | The domain checks the parameter and the translation. Then the touch and `INSERT draft_editor` run. `DELETE parameter_translation t USING parameter p WHERE t.parameter_id = p.id AND p.recipe_version_id = $v AND p.parameter_key = $k AND t.lang = $l`. The statement returns the deleted row for the audit entry | `TranslationRemoved` | `InvalidLangCode` (`E-RCP-027`) from the path value `{lang}` before the use case. `TranslationNotFound` from the domain check. 0 rows → `E-DB-008` |
| `RemoveParameter` | RC | same | The domain checks the parameter. Then the touch and `INSERT draft_editor` run. `DELETE parameter WHERE recipe_version_id = $v AND parameter_key = $k` (cascade to limits and translations). The statement returns the row with its limit and translation rows for the audit entry | `ParameterRemoved` | 0 rows → `E-DB-008` |
| `RebindTypeRevision` | RC | `machine FOR SHARE`, `recipe FOR UPDATE`, `recipe_version FOR UPDATE` with the `row_version` compare. After the plan and the S7 nesting check, the class-2 advisory lock with the key `ARRAY` (section 1.4). The command takes it when a moved parameter is an array, before the first `plc_type` insert | The domain plans the rebind. The plan checks that `to_type_id` is a newer revision of the struct of `from_type_id` on the same machine. The plan maps the value and the limits of every moved parameter by member name and type shape (`domain-model.md` 5.2, ADR-0146). The plan also gives the dimensions of each new array type. Then the S7 nesting check runs on the type of each moved parameter. After the class-2 lock, `EnsureDerivedType` gives each new array type. The domain then checks the definition of every moved parameter and the changed draft. Then the touch and `INSERT draft_editor` run. The command makes three adapter calls for each moved parameter. A moved parameter has the type `from_type_id`, or an array type with that element type. The `UPDATE` of the definition columns of `UpdateParameterDefinition` writes `plc_type_id = $new` and writes the other columns with their current values. `UPDATE parameter SET value = $mapped` follows with the same predicate. Then the limit statements of `ReplaceLimits` write the limits with the mapped leaf paths. The request carries `new_member_values`, a map from `(parameter_key, leaf_path)` to the text of the leaf (ADR-0039). Each new member leaf takes its value from this map | `TypeRevisionRebound` (one entry per parameter) | `RebindTargetInvalid`. `RebindNeedsValue` (a new member leaf without an entry in `new_member_values`) and `RebindDropsLimit`, one list entry per missing leaf and per dropped limit. `ValueShapeMismatch`, `SizeBudgetExceeded`, `S7AddressOverlap` (a larger revision, ADR-0028). `TypeTooLarge` (`E-PLT-018`) from the plan when the type of a moved parameter has more leaves or more levels than the size limits. `TypeTooLarge` (`E-PLT-018`) from the S7 nesting check of the type of each moved parameter before the class-2 lock (ADR-0179 (f)). `TypeTooLarge` (`E-PLT-018`) from `EnsureDerivedType` for a new array type. `PrecisionExceeded` (`E-RCP-055`) from the plan. Domain check of the definitions: `S7AddressPastBlockEnd` (`E-RCP-056`), `S7DataBlockOutOfRange` (`E-RCP-057`), `S7TypeNotAddressable` (`E-RCP-058`) |
| `ApproveVersion` | RC | `recipe FOR UPDATE`, `recipe_version FOR UPDATE` on the draft, then `recipe_version FOR UPDATE` on the approved version for its row image before the change (ADR-0029) | Require `status = 'draft'` and `row_version = $expected`. Idempotent case: status already approved and `row_version = $expected + 1` → return `AlreadyApproved`, write nothing. Separation of duties: `SELECT 1 FROM draft_editor WHERE recipe_version_id = $v AND user_id = $approver` and `created_by = $approver` must both be empty when `approval.separation_of_duties` is on. Before the transaction: limit completeness, S7 overlap and alignment, and outdated types. A parameter with an outdated type stops the command unless the request carries `allow_outdated = true`. Inside the transaction, after the locks, the use case checks the limit count and the outdated types again. The row version compare proves that the locked draft equals the checked draft, so the limit check uses that draft (ADR-0029). A revision that commits after the first check therefore also stops the command. `UPDATE recipe_version SET status = 'retired', retired_at = now() WHERE id = $old AND row_version = $locked_old`, where `$old` is the approved version of the second lock. `UPDATE recipe_version SET status = 'approved', approved_by = $u, approved_at = now(), content_sha256 = $hash WHERE id = $v AND row_version = $locked`. Each `$locked` value is the row version that the lock statement of that row read. 0 rows → `E-DB-008` (ADR-0030) | `VersionRetired` (when a row was retired), `VersionApproved` (`after_state` is the full row plus `allow_outdated`, section 10) | `VersionNotDraft`, `DraftHasNoParameters`, `RecipeDeleted`, `ApproverEditedDraft`, `LimitMissing`, `ValidationFailed`, `S7AddressOverlap`, `S7AddressMisaligned`, `TypeRevisionOutdated` (only when `allow_outdated` is false), `ConcurrentEdit`. The module `export` cannot build the hashed body → `Serialize` (`E-EXP-004`). Validation timeout → `Timeout` (`E-WEB-009`). Two stored parameters of the draft with one tag, key, or identifier are a storage defect → `StorageError::Other` (`E-DB-008`, ADR-0195). `GetApprovalPreview` gives the same `E-DB-008`. `recipe_version_one_approved` is the backstop for I1 |
| `RetireVersion` | RC | `recipe FOR UPDATE`, `recipe_version FOR UPDATE` | After the lock, the domain compares `row_version` with the expected value and checks the state (ADR-0028). `UPDATE recipe_version SET status = 'retired', retired_at = now() WHERE id = $v AND row_version = $locked` (ADR-0030) | `VersionRetired` | `VersionNotApproved` or `ConcurrentEdit` before the write. `RecipeDeleted`. Trigger 4.7 → `E-RCP-033`. 0 rows → `E-DB-008` (ADR-0030) |
| `CreateUser` | RC | none | Before the transaction: read `app_user` by `login` in a `READ ONLY` transaction, without a lock. A known login gives `DuplicateLogin` (`E-IDN-001`) before the hash. The constraint `app_user_login_unique` still finds a race. The request has no password. Generate a one-time password and hash it (Argon2, outside the transaction). `INSERT app_user` with `login`, `role`, this hash, and `must_change_password = true`. For the role `ExportClient`, the value is `false` (ADR-0109 (d)). The generated password is shown once | `UserCreated` (after state without hash) | `app_user_login_unique` → `DuplicateLogin`. Argon2 permit timeout → `Timeout` (`E-WEB-009`). A failed read of the random bytes of the one-time password → `TaskFailed` (`E-WEB-011`) |
| `SetUserRole` | RC | class-4 guard lock (`pg_advisory_xact_lock(4, 0)`), then `app_user FOR NO KEY UPDATE`, then the `session` rows of the user `FOR UPDATE` in `id` order | `SELECT count(*) FROM app_user WHERE role = 'administrator' AND is_active`. `UPDATE app_user SET role, session_epoch = session_epoch + 1`. `WITH locked AS (SELECT id FROM session WHERE user_id = $u ORDER BY id FOR UPDATE) DELETE FROM session WHERE id IN (SELECT id FROM locked)` | `UserRoleSet` | Count would become 0 → `LastAdministrator`. The old or the new role is `ExportClient` → `TechnicalRoleChange` (`E-IDN-011`, 409, ADR-0109 (f)). Lock timeout of the guard lock (`55P03`) → `E-DB-001` |
| `DeactivateUser` | RC | class-4 guard lock (`pg_advisory_xact_lock(4, 0)`), then `app_user FOR NO KEY UPDATE`, then the `session` rows of the user `FOR UPDATE` in `id` order | Require `is_active`. Same count check. `UPDATE app_user SET is_active = false, deactivated_at = now(), session_epoch = session_epoch + 1`. `WITH locked AS (SELECT id FROM session WHERE user_id = $u ORDER BY id FOR UPDATE) DELETE FROM session WHERE id IN (SELECT id FROM locked)` | `UserDeactivated` | Already inactive → `UserAlreadyInactive` (`E-IDN-010`, ADR-0035). No write and no audit entry. `LastAdministrator`. Lock timeout of the guard lock (`55P03`) → `E-DB-001` |
| `ActivateUser` | RC | `app_user FOR NO KEY UPDATE` | `UPDATE app_user SET is_active = true, deactivated_at = NULL` | `UserActivated` | Already active → `UserAlreadyActive` |
| `ResetPassword` | RC | `app_user FOR NO KEY UPDATE`, then the `session` rows of the user `FOR UPDATE` in `id` order | Before the transaction: read `app_user` by `login` in a `READ ONLY` transaction, without a lock. An unknown login gives `NotFound` (`E-WEB-005`) before the hash. `UPDATE app_user SET password_hash = $h, must_change_password = $must_change, session_epoch = session_epoch + 1`. `$must_change` is `false` for the role `ExportClient` (ADR-0109 (e)) and `true` for every other role. `WITH locked AS (SELECT id FROM session WHERE user_id = $u ORDER BY id FOR UPDATE) DELETE FROM session WHERE id IN (SELECT id FROM locked)` (all sessions of the target user) | `PasswordReset` (the full row without `password_hash`, section 10) | Hash format `CHECK`. The server generates the password, so no policy error exists. The password is shown once. Argon2 permit timeout → `Timeout` (`E-WEB-009`). A failed read of the random bytes of the one-time password → `TaskFailed` (`E-WEB-011`) |
| `ChangeOwnPassword` | RC | Before the check: one Argon2 permit, then T1 of `Login` with the own login and the client address (ADR-0035). The transaction: `app_user FOR NO KEY UPDATE`, then the `session` rows of the user `FOR UPDATE` in `id` order | `recipe-web` parses the new `password` into a `NewPassword` with the policy before the use case. A bad value gets `E-IDN-006` under the field `password` and no attempt row, and both fields get their lines in one answer (ADR-0132 (f)). The use case takes the `NewPassword` and returns no policy error. Take a permit and run T1, which inserts the attempt row. Check `current_password` (Argon2, outside the transaction). Hash the new `password`. In the transaction, require `is_active`, the `session_epoch` of the current session, and the `password_hash` of the check. `UPDATE login_attempt SET succeeded = true WHERE id = $attempt`, which can change no row after an `UnlockLogin`. `UPDATE app_user SET password_hash = $h, must_change_password = false, session_epoch = session_epoch + 1`. `WITH locked AS (SELECT id FROM session WHERE user_id = $u ORDER BY id FOR UPDATE) DELETE FROM session WHERE id IN (SELECT id FROM locked)`. `INSERT session` for the current request with a new id, the new `session_epoch`, and a new `csrf_token`. The use case returns the new token, and `recipe-web` sets the cookie | `OwnPasswordChanged` | Throttled → `LoginThrottled` (`E-IDN-005`) and `security_event (login_throttled)`. Wrong current password → `InvalidCurrentPassword` (422). The attempt row of T1 stays a failure. Changed epoch, hash, or active state under the lock → `Unauthenticated` (`E-WEB-004`), no write. Argon2 permit timeout → `Timeout` (`E-WEB-009`). A failed read of the random bytes of the session → `TaskFailed` (`E-WEB-011`) |
| `UnlockLogin` | RC | `app_user FOR NO KEY UPDATE`. The lock gives the row image of the user (ADR-0029, ADR-0035). Then the `login_attempt` rows of the login `FOR UPDATE` in `id` order | `WITH locked AS (SELECT id FROM login_attempt WHERE login = $l ORDER BY id FOR UPDATE), gone AS (DELETE FROM login_attempt WHERE id IN (SELECT id FROM locked) RETURNING id, client_ip, attempted_at, succeeded)` gives the deleted rows for the before-image (section 10). Commit with `LoginUnlocked`. After the commit, `SecurityEventSink` writes `security_event (kind = 'unlock')`. When that write fails, the result is "event lost" with no error, and the unlock stays committed (ADR-0130) | `LoginUnlocked` | — |
| `Login` | RC, two transactions T1 and T2 (ADR-0014) | Before T1: one Argon2 permit (`argon2.acquire_timeout`, else `E-WEB-009`). T1: `pg_advisory_xact_lock(1, hashtext($login))` (section 1.4) as its own statement, so the count that follows sees every committed attempt of the login. T2: `app_user FOR NO KEY UPDATE` (ADR-0035) | T1 through `LoginAttemptStore`: count the failures for `(login, client_ip)` and for `client_ip` in the throttle window → `n`. When the per-IP budget is already reached, T1 inserts nothing. Otherwise `INSERT login_attempt (succeeded = false) RETURNING id`, also in read-only mode. Commit. When `now() < last_failure + delay(n)` or the per-IP budget is exhausted, the attempt is throttled. `SecurityEventSink` writes `security_event (login_throttled)` with the `login_hmac` of the typed login, aggregated per minute (section 3.8). The use case releases the permit and returns 429 with `Retry-After`. Otherwise, outside a transaction: `SELECT app_user WHERE login`, Argon2 check of `password` (a dummy hash when the login is unknown or inactive), release the permit. T2 on success, through `UnitOfWork`: lock the user row and require `is_active` and the `session_epoch` and `password_hash` that the check read. A difference rolls back and returns `InvalidCredentials` (ADR-0035). `UPDATE login_attempt SET succeeded = true WHERE id = $attempt` (`LoginAttemptStore`). This statement can change no row, because `UnlockLogin` can delete the attempt after T1. T2 then continues (ADR-0035). `DELETE session WHERE id = $old` when the request carries a session cookie. `INSERT session (id = sha256(token), epoch = app_user.session_epoch, csrf_token)`. Commit with `UserLoggedIn`. The use case returns the token, and `recipe-web` sets the cookie. T2 on failure: `SecurityEventSink` writes `security_event (login_failed` or `login_rejected_inactive)`. `login_failed` is aggregated per minute (section 3.8). In read-only mode (Assumption A24) every step of this row runs as in normal mode. A failed or throttled login therefore still writes its `login_attempt` and `security_event` rows. These writes are small and stay inside the reserved margin of `reliability.md` 7.8. The use case returns 401 with the same body and timing | `UserLoggedIn` (T2 on success). `entity_type = 'app_user'`, `entity_id` = user id, `after_state = {"session_ref": ...}` | `InvalidCredentials`, `UserInactive` (same response to the client), `LoginThrottled` (429), Argon2 permit timeout → `Timeout` (`E-WEB-009`). A failed read of the random bytes of the session → `TaskFailed` (`E-WEB-011`) |
| `Logout` | RC | none | Through `UnitOfWork`: `DELETE session WHERE id = $current`. Commit with `UserLoggedOut`. `recipe-web` clears the cookie | `UserLoggedOut`. `entity_type = 'app_user'`, `entity_id` = user id, `before_state = {"session_ref": ...}` | — |
| `ExportVersion` | RC | `recipe_version FOR SHARE`. After a lost approved state on `/approved`, one more `recipe_version FOR SHARE` in a new transaction. The flow holds one version lock at a time (ADR-0164 (g)) | `SELECT` version, parameters, limits, types. The machine filter of ADR-0109 (h) and (j) applies to the routes with `{code}`. `/approved` requires status approved under the lock. Another state there ends the transaction without a commit. Then the flow runs the read-only pick once more (ADR-0164 (a)). It locks the new pick in a new transaction and checks the state again. No third pick runs (ADR-0164 (b)). The second pick keeps the `export.permits` permit and runs inside `timeout.export`. It does not run the Basic check, T1, or T2 again (ADR-0164 (e), (f)). `/versions/{n}` accepts approved or retired and has no second pick. Rebuild the hashed body with the module `export` of `recipe-domain` and the array orders of `api.md` 6.3. `parameters[]` is ordered by `unit_path`, segment by segment as integers (the first segment without its `U` prefix), then by `tag` in byte order. `parameter.ordinal` is not exported and not hashed. Compare the SHA-256 of the hashed body with the stored `content_sha256`. The comparison is the same for an approved and a retired version. After the compare, the blocking task checks every value, limit, and S7 address of the version with the current rule set. A broken rule sets `loadable` to `false` and does not change the hash (ADR-0119 (a) to (d), (j)). A unit scope (v2) reads the unit check of ADR-0109 (ja) before the blocking task. Then the blocking task filters `parameters[]`, builds `types[]`, and computes `scope_sha256` (ADR-0109 (w)). The database does not store `scope_sha256` | `VersionExported` (`after_state` holds version id, schema version, `content_sha256`. A unit export adds `scope_unit_path` and `scope_sha256`, section 10) | No approved version at a pick, or a state other than approved under the second lock → `NoApprovedVersion` (404, ADR-0164 (b)). Draft or discarded → `VersionNotExportable` (409). Recipe deleted → `RecipeDeleted` (409, `/versions/{n}` only). Hash mismatch → `ContentHashMismatch` (`E-EXP-002`, 500). Unit without a parameter in the scope → `EmptyScope` (`E-EXP-005`, 404). No such machine, recipe, or unit → `NotFound` (`E-WEB-005`). The alert condition `export_hash_mismatch` of `reliability.md` 3.7 raises the alert. Serializer error → `Serialize` (`E-EXP-004`, 500). Export timeout → `Timeout` (`E-WEB-009`). The rebuild runs in `spawn_blocking`, and a failed task → `TaskFailed` (`E-WEB-011`, ADR-0029) |
| `ExportPlcConnection` | RC | `machine FOR SHARE`, then `plc_connection FOR SHARE` | Before the transaction: take an `export.permits` permit. `timeout.export` covers the steps up to the `open`. The audit insert and the commit run after the limit (`reliability.md` 7.4). Resolve the machine by the `{code}` rule of `api.md` 2.7: the live machine with the code, else the machine with that code and the latest `archived_at`. In the transaction: `SELECT archived_at, db_number FROM machine WHERE id = $m FOR SHARE`. Read the recipe of the query value `recipe` by `reference_number` without a lock. `SELECT ... FROM plc_connection WHERE machine_id = $m FOR SHARE`. Then check the archive state, `recipe.machine_id = $m`, and the record, in this order. Then check the mode of the record. A record in `OpcUa` on S7 or in `RestApi` gives `ConnectionNeedsDocumentV2` before `CredentialCipher::open` (ADR-0232 (b), (d)). When the record holds `password_sealed`, run `CredentialCipher::open`. The order of the v1 route is `E-PLT-027`, then `E-PLT-056`, then `open`. Insert the audit entry and commit. Build the JSON body of `api.md` 6 only after the commit (ADR-0154 (jb)). The field `connection.db_number` of the body comes from `machine.db_number`, not from the record (ADR-0156 (g)). In read-only mode, every step runs as in normal mode (ADR-0154 (l)) | `PlcConnectionExported` (`after_state` holds `machine_id`, `row_version`, the schema version, and the reference number of the recipe, section 10) | Missing, malformed, or unknown `recipe` → `NotFound` (`E-WEB-005`). No such machine → `NotFound` (`E-WEB-005`). Archived machine → `MachineArchived` (`E-PLT-010`, 409). Recipe of another machine → `ConnectionRecipeMismatch` (`E-PLT-029`, 404). No record → `ConnectionNotConfigured` (`E-PLT-027`, 404). Record in a mode that needs the document v2 → `ConnectionNeedsDocumentV2` (`E-PLT-056`, 409). The check follows `E-PLT-027` and comes before `open` and the audit insert. Failed `open` → `SecretUnreadable` (`E-WEB-014`, 500). An S7 record of a machine without `db_number` is a corrupt stored row → `StorageError::Other` (`E-DB-008`, 500). The transaction then rolls back and writes no entry. Export timeout → `Timeout` (`E-WEB-009`). A failed audit insert and a timeout give an error answer without the password |
| `ListExportableRecipes` (query, not a command) | RC, `READ ONLY` | none | Resolve the machine by ADR-0109 (j): the live machine with the code, else the machine with that code and the latest `archived_at`. Join `recipe` and `recipe_version` with `status = 'approved'` and `deleted_at IS NULL`. Select `reference_number`, `name`, `version_number`, `approved_at`, and `content_sha256`. Order by `reference_number` with `COLLATE "C"`. The read runs inside `timeout.export`. The statement takes no row lock | none (ADR-0109 (ab)) | No machine → `NotFound` (`E-WEB-005`). Export timeout → `Timeout` (`E-WEB-009`) |
| `authenticate_basic` (Basic check of the export routes and the adapter routes, not a command) | RC, two transactions T1 and T2 (ADR-0109 (m)) | Before T1: the Basic permit (`export.basic_permits` on an export route, `adapter.basic_permits` on an adapter route, ADR-0227), then one Argon2 permit (`argon2.acquire_timeout`, else `E-WEB-009`). T1: `pg_advisory_xact_lock(1, hashtext($login))` as in `Login`. T2: `app_user FOR NO KEY UPDATE` | T1 through `LoginAttemptStore`, as in `Login`. Outside a transaction: `SELECT app_user WHERE login`. Run the Argon2 check of the password in `spawn_blocking`. An unknown login, an inactive user, and a `TypedLogin` outside `Login` get the dummy hash. Refuse an account of a person after the hash check. T2 through `LoginAttemptStore::confirm_basic(attempt, user, expected_hash)`: lock the user row. Require `is_active`, the role `export_client`, and `password_hash = $expected_hash`. `UPDATE login_attempt SET succeeded = true WHERE id = $attempt`, which can change no row after an `UnlockLogin`. T2 then continues. Commit. T2 inserts no `session` row and writes no audit entry. On a failure, `SecurityEventSink` writes the `security_event` of `Login` with the scheme `basic` in `detail`. In read-only mode, every step runs as in normal mode. The gate layer refuses a claim in read-only mode before the check, so the claim runs no hash (ADR-0227) | none. The check writes no audit entry and does not use `UnitOfWork::commit` | `InvalidCredentials` (`E-IDN-003`, 401) for an unknown, inactive, person, wrong-password, or changed account. `LoginThrottled` (`E-IDN-005`, 429). Argon2 or Basic permit timeout → `Timeout` (`E-WEB-009`) |
| `RequestRecipeLoad` | RC | `machine FOR NO KEY UPDATE`, then `recipe FOR KEY SHARE`, then the approved `recipe_version FOR SHARE`, then the active `load_request FOR UPDATE` (ADR-0227) | Before the transaction: read the `load_request_id` of the form in a `READ COMMITTED READ ONLY` transaction, without a lock. A known id gives the answer of rule 1 or 2 at once, with no permit and no pre-check. For a new id, run the `loadable` check of ADR-0119 (j), (k) on the version, as the version page does (ADR-0119 (l)). The check runs in `spawn_blocking` with a permit of `export.permits` and inside `timeout.export`. In the transaction: read `recipe.machine_id` without a lock. `SELECT archived_at FROM machine WHERE id = $m FOR NO KEY UPDATE`. Read the `load_request_id` again and apply rule 1 or 2. `SELECT machine_id FROM recipe WHERE id = $r FOR KEY SHARE`. `SELECT status, content_sha256 FROM recipe_version WHERE id = $v FOR SHARE`. Apply rules 3 and 4. Rule 5 reads the `machine_link_state` row of the machine without a lock. A status report takes `machine FOR SHARE`, so it waits for the machine lock of this command. `SELECT ... FROM load_request WHERE machine_id = $m AND state IN ('pending', 'claimed') FOR UPDATE`. An overdue `pending` request becomes `expired` with `ended_at = now()`. Then rule 6 checks the active request. Rule 7: `INSERT load_request ... ON CONFLICT (id) DO NOTHING` with the identity columns of 3.20 and the state `pending`. The rules after this table give the conflict path | `RecipeLoadRequested`. Also `RecipeLoadExpired` when the command ends an overdue `pending` request | No such recipe or version, or a malformed `{ref}` or `{n}` → `NotFound` (`E-WEB-005`). The rule order after this table gives `E-LNK-018`, `E-PLT-010`, `E-LNK-014`, `E-LNK-015`, `E-LNK-001`, `E-LNK-002`, and `E-LNK-003`. A busy `export.permits` gate or the end of `timeout.export` → `Timeout` (`E-WEB-009`), and the command writes nothing. A failed blocking task → `TaskFailed` (`E-WEB-011`) |
| `ClaimLoadRequest` | RC | `machine FOR SHARE`, then `recipe_version FOR SHARE`, then `load_request FOR UPDATE` (ADR-0227) | Read `machine_id` and `recipe_version_id` of the request without a lock. The identity columns never change (3.20). `SELECT archived_at, code FROM machine WHERE id = $m FOR SHARE`. `SELECT status FROM recipe_version WHERE id = $v FOR SHARE`. `SELECT ... FROM load_request WHERE id = $id FOR UPDATE`. Apply the rule order after this table. Rule 5: `UPDATE load_request SET state = 'claimed'`, with the account in `claimed_by`, `claimed_at = now()`, and `result_deadline = now() + machine_link.result_timeout`. The answer holds the claimed request and its `result_deadline` (`api.md` 2.11). The claim does not run the `loadable` check. The adapter checks `loadable` of the document (`api.md` 6.3) | `RecipeLoadClaimed` | No request with `{request_id}`, or a malformed value → `E-LNK-004` (404). The rule order after this table gives `E-LNK-006`, `E-LNK-005`, `E-PLT-010`, and `E-LNK-014`. In read-only mode, the gate layer gives `503 E-WEB-006` before the Basic check, so the use case does not run |
| `CancelRecipeLoad` | RC | `machine FOR NO KEY UPDATE`, then `load_request FOR UPDATE` (ADR-0227) | `SELECT archived_at FROM machine WHERE id = $m FOR NO KEY UPDATE` on the live machine of `{code}`. `SELECT ... FROM load_request WHERE id = $id FOR UPDATE`. Apply the rule order after this table. Rule 5: `UPDATE load_request SET state = 'cancelled', ended_at = now()`. In the same transaction, the command reads the active request of the machine for its result | `RecipeLoadCancelled` | No live machine with `{code}`, no request with `{request_id}`, or a malformed value → `NotFound` (`E-WEB-005`). The rule order after this table gives `E-WEB-005`, `E-LNK-006`, and `E-LNK-005` |
| `ReleaseRecipeLoad` | RC | `machine FOR NO KEY UPDATE`, then `load_request FOR UPDATE` (ADR-0227) | `SELECT archived_at FROM machine WHERE id = $m FOR NO KEY UPDATE` on the live machine of `{code}`. `SELECT ... FROM load_request WHERE id = $id FOR UPDATE`. Apply the rule order after this table. Rule 4: `UPDATE load_request SET state = 'released'`, with the user in `released_by` and `released_at = now()`. In the same transaction, the command reads the active request of the machine for its result | `RecipeLoadReleased` | No live machine with `{code}`, no request with `{request_id}`, or a malformed value → `NotFound` (`E-WEB-005`). The rule order after this table gives `E-WEB-005` and `E-LNK-017` |
| `ReportLoadResult` | RC | `load_request FOR UPDATE` only. No machine lock (ADR-0227) | `SELECT ... FROM load_request WHERE id = $id FOR UPDATE`. Apply the rule order after this table. Rule 4 writes the result columns of 3.20 with `reported_at = now()`, also after `result_deadline`. A `succeeded` body with the `content_sha256` of the request gives the state `succeeded`. A `succeeded` body with another hash gives `failed`, the reason `hash_mismatch`, and `written` `all`. A `failed` body gives `failed`, and `reason` and `written` take the received values. A late result after a release keeps the release columns. No rule of the result reads a machine column, so a late result also applies to a request of an archived machine. In read-only mode, every step runs as in normal mode | `RecipeLoadSucceeded` for the stored state `succeeded`, `RecipeLoadFailed` for the stored state `failed` | No request with `{request_id}`, or a malformed value → `E-LNK-004` (404). The rule order after this table gives `E-LNK-008`, `E-LNK-013`, and `E-LNK-007`. A bad body → `E-LNK-009` (422) before the use case |
| `ReportMachineState` (adapter report, not a command) | RC, one short transaction through `MachineLinkStore::record` | The entries sorted once by machine id. Each `machine FOR SHARE`, then each `machine_link_state` upsert, then each lease update of `load_request`. Each step runs in the sorted order (ADR-0227) | `SELECT id, code FROM machine WHERE code = ANY($codes) AND archived_at IS NULL ORDER BY id FOR SHARE` resolves the codes and gives the sorted order. A code without a live machine gets `E-PLT-010` when an archived machine has the code, otherwise `E-PLT-019`. Each upsert is `INSERT machine_link_state ... ON CONFLICT (machine_id) DO UPDATE ... WHERE` the run rule of 3.19 permits the write. A first insert also runs in the sorted order, so a second report waits on the first row and cannot deadlock. The update sets `received_at = GREATEST(received_at, now())`. An entry that the run rule refuses gets `E-LNK-012` for the stored `run_id` and account, otherwise `E-LNK-016`. An applied entry with a `claim` runs the lease: `UPDATE load_request SET result_deadline = GREATEST(result_deadline, now() + machine_link.result_timeout) WHERE id = $claim AND machine_id = $m AND state = 'claimed' AND claimed_by = $account`. Then the report reads `pending` and `claimed` of each applied entry. `claim_lost` holds the `claim` when the lease finds no row. An entry with `E-LNK-012` or `E-LNK-016` only reads `claim_lost` and writes nothing. In read-only mode, every step runs as in normal mode | none. The report and its lease write no audit entry and do not use `UnitOfWork::commit` | A bad body → `E-LNK-009` (422). An empty entry list, too many entries, or a code twice → `E-LNK-010` (422). Both errors come before the use case. The entry results `E-PLT-019`, `E-PLT-010`, `E-LNK-012`, and `E-LNK-016` stay inside the `200` answer (`api.md` 2.11). A `CHECK` of 3.19 is the last line |
| `cleanup` (supervised job, not a command) | RC, one short transaction per statement | The rows of each delete `FOR UPDATE` in `id` order: the expired `session` rows, and the batch of `login_attempt` rows | Through `MaintenanceStore`: `WITH locked AS (SELECT id FROM session WHERE expires_at < now() OR created_at < now() - $absolute_timeout ORDER BY id FOR UPDATE) DELETE FROM session WHERE id IN (SELECT id FROM locked)`. `WITH locked AS (SELECT id FROM login_attempt WHERE id IN (SELECT id FROM login_attempt WHERE attempted_at < now() - $retention ORDER BY attempted_at LIMIT 5000) ORDER BY id FOR UPDATE) DELETE FROM login_attempt WHERE id IN (SELECT id FROM locked)`, each statement in its own transaction, repeated while it deletes 5 000 rows (`login_attempt.purge_batch`). The index `login_attempt_attempted_at_idx` serves it. `SELECT security_event_purge()` once per batch, each call in its own transaction, while the call returns 5 000 (`security_event.purge_batch`, section 4.12) | none | The supervisor logs an error of the job once (`reliability.md` 1.1, 2.4) |
| `CompareSettings` (internal, step 7 of the start of `serve`, not a command) | RC, one transaction | `app_setting FOR NO KEY UPDATE` on every row except the three state keys, ordered by `id`: `SELECT id, key, value, to_jsonb(s) FROM app_setting s WHERE key <> ALL($state_keys) ORDER BY id FOR NO KEY UPDATE`. No other row lock. `app_setting` is outside the lock chain of ADR-0015 | Through `SettingRepository` of the transaction. Compare each configured key with its locked row (`reliability.md` 7.12). A missing row is a difference with the old value `null`. A locked row without a configured key stays unchanged. Per difference: `INSERT INTO app_setting (key, value) VALUES ($k, $v) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_by = NULL`. Trigger `app_setting_set_updated_at` sets `updated_at` on the update path. No statement writes a state key. `upsert` refuses a state key before any write. The operation also runs in read-only mode (ADR-0061 (e)). With no difference, it writes nothing and ends without a commit (ADR-0079) | `SettingChanged` (one entry per difference). `actor = None`, `aggregate_type = 'app_setting'`, the full row before and after (section 10). All entries of one start share one `request_id` | A state key in `upsert` → `E-DB-008`, no write. Each `StorageError` of the transaction. A failed audit insert → `AuditWriteFailed` (`E-AUD-001`). Each failure gives one `ERROR` line, and the server does not start (`reliability.md` 7.12, ADR-0061 (b)) |

`delay(n)` is `0` for `n < 3`, otherwise `min(2^(n-3), 60)` seconds (`reliability.md` section 7.11).

Rules of the load requests (ADR-0227):

- A load request is past a deadline when `now()` of the transaction is equal to or later than that deadline.
- `now()` is the start time of the transaction (1.1). A decision can therefore lag the wall clock by the lock waits of its transaction. `db.lock_timeout` bounds each lock wait (`reliability.md` 7.11).
- Every write reads its rows under the lock and computes the effective state first, with `now()` of its transaction (3.20). It then applies the first rule of the rule order below that matches.
- A write that waited for a lock never moves a time back. The status report sets `received_at = GREATEST(received_at, now())` (3.19).
- A lease sets `result_deadline = GREATEST(result_deadline, now() + machine_link.result_timeout)` (3.20). The lease also applies after the old `result_deadline`.

Rule order. Each row is one rule. The first rule that matches gives the answer:

| Use case | # | Rule | Answer and write |
|---|---|---|---|
| `RequestRecipeLoad` | 1 | A known `load_request_id` with the same machine, recipe, and version | the stored request with its state, writes nothing |
| | 2 | A known `load_request_id` with another machine, recipe, or version | `409 E-LNK-018` |
| | 3 | An archived machine, or a version that is not `Approved` | `E-PLT-010`, or `E-LNK-014` |
| | 4 | The pre-check gave `loadable = false` | `E-LNK-015` |
| | 5 | A link state that is stale, or a state other than `ready_for_changeover` | `E-LNK-001`, or `E-LNK-002` |
| | 6 | An active request, also in the effective state `unknown` | `E-LNK-003`. An overdue `pending` request becomes `expired` first |
| | 7 | Otherwise | a `pending` request with the `load_request_id` as its primary key |
| `ClaimLoadRequest` | 1 | The stored state `claimed` by this account | `200` with the stored claim, writes nothing, also after the claim deadline |
| | 2 | A stored state other than `pending` | `409 E-LNK-006` |
| | 3 | A `pending` request after its claim deadline | `409 E-LNK-005` |
| | 4 | An archived machine, or a version that is no longer `Approved` | `E-PLT-010`, or `409 E-LNK-014` |
| | 5 | Otherwise | `claimed` by this account |
| `CancelRecipeLoad` | 1 | A request of another machine than `{code}` | `404 E-WEB-005` |
| | 2 | The stored state `cancelled` | `200`, writes nothing |
| | 3 | A stored state other than `pending` | `409 E-LNK-006` |
| | 4 | A `pending` request after its claim deadline | `409 E-LNK-005`, writes nothing |
| | 5 | Otherwise | `cancelled` |
| `ReleaseRecipeLoad` | 1 | A request of another machine than `{code}` | `404 E-WEB-005` |
| | 2 | A request with `released_at`, also after a late result | `200`, writes nothing |
| | 3 | An effective state other than `unknown` | `409 E-LNK-017` |
| | 4 | Otherwise | `released` |
| `ReportLoadResult` | 1 | A request that was never claimed (`pending`, `cancelled`, `expired`) | `409 E-LNK-008` |
| | 2 | A request of another claimant | `409 E-LNK-013` |
| | 3 | A request in `succeeded` or `failed` | the parsed body equals the received body: `200` with the stored outcome, writes nothing. Otherwise `409 E-LNK-007` |
| | 4 | A request in `claimed` or `released` | the outcome of the row `ReportLoadResult` above, also after `result_deadline` |

The insert of a load request (ADR-0227):

- `RequestRecipeLoad` inserts with `ON CONFLICT (id) DO NOTHING`, then reads the stored row and applies rule 1 or 2. Two parallel requests with one id for two machines thus get `E-LNK-018`, not `23505`.
- Rule 1 also runs after the `machine` lock, so a parallel retry for the same machine waits for the first commit.
- When the insert finds a conflict, the command reads the stored row in the same transaction. It then rolls the transaction back, also a `RecipeLoadExpired` write of rule 6.
- The command then gives the answer of rule 1 or 2. The answer of rule 1 names the stored state, for example `succeeded`. A second press of an old form thus does not look like a new request.

## 7. PLC primitive type matrix (Assumption A3)

The draft says "required" types without a list. This matrix is the seed content of `plc_type` for `kind = 'primitive'`. A migration can add a row. To delete a row, a migration disables the trigger `plc_type_immutable` of 4.6, deletes the row, and enables the trigger again. The application can do neither. A migration after `0004` that adds or deletes a row writes one audit row per changed row (sections 8 and 10).

"S7 size" is the size of the type on S7 in bytes. It sets the width letter of an address on every platform with an address: `X` for `BOOL`, `B` for 1 byte, `W` for 2 bytes, `D` for 4 bytes. A larger type uses `B` and the address of its first byte. Every `STRING` and `WSTRING` uses `B` for each length (ADR-0139). "Class" is the value of `plc_type.leaf_class` (`LeafClass` of `domain-model.md` 2.1). "Unit" is the base unit of a `duration` or `instant` leaf (Assumption A43). The base-unit table of `domain-model.md` 2.1 gives the range of each count.

| Type | Class | Unit | S7 size | S7 width | CodesysIec | TwinCat3 | S7_1200 | S7_1500 | S7_300 |
|---|---|---|---|---|---|---|---|---|---|
| `BOOL` | `bool` | - | 1 (one bit used) | X | yes | yes | yes | yes | yes |
| `BYTE` | `numeric` | - | 1 | B | yes | yes | yes | yes | yes |
| `WORD` | `numeric` | - | 2 | W | yes | yes | yes | yes | yes |
| `DWORD` | `numeric` | - | 4 | D | yes | yes | yes | yes | yes |
| `LWORD` | `numeric` | - | 8 | B | yes | yes | no | yes | no |
| `SINT` | `numeric` | - | 1 | B | yes | yes | yes | yes | no |
| `USINT` | `numeric` | - | 1 | B | yes | yes | yes | yes | no |
| `INT` | `numeric` | - | 2 | W | yes | yes | yes | yes | yes |
| `UINT` | `numeric` | - | 2 | W | yes | yes | yes | yes | no |
| `DINT` | `numeric` | - | 4 | D | yes | yes | yes | yes | yes |
| `UDINT` | `numeric` | - | 4 | D | yes | yes | yes | yes | no |
| `LINT` | `numeric` | - | 8 | B | yes | yes | no | yes | no |
| `ULINT` | `numeric` | - | 8 | B | yes | yes | no | yes | no |
| `REAL` | `numeric` | - | 4 | D | yes | yes | yes | yes | yes |
| `LREAL` | `numeric` | - | 8 | B | yes | yes | yes | yes | no |
| `STRING` | `string` | - | n + 2 | B | yes | yes | yes | yes | yes |
| `WSTRING` | `string` | - | 2n + 4 | B | yes | yes | yes | yes | no |
| `CHAR` | `char` | - | 1 | B | no | no | yes | yes | yes |
| `WCHAR` | `char` | - | 2 | W | no | no | yes | yes | no |
| `TIME` | `duration` | ms | 4 | D | yes | yes | yes | yes | yes |
| `LTIME` | `duration` | ns | 8 | B | yes | yes | no | yes | no |
| `DATE` | `instant` | day since 1970-01-01 | 2 | W | yes | yes | yes | yes | yes |
| `LDATE` | `instant` | ns since 1970-01-01 | 8 | B | yes | yes | no | no | no |
| `TIME_OF_DAY` | `instant` | ms since midnight | 4 | D | yes | yes | yes | yes | yes |
| `LTOD` | `instant` | ns since midnight | 8 | B | yes | yes | no | yes | no |
| `DATE_AND_TIME` | `instant` | s since 1970-01-01 | 8 | B | yes | yes | no | yes | yes |
| `LDT` | `instant` | ns since 1970-01-01 | 8 | B | yes | yes | no | yes | no |
| `DTL` | `instant` | ns since 1970-01-01 | 12 | B | no | no | yes | yes | no |
| `S5TIME` | `duration` | ms | 2 | W | no | no | no | yes | yes |

Notes:

- One name per type in every document. `LDT` stands for `LDATE_AND_TIME` on CODESYS and TwinCAT 3. `LTOD` stands for `LTIME_OF_DAY`. `TIME_OF_DAY` and `DATE_AND_TIME` are never written as `TOD` or `DT`. The prefixes `TOD#` and `DT#` of `IecLiteral` (`domain-model.md` 2.1) are literal syntax, not type names. A request can use the vendor aliases `TOD`, `DT`, `LTIME_OF_DAY`, and `LDATE_AND_TIME`. `TypeExpr::parse` maps them to the catalog names, and no document holds an alias (ADR-0206).
- A value of a `duration` or `instant` leaf is the integer count of the "Unit" column. The UI shows it as an IEC literal. The "S7 size" column does not change the count.
- On `TwinCat3`, `LDATE`, `LTOD`, and `LDT` need TwinCAT 3.1.4026.0 or later (Assumption A46, ADR-0142).
- On `CodesysIec`, `LDATE`, `LTOD`, and `LDT` need CODESYS V3.5 SP16 or later (Assumption A52, ADR-0200). `LREAL` is an eight-byte binary64 number (Assumption A51, ADR-0199).
- `size_bytes` holds the S7 size on every platform. The editor holds no CODESYS or TwinCAT size and models no layout there (Assumptions A31, A53, ADR-0207). Some vendor sizes differ (ADR-0209 (c)):
  - `DATE` and `DATE_AND_TIME` have 4 bytes on CODESYS and TwinCAT 3.
  - `STRING(n)` has `n + 1` bytes, and `WSTRING(n)` has `2(n + 1)` bytes there.
- String length ranges per platform: the `StringLength` table of `domain-model.md` 2.1 is the definition. The domain checks them. `plc_type_string_length_range` allows 1 to 16382 on every platform.
- `STRING` has two seed rows, both with `machine_id = NULL`. One row has `string_length = 254` and the platforms `S7_300`, `S7_1200` and `S7_1500`. The other row has `string_length = 80` and the platforms `CodesysIec` and `TwinCat3`. `STRING` without a length in a `TypeExpr` means the seed row of the platform of the machine (`domain-model.md` 2.1). A `STRING(20)` for one machine is a `primitive` row with `machine_id` set, `name = 'STRING'`, `string_length = 20`, and `platforms = ARRAY[machine.plc_platform]`, created by `EnsureDerivedType`. The same rule applies to `WSTRING(n)`.
- `WSTRING` has two seed rows, both with `machine_id = NULL`. One row has `string_length = 254` and the platforms `S7_1200` and `S7_1500`. The other row has `string_length = 80` and the platforms `CodesysIec` and `TwinCat3`. `WSTRING` without a length in a `TypeExpr` means the seed row of the platform of the machine.
- S7 layout rules: `S7Address` and `S7Layout` in `domain-model.md` 2.1 define alignment, `BOOL` packing, and overlap. The domain checks them for every parameter with an address (`S7AddressOverlap`, `E-RCP-022`, `S7AddressMisaligned`, `E-RCP-023`). The "S7 size" column is the storage unit of a primitive. The domain computes the layout size of structs and arrays from it and does not store that size.
- Types that are not in scope: IEC `ENUM`, subrange, and alias (Assumption A39), and `POINTER`, `REFERENCE`, `ANY`. A plant that needs another primitive type adds one migration row.
- Siemens families that are not in scope (ADR-0185). The S7 platforms reserve their names as struct names (ADR-0186):
  - parameter and block types: `VARIANT`, `REF_TO`, `TIMER`, `COUNTER`, `BLOCK_FC`, `BLOCK_FB`, `BLOCK_DB`, `BLOCK_SDB`, `VOID`, `PARAMETER`, `INSTANCE`, multi-instances, and formal block parameters
  - system data types: IEC timer and counter types, system structures, `C_ALARM*`, and `C_NOTIFY*`
  - system identifiers: `HW_*`, `EVENT_*`, `OB_*`, `CONN_*`, `DB_ANY`, `DB_WWW`, `DB_DYN`, `REMOTE`, `RTM`, and `PIP`
  - communication and technology types: `TCON_*`, `TADDR_*`, `IF_CONF_*`, `Conf_*`, `TMAIL_*`, `OPC_UA_*`, the technology objects `TO_*`, and FB instance types such as `PID_Compact`
  - the open array `ARRAY[*]` and the named value type (NVT) of S7-1500
- CODESYS and TwinCAT families that are not in scope (ADR-0209). `CodesysIec` and `TwinCat3` reserve some of their names as struct names (ADR-0203):
  - `BIT`, the native integers `__XINT`, `__UXINT`, `__XWORD`, `XINT`, `UXINT`, `XWORD`, and `PVOID`
  - the vector type `__VECTOR`, the compiler types `VERSION` and `__SYSTEM.*`, and library types such as `SysTime`, `RTS_SYSTIMEDATE`, `T_FILETIME`, `TIMESTRUCT`, `T_AmsNetID`, and `ST_AmsAddr`
  - the DUT forms `UNION` and struct `EXTENDS`, `INTERFACE` variables, and function block instances
  - the generic families `ANY_*`, and the open array `ARRAY[*]`
  - the types of the CODESYS Safety Extension, such as `SAFEBOOL` and `SAFEINT`, and every safety program of either vendor
- The editor models the standard program only (Assumption A50). F data types, F-UDTs, F arrays, F open arrays, and F named value types are not in scope.
- The column `S7_1200` is the classic S7-1200 family with firmware 4.1 or later (Assumption A49). The S7-1200 G2 is not in scope.
- `S5TIME` exists on S7-1500 for compatibility. The matrix follows the vendor manuals as of the design date.

## 8. Migrations

- Tool: `sqlx migrate`. Files live in `migrations/` at the repository root. The crate `recipe-db` embeds them with `sqlx::migrate!("../../migrations")`.
- Name: `NNNN_description.sql`, four digits, forward-only. There is no down migration. A mistake is corrected by a new migration. A shipped migration is never edited. `sqlx` verifies the checksum of every applied migration at start and refuses to run when a file changed.
- Files of the first release, of ADR-0098, of ADR-0109, of ADR-0143 to ADR-0145, of ADR-0154, of ADR-0156, of ADR-0157, of ADR-0169, and of ADR-0202:
  - `0001_schema.sql`: functions of 3.0 and 3.3, tables and indexes of section 3, and the one row of `audit_chain_head`. It does not hold the parts of section 3 that `0009`, `0011`, `0012`, and `0013` add.
  - `0002_triggers.sql`: functions and triggers of section 4, except 4.13 and 4.14. `0014` adds 4.13, and `0016` adds 4.14.
  - `0003_grants.sql`: grants and ownership transfer of section 5.2, in the order given there.
  - `0004_seed_plc_types.sql`: the rows of section 7 with UUIDs that never change, so the domain can reference them as constants. Each row carries its `leaf_class`. The insert uses `ON CONFLICT DO NOTHING`, and `sqlx` never re-runs an applied migration.
  - `0005_security_event_guard.sql`: the column grant and the guard trigger of section 5.4 (ADR-0035).
  - `0006_operations.sql`: the index on `security_event.occurred_at`, the function `replication_state()`, and its grant of section 5.5 (ADR-0069).
  - `0007_audit_definer_operators.sql`: the qualified operators and types of `audit_hash_chain()`, `security_event_purge()`, and `security_event_guard()` (ADR-0098 (a)).
  - `0008_audit_log_insert_columns.sql`: the column `INSERT` grants on `audit_log` of section 5.2 (ADR-0098 (b)).
  - `0009_export_client_role.sql`: the value `export_client` of `app_user.role` and its two constraints, added as `NOT VALID` (ADR-0109).
  - `0010_validate_export_client_checks.sql`: `VALIDATE CONSTRAINT` on the two constraints of `0009` (ADR-0109).
  - `0011_plc_type_rules.sql`: one transaction. First the file takes a `SHARE` lock on `plc_type` and `plc_type_member` until it ends (ADR-0143 (k)). A check of the stored rows stops the file when an array row breaks ADR-0145 (a). It also stops the file when two struct names or two member names differ only in case. Then the file runs `CREATE OR REPLACE FUNCTION dims_valid` of section 3.3 (ADR-0145). Then it creates `plc_type_struct_name_ci_unique` of section 3.3 and `plc_type_member_name_ci_unique` of section 3.4 without `CONCURRENTLY` (ADR-0143 (j), (k)). The list `EXEMPT` permits both indexes and the `LOCK TABLE` statement of `0011` (ADR-0143 (k1)).
  - `0012_plc_connection.sql`: the table `plc_connection` of section 3.18, its trigger `plc_connection_a_bump`, and its grants of section 5.2 (ADR-0154). The table is new, so the file rewrites and locks no table that exists.
  - `0013_machine_db_number.sql`: one transaction. Its first statement is `LOCK TABLE machine IN ACCESS EXCLUSIVE MODE`, so no other statement on `machine` runs until the file ends. The list `EXEMPT` permits it (ADR-0157 (i), (i1)). Then a check of the stored rows stops the file when a live S7 machine has no `plc_connection` row. The message names the code of each such machine, and the file changes nothing (ADR-0156 (h)). Then the file adds the column `machine.db_number` of section 3.1 without a default, so it rewrites no table. It adds both checks as `NOT VALID` and the grant of section 5.2 (ADR-0156).
  - `0014_machine_db_number_copy.sql`: one transaction. First it locks every `machine` row `FOR NO KEY UPDATE` in the order of `id` (ADR-0157 (g)). Then one `UPDATE machine ... FROM plc_connection` copies the number of each record with `db_number IS NOT NULL` into its machine (ADR-0156 (i), ADR-0157 (h)). The statement takes a `ROW EXCLUSIVE` lock, not an exclusive lock. The trigger `machine_set_updated_at` sets `updated_at`. The copy writes no audit row (ADR-0156 (i)). Then the file creates the function and the trigger of 4.13 (ADR-0157 (a)).
  - `0015_machine_db_number_validate.sql`: `VALIDATE CONSTRAINT` on the two checks of `0013` (ADR-0156).
  - `0016_recipe_version_insert.sql`: the function and the trigger of 4.14 (ADR-0169). The file does not scan or rewrite a table (ADR-0169 (f)).
  - `0017_machine_string_encoding.sql`: one transaction. It adds the column `machine.string_encoding` of section 3.1 with the constant default `'Latin1'`, so it rewrites no table. It adds both checks as `NOT VALID` and the grant of section 5.2 (ADR-0202 (n), (o)).
  - `0018_machine_string_encoding_validate.sql`: `VALIDATE CONSTRAINT` on the two checks of `0017` (ADR-0202 (o)).
  - `0019_struct_member_transaction.sql`: one transaction. It runs `CREATE OR REPLACE FUNCTION plc_type_immutable` of section 4.6. The file scans and rewrites no table (ADR-0212).
  - `0020_machine_link.sql`: the tables `machine_link_state` of section 3.19 and `load_request` of section 3.20, their indexes, the trigger `load_request_set_updated_at`, and their grants of section 5.2 (ADR-0227). The file also holds the functions and the triggers of 4.15 and 4.16. The tables are new, so the file rewrites and locks no table that exists.
  - `0021_plc_comm_driver.sql`: one transaction. It adds the column `parameter.plc_symbol` of section 3.12 without a default and its column grant of section 5.2. It changes the three checks `plc_connection_shape`, `plc_connection_credentials`, and `plc_connection_mode_value` of section 3.18 and adds `plc_connection_rest_address`. It adds the five checks as `NOT VALID`, so the file scans no table (ADR-0230, ADR-0231).
  - `0022_plc_comm_driver_validate.sql`: `VALIDATE CONSTRAINT` on the five checks of `0021` (ADR-0230, ADR-0231).
  - `0023_parameter_plc_symbol_unique.sql`: it starts with `-- no-transaction`. It holds the one statement `CREATE UNIQUE INDEX CONCURRENTLY` of the index `parameter_plc_symbol_ci_unique` of section 3.12 (ADR-0231). It is the first `-- no-transaction` file. The statement has no `IF NOT EXISTS`. An INVALID index of an earlier attempt therefore makes the next attempt stop on `42P07`. `sqlx` does not record the file as applied.
- Migrations never create roles (section 5.1) and never seed a user. The first administrator is created by `recipe-server create-admin` (ADR-0020). It reads the password from stdin or from a secret file and hashes it with Argon2id. It inserts the row with `must_change_password = true`. It does nothing when an active administrator exists.
- Runner: the one-shot Compose service `migrate` runs `recipe-server migrate` as `recipe_migrator` after `db` is healthy and before `app` starts. The `app` container never holds the migrator credential. Every migration runs in one transaction. `sqlx::migrate!` gives no hook inside that transaction, so a `SET LOCAL` is not possible. The runner therefore sets `lock_timeout` to `migrate.lock_timeout` at session level on its connection, before the first migration. On `55P03` (lock not available) the runner retries up to `migrate.retries` times with a pause of `migrate.retry_pause`, then exits non-zero (`reliability.md` 7.11). The upgrade stops and `app` keeps the old image.
- A migration that needs `CREATE INDEX CONCURRENTLY` starts with the line `-- no-transaction` and contains only that statement. A concurrent index on an audit object is not a migration. Section 5.1 gives the runbook procedure and the migration that records the index.
- Before each attempt, the migrator drops a listed concurrent index that is INVALID or that has no successful row in `_sqlx_migrations`. The list `CONCURRENT_INDEXES` of `crates/recipe-db/src/migrator.rs` names one index for each `-- no-transaction` file. A new `-- no-transaction` file adds its pair to that list in the same change. `reliability.md` 5 gives the steps (ADR-0233).
- CI rejects a migration that rewrites a table, scans it under an exclusive lock, or holds a lock that blocks writes. The rule applies to every table (`reliability.md` 5). The script `deploy/ci/migration_rewrite.py` runs this check on every file of `migrations/`. The script rejects these forms (ADR-0127 (n) to (u), ADR-0136, ADR-0153):
  - `ALTER TABLE ... TYPE`.
  - `ADD COLUMN ... DEFAULT` with a volatile default. `ADD COLUMN` without a `DEFAULT` also counts when its domain type has a volatile default (ADR-0153 (i)).
  - `SET NOT NULL` without a valid `CHECK (... IS NOT NULL)` first.
  - `ADD COLUMN ... GENERATED ALWAYS AS (...) STORED`.
  - `ADD CHECK` or `ADD FOREIGN KEY` without `NOT VALID`. An inline `CHECK` or `REFERENCES` in `ADD COLUMN` also counts.
  - `CREATE INDEX` without `CONCURRENTLY`, also with `IF NOT EXISTS`.
  - `ADD UNIQUE` without `USING INDEX`. An inline `UNIQUE` in `ADD COLUMN` also counts.
  - `ADD PRIMARY KEY`, also with `USING INDEX`. An inline `PRIMARY KEY` in `ADD COLUMN` also counts.
  - `ADD EXCLUDE`.
  - `VACUUM FULL`, also in the form `VACUUM (FULL, ...)`.
  - `CLUSTER`.
  - `ALTER TABLE ... SET TABLESPACE`.
  - `ALTER TABLE ... SET LOGGED` or `SET UNLOGGED`.
  - `ALTER TABLE ... SET ACCESS METHOD`.
  - `ALTER DOMAIN ... ADD CHECK` without `NOT VALID`, and `ALTER DOMAIN ... SET NOT NULL`.
  - `ALTER DOMAIN ... VALIDATE CONSTRAINT`. It takes a `SHARE` lock on each table that uses the domain and scans that table.
  - `LOCK TABLE`.
  - `ADD COLUMN` with a domain type that has a `CHECK` or a `NOT NULL`, also through its base domain. The form counts also without a `DEFAULT`.

  A table that an unconditional `CREATE TABLE` in the same file creates is exempt, except for `VACUUM FULL` and `CLUSTER` without a table name. A domain that an unconditional `CREATE DOMAIN` in the same file creates is exempt in the same way, also for `ALTER DOMAIN ... VALIDATE CONSTRAINT`. That domain gives no exemption for `ADD COLUMN` on a table of an earlier file (ADR-0153 (d), (i)). A `DO` block also fails the check. An entry of the list `EXEMPT` permits one (file, form) pair when it cites an ADR. Breaking changes use expand and contract. ADR-0136 (Risks) lists the forms that the check does not read.
- A migration never rewrites `audit_log` rows and never drops a column that an older audit row references in `before_state` or `after_state`.
- Schema changes and the seed of `0004` write no audit row. `_sqlx_migrations` is their record. A later data migration that changes catalog rows writes one audit row per changed row under `SET ROLE audit_owner` (section 5.1). The row has `actor_user_id = NULL`, and `request_id` is the UUID of the migration version, a constant in the file. The state rule of section 10 applies.
- The one-shot service `backup-premigrate` writes a `_premigrate` dump before `migrate` starts (`reliability.md` sections 7.1 and 7.7).

## 9. Examples

### 9.1 JSONB value

UDT `ST_Zone` for machine `M12` on `S7_300`, revision 1:

| ordinal | member_name | member_type |
|---|---|---|
| 1 | `temp_sp` | `REAL` |
| 2 | `active` | `BOOL` |
| 3 | `ramps` | `ARRAY[1..3] OF INT` (an `array` row with `element_type_id = INT`, `dim_lower = {1}`, `dim_upper = {3}`, `name = NULL`) |
| 4 | `label` | `STRING(16)` (a machine-specific `primitive` row) |

Parameter `ZONE_1` with `plc_type_id = ST_Zone` has this `value`:

```json
{
  "temp_sp": 85.5,
  "active": true,
  "ramps": [10, 20, 30],
  "label": "Zone A"
}
```

Rules that the domain checks before the row is written (I7):

- The object has exactly the member names `temp_sp`, `active`, `ramps`, `label`. No extra key. No missing key.
- `ramps` has exactly 3 elements. Index 1 of the PLC is JSON index 0. A two-dimensional array `ARRAY[0..1,1..2]` is a JSON array of 2 arrays of 2 elements. The first dimension is the outer JSON level, and the last index changes fastest (ADR-0209 (e)). `ARRAY[1..2,1..3] OF INT` is a JSON array of 2 arrays of 3 elements.
- `85.5` is a valid `REAL`. The domain writes numbers in canonical decimal form (`150`, not `1.5e2`), so the stored text is stable. `"Zone A"` has at most 16 characters.

Matching `parameter_limit` rows for `ZONE_1` (Assumption A36, ADR-0022: every numeric, string, duration, and instant leaf has a limit):

| parameter_id | recipe_version_id | leaf_path | min_value | max_value | max_length |
|---|---|---|---|---|---|
| `ZONE_1` | `V7` | `.temp_sp` | `20` | `120` | NULL |
| `ZONE_1` | `V7` | `.ramps[*]` | `0` | `100` | NULL |
| `ZONE_1` | `V7` | `.label` | NULL | NULL | `12` |

`.active` has no row. A `BOOL` leaf has no limit. `.ramps[*]` applies to every element of `ramps`. A row `.ramps[2]` next to `.ramps[*]` is rejected by the domain. `leaf_path` uses PLC indices (`[1]` to `[3]`), not JSON indices. A primitive parameter such as `SPEED : INT` has one row with `leaf_path = ''`.

### 9.2 Audit diff for a parameter

`SetParameterValue` on `ZONE_1` changes `temp_sp` from `85.5` to `90`. The audit entry stores a diff, not two full rows:

```json
{
  "action": "ParameterValueSet",
  "entity_type": "parameter",
  "entity_id": "…ZONE_1 row id…",
  "aggregate_type": "recipe",
  "aggregate_id": "…recipe id…",
  "before_state": { "value": { ".temp_sp": 85.5 } },
  "after_state":  { "value": { ".temp_sp": 90 } }
}
```

Keys of the diff are leaf paths. `ParameterDefinitionUpdated` uses column names (`"tag"`, `"unit_id"`, `"plc_type_id"`, `"s7_address"`, `"plc_symbol"`) in the same shape. `ParameterAdded` stores the full row in `after_state`, and `ParameterRemoved` stores it in `before_state` (section 10). When `ParameterDefinitionUpdated` replaces a type that has no tree, `before_state.value` holds the whole stored value under the key `""`. `after_state.value` then holds the value leaves of the new type, also when both sides are equal (ADR-0195).

## 10. Audit actions

`audit_log.action` holds one of these names. The domain enum `AuditAction` has the same variants. No other value is written.

| Context | Actions |
|---|---|
| Plant Model | `MachineCreated`, `MachineRenamed`, `MachineDataBlockSet`, `MachineStringEncodingSet`, `MachineArchived`, `UnitAdded`, `UnitRenamed`, `UnitArchived`, `UdtDefined`, `DerivedTypeCreated`, `PlcConnectionSet` |
| Recipe Management | `RecipeCreated`, `RecipeRenamed`, `RecipeDeleted`, `RecipeRestored`, `VersionCreated`, `DraftDiscarded`, `VersionApproved`, `VersionRetired`, `ParameterAdded`, `ParameterDefinitionUpdated`, `ParameterValueSet`, `LimitsReplaced`, `TranslationUpserted`, `TranslationRemoved`, `ParameterRemoved`, `TypeRevisionRebound` |
| Identity and Access | `UserLoggedIn`, `UserLoggedOut`, `UserCreated`, `UserRoleSet`, `UserDeactivated`, `UserActivated`, `PasswordReset`, `OwnPasswordChanged`, `LoginUnlocked` |
| Export | `VersionExported`, `PlcConnectionExported` |
| Machine Link | `RecipeLoadRequested`, `RecipeLoadClaimed`, `RecipeLoadSucceeded`, `RecipeLoadFailed`, `RecipeLoadCancelled`, `RecipeLoadExpired`, `RecipeLoadReleased` |
| Configuration | `SettingChanged` |

State rule for `before_state` and `after_state` (the same rule as ADR-0005 and `domain-model.md` 2.4):

- Five actions store a diff object of the changed fields: `ParameterDefinitionUpdated`, `ParameterValueSet`, `LimitsReplaced`, `TranslationUpserted`, and `TypeRevisionRebound`. One exception applies. When `ParameterDefinitionUpdated` replaces a type without a tree, it writes both value sections, also for equal sides (ADR-0195).
- Every other action stores the full row of the changed entity as JSON, without `password_hash`. This includes `ParameterAdded` and `ParameterRemoved`. A create stores the row in `after_state`, a delete stores it in `before_state`, and an update stores it in both.
- The full row of a parameter holds its limit rows and its translation rows. The full row of a struct holds its member rows. The lock statement gives the row before the change, and the write statement gives the row after it (ADR-0029).
- The full row of `LoginUnlocked` is the `app_user` row without `password_hash`, with the child array `login_attempts`. The before-state holds the newest `audit.unlock_rows` deleted attempts and the field `login_attempt_count` with the number of all deleted attempts. The after-state holds an empty array (ADR-0035).
- Four actions store a specific state object instead of a row. `UserLoggedIn` and `UserLoggedOut` store `session_ref`. `VersionExported` stores the version id, the schema version, and `content_sha256`.
- The full row of `ParameterAdded` and `ParameterRemoved` holds the key `plc_symbol`, with `null` for a parameter without a symbol. The diff of `ParameterDefinitionUpdated` holds the key `plc_symbol` only when it changes (ADR-0231).
- `PlcConnectionExported` stores `machine_id`, `row_version`, the schema version, and the reference number of the recipe (ADR-0154 (j)).
- `PlcConnectionSet` stores the full `plc_connection` row without `password_sealed`. It adds `password_set` and `password_changed` to the full row (ADR-0154 (h)).
- `password_set` tells whether the row holds a ciphertext. `password_changed` tells whether the command wrote a new ciphertext or set the column to `NULL`.
- A unit export (document v2) adds two keys to the `after_state` of `VersionExported`. `scope_unit_path` holds the `UnitPath` of the request. `scope_sha256` holds the hash of the scope hashed body. The key for the schema version holds `"2"` (ADR-0109 (ab)). An export of the whole version has neither key.
- An export with HTTP Basic has the `ExportClient` account as actor. `exported_by` holds its login. The entry holds no session reference, because the request has no session (ADR-0109 (mb)). `PlcConnectionExported` follows the same actor rule and holds no session reference (ADR-0154 (j)).
- `VersionApproved` adds `allow_outdated` to the full row.
- `MachineDataBlockSet` stores the full `machine` row in both states, as `MachineRenamed`. The copy in `plc_connection` writes no entry (ADR-0156 (j)).
- `MachineStringEncodingSet` stores the full `machine` row in both states, as `MachineDataBlockSet` (ADR-0202 (d4)).
- The seven actions of a load request store the full `load_request` row of 3.20 (ADR-0005, ADR-0227). `RecipeLoadRequested` is a create and stores the row only in `after_state`.
- The other six actions of a load request store the row in `before_state` and in `after_state`. The lock statement gives the row before the change, and the write statement gives the row after it.
- The row holds account ids and no secret. It holds no password, no hash of a password, and no token.
- `RecipeLoadClaimed`, `RecipeLoadSucceeded`, and `RecipeLoadFailed` have the `ExportClient` account of the adapter as actor (ADR-0227).
- The status report `ReportMachineState` and its lease write no audit entry (`domain-model.md` 5). The table `machine_link_state` is not audited (ADR-0227).

`aggregate_type` and `aggregate_id` per entity type:

| `entity_type` | `aggregate_type` | `aggregate_id` |
|---|---|---|
| `machine`, `unit`, `plc_type` | `machine` | machine id. The application never writes a global type, so a type row that the application writes always has a machine |
| `plc_type`, a global primitive row that a data migration changes (section 8) | `plc_type` | type id |
| `recipe`, `recipe_version`, `parameter` | `recipe` | recipe id |
| `app_user` | `app_user` | user id |
| `app_setting` | `app_setting` | setting id |
| `plc_connection` | `machine` | machine id |
| `load_request` | `machine` | machine id (ADR-0227) |

`entity_type` is the table name of the changed row, with one exception. A change of a `parameter_limit` row or a `parameter_translation` row writes `entity_type = 'parameter'` and `entity_id` = the parameter id. The diff names the leaf path of the limit or the language of the translation. `draft_editor` rows are not audited.

`UserLoggedIn` and `UserLoggedOut` write `entity_type = 'app_user'` and `entity_id` = the user id, because `session.id` is text and `entity_id` is a UUID. Their state object holds `session_ref`, the first 16 hex characters of the session id. The audit filter of `AuditViewRecipes` (`api.md` 2.9) selects `aggregate_type = 'recipe'`. A role with only `AuditViewRecipes` thus does not see the entries of a load request (ADR-0227).
