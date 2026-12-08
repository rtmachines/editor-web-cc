# Reliability

Status: Accepted (design stage, revised 2026-10-12 after review)
Source of requirements: `general-draft.txt` (R29 to R38, R42, R43)
Related: `overview.md`, `domain-model.md`, `data-model.md`, `api.md`, ADR-0014, ADR-0015, ADR-0019, ADR-0020, ADR-0022, ADR-0057 to ADR-0071

This document specifies how the system stays correct and available during continuous 24/7 operation. Each section names the rule and the mechanism that enforces it. Section 7.11 is the single source for every numeric setting. Other documents link to it. A value repeated elsewhere must equal 7.11.

## 1. Error handling

### 1.1 Error types per crate

Each library crate owns its error types, with two exceptions. `recipe-export` returns `ExportError` of `recipe-domain`. `recipe-db` maps into `StorageError` of `recipe-app`. The binary crate uses `anyhow`. Every variant has exactly one owner.

| Crate | Error type | Variants |
|---|---|---|
| `recipe-domain` | `PlantError`, `RecipeError`, `IdentityError`, `ExportError`, `LinkError` | One `thiserror` enum per bounded context. Leaf errors. Every row with prefix `E-PLT`, `E-RCP`, `E-IDN` and a number below 030 in section 1.2, and every `E-PLT-050..069` and `E-RCP-050..069` row. `LinkError` is the fifth enum. It owns every `E-LNK` row with a number below 030 (ADR-0227). `ExportError` lives in the module `export` and owns every `E-EXP` row: `NoApprovedVersion { reference }`, `VersionNotExportable { reference, number }`, `ContentHashMismatch { reference, number }`, `Serialize(#[from] serde_json::Error)`. Three carriers own no row of section 1.2 (ADR-0027, ADR-0165 (b)). The `code()` of a carrier returns the code of an inner error. `RecipeErrors` holds one or more `RecipeError` values, and its `code()` returns the code of the first entry. `DraftError` holds a `RecipeError`, a `PlantError`, a `RecipeErrors`, or a `StoredDefect` (ADR-0195). A `StoredDefect` is a stored part that a command reads and that fails the earlier rule set. It holds the key of the parameter when one exists and the first error of the part. `From<DraftError> for AppError` turns it into `StorageError::Other` (`E-DB-008`). `PlantErrors` holds one or more `PlantError` values of one connection request (ADR-0154). Its `code()` returns the code of the first entry, like `RecipeErrors` (ADR-0165 (c)). `SnapshotItem` is one problem of the snapshot check. Its `code()` returns the code of its inner error, and `SnapshotItem::UnknownUnit` returns `E-PLT-020` (ADR-0165 (j)). `ValueFaults` holds the faults of one value and owns no code. A draft function turns it into `RecipeErrors` (ADR-0041). `LeafTextsError` is a parse reason of `LeafTexts` without a code (ADR-0025, ADR-0039) |
| `recipe-app` | `AppError`, `AuditError`, `StorageError`, `CheckResultFault` | `AppError`: `#[from] PlantError`, `#[from] PlantErrors`, `#[from] RecipeError`, `#[from] RecipeErrors`, `#[from] IdentityError`, `#[from] ExportError`, `#[from] LinkError` (ADR-0227), plus `Forbidden { operation }`, `Unauthenticated`, `NotFound { entity }`, `ConcurrentEdit { reference, number, expected, actual }`, `ConnectionConcurrentEdit { code, expected, actual }`, `SecretUnreadable { code }`, `Timeout { stage }`, `TaskFailed { stage }`, `AuditWriteFailed { cause }`, `Storage(#[from] StorageError)`, `Audit(#[from] AuditError)` (ADR-0089 (a)). `stage` of `Timeout` is `Argon2Permit`, `ValueBodyPermit` (ADR-0211), `Validation`, `Export`, `Request`, `Diff` (ADR-0050), or `DetachedSlot`. `stage` of `TaskFailed` is `PasswordHash` or `Validation`, the two kinds of `spawn_blocking` work (2.2), `Export` (ADR-0029), `Token`, a failed read of random bytes from the operating system (ADR-0035), or `Diff` (ADR-0050). `stage` of `TaskFailed` can also be `Detached`, a panic of a detached task (ADR-0172 (aa)). `DetachedSlot` of `Timeout` is the wait for a slot of a detached task (2.4 rule 7, ADR-0172 (w)). `cause` of `AuditWriteFailed` is the `StorageError` of the failed audit insert. It is the `source` of the error. It is not part of the user message, and the `WebError` mapping logs it with the error. `AuditError`: `ChainBroken { chain_seq }`, raised by the job `audit_chain_check`. The job returns it as `AppError::Audit`, and `AppError::code()` gives its code `E-AUD-002`. `StorageError` is the error type of the storage ports: `Duplicate { constraint }`, `MissingReference { constraint }`, `Constraint { code, message }`, `Deadlock { cause }`, `StatementTimeout`, `PoolTimeout`, `Unavailable`, `Other { sqlstate, source }`. `cause` of `Deadlock` is `Deadlock`, `LockTimeout`, or `Serialization` (ADR-0035). `source` is a boxed `std::error::Error`, so `recipe-app` holds no `sqlx` type. `WebhookFault` is the reason of a failed call of the port `AlertWebhook` and owns no code, like `ValueFaults` (ADR-0025, ADR-0060 (r), ADR-0063 (n)). `CipherFault` is the reason of a failed call of the port `CredentialCipher` and owns no code, like `WebhookFault`. The use case maps a failed `open` to `SecretUnreadable` and a failed `seal` to `TaskFailed { stage: Token }` (ADR-0154). `code` of `ConnectionConcurrentEdit` and `SecretUnreadable` is the machine code. `CheckResultFault` is the error type of a failed read of the port `CheckResults` (ADR-0151 (j3), ADR-0165 (d)). `Unreadable { check, source }` owns `E-WEB-016`, and `Malformed { check }` owns `E-WEB-017` (ADR-0165 (e)). The job `alerts` writes the `WARN` line of this fault with the field `error_code` (ADR-0165 (h)) |
| `recipe-db` | none public | Maps `sqlx::Error` into `StorageError` of `recipe-app` with the rule below. `recipe-db` depends on `recipe-app`, and `recipe-app` does not depend on `recipe-db` (`overview.md` 5) |
| `recipe-export` | none | No error type of its own. The JSON writer of the HTTP response returns `ExportError` of `recipe-domain` |
| `recipe-web` | `WebError` | `#[from] AppError`, plus `PayloadTooLarge { limit }`, `BadRequest { field, reason }`, `BadRow { row, field, reason }` (ADR-0037), `BadQuery { field, reason }` (a query value with no input on the page, ADR-0050 (e)), `CsrfRejected`, `ReadOnlyMode`, `MissingBasicCredentials`, `Internal { request_id }`. `MissingBasicCredentials` is a unit variant with `E-WEB-012`. It carries no part of the `Authorization` header, because the header holds a password (ADR-0109 (ma)). Two carriers own no code. `Fields { lines, form, failure }` holds a non-empty list of field errors, and `code()` returns the code of the first line (ADR-0041). `failure` holds the `AppError` of a failed read that the handler needs for its form. A caller sets `failure` only with `form: None`. The `WebError` mapping logs it once, in the line of the error (ADR-0049). `Conflict { error, view }` holds `AppError::ConcurrentEdit` and the data of the last change, and `code()` returns `E-WEB-001` of the inner error (ADR-0043). `WebError` has no `#[from] ExportError`. An `ExportError` of the JSON writer becomes `AppError` first and reaches `WebError` only through `AppError` |
| `recipe-server` | `anyhow::Error` | Everything, only in `main()`, configuration loading, subcommands, and wiring. One exception owns no code: `AcceptLoopEnded`, a marker in the `anyhow` chain that `exit_code` reads to give exit code 70 (ADR-0125 (c), (d)) |

Rules:

- Every error variant carries the values that identify the failure (recipe reference, version number, tag, leaf path). It never carries a password, a password hash, a session token, or a cookie value.
- Every error type implements `Display` for the user message and for the log line. `Debug` on a type that holds a secret redacts it. The log never uses `Debug`.
- Every error type has a `code(&self) -> ErrorCode` method. The code is stable. The message template can change. The code cannot.
- A value object without its own row in section 1.2 returns a reason from `parse`. A reason is a field type, not an error type, and has no `code()`. The caller wraps it into its coded error (ADR-0025). `WebhookFault`, the reason of a failed call of the port `AlertWebhook`, is a reason of the same kind (ADR-0060 (r)). `DiskFault` of the port `DiskSpace` and `BackupFault` of the port `BackupDirectory` are reasons of the same kind too (ADR-0073 (b)). `CipherFault` of the port `CredentialCipher` is a reason of the same kind (ADR-0154).
- `?` converts between layers through `From`. A `map_err` closure appears only when it adds context.
- `recipe-db` maps `sqlx::Error` to `StorageError` by SQLSTATE in this order: a `RAISE EXCEPTION` whose message starts with a trigger code from section 1.2 becomes `StorageError::Constraint { code, message }` with that code. The trigger codes are `E-PLT-030..049`, `E-RCP-030..049`, `E-LNK-030..049` (ADR-0227), and `E-AUD-003`. `23505` becomes `Duplicate`. `23503` becomes `MissingReference`. `23514` without a trigger code becomes `Constraint { code: "E-DB-003", .. }`. `40P01` becomes `Deadlock { cause: Deadlock }`. `40001` becomes `Deadlock { cause: Serialization }`. `57014` becomes `StatementTimeout`. `55P03` becomes `Deadlock { cause: LockTimeout }` (a lock wait that hit `lock_timeout`). A pool acquire timeout becomes `PoolTimeout`. A connection error becomes `Unavailable`. Any other code becomes `Other`.
- `SetUserRole` and `DeactivateUser` run in `READ COMMITTED` with no retry. They take the class-4 guard lock of the last Administrator first (ADR-0096). Only the first-administrator operation of `create-admin` runs in `SERIALIZABLE`. It runs once more on `Deadlock { cause: Serialization }`, also when it comes from the audit insert or from the commit. A second serialization failure returns `E-DB-001` (ADR-0035). Every other command runs in `READ COMMITTED` with no retry. `40P01` maps to `E-DB-001` and is logged at `ERROR`, because a deadlock is a bug in the lock order (ADR-0015).
- `recipe-app` maps `StorageError::Duplicate` to the domain duplicate error of the use case (`DuplicateReference`, `DuplicateMachineCode`, `DuplicateUnitPath`, `DuplicateLogin`, `DuplicateTag`, `DuplicateTypeName`, `DuplicateMemberName`, `DraftAlreadyExists`) by the constraint name. A `Duplicate` with an unknown constraint name stays `AppError::Storage` with code `E-DB-006`. The same rule maps `StorageError::MissingReference` by the constraint name, for example `unit_parent_exists` to `ParentNotFound`. An unknown name gives `E-DB-007`.
- `AppError::Timeout { stage }` owns `E-WEB-009`. The Argon2 permit, the value body permit (stage `ValueBodyPermit`, ADR-0211 (o)), the snapshot validation, the export, and the diff of two versions (ADR-0050) use it. The request timeout layer of `recipe-web` returns `AppError::Timeout { stage: Request }` (ADR-0058 (g)), so every timeout has one code.
- A slot of `identity.detached_tasks` that does not come within `argon2.acquire_timeout` also gives `Timeout { stage: DetachedSlot }`. Nothing commits (ADR-0172 (w)). After the drain of 7.3, the slot wait and the spawn fail at once with this error (ADR-0173 (x), (y)).
- A body that does not arrive within the body deadline of 7.4 also gives `AppError::Timeout { stage: Request }` (`E-WEB-009`). Every other error of the body read stays `E-WEB-003` (ADR-0058 (j)).
- `AppError::TaskFailed { stage }` owns `E-WEB-011`. `E-WEB-010` stays the code of a panic that one of the two panic layers of 2.4 rule 3 catches.
- This rule holds the one list of the causes of `E-WEB-011`. Other documents refer to it.
  - The use case maps the `JoinError` of a `spawn_blocking` task to it (2.4).
  - The use case maps the closed sender of a detached task to it (ADR-0172 (aa)).
  - A failed read of random bytes gives it with the stage `Token` (ADR-0195). The bytes are those of an identifier, a session token, a CSRF token, or a one-time password.
  - A failed seal of a PLC password gives it with the stage `Token` too (ADR-0154).
  - A failed Argon2 hash gives it with the stage `PasswordHash` (ADR-0195). This includes a failed read of the random bytes of the salt.
  - A closed Argon2 permit gives it with the stage `PasswordHash` too (ADR-0195).
- An error is logged exactly once. The log statement is in the `WebError` to HTTP mapping in `recipe-web`. Lower layers add context and propagate. They do not log the error.
- The backstop panic layer of 2.4 rule 3 writes the line of its own `E-WEB-010` answer, because `render_errors` does not run for it (ADR-0057 (g)).
- A caught panic gives two `ERROR` lines: the event of the panic hook and the line of `E-WEB-010`. These are two events, so the rule above stays true (ADR-0057 (f)).
- The detached task of 2.4 rule 7 logs a lost security event once at `WARN`. It writes the line before it sends its result. It also writes the event of a T2 refusal (ADR-0172 (m), (n), ADR-0173 (e), (h)).
- The line holds `error_code` and `request_id`. The task runs with `.instrument(Span::current())`, so the line keeps the span of the request (ADR-0172 (t)).
- The use case does not return the storage fault of the event. The handler never logs a lost event (ADR-0172 (o), (r)).
- When no request future receives an `Err` result, the task logs it once at `WARN` with `error_code` and `chain` (ADR-0173 (m) to (p)).
- After a lost event, `UnlockLogin` completes (ADR-0130 (a)). `Login`, `ChangeOwnPassword`, and the Basic check give their refusal or their throttle answer (ADR-0172 (p), (q)).
- A handler of `api.md` section 5.4 logs a failed read after a committed command once at `WARN`. The line holds `error_code`, `request_id`, and `chain` (ADR-0163 (i)).
- The handlers `save` and `rebind` log a render fault or a missing target name after the commit the same way, with `E-WEB-010` (ADR-0245).
- The shared function of the notice answer in `recipe-web` writes this line. The `WebError` mapping does not run for it (ADR-0163 (j)).
- A background job logs a handled fault once at `WARN` and continues, for example a `WebhookFault`. It returns `Err` only for an error of level `ERROR` of 3.3. The supervisor logs that `Err` once inside the span `job` of 3.2 (ADR-0060 (p), (q), ADR-0088 (a)). The one exception is the failed snapshot read of the job `alerts` in 3.7. The supervisor logs it at `WARN` (ADR-0089 (d)).
- The log line of an error holds its code and the `Display` text of each error in the chain. It never holds the `Debug` output of an error, because the `Debug` of a database error holds the row values of the detail (ADR-0035).
- The log line of `AppError::Timeout` also has the field `stage` with the `Display` text of `TimeoutStage`. The line of another error has no field `stage`, and the chain holds no stage text (ADR-0129).
- The HTTP response contains the error code, the user message, and the `request_id`. It does not contain the `Debug` output, a stack trace, or an SQL fragment.

### 1.2 Error code registry

Format: `E-<CTX>-<nnn>`. `CTX` names the layer that reports the code: `PLT` (Plant Model), `RCP` (Recipe Management), `IDN` (Identity and Access), `AUD` (Audit), `EXP` (Export), `DB` (storage adapter), `WEB` (HTTP layer and cross-cutting application results). `nnn` is a three-digit number. Ranges: `E-PLT-001..029` and `E-RCP-001..029` for domain variants, `E-PLT-030..049` and `E-RCP-030..049` for database triggers, `E-PLT-050..069` and `E-RCP-050..069` for domain variants after `E-PLT-029` and `E-RCP-029`, `E-IDN-001..019`, `E-AUD-001..009`, `E-EXP-001..009`, `E-DB-001..009`, `E-WEB-001..019`. The context `LNK` (Machine Link, ADR-0227) uses `E-LNK-001..029` for domain variants and `E-LNK-030..049` for database triggers. A number is never reused after a variant is deleted.

The registry lives in `crates/recipe-domain/src/error_codes.rs` as one constant table. A test in `recipe-server` collects the `code()` of every variant of every crate and checks that each code is unique and present in the table.

Message templates are English, ASD-STE100. `{…}` marks a value from the variant.

| Code | Owner::Variant { fields } | HTTP | User message |
|---|---|---|---|
| `E-PLT-001` | `PlantError::DuplicateMachineCode { code }` | 409 | Machine code {code} is already in use. Use a different code. |
| `E-PLT-002` | `PlantError::UnitDepthExceeded { path }` | 422 | Unit path {path} has more than 5 levels. Use at most 5 levels. |
| `E-PLT-003` | `PlantError::ParentNotFound { path }` | 422 | The parent unit of {path} does not exist. Create the parent unit first. |
| `E-PLT-004` | `PlantError::DuplicateUnitPath { path }` | 409 | Unit {path} already exists on this machine. |
| `E-PLT-005` | `PlantError::TypeCycle { type_name }` | 422 | Type {type_name} contains itself. Delete the circular member. |
| `E-PLT-006` | `PlantError::MemberTypeNotOnPlatform { type_name, member, platform }` | 422 | Member {member} of {type_name} uses a type that does not exist on {platform}. |
| `E-PLT-008` | `PlantError::LastMainUnit { code, path }` | 409 | Unit {path} is the last main unit of machine {code}. A machine needs one main unit. |
| `E-PLT-009` | `PlantError::UnitArchived { path }` | 409 | Unit {path} is archived. Select a live unit. |
| `E-PLT-010` | `PlantError::MachineArchived { code }` | 409 | Machine {code} is archived. |
| `E-PLT-011` | `PlantError::MachineHasDraft { code, reference }` | 409 | Machine {code} has a draft in recipe {reference}. Approve or discard the draft first. |
| `E-PLT-012` | `PlantError::UnitReferencedByDraft { path, reference }` | 409 | Unit {path} is used by the draft of recipe {reference}. Move or delete those parameters first. |
| `E-PLT-013` | `PlantError::DerivedTypeInvalid { type_expr, reason }` | 422 | The type {type_expr} is not valid: {reason}. Use a type such as INT, STRING(20), ST_Zone@3, or ARRAY[1..8] OF REAL. |
| `E-PLT-014` | `PlantError::UnitReferencedByApproved { path, reference }` | 409 | Unit {path} is used by the approved version of recipe {reference}. An Administrator can retire the version. |
| `E-PLT-015` | `PlantError::DuplicateTypeName { type_name }` | 409 | Type {type_name} already exists on this machine. Create a new revision instead. |
| `E-PLT-016` | `PlantError::StructHasNoMembers { type_name }` | 422 | Type {type_name} has no members. Add at least one member. |
| `E-PLT-017` | `PlantError::InvalidUnitPath { text }` | 422 | {text} is not a unit path. A unit path is U and 1 to 5 numbers from 1 to 64, with a dot between two numbers. Example: U1.2. |
| `E-PLT-018` | `PlantError::TypeTooLarge { type_name, limit }` | 422 | Type {type_name} is larger than the limit {limit}. Use fewer elements, fewer members, fewer levels, or shorter member names. |
| `E-PLT-019` | `PlantError::MachineNotFound` | 404 | The selected machine does not exist. Reload the page and select a machine again. |
| `E-PLT-020` | `PlantError::UnitNotFound { path }`, `SnapshotItem::UnknownUnit { tag, unit }` (ADR-0165 (k)) | 404 | Unit {path} does not exist on this machine. Select an existing unit. |
| `E-PLT-021` | `PlantError::DuplicateMemberName { type_name, member }` | 422 | Type {type_name} has two members with the name {member}. Give each member a different name. |
| `E-PLT-022` | `PlantError::ConnectionFieldNotOnPlatform { code, field, platform }` | 422 | The connection of machine {code} has no field {field} on platform {platform}. Delete the value of {field}. |
| `E-PLT-023` | `PlantError::ConnectionFieldMissing { code, field }` | 422 | The connection of machine {code} needs a value in field {field}. Enter a value. |
| `E-PLT-024` | `PlantError::DataBlockOutOfRange { code, number, max }` | 422 | Data block {number} of machine {code} is above {max}. The controller of the machine has no such data block. |
| `E-PLT-025` | `PlantError::CommModeNotOnPlatform { code, mode, platform }` | 422 | Platform {platform} of machine {code} does not support the mode {mode}. Select a mode of this platform. |
| `E-PLT-026` | `PlantError::AddressNotAmsNetId { code, address }` | 422 | Address {address} of machine {code} is not an AMS Net ID. The mode Ads needs an AMS Net ID. |
| `E-PLT-027` | `PlantError::ConnectionNotConfigured { code }` | 404 | Machine {code} has no connection settings. Enter the settings on the page of the machine first. |
| `E-PLT-028` | `PlantError::ConnectionFieldNotInMode { code, field, mode }` | 422 | The mode {mode} of machine {code} does not use field {field}. Delete the value of {field}. |
| `E-PLT-029` | `PlantError::ConnectionRecipeMismatch { code, reference }` | 404 | Recipe {reference} does not belong to machine {code}. Use a recipe of this machine. |
| `E-PLT-030` | `StorageError::Constraint`, trigger function `machine_platform_frozen` (data-model.md 4.5) | 409 | The PLC platform of a machine with recipes cannot change. Reference: {request_id}. |
| `E-PLT-031` | `StorageError::Constraint`, trigger function `enforce_type_platform` (data-model.md 4.2) | 422 | The type does not exist on the platform of the version. Reference: {request_id}. |
| `E-PLT-032` | `StorageError::Constraint`, trigger function `enforce_type_platform` (data-model.md 4.2) | 422 | The type belongs to another machine. Reference: {request_id}. |
| `E-PLT-033` | `StorageError::Constraint`, trigger function `plc_type_immutable` (data-model.md 4.6) | 409 | A type definition cannot change. Create a new revision. Reference: {request_id}. |
| `E-PLT-034` | `StorageError::Constraint`, trigger function `plc_type_immutable` (data-model.md 4.6) | 409 | The members of a type cannot change after the type is created. Reference: {request_id}. |
| `E-PLT-035` | `StorageError::Constraint`, trigger function `plc_type_immutable` (data-model.md 4.6) | 422 | Only a struct type has members. Reference: {request_id}. |
| `E-PLT-036` | `StorageError::Constraint`, trigger function `plc_type_struct_has_member` (data-model.md 4.6) | 422 | A struct needs at least one member. Reference: {request_id}. |
| `E-PLT-037` | `StorageError::Constraint`, trigger function `freeze_identifiers` (data-model.md 4.8) | 409 | The machine code cannot change while a version that is not a draft uses it. Reference: {request_id}. |
| `E-PLT-038` | `StorageError::Constraint`, trigger function `freeze_identifiers` (data-model.md 4.8) | 409 | The unit path or the machine of a unit cannot change while a version uses the unit. Reference: {request_id}. |
| `E-PLT-050` | `PlantError::DataBlockMissing { code, platform }` | 422 | Machine {code} on platform {platform} needs a data block number. Enter a number. |
| `E-PLT-051` | `PlantError::DataBlockNotOnPlatform { code, platform }` | 422 | Platform {platform} of machine {code} has no data block number. Delete the number. |
| `E-PLT-052` | `PlantError::RevisionUnchanged { type_name, revision }` | 409 | Revision {revision} of type {type_name} has the same members. Change a member before you create the revision. |
| `E-PLT-053` | `PlantError::StringEncodingNotOnPlatform { code, encoding, platform }` | 422 | Platform {platform} of machine {code} has no STRING encoding {encoding}. Select Latin1. |
| `E-PLT-054` | `PlantError::StringEncodingFrozen { code }` | 409 | The STRING encoding of machine {code} cannot change, because the machine has a recipe version. |
| `E-PLT-055` | `PlantError::AddressNotHttpUrl { code }` | 422 | The address of machine {code} is not an HTTP address. Use the form http://host/path or https://host:port/path. Do not enter a login, a query, or a fragment. |
| `E-PLT-056` | `PlantError::ConnectionNeedsDocumentV2 { code, mode }` | 409 | The connection document v1 cannot hold machine {code}, because it uses the mode {mode}. Use the route of the connection document v2. |
| `E-PLT-057` | `PlantError::ConnectionMachineMismatch { code }` | 409 | This connection form is for a different machine. Reload the page of machine {code} and enter the settings again. |
| `E-PLT-058` | `PlantError::PasswordForNewTarget { code }` | 422 | The connection of machine {code} has a new mode, host, port, or address. Enter the password again. |
| `E-PLT-059` | `PlantError::MachineFormMismatch { code }` | 409 | This form is for a different machine. Reload the page of machine {code} and enter the change again. |
| `E-RCP-001` | `RecipeError::DuplicateReference { reference }` | 409 | Reference number {reference} is already in use. |
| `E-RCP-002` | `RecipeError::VersionNotEditable { reference, number, status }` | 409 | Version {number} of recipe {reference} is {status}. Create a new draft to make changes. |
| `E-RCP-003` | `RecipeError::S7AddressRequired { tag }` | 422 | Parameter {tag} needs a PLC address. The machine uses an S7-300 controller. |
| `E-RCP-004` | `RecipeError::ValueOutOfLimit { tag, leaf, value, min, max }` | 422 | Value {value} of {tag}{leaf} is outside the process limit {min} to {max}. |
| `E-RCP-005` | `RecipeError::ValueShapeMismatch { tag, leaf, expected }` | 422 | Value of {tag}{leaf} does not match the type. Expected {expected}. |
| `E-RCP-006` | `RecipeError::LimitOutsideTypeRange { tag, leaf }` | 422 | Process limit of {tag}{leaf} is outside the range of the data type. |
| `E-RCP-007` | `RecipeError::VersionNotDraft { reference, number }` | 409 | Version {number} of recipe {reference} is not a draft. |
| `E-RCP-008` | `RecipeError::DraftHasNoParameters { reference, number }` | 422 | Version {number} of recipe {reference} has no parameters. Add at least one parameter before approval. |
| `E-RCP-009` | `RecipeError::VersionNotApproved { reference, number }` | 409 | Version {number} of recipe {reference} is not approved. |
| `E-RCP-010` | `RecipeError::RecipeHasApprovedVersion { reference }` | 409 | Recipe {reference} has an approved version. An Administrator can retire the version. |
| `E-RCP-011` | `RecipeError::DraftAlreadyExists { reference, number }` | 409 | Recipe {reference} already has draft version {number}. Edit or discard that draft. |
| `E-RCP-012` | `RecipeError::RecipeDeleted { reference }` | 409 | Recipe {reference} is deleted. An administrator can restore it. (On export: only `/export/v1/recipes/{ref}/versions/{n}` returns this code. `/approved` of a deleted recipe returns 404 `E-EXP-001`.) |
| `E-RCP-013` | `RecipeError::TypeNotOnPlatform { tag, type_name, platform }` | 422 | Parameter {tag} uses type {type_name}. This type does not exist on {platform}. (Only an item inside `E-RCP-020 ValidationFailed`. The snapshot check reports it for a stored parameter whose type is no longer on the platform. A `TypeExpr` that is not on the platform is `E-PLT-013`, or `E-PLT-006` for a member of `DefineUdt`.) |
| `E-RCP-014` | `RecipeError::DuplicateTag { tag, number }` | 409 | Parameter tag {tag} is already used in version {number}. |
| `E-RCP-015` | `RecipeError::ApproverEditedDraft { reference, number, login }` | 409 | User {login} created or edited draft {number} of recipe {reference}. A different user must approve it. |
| `E-RCP-016` | `RecipeError::LimitMissing { tag, leaf }` | 422 | {tag}{leaf} has no process limit. Set a limit before approval. |
| `E-RCP-017` | `RecipeError::LeafPathNotFound { tag, leaf }` | 422 | Path {leaf} does not exist in the type of {tag}. |
| `E-RCP-018` | `RecipeError::MinGreaterThanMax { tag, leaf, min, max }` | 422 | The minimum {min} of {tag}{leaf} is greater than the maximum {max}. |
| `E-RCP-019` | `RecipeError::LimitNotApplicable { tag, leaf }` | 422 | {tag}{leaf} does not accept this limit. A BOOL, CHAR, or WCHAR leaf has no limit. A string leaf has only a maximum length. |
| `E-RCP-020` | `RecipeError::ValidationFailed { items }` | 422 | {count} parameters are not valid. See the list. |
| `E-RCP-021` | `RecipeError::SizeBudgetExceeded { budget, limit, actual }` | 422 | The version exceeds the limit of {limit} {budget}. Current count: {actual}. |
| `E-RCP-022` | `RecipeError::S7AddressOverlap { tag, other_tag, address }` | 422 | Address {address} of {tag} overlaps with {other_tag}. |
| `E-RCP-023` | `RecipeError::S7AddressMisaligned { tag, address }` | 422 | Address {address} of {tag} must start at an even byte. |
| `E-RCP-024` | `RecipeError::TypeRevisionOutdated { tag, type_name, current, newest }` | 422 | {tag} uses revision {current} of {type_name}. The newest revision is {newest}. Rebind the parameter. |
| `E-RCP-025` | `RecipeError::RecipeNotDeleted { reference }` | 409 | Recipe {reference} is not deleted. |
| `E-RCP-026` | `RecipeError::RecipeHasRetiredVersion { reference }` | 409 | Recipe {reference} has a retired version. Only an administrator can delete it. |
| `E-RCP-027` | `RecipeError::InvalidLangCode { lang }` | 422 | {lang} is not a language code. Use a code such as pl or de-AT. |
| `E-RCP-028` | `RecipeError::RebindNeedsValue { tag, leaf }` | 422 | {tag}{leaf} is a new member. Give it a value. |
| `E-RCP-029` | `RecipeError::RebindDropsLimit { tag, leaf }` | 422 | {tag}{leaf} has a limit, but the new revision has no such member or gives the member another type. Delete the limit first. After the rebind, set the limit again. |
| `E-RCP-030` | `StorageError::Constraint`, trigger function `enforce_version_mutable` (data-model.md 4.1) | 409 | A parameter row cannot move to another version. Reference: {request_id}. |
| `E-RCP-031` | `StorageError::Constraint`, trigger function `enforce_version_mutable` (data-model.md 4.1) | 409 | The version is not a live draft. Reference: {request_id}. |
| `E-RCP-032` | `StorageError::Constraint`, trigger function `enforce_unit_machine` (data-model.md 4.3) | 422 | The unit does not belong to the machine of the recipe. Reference: {request_id}. |
| `E-RCP-033` | `StorageError::Constraint`, trigger function `recipe_version_transition` (data-model.md 4.7) | 409 | The version status or a frozen column of the version cannot change in this way. Reference: {request_id}. |
| `E-RCP-034` | `StorageError::Constraint`, trigger function `freeze_identifiers` (data-model.md 4.8) | 409 | The reference number or the machine of a recipe cannot change while a version uses it. Reference: {request_id}. |
| `E-RCP-035` | `StorageError::Constraint`, trigger function `version_size_budget` (data-model.md 4.10) | 422 | The version has more than 4 000 parameters. Reference: {request_id}. |
| `E-RCP-036` | `StorageError::Constraint`, trigger function `version_size_budget` (data-model.md 4.10) | 422 | The version has more than 32 768 limit rows. Reference: {request_id}. |
| `E-RCP-037` | `StorageError::Constraint`, trigger function `recipe_version_insert_draft` (data-model.md 4.14) | 409 | A new version must be a live draft. Reference: {request_id}. |
| `E-RCP-050` | `RecipeError::TranslationNotFound { reference, number, tag, lang }` | 404 | Parameter {tag} in version {number} of recipe {reference} has no translation for {lang}. |
| `E-RCP-051` | `RecipeError::ParameterNotFound { reference, number, key }` | 404 | Parameter {key} does not exist in version {number} of recipe {reference}. |
| `E-RCP-052` | `RecipeError::RebindTargetInvalid { type_name, reason }` | 422 | The rebind of {type_name} is not possible: {reason}. |
| `E-RCP-053` | `RecipeError::S7AddressNotAllowed { tag, platform }` | 422 | Parameter {tag} cannot have a PLC address on platform {platform}. Delete the address. |
| `E-RCP-054` | `RecipeError::S7AddressWidthMismatch { tag, address, width }` | 422 | Address {address} of {tag} does not match the type of {tag}. Use the width {width}. |
| `E-RCP-055` | `RecipeError::PrecisionExceeded { tag, leaf, field, type_name, max_digits }` | 422 | A number of {tag}{leaf} has too many significant digits for {type_name}. Use at most {max_digits} digits. |
| `E-RCP-056` | `RecipeError::S7AddressPastBlockEnd { tag, address, size }` | 422 | Parameter {tag} at {address} needs {size} bytes. It ends after byte 65535 of the data block. |
| `E-RCP-057` | `RecipeError::S7DataBlockOutOfRange { tag, address, max }` | 422 | Address {address} of {tag} uses a data block above {max}. The controller of the machine has no such data block. |
| `E-RCP-058` | `RecipeError::S7TypeNotAddressable { tag, address, reason }` | 422 | Parameter {tag} at {address} has a type that a data block with standard access cannot hold: {reason}. Change the type. |
| `E-RCP-059` | `RecipeError::DuplicatePlcSymbol { symbol, number }` | 409 | PLC symbol {symbol} is already used in version {number}. Letter case does not count. |
| `E-IDN-001` | `IdentityError::DuplicateLogin { login }` | 409 | Login {login} is already in use. |
| `E-IDN-002` | `IdentityError::LastAdministrator { login }` | 409 | {login} is the last active administrator. Add another administrator first. |
| `E-IDN-003` | `IdentityError::InvalidCredentials` | 401 | Login or password is not correct. (An unknown login and an inactive user get the same message on purpose, A42. The Basic check of an export route and the refusal of an `ExportClient` account at `Login` return it too.) |
| `E-IDN-004` | `IdentityError::UserInactive` | 401, as `E-IDN-003` | Not shown to the user. `Login` returns `E-IDN-003` with the same body and timing (A42). `UserInactive` is recorded as the `security_event` kind `login_rejected_inactive` and in the event log. |
| `E-IDN-005` | `IdentityError::LoginThrottled { retry_after }` | 429 | Too many failed logins from this address. Try again in {retry_after} seconds. |
| `E-IDN-006` | `IdentityError::PasswordPolicy { reason }` | 422 | The password is not accepted: {reason}. Use 12 to 128 characters that are not in the breached-password list. |
| `E-IDN-007` | `IdentityError::MustChangePassword` | 303 | Not an error page. The server redirects to `/me/password`. |
| `E-IDN-008` | `IdentityError::InvalidCurrentPassword` | 422 | The current password is not correct. |
| `E-IDN-009` | `IdentityError::UserAlreadyActive { login }` | 409 | User {login} is already active. |
| `E-IDN-010` | `IdentityError::UserAlreadyInactive { login }` | 409 | User {login} is already inactive. |
| `E-IDN-011` | `IdentityError::TechnicalRoleChange { login }` | 409 | The role of {login} cannot change to or from ExportClient. Create a new user. |
| `E-IDN-012` | `IdentityError::ThrottlePolicyInvalid { field }` | - | The value of {field} is not valid for the login throttle. (No route returns this code. No setting builds the policy yet, so no startup check exists. ADR-0215 (f) and (g).) |
| `E-AUD-001` | `AppError::AuditWriteFailed` | 500 | The change was not saved. The system could not record the audit entry. Contact the administrator. Reference: {request_id}. |
| `E-AUD-002` | `AuditError::ChainBroken { chain_seq }`, check of data-model.md 4.9 | 500 | Audit entry {chain_seq} does not match the hash chain. Contact the administrator. The job `audit_chain_check` returns this code after a nightly run or a catch-up run. The supervisor writes it to the event log (ADR-0089 (a)). The job `alerts` raises the alert. No user request returns it. |
| `E-AUD-003` | `StorageError::Constraint { code: "E-AUD-003", .. }`, trigger `security_event_guard` of data-model.md 5.4 | 500 | A security event cannot change. Contact the administrator. Reference: {request_id}. |
| `E-EXP-001` | `ExportError::NoApprovedVersion { reference }` | 404 | Recipe {reference} has no approved version. |
| `E-EXP-002` | `ExportError::ContentHashMismatch { reference, number }` | 500 | Version {number} of recipe {reference} does not match its stored hash. The export is refused. Contact the administrator. Reference: {request_id}. |
| `E-EXP-003` | `ExportError::VersionNotExportable { reference, number }` | 409 | Version {number} of recipe {reference} is a draft or was discarded. Only approved and retired versions can be exported. |
| `E-EXP-004` | `ExportError::Serialize` | 500 | The server cannot create the export document. Contact the administrator. Reference: {request_id}. |
| `E-EXP-005` | `ExportError::EmptyScope { reference, number, path }` | 404 | Version {number} of recipe {reference} has no parameter in unit {path} or below it. |
| `E-LNK-001` | `LinkError::NoFreshReport { machine }` | 409 | Machine {machine} has no fresh status report. Wait until the adapter sends a report. |
| `E-LNK-002` | `LinkError::MachineNotReady { machine }` | 409 | Machine {machine} does not report ready for changeover. Wait until the machine is ready. |
| `E-LNK-003` | `LinkError::LoadRequestActive { machine }` | 409 | Machine {machine} has an active load request. Wait until the request ends. |
| `E-LNK-004` | `LinkError::LoadRequestNotFound` | 404 | The load request does not exist. |
| `E-LNK-005` | `LinkError::ClaimDeadlinePassed` | 409 | The claim deadline of the load request passed. |
| `E-LNK-006` | `LinkError::LoadRequestNotPending` | 409 | The load request is not pending. |
| `E-LNK-007` | `LinkError::ResultDiffers` | 409 | The load request already has a different result. |
| `E-LNK-008` | `LinkError::ResultWithoutClaim` | 409 | The load request has no claim, so it cannot get a result. |
| `E-LNK-009` | `LinkError::BadBody { path }` | 422 | The request body is not valid. |
| `E-LNK-010` | `LinkError::BadEntryList` | 422 | The report has no entry, too many entries, or a machine code twice. |
| `E-LNK-012` | `LinkError::ReportNotNewer` | - | The status report is not newer than the stored report. (No route returns this code. It is the entry result of a status report, `api.md` section 10.4.) |
| `E-LNK-013` | `LinkError::ResultFromOtherAccount` | 409 | Another account claimed the load request, so this account cannot send its result. |
| `E-LNK-014` | `LinkError::VersionNotApproved` | 409 | The version is not approved. |
| `E-LNK-015` | `LinkError::VersionNotLoadable` | 409 | The version is not loadable. |
| `E-LNK-016` | `LinkError::ReportedByOtherRun` | - | Another run or account reported the machine while its stored report is fresh. (No route returns this code. It is the entry result of a status report, `api.md` section 10.4.) |
| `E-LNK-017` | `LinkError::NoUnknownResult` | 409 | The load request has no unknown result. |
| `E-LNK-018` | `LinkError::LoadRequestIdInUse` | 409 | The load request id names another request. |
| `E-LNK-030` | `StorageError::Constraint`, trigger function `load_request_transition` (data-model.md 4.16) | 409 | A load request cannot change to this state. Reference: {request_id}. |
| `E-LNK-031` | `StorageError::Constraint`, trigger function `load_request_insert` (data-model.md 4.15) | 422 | A new load request must be pending and must have no claim, result, or release. Reference: {request_id}. |
| `E-LNK-032` | `StorageError::Constraint`, trigger function `load_request_insert` (data-model.md 4.15) | 422 | The version does not exist or belongs to a recipe of another machine. Reference: {request_id}. |
| `E-LNK-033` | `StorageError::Constraint`, trigger function `load_request_transition` (data-model.md 4.16) | 409 | The identity of a load request cannot change. Reference: {request_id}. |
| `E-LNK-034` | `StorageError::Constraint`, trigger function `load_request_transition` (data-model.md 4.16) | 422 | The claim, the result deadline, or the release of the load request does not fit its state. Reference: {request_id}. |
| `E-LNK-035` | `StorageError::Constraint`, trigger function `load_request_transition` (data-model.md 4.16) | 422 | The result or the end time of the load request does not fit its state. Reference: {request_id}. |
| `E-LNK-036` | `StorageError::Constraint`, trigger function `load_request_transition` (data-model.md 4.16) | 409 | The result deadline of a load request cannot change in this way. Reference: {request_id}. |
| `E-LNK-037` | `StorageError::Constraint`, trigger function `load_request_transition` (data-model.md 4.16) | 409 | The claim or the release of a load request cannot change after it is set. Reference: {request_id}. |
| `E-DB-001` | `StorageError::Deadlock` | 503 | Another operation holds a lock on the same data. Try again. Reference: {request_id}. |
| `E-DB-002` | `StorageError::StatementTimeout` | 503 | The operation took too long and was stopped. Try again. Reference: {request_id}. |
| `E-DB-003` | `StorageError::Constraint { code: "E-DB-003", .. }` | 409 | The change violates a database rule. Reference: {request_id}. |
| `E-DB-004` | `StorageError::PoolTimeout` | 503 | No database connection is free. Try again. Reference: {request_id}. |
| `E-DB-005` | `StorageError::Unavailable` | 503 | The database does not answer. Try again. Reference: {request_id}. |
| `E-DB-006` | `StorageError::Duplicate { constraint }`, unknown constraint name | 409 | The change conflicts with an existing entry. Reference: {request_id}. |
| `E-DB-007` | `StorageError::MissingReference { constraint }`, unknown constraint name | 409 | The change refers to an entry that does not exist. Reference: {request_id}. |
| `E-DB-008` | `StorageError::Other { sqlstate, source }` | 500 | An unexpected database error occurred. Contact the administrator. Reference: {request_id}. |
| `E-WEB-001` | `AppError::ConcurrentEdit { reference, number, expected, actual }` | 409 | Another user changed version {number} of recipe {reference}. Reload the page and apply your change again. |
| `E-WEB-002` | `AppError::Forbidden { operation }` | 403 | Your role does not permit the operation {operation}. |
| `E-WEB-003` | `WebError::PayloadTooLarge { limit }` | 413 | The request is larger than {limit}. |
| `E-WEB-004` | `AppError::Unauthenticated` | 401 | Log in to continue. |
| `E-WEB-005` | `AppError::NotFound { entity }` | 404 | {entity} does not exist. |
| `E-WEB-006` | `WebError::ReadOnlyMode` | 503 | The system is in read-only mode because the free disk space is low or unknown. Contact the administrator. |
| `E-WEB-007` | `WebError::CsrfRejected` | 403 | The form is no longer valid. Reload the page and try again. |
| `E-WEB-008` | `WebError::BadRequest { field, reason }`, `WebError::BadQuery { field, reason }` (ADR-0050 (e)), `WebError::BadRow { row, field, reason }` | 422 | Field {field} is not valid: {reason}. |
| `E-WEB-009` | `AppError::Timeout { stage }` | 503 | The request took too long and was stopped. Try again. Reference: {request_id}. |
| `E-WEB-010` | `WebError::Internal { request_id }` | 500 | An internal error occurred. Contact the administrator. Reference: {request_id}. |
| `E-WEB-011` | `AppError::TaskFailed { stage }` | 500 | The operation {stage} did not complete. Try again. Reference: {request_id}. |
| `E-WEB-012` | `WebError::MissingBasicCredentials` | 401 | The request has no valid Basic credentials. Send the login and the password of a transfer account. |
| `E-WEB-013` | `AppError::ConnectionConcurrentEdit { code, expected, actual }` | 409 | Another user changed the connection settings of machine {code}. Reload the page and apply your change again. |
| `E-WEB-014` | `AppError::SecretUnreadable { code }` | 500 | The server cannot read the stored PLC password of machine {code}. Enter the password again or contact the administrator. Reference: {request_id}. |
| `E-WEB-015` | The script `request-state.js` | - | The server sent no answer. The result of the action is not known. Reload the page and check the data before you try again. |
| `E-WEB-016` | `CheckResultFault::Unreadable { check, source }` | - | The result file of the {check} cannot be read. |
| `E-WEB-017` | `CheckResultFault::Malformed { check }` | - | The result file of the {check} is malformed. |

A trigger code (`E-PLT-030..038`, `E-RCP-030..037`, `E-LNK-030..037`, `E-AUD-003`) reaches the user only when a domain check did not fire first. No command of the application changes a security event, so `E-AUD-003` always marks a defect. The HTTP layer returns the status of the row: 409 for a state rule, 422 for a shape rule. The event log gets an `ERROR` line, because the domain check should have caught the condition. This registry is the authority for every code. `data-model.md` section 4.11 maps each trigger code to its function.

Codes after `E-RCP-029`: `E-RCP-050 TranslationNotFound` (`RemoveTranslation`), `E-RCP-051 ParameterNotFound` (every draft command with `{key}` in the URL), `E-RCP-052 RebindTargetInvalid` (`RebindTypeRevision`), `E-RCP-053 S7AddressNotAllowed` (`AddParameter`, `UpdateParameterDefinition`), and `E-RCP-054 S7AddressWidthMismatch` (`AddParameter`, `UpdateParameterDefinition`, ADR-0024). `E-RCP-001..029` has no free number, so the block `E-RCP-050..069` holds them. The `{lang}` and `{key}` values of `E-RCP-050` and `E-RCP-051` come from the URL, so their status is 404. `api.md` 1 gives the rule. `E-RCP-051` and `E-RCP-050` are for a well-formed `{key}` or `{lang}` that the existing draft does not hold. `E-WEB-005` is for every other missing resource in the URL.

`E-PLT-019 MachineNotFound` and `E-PLT-020 UnitNotFound` are for a request field that names a machine or a unit that does not exist. Their status is 404 (`api.md` 1). `E-WEB-005` is for URL values only. `E-PLT-019` belongs to `CreateRecipe` (`machine_id`). `E-PLT-020` belongs to `AddParameter` and `UpdateParameterDefinition` (`unit_path`). The snapshot check also gives `E-PLT-020` through `SnapshotItem::UnknownUnit`, for a stored unit that the machine does not know (ADR-0165 (k)).

### 1.3 Reference shape

```rust
#[derive(Debug, thiserror::Error)]
pub enum RecipeError {
    #[error("Reference number {reference} is already in use.")]
    DuplicateReference { reference: ReferenceNumber },
    #[error("Version {number} of recipe {reference} is {status}. Create a new draft to make changes.")]
    VersionNotEditable { reference: ReferenceNumber, number: u32, status: VersionStatus },
    #[error("User {login} created or edited draft {number} of recipe {reference}. A different user must approve it.")]
    ApproverEditedDraft { reference: ReferenceNumber, number: u32, login: Login },
    // ... one variant per E-RCP row below 030 and in 050..069 in 1.2
}

impl RecipeError {
    pub fn code(&self) -> ErrorCode {
        match self { .. }
    }
}
```

## 2. No-panic policy and lints

### 2.1 Workspace lints

Every crate has `#![forbid(unsafe_code)]`. The workspace `Cargo.toml` sets these lints. Every crate inherits them with `[lints] workspace = true`.

| Lint | Level | Reason |
|---|---|---|
| `clippy::unwrap_used` | deny | An `unwrap` on input-derived data is a panic path (R32) |
| `clippy::expect_used` | deny | Same as above. No exception outside tests |
| `clippy::panic` | deny | No explicit `panic!` in application code |
| `clippy::unreachable` | deny | `unreachable!` is a panic path |
| `clippy::todo`, `clippy::unimplemented` | deny | Placeholders do not ship |
| `clippy::indexing_slicing` | deny | `v[i]` panics on a bad index. Use `get` |
| `clippy::arithmetic_side_effects` | deny | `a + b` on integers can overflow. See 2.2 |
| `clippy::cast_possible_truncation`, `clippy::cast_sign_loss`, `clippy::cast_possible_wrap`, `clippy::cast_precision_loss` | deny | An `as` cast silently changes the value |
| `clippy::exit` | deny | `main` ends the process with a return value. The watchdog function is the one documented exception (2.3) |
| `clippy::print_stdout`, `clippy::print_stderr` | deny | All output of the code goes through `tracing`. Only the std `Termination` of `main` writes outside `tracing` (3.1, ADR-0080 (c)) |
| `clippy::large_futures` | warn | Keeps task stacks small |
| `unused_must_use` | deny | A dropped `Result` hides an error |

The `[profile.release]` section sets `overflow-checks = true`. An overflow in release is a panic with a clear message instead of a wrong value. Section 2.2 makes such a panic unreachable in application code. Section 2.4 contains a panic that still happens.

### 2.2 Rules for code that cannot panic

| Situation | Rule |
|---|---|
| Integer arithmetic | Use `checked_add`, `checked_sub`, `checked_mul`, `checked_div`. Return `Err` on `None`. Use `saturating_*` only for counters that the UI shows, where a clamp is correct. `finish` of the stalled-path count in `recipe-server` keeps a defined result in `Drop` (ADR-0161 (i)) |
| Integer conversion | Use `u32::try_from(x)?` and `i64::try_from(x)?`. Never `as` between integer types in application code |
| Float to integer | Not needed in the domain. Values are `rust_decimal::Decimal`. If a conversion is needed, use `Decimal::to_i64()` and handle `None` |
| Decimal arithmetic | Use `checked_add`, `checked_mul`, `checked_div` of `rust_decimal`. A limit check uses comparison only. Comparison cannot fail |
| Slice and `Vec` access | Use `get(i)`, `first()`, `last()`, `chunks`, iterators. Never `v[i]` |
| `Option` | Use `let Some(x) = opt else { return Err(...) };` or `opt.ok_or(Error::...)?` |
| `HashMap` | Use `get` and `entry`. Never `map[&key]` |
| String slicing | Use `char_indices`, `get(a..b)`, or `split`. Never `s[a..b]` |
| Division | Check the divisor before the operation or use `checked_div` |
| Recursion on type trees | Depth is bounded by the `TypeTree` validation (section 4.4). Resolution uses an explicit stack, not recursion |
| Regular expressions | The pattern is a literal in a `static` of type `LazyLock<Result<Regex, regex::Error>>`. The first use compiles it. The caller maps an `Err` to its own error type with `map_err`, never with `expect`. A unit test compiles every pattern, so a bad pattern fails the build |
| `Mutex` lock | Use `parking_lot::Mutex` whose `lock()` cannot return an error |
| Tokio `JoinHandle` | `handle.await` returns `Result<T, JoinError>`. The use case maps the `JoinError` of a `spawn_blocking` task to `AppError::TaskFailed { stage }` (`E-WEB-011`). The join of a detached task reads its `JoinError` in `try_join_next` (2.4 rule 7, ADR-0172 (ae)). Never `unwrap` it |
| Blocking inside async | Never `block_on` inside an async context. CPU-heavy work (Argon2id hashing, snapshot validation, export rebuild, diff of two versions) runs in `spawn_blocking` |
| Time | Use `time::OffsetDateTime::now_utc()`, which does not fail |

### 2.3 Permitted exceptions

- Test code (`#[cfg(test)]` and `tests/`) may use `unwrap`, `expect`, and indexing. The lint is set to `allow` for test targets.
- The watchdog function of 2.4 has the attribute `#[allow(clippy::exit)]`, because it must end a stalled process with `std::process::exit(70)`. It is the only function with this attribute. A comment on the attribute names this section.
- No other exception. `recipe-server::main` returns `anyhow::Result<std::process::ExitCode>`. A startup precondition that fails returns an error with context, and the process exits with code 1 after one `ERROR` line from `main`. An accept loop that ends before the stop exits with code 70 after one `ERROR` line (ADR-0125 (d)). A panic hook line is not counted (ADR-0061 (j)). A pull request that adds `#[allow(clippy::unwrap_used)]` outside tests is rejected in review.

### 2.4 Panic containment

A panic in application code is a bug, not an error. The system contains it and keeps serving (Assumption A41, R30):

1. `[profile.release]` keeps `panic = "unwind"`. The CI job `musl-unwind` gives two proofs of the
   unwind on the musl target of the image (ADR-0224 (o)):
   - The panic tests of `recipe-web` unwind with the allocator of musl (ADR-0064 (m), ADR-0070 (z)).
   - An integration test of `recipe-server` with `mimalloc` as its global allocator unwinds through
     `CatchPanicLayer` (ADR-0224 (q)).

   The test of `recipe-server` runs in the dev profile and in the release profile.
   No CI job proves the unwind of the shipped binary, because every proof runs in a test binary.

2. `recipe-server` installs a panic hook with `std::panic::set_hook` in step 1 of the start (ADR-0061). The hook writes one `tracing::error!` event with the panic message, the location, and the current `request_id` when a span is active. It increments the panic counter of 3.7. The hook does not end the process.
3. The router has two instances of `tower_http::catch_panic::CatchPanicLayer` (ADR-0057):
   - The inner layer sits directly inside `render_errors`. A panic inside a request becomes the `500 E-WEB-010` page, HTMX fragment, or JSON body of `api.md` 5 with the `request_id`.
   - The inner layer answers `204` with no body to a passive request of `api.md` 7.2 instead of that `500`. The status part of the link panel thus keeps its content (ADR-0227). The panic still writes its one `E-WEB-010` line of 1.1. The `204` holds no code, no message, and no `request_id`.
   - The backstop sits directly inside the layer `request_id` and catches a panic of the outer layers. `api.md` 5.1 gives its plain text answer, the one exception to `api.md` 5.1 to 5.3 and 9 (ADR-0057 (d), (e), (j)).
   - The backstop keeps its plain `500` also for a passive request (ADR-0227).
   - The open transaction of the request is dropped and PostgreSQL rolls it back. No partial write survives (R29).
4. Every background job of the table below runs inside a supervisor loop. A panic in one iteration is caught by the task join, logged with the `job` field, and the job restarts after `job.restart_delay`.
5. Watchdog: an OS thread, started before the Tokio runtime, probes `/healthz` on the internal listener every `watchdog.probe_interval`. The probe is the probe of the subcommand `healthcheck` with the budget `watchdog.probe_timeout` (ADR-0059 (d), (e)). After `watchdog.failures` failed probes in `watchdog.window`, the thread writes one `ERROR` line and calls `std::process::exit(70)` (the exception of 2.3). Docker restarts the container. This covers a stalled runtime, which `restart: always` alone does not detect. The watchdog counts no failed probe before the internal listener opens. It stops at the signal or at the end of an accept loop (ADR-0061 (g), ADR-0058 (l), ADR-0125 (i)).
6. Application code never calls `std::panic::catch_unwind` itself. Nine places catch a panic:
   - the inner layer and the backstop of rule 3,
   - the supervisor in rule 4, with the `JoinSet` of the job loops in `Supervisor::drain`,
   - the join of a `spawn_blocking` task,
   - the `JoinSet` of the connection tasks of the accept loop (ADR-0058 (f)). That panic ends only its connection.
   - the `JoinSet` of the webhook calls of one run of the job `alerts` (ADR-0092). That panic gives `WebhookFault::Connection` for its own call only. The other calls keep their results, and the job does not restart.
   - the join of the task of an accept loop. A panic there ends the loop, and the server stops (ADR-0125 (a), (f)).
   - the join of the watchdog thread in `Watchdog::stop`. A panic there sets `watchdog_panicked`, and the stop continues (ADR-0125 (f)).
   - the `JoinSet` of the detached tasks of rule 7. A panic there only frees its slot (ADR-0172 (ab), (ad)).
7. A panic inside a `spawn_blocking` task (Argon2id hashing, snapshot validation, export rebuild, diff of two versions) reaches the use case as a `JoinError`. The use case maps it to `AppError::TaskFailed { stage }`, which returns `500 E-WEB-011`. The panic hook of rule 2 logs the panic.
   - `Login`, `ChangeOwnPassword`, `UnlockLogin`, and the Basic check run a detached task from their first transaction to the security event (`domain-model.md` 5, ADR-0172 (g), (i)). The task of `Login` and of the Basic check keeps its slot until T2 decides (ADR-0173 (d)).
   - The detached tasks run in one `JoinSet` behind a `parking_lot::Mutex`. Each task holds an owned permit of `identity.detached_tasks` as its slot (ADR-0172 (x), (y)).
   - The slot drops when the task ends, also after an error and during the unwind of a panic (ADR-0172 (x)).
   - Each spawn first reaps every finished task with `try_join_next`. The `JoinSet` therefore holds at most `identity.detached_tasks` open tasks and the tasks that ended since the last spawn (ADR-0172 (z)).
   - A panic inside a detached task closes its `oneshot` sender. The use case maps the closed sender to `AppError::TaskFailed { stage: Detached }` (`E-WEB-011`, ADR-0172 (aa)).
   - The reaper writes no line for a panic. The panic hook of rule 2 logs the panic. While the client waits, the `WebError` mapping also logs the `TaskFailed` (ADR-0172 (ab), (ac)). With no client, the task logs a `TaskFailed` of its `spawn_blocking` work at `WARN` (1.1, ADR-0173 (q)).

A panic is a visible signal. The job `alerts` raises an alert when more than `alerts.panic_count` panic events occur in `alerts.panic_window` (section 3.7).

Supervised background jobs. They run inside `app`. The intervals are keys of section 7.11.

| Job | Work | Interval |
|---|---|---|
| `cleanup` | Deletes expired `session` rows every `session.cleanup_interval`. Deletes old `login_attempt` rows every `login.attempt_cleanup_interval`, in batches of `login_attempt.purge_batch` rows (`data-model.md` 6). Calls `security_event_purge()` once per batch of `security_event.purge_batch` rows when its last purge is older than `security_event.purge_interval` (`data-model.md` 4.12). A failed batch keeps the batches before it, and the next run continues. One loop runs the job at the shorter of the first two intervals, and the job keeps a due time for each cadence (ADR-0088 (c)). Uses the port `MaintenanceStore` and writes no audit entry | `session.cleanup_interval`, `login.attempt_cleanup_interval`, `security_event.purge_interval` |
| `disk_check` | Measures free space and sets the read-only mode (7.8). Runs once at the start before the listeners open (ADR-0061 step 6). The supervisor runs that first run with `run_at_start` (ADR-0089 (b)). On a system without `statvfs` it writes one `WARN` line per process. A failed measurement on a system with `statvfs` turns the read-only mode on (ADR-0073 (d)). One measurement waits at most `health.disk_check_interval`. A measurement that reaches this limit is a failed measurement (ADR-0133 (a), (b)) | `health.disk_check_interval` |
| `audit_chain_check` | Recomputes the audit hash chain up to the head that it reads first (`data-model.md` 4.9). A batch ends at `audit.check_batch` rows or `audit.check_batch_bytes`. Each batch runs in its own short transaction under `audit.check_statement_timeout`. Writes a break through the port `SecurityEventSink`. After a completed check, it records `audit.last_check_seq` and `audit.last_check_at` in `app_setting` through the port `MaintenanceStore`, with no audit entry. The catch-up of 7.9 adds one run after a start | `audit.check_time`, `audit.catchup_delay` |
| `heartbeat` | Writes the state key `heartbeat.last_at` in `app_setting` through the port `MaintenanceStore`, with no audit entry. The write keeps the WAL stream active (7.7) | `heartbeat.interval` |
| `clock_check` | Compares the clocks of `app` and `db` (7.9) | `clock.check_interval` |
| `alerts` | Checks the alert conditions (3.7) | `alerts.interval` |

Rules of the jobs (ADR-0060):

- `recipe-app` holds one iteration of each job, `run_once`, behind its ports. The supervisor passes the `request_id` of the run and its `RunKind` (ADR-0088 (b), (d)). `recipe-server` holds the supervisor, the schedules, the watchdog, the panic hook, and the wiring.
- The supervisor runs one `tokio::spawn` per iteration and stops on a `CancellationToken`. It starts the next run one interval after the end of the last run, so a late run gives no burst.
- Each run gets its own `request_id`. Only the rows that the run writes hold it (3.2).
- The six jobs and `CompareSettings` of 7.12 are internal operations, like `EnsureDerivedType`. They have no permission and no row of the permission matrix.

## 3. Structured logging and tracing

### 3.1 Stack

- `tracing` for spans and events in all crates.
- `tracing-subscriber` with the JSON formatter. Output goes to stdout. Docker collects it.
- `tower-http::trace::TraceLayer` creates the request span.
- One line per event. One JSON object per line.
- `RUST_LOG` goes through `EnvFilter`. A `RUST_LOG` without a directive gives the default `info,sqlx=warn,hyper=warn` of 3.3. A bad directive stops the start, and a fallback logger writes the one `ERROR` line (ADR-0061 (c), (d), ADR-0080 (a)).
- After the JSON `ERROR` line of a failed start or subcommand, the std `Termination` of `main` writes `Error: ` and the error chain to stderr. That text is not a log line and holds no secret (1.1, ADR-0080 (c)).

### 3.2 Span fields

| Span | Fields |
|---|---|
| `http.request` | `request_id`: UUID v7, generated by the server, returned in the `X-Request-Id` response header. `method`. `route`: the pattern, for example `/recipes/{ref}/versions/{n}`, not the concrete path. `client_ip`: from the trusted proxy (section 7.11). `user_agent`: first `http.user_agent_max` characters. `session_ref`: first `log.session_ref_length` hex characters of the session id hash, the same value as `audit_log.session_ref`. `user_id`, `role`, `status`, `latency_ms`. `error_code` when the result is an error |
| `use_case` | `name` (for example `ApproveVersion`), `recipe_ref`, `version`, `machine_code`, `outcome` (`ok` or the error code) |
| `db.statement` | `name` (a label such as `recipe_version.update_status`), `rows_affected`, `latency_ms`. Never the SQL text with bound values |
| `uow.transaction` | `isolation`, `outcome` |
| `job` | `job` (the name of the job, for example `cleanup`), `iteration`, `outcome` (`ok`, the code of the `Err`, or `panic`) |

The `request_id` of the HTTP span is inherited by all child spans. A log line without a `request_id` comes from startup, shutdown, a background job, or the backstop panic layer. A line of a job carries the field `job` of the span `job` instead.

- The span field has the name `job` and not `name`. The JSON formatter of `tracing-subscriber` writes its own key `name` for the name of each span (ADR-0088 (a)).
- The supervisor opens the span `job` around each run. Every event of the run gets the field `job`, also the `WARN` lines of the job and the line of the panic hook (ADR-0088 (a)).
- The first run of `disk_check` in step 6 of the start also runs inside the span, with `iteration` 1. The loop of the job continues with 2 (ADR-0089 (b)).

- Each run of a job has its own `request_id`. Only the rows of the run hold it, for example the row `audit_chain_broken` of `security_event` (ADR-0060 (s)).
- The backstop panic layer of 2.4 rule 3 gets only the panic payload, so its line holds no `request_id`. The line of the panic hook holds it while the request span is active (ADR-0057 (g)).

### 3.3 Level policy

| Level | Use |
|---|---|
| `ERROR` | The system could not do what was asked because of an internal failure. Examples: storage error, audit write failure, caught panic, deadlock, trigger code reached the user, startup failure, audit chain break. Each `ERROR` line is actionable |
| `WARN` | Degraded but working. Examples: slow query (above `db.slow_query`), pool near exhaustion, disk space below the warning threshold, login throttled, CSRF rejected, Forbidden on `UserManage`, clock skew. Also a failed webhook call and an active alert condition |
| `INFO` | One line per request (from `TraceLayer`), one line per use case outcome, failed login, startup and shutdown, migration applied, backup completed |
| `DEBUG` | SQL statement names and timings, cache of type trees, template rendering |
| `TRACE` | Not used in production. Available for local debugging |

A validation error from a user (HTTP 4xx) is `INFO`, not `WARN`. It is a normal outcome. A 5xx is `ERROR`. A failed snapshot read of the job `alerts` is a storage error at `WARN` (ADR-0089 (d)). The one exception is the health router of 7.2: its finish line has the level `DEBUG` for every status (ADR-0059 (l)).

Production runs at `INFO` for all crates and `WARN` for `sqlx` and `hyper`. The level is set by the `RUST_LOG` variable and can change without a rebuild.

A `RUST_LOG` has no directive when the variable is missing or empty, or when it holds only spaces and commas. Such a text gives the default `info,sqlx=warn,hyper=warn`. The server trims each comma piece and drops the empty pieces before the parse (ADR-0080 (a)).

A string field value in a directive needs double quotes, for example `[span{field="text"}]=debug`. The filter compares the `Debug` text of the value as literal text, and that text holds the quotes (ADR-0061 (c), ADR-0080 (b)).

### 3.4 Redaction

Never written to the log:

- passwords, password hashes, and the one-time password of `CreateUser` and `ResetPassword`
- session tokens, session ids, the `Cookie` and `Set-Cookie` headers. The log holds `session_ref` (the first 16 hex characters of the session id hash, 3.2) instead of the session id
- the `X-CSRF-Token` header and the `csrf_token` and `csrf_pre` fields
- the `Authorization` header
- the full request body of the login and password forms
- `DATABASE_URL`, every `*_PASSWORD` and `*_FILE` secret, the keys `login_hmac_key`, `csrf_signing_key`, and `plc_credential_key`, the bootstrap administrator password, the PLC password of a connection record (ADR-0154)
- the `Debug` output of configuration structs
- the webhook URL of `alerts.webhook_url_file`, and every part of it: no host, no path, and no query (ADR-0063 (f))

The `Debug` implementation of `PasswordHash`, `SessionToken`, `CsrfToken`, `LoginForm`, `PasswordForm`, and `Config` prints `[redacted]` for the secret fields. The `Display` and `Debug` text of `WebhookFault` and of the type that holds the webhook URL hold no part of the URL (ADR-0063 (g)). The `TraceLayer` is configured to skip the `Cookie`, `Set-Cookie`, `Authorization`, and `X-CSRF-Token` headers.

Parameter values and process limits are not secret. The use case span may include them at `DEBUG`.

### 3.5 Retention

Docker uses the `json-file` log driver with `max-size` and `max-file` from `log.max_size` and `log.max_file` (section 7.11). This keeps about 1 GB of logs per container. Older lines are discarded.

One logging anchor of `compose.yaml` serves the seven services. It sets `mode` to `log.mode` and `max-buffer-size` to `log.max_buffer_size`, so a slow log driver cannot block `app`. A full buffer drops lines, which agrees with the best effort of the event log in 3.6 (ADR-0070 (s), (t)). A site that needs longer retention forwards stdout to its own collector. The application does not write log files.

### 3.6 Audit log, security events, event log

| | Audit log | Security events | Event log |
|---|---|---|---|
| Location | PostgreSQL table `audit_log` | PostgreSQL table `security_event` | Container stdout |
| Content | Who changed what, before and after values, `aggregate_type`, `aggregate_id`, `client_ip`, `session_ref`, hash chain. Setting changes (`SettingChanged`, 7.12) | Failed logins, throttling, CSRF rejections, Forbidden results, unlocks, audit chain breaks (A33). `client_ip` is NULL only for `audit_chain_broken` | How the system behaved: latencies, errors, panics |
| Written | In the same transaction as the change (ADR-0005) | In its own short transaction, also when the request fails | Asynchronously, best effort |
| Retention | Forever. Part of the backup | `security_event.retention` (section 7.11). Then the job `cleanup` deletes the rows through `security_event_purge()` (`data-model.md` 4.12) | 1 GB rolling window |
| Reader | Administrator (all), ProcessEngineer (recipe entries), every role (recipe history page), per A20 | Administrator | Operations staff through Docker tools |
| Tamper evidence | `entry_hash` chain, checked every night (ADR-0022) | Append-only for `recipe_app`, except `count` of an aggregated row (`data-model.md` 3.8) | none |

A business question ("who approved version 7?") is answered by the audit log. A security question ("who tried to log in as admin at 03:00?") is answered by the security events. An operations question ("why was the approval slow?") is answered by the event log. The `request_id` is present in all three and links them.

### 3.7 Alerts

The supervised job `alerts` runs inside `app` every `alerts.interval` (section 7.11). It evaluates the conditions below. It reads the database values of one run in one `READ ONLY` transaction (ADR-0060 (e)). When that read fails, the run returns the error and evaluates no condition. The supervisor logs the error once with the level of 1.1, and the next run follows after `alerts.interval` (ADR-0089 (d)).

For each active condition it writes one `WARN` line to the event log. The field `alert` of the line holds the name of the condition (ADR-0075 (c)). The exception is `low_disk`: it writes one line for each low or unreadable volume, with the field `volume` (ADR-0075 (e)). There is no alert cron in the `backup` container (ADR-0020).

| Name | Condition | Source |
|---|---|---|
| `panics` | More than `alerts.panic_count` panic events in `alerts.panic_window` | In-process counter of the panic hook (2.4) |
| `not_ready` | `/readyz` not ready for more than `alerts.not_ready_for` | In-process readiness state |
| `backup_age` | Latest dump older than `backup.max_age_alert` | The newest complete set on the read-only mount of the `backups` volume. A set is complete when its manifest exists (7.7). An unreadable directory is an error, not "no set" (ADR-0060 (f)). It makes the condition active, also during the start grace. The job writes one `WARN` line of the `BackupFault` (ADR-0073 (c)). A scan that waits longer than `health.disk_check_interval` is also `BackupFault::Unreadable` (ADR-0151 (o)) |
| `restore_test` | The result is `failed`. The result is `passed` and older than `restore_test.max_age_alert`. The file is missing after the start grace. The file cannot be read or parsed (ADR-0151 (i)) | The file `/backups/restore-test.result`, written by `restore-test` (ADR-0151 (a)). A read fault makes the condition active, also during the start grace. The job writes one `WARN` line of the fault (ADR-0151 (j1)) |
| `base_backup` | The result is `failed`. The result is `passed` and older than `basebackup.max_age_alert`. The file is missing after the start grace. The file cannot be read or parsed (ADR-0151 (i)) | The file `/wal/base-backup.result`, written by `basebackup-once` (ADR-0151 (a)). A read fault makes the condition active, also during the start grace. The job writes one `WARN` line of the fault (ADR-0151 (j1)) |
| `replication` | `recipe_replicator` not connected, or its lag `pg_current_wal_lsn() - sent_lsn` at or above `wal.max_lag_bytes`. A row without `sent_lsn` gives no lag, and the condition is active too (ADR-0090 (a)) | The row of `recipe_replicator` with `application_name = 'walarchive'` in `pg_stat_replication`. `recipe_app` reads it through the function `replication_state()` of `data-model.md` 5.5 (ADR-0068 (p), ADR-0069 (j)) |
| `low_disk` | Free disk below `disk.warn_percent` on `pgdata`, `backups`, or `walarchive` | `statvfs` on the read-only mounts. A `DiskFault::Unreadable` on a mount makes the condition active for that volume, and the job writes one `WARN` line of the fault. `DiskFault::Unsupported` keeps the condition inactive (ADR-0073 (e), (f)). A measurement that waits longer than `health.disk_check_interval` is also `DiskFault::Unreadable` (ADR-0133 (a), (b)) |
| `failed_logins` | More than `alerts.failed_login_count` failed logins in `alerts.failed_login_window` | Sum of `count` of the `login_failed` rows in `security_event` |
| `security_events` | Any `csrf_rejected`, or a `forbidden` on `UserManage`, in the last `alerts.security_window` | `security_event`. Known limit: ADR-0216 |
| `audit_chain_broken` | Audit chain check failed | `security_event` kind `audit_chain_broken`, written by the job `audit_chain_check`. The condition is active while the newest row of this kind is younger than `audit.max_check_age`. A chain that stays broken gives a new row at each nightly check (ADR-0073 (a)) |
| `audit_check_age` | `audit.last_check_at` older than `audit.max_check_age` | `audit.last_check_at` in `app_setting`, written by the job `audit_chain_check` (`data-model.md` 4.9) |
| `export_hash_mismatch` | One or more `E-EXP-002` since the previous run. The first run compares with 0. A run with a failed snapshot keeps the previous total (ADR-0073 (g), ADR-0093 (b)) | In-process error counter of the job `alerts`. `ExportVersion` increments it (`data-model.md` 6) |

The column "Name" gives the stable name of each condition. ADR-0075 (b) gives the rules of a name.

Webhook (ADR-0063):

- The secret file of `alerts.webhook_url_file` holds the URL. An empty key or an empty file means no webhook. The start then writes one `INFO` line that names the key.
- A missing file at a set path stops the start. A URL that does not parse, a scheme other than `https`, a carriage return, or a second line also stops the start. The `ERROR` line names the key only (ADR-0063 (a), (b)).
- The client trusts the webpki roots, or only the certificates of `alerts.webhook_ca_file` when the key is set. It follows no redirect (ADR-0063 (j), (k)).
- The job sends one HTTPS `POST` with the body `{"alert":"<name>"}` for each active condition. `<name>` is the name of the condition in the table above (ADR-0075 (c)). The calls of one run go out at the same time under one `alerts.webhook_timeout`.
- A connection fault, a status outside `2xx`, a timeout, or a TLS fault is a `WebhookFault`. The job writes one `WARN` line without the URL and continues.
- `app` reaches the webhook host through the network `egress` (ADR-0065 (n)).

Start grace (ADR-0060 (x), (y)): the first start of the installation is the oldest `created_at` in `app_setting`. During `backup.max_age_alert` after the first start, a missing dump raises no alert. During `audit.max_check_age` after the first start, a missing `audit.last_check_at` raises no alert. A read fault of the backup directory raises the alert also during the grace (ADR-0073 (c)).

Start grace of the result files: during `restore_test.max_age_alert` after the first start, a missing `/backups/restore-test.result` raises no alert (ADR-0151 (i), (l)). During `basebackup.max_age_alert` after the first start, a missing `/wal/base-backup.result` raises no alert (ADR-0151 (i), (l)). A read fault of a result file raises its alert also during the grace (ADR-0151 (j1)).

Clock trust (ADR-0093 (a)): a stored time later than `database_now` of the snapshot by more than `alerts.interval` is untrusted, and its condition stays active. For the two result files, the comparison time is `database_now` plus the monotonic time from the snapshot to the end of the read (ADR-0151 (j2)). A result time later than that comparison time by more than `alerts.interval` is untrusted, and its condition stays active (ADR-0151 (j2a)).

A restart loop of `app` also ends this job. Docker marks the container unhealthy. The runbook names `docker compose ps` and the host monitoring as the check for a restart loop.

## 4. Input validation

### 4.1 Three layers

| Layer | Where | What it rejects |
|---|---|---|
| (a) HTTP | `recipe-web` extractors | Wrong shape, wrong encoding, too large, unknown fields |
| (b) Domain | `recipe-domain` value object constructors and snapshot validation | Values that violate a domain rule |
| (c) Database | `CHECK`, `UNIQUE`, FK, triggers (`data-model.md`) | Anything that passes (a) and (b) because of a bug |

A request that passes layer (a) is well-formed. A value that passes layer (b) is valid. Layer (c) exists so that a bug in (a) or (b) produces an error instead of corrupt data.

### 4.2 HTTP layer rules

- Body limits are in section 7.11. The server returns `E-WEB-003` above the limit. The value fields of a parameter have their own limit, because a form with 16 384 leaves does not fit in the form limit.
- All JSON types derive `serde::Deserialize` with `#[serde(deny_unknown_fields)]`.
- An adapter route under `/adapter/v1/` reads a JSON body, not a form body (ADR-0227). `api.md` 10 gives the bodies and the error paths.
  - The media type is `application/json`, with no parameter or with `charset=utf-8`. Another media type gives `422 E-LNK-009`.
  - A JSON syntax error, a missing field, an unknown field, or a value outside its grammar gives `422 E-LNK-009` with the path of the fault.
  - A body above `http.body_limit.adapter` gives `413 E-WEB-003`. The form limit does not apply to an adapter route.
- Form parsing uses `axum::Form` with `serde` structs. A missing required field is `422 E-WEB-008` with the field name. A form with indexed fields or value fields is read as pairs of key and value, and the reader rejects an unknown key (ADR-0037, ADR-0039).
- A path parameter is parsed directly into the value object (`ReferenceNumber`, `MachineCode`, `UnitPath`, `ParameterKey`, `LangCode`). A bad path parameter never gives a 500. The rule has two cases (`api.md` 1):
  - A path value that is a domain value object with its own error code returns that code with 422. `LangCode` returns `E-RCP-027`. `UnitPath` returns `E-PLT-017` for a malformed text or segment and `E-PLT-002` for more than 5 segments. No path holds an S7 address.
  - A path value that names a resource returns `404 E-WEB-005` when the resource does not exist. This applies also when the text cannot name a resource, for example a bad `ReferenceNumber`. The exemption: a command on a draft returns `404 E-RCP-051` for a well-formed `{key}` and `404 E-RCP-050` for a well-formed `{lang}` that the existing draft does not hold (`api.md` 1).
  - A second exemption: on an adapter route, a malformed or unknown `{request_id}` returns `404 E-LNK-004` (ADR-0227).
- A request field that names a machine or a unit that does not exist returns `404 E-PLT-019` or `404 E-PLT-020` (`api.md` 1). The exemption: an entry of a status report with an unknown machine code gets the entry result `E-PLT-019` in a `200` answer (ADR-0227).
- The `Content-Type` of a request must match the route. Every mutating route outside `/adapter/v1/` accepts only `application/x-www-form-urlencoded`. A parameter value travels as one field per leaf (ADR-0039).
- Every mutating route uses `POST` (ADR-0040). The `htmx-config` meta tag keeps `methodsThatUseUrlParams: ["get"]` (`api.md` 9).
- Text fields are trimmed and normalized to Unicode NFC before layer (b). Exception: the text of a `String` or `Char` leaf of a value is kept as sent (ADR-0039).
- The `row_version` of a draft is a hidden form field. A missing `row_version` on a mutating draft request is `422 E-WEB-008`.
- The `next` field of `POST /lang` must be a relative path that starts with `/` and not with `//`. Anything else is replaced by `/recipes`.
- The `lang` field of `POST /lang` and the cookie `recipe_lang` accept only `pl` and `en`. The server ignores any other cookie value and uses `pl`.

### 4.3 Domain value objects

Each value object has one input constructor `parse(input) -> Result<Self, Error>` and no public `new`, except the stored-data constructor below. `Error` is the error type of its row in section 1.2, or a reason when no row exists (section 1.1, ADR-0025). A value object instance is valid by construction. `domain-model.md` section 2 is the authority for every grammar. A row that names `domain-model.md` does not repeat the grammar.

A value object can have a second public constructor `from_stored(stored, ..., rules)` for stored data (ADR-0166 (a)). The last parameter is a `RuleSet`. A caller that reads stored data and does not write it passes `RuleSet::Earlier` (ADR-0166 (c)). The stored form and the input form of one value can differ, so each form has its own constructor. `parse` and `from_stored` share one check function (ADR-0166 (d)). `VersionState::from_stored` and `LoadFailureReason::from_stored` are outside this exception (ADR-0166 (aa), ADR-0243 (a)).

| Value object | Grammar or rule |
|---|---|
| `MachineCode` | `^M[1-9][0-9]{0,6}$`, number `1..=9999999` |
| `UnitPath` | `^U([1-9]\|[1-5][0-9]\|6[0-4])(\.([1-9]\|[1-5][0-9]\|6[0-4])){0,4}$`, 1 to 5 segments, each `1..=64` (A6, A30). A malformed text or segment is `E-PLT-017`. More than 5 segments is `E-PLT-002` |
| `ReferenceNumber` | `^[A-Z0-9][A-Z0-9_-]{0,49}$` after uppercasing (A27) |
| `ParameterTag` | `^[A-Z][A-Z0-9_]{0,63}$` |
| `ParameterKey` | UUID, generated by the server (A40) |
| `Login` | `^[a-z0-9._-]{3,64}$` after lowercasing |
| `Text` (names: machine, unit, recipe) | Not empty after trim, at most 200 characters, no control characters |
| `Text` (description, change note) | Not empty after trim, at most 4 000 characters, no control characters except a line end. A line end is LF or CRLF (ADR-0028). `description_en` is required (A36) |
| `Text` (translation name, description) | Name: not empty, at most 200 characters. Description: 0 to 4 000 characters, may be empty. No control characters except a line end (LF or CRLF) in the description |
| `LangCode` | `^[a-z]{2,3}(-[A-Z]{2})?$`, not `en` (English is the base text, A17) |
| `S7Address` | Grammar, width rule, alignment rule, overlap rule, the end and data block rules of ADR-0116, and the standard-access rule of ADR-0178 and ADR-0187: `domain-model.md` 2.1. Platform rule: required on `S7_300`, optional on `S7_1200` and `S7_1500`, not allowed on `CodesysIec` and `TwinCat3` (A31) |
| `S7Layout` | `domain-model.md` 2.1: `BOOL` packing, even-byte alignment, struct and array size |
| `TypeName` (UDT) | `^[A-Za-z_][A-Za-z0-9_]{0,63}$`, not a reserved word of ADR-0143 (c) in any case. A stored name passes the earlier rule of ADR-0143 (i). On the S7 platforms, a command also refuses a Siemens reserved name of ADR-0186 |
| `StringLength` | Range per platform: the `StringLength` table of `domain-model.md` 2.1 |
| `TypeExpr` | Grammar, rules, and errors: `domain-model.md` 2.1. Every failure of the reason table of `domain-model.md` 2.1 is `E-PLT-013`. The exception is a member of `DefineUdt` whose type is not on the platform: `E-PLT-006`. A type above a size limit is `E-PLT-018`, also a type with a leaf path above `budget.leaf_path_bytes` and a type above `type.s7_max_nesting` on the S7 platforms (ADR-0179) |
| `ArrayDimension` | `lower <= upper`, `upper - lower < 65536`, at most 3 dimensions (A38, `domain-model.md` 2.1) |
| `LeafPath` | Grammar: `domain-model.md` 2.1. The empty path is the parameter itself. `[*]` means every element of that array level. Resolves against the `TypeTree` |
| `ProcessLimit` | `min <= max` when both set. Inside the type range. `max_length <= string_length`. The limit fields follow the `LeafClass` of the leaf. Not on a `BOOL`, `CHAR`, or `WCHAR` leaf (`domain-model.md` 2.2) |
| `IecLiteral` | Grammar, prefixes, and base units: `domain-model.md` 2.1. A text that does not parse, or a count outside the range, is `E-RCP-005` for a value and `E-RCP-006` for a limit |
| `Password` (input only) | 1 to 128 characters, no policy, because an old password can be weak. The login, the Basic check, and the current password of `ChangeOwnPassword` use it (ADR-0243 (b)) |
| `NewPassword` (input only) | 12 to 128 characters, not in the breached-password list (A23). Hashed at once. The plain text is dropped after hashing (ADR-0243 (b)) |

### 4.4 Parameter value JSON

- A form carries the text of each leaf (ADR-0039). `recipe-domain` builds the JSON form of each leaf from its text and its `LeafClass` (`domain-model.md` 2.1). Then the rules of this section apply.
- The JSON is parsed by `serde_json` with the `arbitrary_precision` feature. A number stays a decimal string inside `serde_json::Number`. There is no `f64` round trip.
- The domain converts each numeric, duration, or instant leaf to `rust_decimal::Decimal` for range and limit checks. A number that does not fit in `Decimal` (more than 28 significant digits) is rejected with `E-RCP-005`.
- Canonical form: before storage the domain rewrites every numeric, duration, and instant leaf to the canonical decimal text of `Decimal`. This text has no exponent and no trailing zeros, and `-0` becomes `0`. `1.5e2` is stored as `150`. `JSONB` keeps this canonical form. The export writes each of these leaves and each limit as a JSON string that holds this canonical text (`api.md` 6.1). The content hash therefore does not depend on a JSON number format. Equality of two values is equality of canonical forms.
- `REAL` and `LREAL` leaves are additionally checked to fit the IEEE 754 single or double range. The range of `Decimal` lies inside both ranges, and a unit test proves it (ADR-0028). The significant digit rule of ADR-0117 is in `domain-model.md` 2.1.
- A number with a fraction is outside the range of an integer type and gives `E-RCP-005` (ADR-0028).
- The JSON parser enforces the depth limit `json.max_depth` (section 7.11). `DefineUdt` and `EnsureDerivedType` reject a `TypeTree` deeper than this limit with `E-PLT-018`, so a valid value never reaches it.
- On `S7_300`, `S7_1200`, and `S7_1500`, `DefineUdt`, `AddParameter`, and `UpdateParameterDefinition` also reject a written type above `type.s7_max_nesting` with `E-PLT-018`. `RebindTypeRevision` rejects a moved type above this limit with the same code. The Siemens count of ADR-0179 (b) gives the levels.
- Size budgets (Assumption A26, section 7.11): at most 16 384 scalar leaves per parameter and a leaf path of at most `budget.leaf_path_bytes` bytes. Per version: at most 262 144 leaves, 32 768 limit rows, and 4 000 parameters. `TypeTree` resolution counts leaves. `DefineUdt` and `EnsureDerivedType` reject a type above the per-parameter budget, with a longer leaf path, or above `type.max_members` with `E-PLT-018` (ADR-0211). The preview of the parameter form runs the leaf path check when it adds an array row (ADR-0244). `AddParameter`, `UpdateParameterDefinition`, `SetParameterValue`, `ReplaceLimits`, `RebindTypeRevision`, and `CreateVersion` check the per-version budgets with `E-RCP-021`. Statement-level triggers on `parameter` and `parameter_limit` are the last line (`E-RCP-035`, `E-RCP-036`).
- The shape check is exact: an array has at most 3 dimensions (Assumption A38) and exactly `(upper - lower + 1)` elements per dimension. A struct has exactly the member names. No extra key, no missing key.
- The domain checks the length of a `STRING` or `WSTRING` value against `string_length` in the unit of `StringLength` (`domain-model.md` 2.1, ADR-0137). On a `Latin1` machine, a `STRING` character outside Latin-1 gives `E-RCP-005` (ADR-0028). On a `Utf8` machine, ADR-0202 (f) applies. `U+0000` in a `CHAR`, `WCHAR`, `STRING`, or `WSTRING` value gives `E-RCP-005` (ADR-0137). LF (`U+000A`) and CR (`U+000D`) in such a value that a command receives give `E-RCP-005`. A read of a stored value does not apply this rule (ADR-0210).
- `BOOL` accepts only JSON `true` and `false`. Not `0`, `1`, or `"true"`.
- `CHAR` and `WCHAR` accept a JSON string with exactly one Unicode scalar inside the range of `domain-model.md` 2.1.
- Time types (`TIME`, `LTIME`, `S5TIME`, `DATE`, `LDATE`, `TIME_OF_DAY`, `LTOD`, `DATE_AND_TIME`, `LDT`, `DTL`) have the class `duration` or `instant` (`domain-model.md` 2.1). A request carries an IEC literal, for example `T#1d2h3m4s5ms` or `DT#2026-10-12-12:30:00`. The parser `IecLiteral` of `recipe-domain` converts it to an integer count of the base unit. The domain stores, hashes, and limits this count as canonical decimal text. The base-unit table of `domain-model.md` 2.1 gives the range of each count. Type names are the names of the matrix in `data-model.md` section 7.
- Snapshot validation (`CreateVersion`, `ApproveVersion`) runs in `spawn_blocking` before the transaction opens. The transaction then locks the rows and re-checks `row_version`. It also repeats two checks that can change after the snapshot (`data-model.md` 6). `CreateVersion` checks the units again. `ApproveVersion` checks the limit count and the outdated types again. A validation that takes longer than `timeout.validation` returns `E-WEB-009`.

## 5. Migrations and schema evolution

- Migrations are SQL files in `migrations/` at the repository root, managed by `sqlx::migrate!`. The file name is `NNNN_description.sql`. The first release ships `0001_schema.sql`, `0002_triggers.sql`, `0003_grants.sql`, `0004_seed_plc_types.sql`, `0005_security_event_guard.sql`, and `0006_operations.sql` (`data-model.md` 8). The release of ADR-0098 adds `0007_audit_definer_operators.sql` and `0008_audit_log_insert_columns.sql`. The release of ADR-0109 adds `0009_export_client_role.sql` and `0010_validate_export_client_checks.sql`. The release of ADR-0143 to ADR-0145 adds `0011_plc_type_rules.sql`.
- Migrations are forward-only. There is no `down` file. A rollback is a new forward migration or a restore from backup.
- A migration that shipped is never edited. `sqlx` stores a checksum of each applied migration in `_sqlx_migrations`. A changed checksum stops the migrator with an error.
- Roles and the database are not created by a migration. The script `deploy/db/initdb/01-roles.sh` runs once as the PostgreSQL superuser when the `db` volume is empty. It reads the Docker secrets and creates `recipe_migrator`, `recipe_app`, `audit_owner`, `recipe_backup`, `recipe_replicator`, and the database. It grants `pg_read_all_stats` to `audit_owner` and not to `recipe_app` (ADR-0069 (f)).
- `01-roles.sh` writes the whole `pg_hba.conf` in place of the catch-all line of the image. `data-model.md` 5.1 gives its client rules (ADR-0069 (r) to (t)).
- `recipe-db` builds its connect options without the pgpass file of libpq. Code sets every field, and the TLS mode is `ssl_mode = disable` inside the Compose network (ADR-0069 (a)).
- `serve`, `migrate`, and `create-admin` refuse to start when a variable whose name starts with `PG` is set. The refusal writes one `ERROR` line with the name of the variable and not its value. The exit code is 1 (ADR-0069 (b), (c)).
- The server binary has a `migrate` subcommand: `recipe-server migrate`. The Compose service `migrate` runs it once (`restart: no`). It is the only service that holds the migrator secret. The `app` service never connects as `recipe_migrator`. At startup `app` checks that `current_user` is `recipe_app`, is not a superuser, and owns no table. It refuses to serve otherwise.
- The migrator takes an advisory lock. Two migrators cannot run at the same time.
- The migrator connects within `migrate.connect_timeout`. Otherwise it writes one `ERROR` line and exits with code 1 (ADR-0069 (d)).
- The migrator sets `lock_timeout` to `migrate.lock_timeout` at session level on its connection, before `sqlx::migrate!` runs. The migrator retries a migration that failed on `55P03` up to `migrate.retries` times with a pause of `migrate.retry_pause` (section 7.11). A migration that must build an index on a large table uses `CREATE INDEX CONCURRENTLY` in a file that starts with `-- no-transaction`. Such a file holds one statement only, so it cannot run `SET ROLE audit_owner`. A concurrent index on an audit object is therefore a runbook procedure, not a migration (7.10, `data-model.md` 5.1). CI rejects a migration that rewrites a table or scans it under an exclusive lock. `data-model.md` 8 lists the rejected forms. The rule applies to every table (`data-model.md` 8).
- A failed `CREATE INDEX CONCURRENTLY` can leave an INVALID index, and the next attempt then stops on `42P07`. The migrator therefore runs a drop step before each attempt (ADR-0233):
  1. The list `CONCURRENT_INDEXES` of `crates/recipe-db/src/migrator.rs` names the index and the version of each `-- no-transaction` file. A test keeps the list equal to the files.
  2. The step takes the advisory lock of `sqlx` with `Migrate::lock` on the connection of the attempt.
  3. For each listed index that exists, the step drops the index when it is INVALID or when `_sqlx_migrations` has no successful row of its version.
  4. The step drops with `DROP INDEX CONCURRENTLY IF EXISTS`. Then `sqlx` takes the same lock again and runs the migrations. After a successful run, `sqlx` releases one level of the lock. The close of the connection releases the rest.
  5. A `55P03` of the step is a failure of the attempt and gets the retry of a migration.
- CI starts a fresh cluster, runs `01-roles.sh`, and applies every migration as `recipe_migrator`. Then it runs the grants test of `data-model.md` 5.3. A migration that fails as `recipe_migrator` therefore fails the build.
- A breaking change uses the expand-and-contract pattern across releases: release N adds the new column or table and writes both. Release N+1 reads the new one. Release N+2 deletes the old one.
- Start order in Compose: `db` healthy → `backup-premigrate` (one-shot `pg_dump` with suffix `_premigrate`) completed → `migrate` completed → `app` → `proxy`. The `depends_on` conditions encode this chain (section 7.1). The upgrade procedure in 7.10 depends on the `_premigrate` dump.
- The first administrator is not a migration. `recipe-server create-admin` reads the login from an argument and the password from stdin or from a secret file. It does nothing when an active administrator exists. It sets `must_change_password`. The Compose file does not run it. The runbook runs it once after the first `migrate`. CI runs `create-admin --password-file` (ADR-0062 (q)).
- Primitive `plc_type` rows are seed data in `0004_seed_plc_types.sql`. Each row has a UUID that never changes. The insert uses `ON CONFLICT DO NOTHING`, and `sqlx` never re-runs an applied migration (`data-model.md` 8).

## 6. Testing strategy

| Level | Scope | Tooling | Rule |
|---|---|---|---|
| Unit, domain | `recipe-domain` | `cargo test`, no I/O | Every invariant in `domain-model.md` section 3 has at least one passing and one failing test. Every domain error variant (below 030 and `E-RCP-050..069`) is produced by at least one test |
| Unit, use case | `recipe-app` | In-memory implementations of all ports | Every command in `domain-model.md` section 5 has tests for success, each listed error, and the audit entry it writes. `SetParameterValue` leaves limit and translation rows unchanged. `ReplaceLimits` leaves the value unchanged. Separation of duties: the creator and each editor of a draft get `E-RCP-015`. Limit completeness: a numeric leaf without a limit blocks approval with `E-RCP-016` |
| Permission matrix | `recipe-app` | Generated test from the matrix in `api.md` section 3 | One test per (operation, role) pair, for commands and for queries. The form and preview queries of `domain-model.md` 5.5 are part of it, with the permission of the command that they prepare. The test asserts `Ok` or `AppError::Forbidden`. A new use case without a matrix row fails the build. `EnsureDerivedType`, the six supervised jobs of 2.4, and `CompareSettings` of 7.12 are internal operations, not use cases, and have no matrix row (ADR-0060 (t)). A demoted user with an open session gets `AppError::Unauthenticated` (`401 E-WEB-004`) on the next request, not `Forbidden`, because `SetUserRole` deletes the sessions of the user and increments `session_epoch` |
| Property | `recipe-domain` | `proptest` | `UnitPath`, `S7Address`, `ReferenceNumber`, `LeafPath`, `IecLiteral` round-trip through `parse` and `Display`. `ParameterValue::parse` and `ParameterValue::check` against random `TypeTree`s up to depth 6 with random limits: a generated valid value passes, a mutated value fails. `S7Layout`: random sets of parameters in one data block, overlap and misalignment are always detected, non-overlapping aligned sets always pass |
| Integration, storage | `recipe-db` | `testcontainers` with the pinned `postgres` image (ADR-0101) | Every `CHECK`, `UNIQUE`, FK, partial index, and trigger in `data-model.md` has a test that violates it and asserts the SQLSTATE and the trigger code. As `recipe_app`, an update of a column outside the UPDATE grant of `recipe_version` (`number`, `recipe_id`, `based_on_version_id`) fails with SQLSTATE `42501` before any trigger runs. The test fixture runs the forbidden version transitions as the table owner `recipe_migrator`. These are `approved→draft`, `retired→approved`, `retired→draft`, and the undelete of a discarded draft. They also include a change of `number`, `recipe_id`, `based_on_version_id`, or `content_sha256` on an approved row. Each one fails with `E-RCP-033`. The grants of `recipe_app` (`role_table_grants`, `role_column_grants`, `role_routine_grants`) equal a checked-in list (ADR-0069 (q)). `RemoveParameter` on a parameter with limits and translations succeeds. A second `STRING(20)` on one machine succeeds. Every transactional operation in `data-model.md` section 6 has a test that fails midway and asserts no partial write. The grant test also compares the rights of `PUBLIC` on the schema `public` and its objects (ADR-0127 (j) to (m)). |
| Concurrency | `recipe-db` | Two connections | Two approvals of the same draft with the same `row_version`: exactly one writes. The other returns `AlreadyApproved` and writes no audit entry. An approval with an older `row_version` gets `E-WEB-001`. Two parallel audit inserts get consecutive `chain_seq` values, and the chain check passes. A parameter insert during an approval waits and then fails with `E-RCP-031`. `DeleteRecipe` during `ApproveVersion`: the second one fails. Two edits with the same `row_version`: exactly one succeeds. Two concurrent failed logins: both count. `ArchiveUnit` against `AddParameter` with a new derived type: one waits on the machine row, and no `40P01` occurs. `ArchiveMachine` against `CreateVersion`: the same result |
| HTTP | `recipe-web` | `tower::ServiceExt::oneshot` with in-memory ports | Every route: status code, error code in the body, `X-Request-Id` header, security headers, no secret in the body. Login, logout, session expiry, session epoch invalidation, CSRF rejection, pre-session CSRF on `/login` and `/lang`, `must_change_password` gate. An XSS payload corpus through every text field. A panic on a page, on an HTMX request, and on an export route (ADR-0057). The answer of the backstop, with `X-Request-Id` and without the other headers of `api.md` 9. A normal answer after the panic |
| Load | `recipe-web` with Compose database | `oha` | Login flood: 200 concurrent `POST /login` with random logins. The container stays under its memory limit, and no request waits more than 5 seconds. ADR-0240 gives the pass rules and the fail rules of the flood. A version at the size budget: `CreateVersion`, `ApproveVersion`, and the version page each finish under 10 seconds. The value leg sends two rounds of four parallel value bodies (ADR-0222). Each round runs on its own new container `app`. On the musl leg, round 2 keeps `memory.peak` of `app` below `soak.memory_ceiling`. Round 1 only reports its peak. The `cc-debian13` leg reports only. Round 1 sends bodies of nearly 16 MiB that get `422` for `description_en`. Round 2 sends the write form. The route test of the permits checks the `503 E-WEB-009` after a long wait (ADR-0211) |
| Browser regression | `recipe-web` with `examples/dev_server.rs` and its in-memory store | Playwright Test in `e2e/` (ADR-0048) | The browser-only checks of ADR-0048 (c). They include no sideways scroll at 320 CSS px, the keyboard path through the leaf grid, and the focus after a swap. They also include WCAG 2.4.11 and the CSP checks of each page. CI runs the suite on every push to `main` and on every pull request |
| Stack | Compose stack built from zero in the CI job `compose` on `ubuntu-24.04`, on `workflow_dispatch` and on a push to `main` (ADR-0094) | Docker Compose, the scripts of `deploy/ci/`, the test scripts of `deploy/pgtools/tests/` | `/readyz` answers `ok` within 60 s. Then the job runs the checks of ADR-0070 (y). They cover the first administrator, the login, the health path variants, and the uid of `app`. They also cover the backup, the restore test, the base backup, the recovery from the WAL archive, and the stop with exit code 0. A last check requires that the backup healthcheck fails when the backup path and `pgdata` share one filesystem. A separate job `musl-unwind` runs the panic tests of `recipe-web` and the unwind test of `recipe-server` with `mimalloc` on the musl target (ADR-0070 (z), ADR-0224 (q)) |
| End to end | Compose stack | Playwright Test smoke suite in `e2e/` (ADR-0048) | Create machine, create recipe, add parameter, set limits, approve by a second user, export, check the hash, check the audit page |
| Soak | Compose stack, nightly CI | The same request mix for 24 h at a constant rate, with a login flood every hour | Memory of the `app` container stays under 384 MiB (section 7.11). No `ERROR` line. No restart. p99 latency stays under 500 ms. For the musl image, a value above the memory ceiling or the p99 bound applies the fallback rule of ADR-0064 (o) and (p) |
| Lint gate | Workspace | `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check` | Runs on every pull request |

Coverage target: 80 % line coverage per crate, measured with `cargo llvm-cov`. The CI job fails below the target.

The gate counts production code only. It finds test code from the source. It fails on an inline test module. It fails on a production file with a test file name. It fails on a required production file that has no reported line (ADR-0127 (a) to (i)).

A declaration-only file needs no report entry (ADR-0162). The gate first reconciles the report with an inventory of the tracked source files (ADR-0162).

## 7. Operations for 24/7

### 7.1 Compose layout

| Service | Image | Role | Restart | Healthcheck |
|---|---|---|---|---|
| `proxy` | `caddy`, pinned by digest | TLS termination, HTTP to HTTPS redirect, `404` for `/healthz*` and `/readyz*`. Mandatory. Every TLS connection of a client ends at Caddy, also from a plant device in front of it. Caddy sends plain HTTP to `app:8080` (A18, ADR-0065) | `always` | `GET http://app:9000/healthz` |
| `backup-premigrate` | same as `backup` | One-shot `pg_dump` with suffix `_premigrate` | `no` | Exit code |
| `migrate` | `recipe-server` with `migrate` | One-shot schema migration. Holds the migrator secret | `no` | Exit code |
| `app` | `recipe-server` | The application and its supervised jobs, `alerts` included (2.4). Public listener on `http.public_port` (`expose`, never `ports`). Internal listener on `http.internal_port` | `always` | `recipe-server healthcheck --path /readyz` every `health.check_interval` (ADR-0059). `health.check_failures` failures mark it unhealthy |
| `db` | `postgres:16.<x>-bookworm`, pinned by digest | Database. `POSTGRES_INITDB_ARGS="--data-checksums --lc-collate=C --lc-ctype=C.UTF-8"`. Port 5432 not published. Runs as `user: 999:999` with the `command:` list of 7.6, `db.stop_grace_period`, and `db.shm_size` | `always` | `pg_isready -h 127.0.0.1 -p 5432 -U pg_isready -d recipe` every `health.check_interval`. `db` is healthy only after its init (ADR-0070 (q)) |
| `backup` | `recipe-pgtools` | Daily `pg_dump`, the weekly restore test, the `backup-now` command, and the retention (7.7). supercronic runs the schedule (ADR-0066 (j)). Connects as `recipe_backup` | `always` | `backup-health`: the backup path is not on the filesystem of `pgdata`, the marker file exists, and a complete set is younger than `backup.max_age_alert`. `pgdata` is mounted read-only into `backup` for this check |
| `walarchive` | `recipe-pgtools` | `pg_receivewal` and the weekly `pg_basebackup` to a bind-backed volume on a second disk (A35, ADR-0020, ADR-0068). Connects as `recipe_replicator` over the replication protocol | `always` | `walarchive-health`: the `pg_receivewal` process runs. The job `alerts` checks the replication lag against `wal.max_lag_bytes` (3.7) |

Seven services. Start order through `depends_on`: `db` (healthy) → `backup-premigrate` (completed successfully) → `migrate` (completed successfully) → `app` → `proxy`. `walarchive` and `backup` depend only on `db`.

Three one-shot services are not part of the seven. `pitr-check` has the profile `pitr`, `restore-volume` has the profile `restore` (7.7, ADR-0103 (h)), and `pitr-volume` has the profile `restore` (ADR-0106 (e)). `docker compose up` starts none of them.

Images (ADR-0064):

- The project builds `recipe-server:<version>` and `recipe-pgtools:<version>`. `compose.yaml` names them with `image:` and `${RECIPE_VERSION}`. Each external image has a pinned digest.
- `recipe-server` runs on `gcr.io/distroless/static-debian13:nonroot` as the user `65532:65532`. The
  binary is built for `x86_64-unknown-linux-musl`. On that target, `mimalloc` is the global
  allocator with its default options (ADR-0224). The image holds no shell.
- `recipe-pgtools` builds on the pinned image of `db` and adds supercronic and the scripts of `deploy/pgtools/bin/`. It runs as uid 999 (ADR-0066).
- A release moves the images as files of `docker save`. The plant loads them with `docker load` (7.10).

Networks and capabilities (ADR-0065, ADR-0070):

- The network `backend` has `internal: true`, the subnet `${COMPOSE_SUBNET}`, and `ip_range: ${COMPOSE_IP_RANGE}`. It holds the seven services. `proxy` always has the address `${PROXY_ADDRESS}` on it.
- The network `edge` holds `proxy` and the published ports. The network `egress` holds `app` only, for the webhook of 3.7. It publishes no port.
- `db` is only on `backend`. No service except `proxy` publishes a port.
- Every service gets `cap_drop: [ALL]` and `security_opt: [no-new-privileges:true]`. `proxy` gets `cap_add: [NET_BIND_SERVICE]` only.
- `app` and `proxy` get `read_only: true`. `proxy` mounts the volume `caddy` on `/data`. `backup`, `backup-premigrate`, and `walarchive` get `tmpfs: /run/pgpass`.
- `proxy` keeps an idle upstream connection for `proxy.upstream_keepalive`, below `http.body_read_timeout` of `app` (ADR-0065 (i)).

Healthchecks: each healthcheck uses `health.check_interval`, `health.check_failures`, `health.check_timeout`, `health.start_period`, and `health.start_interval` (ADR-0070 (n), (o)).

Secrets: every password is a Docker secret mounted as a file. The application reads `*_FILE` variables only. There is no env-file option. The file `deploy/.env` holds only the nine values of the Compose interpolation and no password. The application never reads it (ADR-0062 (i), (j)). The ninth value `RECIPE_PGDATA_VOLUME` names the volume `pgdata` (7.8, ADR-0103 (d)).

The superuser password exists only in `db` and in the initdb script. Its file is `secrets.postgres_password_file` (ADR-0069 (e)). The secret `replicator_password` (`secrets.replicator_password_file` of 7.11) exists only in `db` and in `walarchive`. The initdb script creates `recipe_replicator` from it (`data-model.md` 5.1).

Secret files on the host (ADR-0062 (l) to (o), ADR-0065 (b)):

- The secret files live in a directory outside the repository. The directory belongs to `root` and has the mode `0700`. `${RECIPE_SECRETS_DIR}` names it, and `compose.yaml` names each file as `${RECIPE_SECRETS_DIR:?}/<name>`.
- Each file with one reader has the mode `0400` and the uid of its reader.
- `app_password` and `migrator_password` have two readers, uid 999 and uid 65532. Each of them gets a POSIX ACL for both uids with the mask `r--`. Its mode then shows `0440`. The owning group gets no right.
- `tls_cert` and `tls_key` hold the certificate and the key of the plant PKI. They belong to uid 0, the user of the Caddy image, with the mode `0400`. In development and in CI, `Caddyfile.dev` uses `tls internal` and needs no file.
- The secret `alerts_webhook_url` holds the URL of the webhook (3.7, ADR-0063).
- A secret file holds one line (ADR-0031).

Three more Docker secrets hold keys of 32 bytes. `login_hmac_key` is the HMAC-SHA256 key of `security_event.login_hmac`. `csrf_signing_key` signs the pre-session CSRF cookie (`api.md` 7.3). `plc_credential_key` is the AES-256-GCM key of the PLC password (ADR-0154). The keys `security.login_hmac_key_file`, `security.csrf_signing_key_file`, and `security.plc_credential_key_file` of 7.11 name the files.

A key file holds one key per line, the newest key first. Each line holds the 32 bytes of a key as 64 lower-case hex characters (ADR-0035). The server writes and signs with the first key and accepts every key in the file. The file `plc_credential_key` holds exactly one key line, because ADR-0154 has no key rotation.

Rotation: the operator adds the new key as the first line. Both keys are accepted for `security.key_rotation_overlap`. Then the operator deletes the old line.

The Docker secret `backup_manifest_key` is the HMAC key of the backup manifest (ADR-0174 (m)). Three services mount it: `backup`, `backup-premigrate`, and `restore-volume`. Its host file has the mode `0400` and the owner uid 999. `secrets.backup_manifest_key_file` of 7.11 names the file. It follows the key file grammar above with at most `backup_manifest.max_keys` lines.

The key file and `BACKUP_DIR` must lie on two different filesystems (ADR-0174 (p)). A script that finds one filesystem for both stops with one `ERROR` line.

The rotation of `backup_manifest_key` is separate from `security.key_rotation_overlap` (ADR-0174 (q)). A key line stays while a kept set, a `_premigrate` set, or an off-site copy needs it. `backup_manifest.max_keys` sets the limit.

### 7.2 Health endpoints

| Endpoint | Checks | Use |
|---|---|---|
| `GET /healthz` | The process is up and the router answers | Liveness. The watchdog thread (section 2.4) and the proxy healthcheck use it |
| `GET /readyz` | A connection of the health pool can run `SELECT 1` within `health.db_check_timeout`. Every migration of the binary is in `_sqlx_migrations` with the same checksum, and no failed row exists. A database with a newer migration stays ready (ADR-0059 (h), (i)) | Readiness. Docker marks the container unhealthy after `health.check_failures` failures. The result is cached for `health.readiness_cache` |

Both endpoints live on the internal listener on `http.internal_port`. They need no session. They return `text/plain` with `ok` and the status 200, or `not ready` and the status 503 (ADR-0059 (g)). They do not return version strings, hostnames, or check details. Readiness turns on after the first successful check after the start, and it turns off at the signal (ADR-0059 (j)).

- The internal listener serves a separate health router. The public router answers `404` for `/healthz` and `/readyz` (ADR-0059 (k)).
- The health router has the layer `request_id`, the security headers of `api.md` 9, and `TraceLayer`. It has no layer `client_address`, no session layer, no CSRF layer, and no `CatchPanicLayer` (ADR-0059 (l), (m)).
- The subcommand `recipe-server healthcheck [--path <path>]` sends `GET` to `127.0.0.1` on `http.internal_port`. The default path is `/readyz`. It exits with code 0 for the status 200 and with code 1 otherwise.
- The subcommand uses `std` only and the budget `watchdog.probe_timeout`. It reads `RECIPE_HTTP__INTERNAL_PORT` and no other value (ADR-0059 (b), (c), (e)). Disk space is not part of readiness. A low-disk condition changes the mode of the application (7.8), not its readiness.

### 7.3 Graceful shutdown

ADR-0058 (l) to (p) holds the stop. ADR-0087 amends the drain of the internal listener and the abort. ADR-0088 (e) adds the cut count of the jobs to the `WARN` line of step 6. ADR-0089 (c) writes that line only for a cut.

ADR-0090 (b) holds a pool close that reaches its limit. ADR-0061 (f) holds a signal during the start. ADR-0125 (b), (g), and (i) hold the stop after an end of an accept loop.

1. The process receives `SIGTERM` from Docker, or an accept loop ends (ADR-0125 (i)). Both events start the stop.
2. Readiness turns off, and the watchdog stops. The public listener stops accepting new connections. The supervised jobs get the cancel.
3. Requests in flight, open job iterations, and the detached tasks of 2.4 rule 7 continue together. They share the one deadline of `shutdown.drain` (ADR-0172 (af), (ag)). The drain of the detached tasks closes their slots, so a new identity command gets `E-WEB-009` at once (ADR-0173 (x), (y)). Open transactions commit or roll back as their use case finishes. The internal listener still serves `/healthz` with `ok` and `/readyz` with `not ready`.
4. After `shutdown.drain`, the server aborts the open connections and does not wait for them. Their transactions roll back (ADR-0087 (d)). The supervisor aborts the open job iterations in the same way (ADR-0060 (j)).
   - The server also aborts the open detached tasks with one `WARN` line that gives their count. Their transactions roll back (ADR-0172 (ah)).
5. Both pools close after the drain of the detached tasks (ADR-0172 (af)), within `shutdown.pool_close`. The pool close waits for the connections of the aborted tasks. A pool whose close reaches the limit gets one `WARN` line that names the pool, and the stop continues (ADR-0090 (b), 1.1). Then the internal listener stops with the drain `shutdown.internal_drain` of 0 s. It cuts its connections at once (ADR-0087 (a)).
6. The runtime stops within `shutdown.runtime_stop`. The process exits with code 0, also after a cut drain or a pool close that reached its limit. After an end of an accept loop, it exits with code 70 instead, so Docker restarts it (ADR-0125 (g)). When at least one count is above 0, one `WARN` line gives three counts (ADR-0088 (e), ADR-0089 (c)):
   - `cut_public`: the cut connections of the public listener,
   - `cut_internal`: the cut connections of the internal listener,
   - `cut_jobs`: the cut job iterations.

   When all three counts are 0, the stop writes no such line. A full stop writes one `INFO` line, "the server stopped", through the step 1 logger (ADR-0061), and an early or failed start writes none.
7. The Compose setting `stop_grace_period` of the service `app` is `app.stop_grace_period`.

Two sum rules hold for the values of 7.11. A test reads both from 7.11 (ADR-0058 (p), ADR-0070 (v)):

- `shutdown.drain + shutdown.pool_close + shutdown.internal_drain + shutdown.runtime_stop < app.stop_grace_period`, so step 6 completes before `SIGKILL` (ADR-0087 (e)).
- `http.request_timeout <= shutdown.drain`.

### 7.4 Timeouts

The values are in section 7.11. This table gives the key and the mechanism.

| Where | Key (7.11) | Mechanism |
|---|---|---|
| HTTP request total | `http.request_timeout` | A `from_fn` layer wraps `next.run` in `tokio::time::timeout`. It returns `AppError::Timeout { stage: Request }`, and `render_errors` gives `503 E-WEB-009` with `Retry-After` (ADR-0058 (g), (h)). A request on an export path runs without this limit and keeps its own limits (ADR-0072) |
| Request headers | `http.body_read_timeout` | `header_read_timeout` of `hyper` `http1` in the accept loop of `recipe-server`, on both listeners. An idle keep-alive connection closes after the same time (ADR-0058 (a), (c), (k)) |
| Request body read | `http.body_read_timeout` | `tower_http::timeout::RequestBodyDeadlineLayer`, one deadline for the whole body. A late body gives `503 E-WEB-009` (ADR-0058 (i), (j)) |
| Value body permit | `http.body_read_timeout` | A layer `value_body_permit` takes an owned permit for each `POST` on the four value routes. It runs inside the request timeout and outside the body deadline, so a waiting request keeps its full body deadline. The wait lasts at most this key. Then the layer returns `AppError::Timeout { stage: ValueBodyPermit }`, and `render_errors` gives `503 E-WEB-009` with `Retry-After` (ADR-0211 (n), (o)) |
| SQL statement | `db.statement_timeout` | `statement_timeout` set per connection by the pool `after_connect` hook |
| Lock wait | `db.lock_timeout` | `lock_timeout` per connection. A timeout becomes `E-DB-001` |
| Idle in transaction | `db.idle_in_transaction_timeout` | `idle_in_transaction_session_timeout` per connection. Between two statements of a transaction, no use case waits for I/O or for a lock that it does not already hold. The parsing of the request and of its value objects runs before the transaction. The conversion of a value against the locked type tree and each other check of the locked state run under the lock. They use the CPU only and wait for no I/O. |
| Pool acquire | `db.pool_acquire_timeout` | `sqlx::PoolOptions::acquire_timeout`. A timeout becomes `E-DB-004` |
| Pool idle connection | `db.pool_idle_timeout` | `idle_timeout` |
| Pool max lifetime | `db.pool_max_lifetime` | `max_lifetime`. Avoids stale connections after a database restart |
| Argon2id semaphore | `argon2.acquire_timeout` | Acquire timeout. A timeout returns `503 E-WEB-009` (`AppError::Timeout`) |
| Export generation and transfer of the PLC connection | `timeout.export` | Timeout around the wait for an `export.permits` permit, the read, the locks, and the rebuild in `spawn_blocking`. It also covers the hash compare and the writer. It returns `503 E-WEB-009`. The use case takes the permit before its transaction. The blocking task holds the permit to its end (ADR-0056). The commit runs after this limit, so a timeout never hides a committed `VersionExported` entry (ADR-0029). The transfer route of the PLC connection uses the same limit. It covers the permit wait, the reads, the locks, and the `open` of the password. Its audit insert and its commit run after this limit, so a timeout never hides a committed `PlcConnectionExported` entry (ADR-0154) |
| Snapshot validation | `timeout.validation` | Timeout around the `spawn_blocking` call. Returns `503 E-WEB-009` |
| Diff of two versions | `timeout.validation` | Timeout around the wait for a `diff.permits` permit and the `spawn_blocking` call. Returns `503 E-WEB-009`. The query takes the permit before its `REPEATABLE READ` transaction and holds it to the end of the render (ADR-0050) |
| Read check of the parameter table | `timeout.validation` | Timeout around the `spawn_blocking` call of `ListParameters` that builds the value texts and runs the read check. The call starts after the read transaction ends. No permit. Returns `503 E-WEB-009` (ADR-0121, ADR-0122) |
| Check of the version page of an `Approved` version | `timeout.export` | Timeout around the wait for an `export.permits` permit, the second `REPEATABLE READ` read, and the check in `spawn_blocking`. Returns `503 E-WEB-009`. The query takes the permit outside any transaction. The blocking task holds the permit to its end (ADR-0119, ADR-0122) |
| Pre-check of `RequestRecipeLoad` | `timeout.export` | Timeout around the wait for an `export.permits` permit and the `loadable` check in `spawn_blocking`. Returns `503 E-WEB-009`. The use case takes the permit before its transaction, only for a new `load_request_id`. The blocking task holds the permit to its end (ADR-0119, ADR-0122, ADR-0227 (cg)) |

### 7.5 Connection pool

Pool size is `db.pool_size` connections for the application and `db.health_pool_size` for health checks. PostgreSQL `max_connections` is `db.max_connections` (section 7.11). The pool tests a connection before use with `test_before_acquire = true`. The `after_release` hook of the pool closes a released connection that holds an open transaction (ADR-0124). A pool exhaustion wait above `db.pool_wait_warn` produces a `WARN` event. The `Login` use case acquires its connection only after the Argon2 semaphore permit, so a login flood cannot hold the pool.

### 7.6 PostgreSQL settings for data safety

| Setting | Value | Reason |
|---|---|---|
| `fsync` | `on` | A commit is on disk before the client sees it |
| `synchronous_commit` | `on` | Same |
| `full_page_writes` | `on` | Protects against torn pages after a power loss |
| `wal_level` | `replica` | Required by `pg_receivewal` |
| `archive_mode` | `off` | `walarchive` streams with `pg_receivewal`. No archive command inside the container |
| `max_wal_senders` | `pg.max_wal_senders` (7.11) | One for `pg_receivewal`, one for the weekly `pg_basebackup --wal-method=fetch`, one spare for a future replica (ADR-0068 (h)) |
| `wal_keep_size` | `pg.wal_keep_size` (7.11) | Bridges a short outage of `walarchive`. Keeps the WAL of a running base backup (ADR-0068 (h)) |
| `checkpoint_timeout` | `pg.checkpoint_timeout` (7.11) | Bounded recovery time |
| `shared_buffers` | `pg.shared_buffers` (7.11) | Default guidance |
| `log_min_duration_statement` | `db.slow_query` (7.11) | Slow statements appear in the database log |
| `log_lock_waits` | `on` | Every lock wait above `deadlock_timeout` is logged |
| `default_transaction_isolation` | `read committed` | Every command runs in it, including `SetUserRole` and `DeactivateUser` (ADR-0096). Only the first-administrator operation of `create-admin` sets `SERIALIZABLE` explicitly (ADR-0035, section 7.11). The draft queries of ADR-0042 set `REPEATABLE READ` explicitly |
| `timezone` | `UTC` | All timestamps are `TIMESTAMPTZ`. The UI converts to the plant time zone |
| data checksums | on, set at `initdb` | Detects silent corruption. Cannot be enabled later without a rebuild |
| collation | `C` for `lc-collate`, `C.UTF-8` for `lc-ctype`, set at `initdb` | A glibc update cannot corrupt text indexes. The UI sorts names with `COLLATE "und-x-icu"` |

The `command:` list of `db` in `compose.yaml` sets the server settings of this table and `max_connections` from `db.max_connections` (ADR-0070 (l)). `db` sets no `synchronous_standby_names`, so a commit never waits for the archive (ADR-0068 (b)).

### 7.7 Backup and restore

Disks (ADR-0066 (a) to (d)):

- `backups` and `walarchive` are named volumes with `driver: local` and a bind to `RECIPE_BACKUP_DIR` and `RECIPE_WALARCHIVE_DIR` of `deploy/.env`. Each path is on a second disk.
- The operator creates one marker file at the top of each disk (ADR-0074 (a)). The backup disk gets `.backup-marker`, and the WAL archive disk gets `.walarchive-marker`. Each script of `backup` and `walarchive` checks the marker first. Without it, the script writes one `ERROR` line and writes no file.
- The backup healthcheck `backup-health` fails when the backup path and `pgdata` are on the same filesystem (`stat -c %d`). It also fails without the marker or without a complete set younger than `backup.max_age_alert`. A `_premigrate` set counts. `pgdata` is mounted read-only into `backup` for this check. The script computes the age of a complete set as the clock minus the manifest time (ADR-0219 (c)). A manifest time ahead of the clock by at most `alerts.interval` (60 s) gives the age 0. The healthcheck fails for a set with a manifest time ahead of the clock by more than `alerts.interval`. The healthcheck applies this rule to each complete set, not only to the newest set. An untrusted set fails the healthcheck even when a newer set is complete and younger than `backup.max_age_alert` (ADR-0219 (d)). The tolerance matches the clock rule of the job `alerts` (ADR-0093 (a)).

Dump (ADR-0066 (e) to (l), ADR-0074 (b), (c)):

- The `backup` service runs `pg_dump --format=custom --exclude-table-data=session --exclude-table-data=login_attempt` daily at `backup.time` to the `backups` volume. The same run writes the globals file with `pg_dumpall --globals-only --no-role-passwords -l recipe`, because roles are not inside a `pg_dump`. The file holds no password. A restore sets the role passwords from the secret files (ADR-0033).
- One run writes one set: `recipe_<YYYYMMDD_HHMM><suffix>.dump`, `globals_<YYYYMMDD_HHMM><suffix>.sql`, and `recipe_<YYYYMMDD_HHMM><suffix>.counts`. `<suffix>` is empty for the daily run, `_premigrate` for `backup-premigrate`, and `_now` for `backup-now`.
- The manifest `recipe_<YYYYMMDD_HHMM><suffix>.dump.sha256` covers the three files. The script writes it last. A set without a manifest is not complete. The restore script checks the manifest before it restores.
- The tag file `recipe_<YYYYMMDD_HHMM><suffix>.dump.sha256.hmac` lies in the same directory as the manifest and has the mode `0600`. It holds one line: `hmac-sha256-v1 <key id> <tag>`. The tag is HMAC-SHA-256 over the label `recipe-backup-manifest-v1`, one line feed, and the manifest bytes (ADR-0174 (e) to (h)). The key is the secret `backup_manifest_key` of 7.1.
- The tag file name does not match the set grammar below. The tag file therefore never counts as a set (ADR-0174 (i)).
- A run writes each file of a new set first under the temp name `.tmp-<final name>` in the same directory. It publishes the file with a hard link (`ln -T` without `-f`) and then deletes the temp name. A publish never replaces a file (ADR-0074 (b)).
- The script hashes each file of the set under its temp name, before it publishes the file (ADR-0174 (t)). It checks the key file in step 2, before the snapshot session starts (ADR-0174 (s)).
- Step 5 of `backup-once` publishes the three data files. It writes the manifest and then the tag file under temp names. It runs `sync`, publishes the tag file, and publishes the manifest last (ADR-0174 (u)).
- A failed step publishes no manifest. The cleanup deletes the temp names and the published files of the run, the tag file included. The retention deletes the manifest first and then the tag file with the other files of the set.
- A temp name never counts as a set. The temp files of a killed run stay until the operator deletes them.
- A reader finds a manifest only by the anchored grammar `^recipe_[0-9]{8}_[0-9]{4}(_premigrate|_now)?\.dump\.sha256$` of the whole name. `[0-9]` stands for the ASCII digits only (ADR-0074 (c)).
- The retention, `backup-health`, `restore-test`, and the adapter of `BackupDirectory` use this grammar. A name that does not match is not a set, and the retention never deletes it.
- The counts file holds the row count of each table in the snapshot of the dump. It holds no row for `session` and `login_attempt`, because the dump excludes their data.
- A psql session opens `BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY` and exports the snapshot. It counts the rows in the same transaction and keeps it open until `pg_dump --snapshot` ends.
- `flock` stops a second run while one run writes. The script writes the pgpass file in the tmpfs `/run/pgpass` from `/run/secrets/backup_password`.
- Retention: after a successful new set, the script deletes every set older than `backup.retention`. The rule covers the daily sets, `_premigrate`, and `_now`. The newest daily set and the newest `_premigrate` set always stay.
- A failed run deletes no file of another set. It deletes only its own temp names and the files that it published without a manifest (ADR-0074 (b)). A delete uses `rm -- "${path:?}"` after a check of the path prefix. The marker file and the scratch directory of the restore test always stay.

Rules of every script of `recipe-pgtools` (ADR-0066 (m) to (o)):

- `umask 077` is the first command. Files get `0600`, and directories get `0700`. Only the top directory of `backups` gets `0755`, so uid 65532 in `app` can list the names.
- The result file of a script is the one file with the mode `0644` (ADR-0151 (g)). Its name matches no set grammar, no base backup grammar, and no WAL segment name (ADR-0151 (d)). The retention and `pg_archivecleanup` therefore ignore it.
- The top directory of `walarchive` gets the mode `0711` (ADR-0151 (k)). Uid 65532 in `app` can open a file by its name, but it cannot list the names. `walarchive-entry` sets this mode at each start, after the check of the marker file (ADR-0151 (k1)).
- A script writes one result file (ADR-0151 (a), (b)). The file holds one JSON line with the keys `result` and `finished_at`. `result` is `passed` or `failed`.
- `finished_at` is the end time in UTC, in the form `YYYY-MM-DDTHH:MM:SSZ` (ADR-0151 (b1)). The form has no fraction of a second and no offset.
- The file holds no path and no secret. It holds at most `check_result.max_bytes` bytes (ADR-0151 (c)).
- A run writes its result file only while it holds its lock. A run without the marker file or without its lock writes no result file (ADR-0151 (e)).
- The exit trap writes the result file last, after the cleanup of the run. Exit code 0 gives `passed`. Every other exit code gives `failed`. A run that the kernel kills writes no file (ADR-0151 (f)).
- Each script sets its own traps for `TERM`, `INT`, and `HUP`. They exit with the codes 143, 130, and 129, so a signal never gives the exit trap the status 0 (ADR-0151 (f1)).
- A script writes the temp name `.tmp-<final name>` in the same directory and sets the mode `0644`. It then renames the temp file to the final name. The rename replaces the old result file (ADR-0151 (g)).
- A script writes one JSON object per line to stdout.
- A script escapes `\` and `:` in the pgpass file. It keeps each password out of the argument list and out of shell variables. No script enables `xtrace`.

WAL archive (ADR-0068, ADR-0077):

- `walarchive` streams WAL with `pg_receivewal --synchronous` and the connection value `application_name=walarchive` to its volume on a second disk. It uses no replication slot. `pg_receivewal` and `pg_basebackup` connect as `recipe_replicator`, which the `pg_hba.conf` line of `data-model.md` 5.1 admits.
- Recovery point objective: minutes. Recovery time objective: 1 hour (ADR-0020). Without the second disk the recovery point objective is 24 hours (A35).
- An outage longer than `pg.wal_keep_size` leaves a gap. The runbook then moves the old segments aside and starts the stream again. After `pg_stat_replication` shows the stream, it takes a new base backup and checks the WAL of that base backup in the archive (ADR-0068 (e), ADR-0099).
- `basebackup-once` runs at `basebackup.time`. It runs `pg_basebackup --wal-method=fetch -Fp --checkpoint=fast --manifest-checksums=SHA256`, and then `pg_verifybackup` checks the new base backup.
- After a passed check, the script keeps the newest `basebackup.retention` base backups. Then `pg_archivecleanup` deletes the WAL segments before the lowest start segment of all kept base backups (ADR-0077 (f)).
- The start segment comes from the line `START WAL LOCATION` of the `backup_label`. The comparison uses the 16 hex characters after the timeline, as `pg_archivecleanup` does. A failed `pg_verifybackup` deletes no base backup and no WAL segment.
- `basebackup-once` writes its result to `/wal/base-backup.result` (ADR-0151 (a)). The job `alerts` reads that file for the condition `base_backup` (ADR-0151 (h)).
- Layout of the WAL archive disk (ADR-0077 (d)). The WAL segments lie at the top of `/wal`. Each base backup is the directory `/wal/base/base_<YYYYMMDD_HHMMSS>`.
- A reader finds a base backup only by the anchored grammar `^base_[0-9]{8}_[0-9]{6}$` of the whole name, with `LC_ALL=C`. A link or a file with this name is not a base backup.
- A run of `basebackup-once` writes the base backup first under the temp name `.tmp-base_<YYYYMMDD_HHMMSS>` and renames it after the check. The marker file, the lock file `/wal/.lock`, and the directory `/wal/.pitr-scratch` always stay.
- The directory `.tmp-base_*` of a killed run stays in `/wal/base`. The operator deletes it when no `basebackup-once` runs (ADR-0077 (h)).
- A recovery uses `restore_command = 'cp /wal/%f %p || cp /wal/%f.partial %p'`. The fallback replays the transactions of the partial last segment.
- The CI script `pitr-check` proves a recovery from the archive (ADR-0068 (m) to (o), ADR-0077). CI runs `basebackup-once`, then the command `ChangeOwnPassword` as the marker entry, then `pitr-check`.
- Before `pitr-check`, CI waits until `pg_stat_replication` shows the flush of the marker commit by `walarchive`. CI gives `chain_seq` and `entry_hash` of the marker entry to `pitr-check` (ADR-0077 (a) to (c)).
- `pitr-check` copies the newest base backup into `/wal/.pitr-scratch` under `/wal/.lock` and recovers a scratch cluster from the copy and the archive. It opens no connection to `db` and mounts no secret.
- The copy needs free space on the WAL archive disk for the newest base backup and the WAL of the recovery. After the recovery, `pitr-check` finds the marker entry and runs the audit chain check (ADR-0077 (e)).
- `pitr-check` runs in a temporary container of `recipe-pgtools` with `container.backup_memory` and `container.small_cpus`. Its cluster uses the `scratch.*` settings of 7.11 (ADR-0068 (o), ADR-0081 (a)).
- WAL health is the replication lag. The job `alerts` reads the row of `recipe_replicator` with `application_name = 'walarchive'` through the function `replication_state()` (`data-model.md` 5.5, ADR-0069 (j)). It raises the alert `replication` when its condition of 3.7 is active.
- The job `heartbeat` writes `heartbeat.last_at` in `app_setting` every `heartbeat.interval`. The WAL stream therefore never stays idle for long, also on a quiet night.

Copies and restore:
- The latest dump and the WAL archive are copied to the external backup storage by a site procedure (ADR-0020). The dump contains password hashes and the audit log. The site procedure MUST protect the copies with the same access control as the database.
- A restore test runs each week at `restore_test.time`, before each release, and in steps 5 and 6 of 7.10 (ADR-0067, ADR-0083). The service `backup` runs `restore-test` through supercronic. Before a release, step 3 of 7.10 runs `restore-test` in a new container of the previous image (ADR-0105 (g)).
- `restore-test` writes its result to `/backups/restore-test.result` (ADR-0151 (a)). The job `alerts` reads that file for the condition `restore_test` (ADR-0151 (h)).
- The image `recipe-pgtools` holds the `restore-code.expected` of its release. `backup` and `walarchive` therefore run the image of the release whose migrations the schema of `db` holds (ADR-0083 (a)).
- After a rollback with the expand pattern, `app` runs the previous image, and `backup` and `walarchive` keep the new image (ADR-0083 (c)).
- The script uses a private scratch cluster on the backup disk. It runs `initdb` with the arguments of 7.1 and with `--auth-local=peer --auth-host=scram-sha-256`. The scratch server listens on `127.0.0.1` only and uses the `scratch.*` settings of 7.11.
- The script runs these steps (ADR-0067):
  1. It selects the newest complete set and takes a private copy of its manifest and its tag file. It checks the key file with the rules of 7.1. It checks the tag over the copy of the manifest (ADR-0174 (w)). A missing tag file, an unknown key id, or a different tag stops the test. The test never selects an older set. No option skips this check (ADR-0174 (x)). It then checks the copy of the manifest with `sha256sum -c --strict`. Last, it checks each line of the globals file against the role grammar of five statement forms (ADR-0095 (a), (b)). A line outside the grammar stops the test before any PostgreSQL tool runs.
  2. It compares the names of the entries `FUNCTION`, `TRIGGER`, and `EVENT TRIGGER` of `pg_restore -l`. It compares them with the names of the lines of these kinds in `deploy/pgtools/restore-code.expected`. A storage test compares that file with a database after `01-roles.sh` and every migration. An unknown entry stops the test (ADR-0076 (b)). An entry of the kind `PROCEDURE`, `AGGREGATE`, `MATERIALIZED VIEW`, or `OPERATOR` also stops the test (ADR-0078 (b)).
  3. It restores the globals file only after step 1 accepts it (ADR-0095 (f)). It then sets a random password for each login role.
  4. It restores the section `pre-data` of the dump into the scratch cluster. It compares the SHA-256 of each function, `CHECK` constraint, and generated column with the lines of these kinds in `restore-code.expected`. A difference stops the test before the data load (ADR-0067 (h) to (l), ADR-0076 (c)). The restore of `pre-data` can run the code of a generated column before this comparison, as the scratch superuser. That code can write files as uid 999, hide its change from the comparison, or keep the restore from ending. ADR-0084 accepts this residual risk.
  5. It restores the sections `data` and `post-data`. Then it compares the lines of every kind with `restore-code.expected`. This includes each trigger with its enabled state and each event trigger. A difference stops the test before step 6 (ADR-0076 (a), (c), ADR-0078 (a)).
  6. It compares the row count of each table of the counts file with the restored table.
  7. It runs the audit chain check of `data-model.md` 4.9.
  8. Each login role logs in over `127.0.0.1` with its random password. A login with a wrong password must fail.
  9. It writes one JSON line with the result to the event log. A failed step is an `ERROR` event and ends the script with a code other than 0.
- A `trap` deletes the scratch cluster only after a successful stop of the scratch server (ADR-0218 (a)). A failed stop keeps the scratch cluster, writes one `ERROR` line, and ends the script with a code other than 0 (ADR-0218 (b)).
- After a restore into production, the operator truncates `session` and `login_attempt`. The operator then re-applies every user deactivation and password reset recorded after the dump time, from the off-site audit copy when one exists. Last, the operator waits for the next completed run of the job `audit_chain_check` and reads its result (ADR-0100, ADR-0102).

Restore into production (ADR-0103):

- Every restore into production writes into a new, empty volume. The rule covers a restore of the same major version, the rollback with `_premigrate`, and the major upgrade (ADR-0103 (a)).
- Each restore uses one order. `restore-test` passes first. Then the operator deletes the containers of `app` and `backup`. `restore-volume` fills the new volume while `db` runs on the old volume (ADR-0103 (b), ADR-0175).
- When the set to restore is not the newest set, steps 1 to 8 of `restore-volume` (ADR-0103 (i)) are the test of that set. The login check of step 8 of the restore test then has no equal before the switch.
- Then the switch of 7.8 runs. The operator sets the role passwords in `db` from the secret files (ADR-0033). Then the new WAL line starts.
- Then the operator truncates `session` and `login_attempt`, re-applies the user changes, and records the values of ADR-0100 (c). Last, the operator runs `docker compose up -d --no-deps app`, then `docker compose up -d --no-deps proxy backup`. The wait of the bullet "After a restore into production" follows.
- `restore-volume` runs in a temporary container of `recipe-pgtools` with `network_mode: none`. It mounts one secret, `backup_manifest_key`. It reads no password, sets no known password, and joins no network (ADR-0174 (y)). Its image has the tag of the schema of the set (ADR-0083 (a)).
- The script refuses a target that is not empty. It also refuses a run as a user other than uid 999 with the name `postgres` (ADR-0105 (r)). It takes `flock` on the existing lock of the restore test and opens it read-only (ADR-0103 (i)).
- It runs the gates of steps 1 and 2 of the restore test and writes nothing to `/backups`. Then it runs `initdb` with the arguments of 7.1.
- The command `restore-volume --check-only <stamp>` runs the check of step 1 of the restore test with the same functions as a full restore (ADR-0174 (w)). It needs no target volume and runs no PostgreSQL tool.
- On a pass, `--check-only` writes one `INFO` line "the set passed the check" and exits with code 0. On a fault, it writes the `ERROR` line of a full restore and exits with a code other than 0.
- It restores the checked globals file and the dump. It runs the comparisons, the counts, and the audit chain check of steps 4 to 7 of the restore test.
- The script sets no known password. Until the operator sets the passwords after the switch, no password login succeeds (ADR-0103 (k)).
- Its temporary server has no TCP listener and keeps `fsync` on. It uses the `scratch.*` sizes and the waits `restore_volume.start_timeout` and `restore_volume.stop_timeout` of 7.11 (ADR-0103 (j)).
- Then the script runs the two `REVOKE` statements of `data-model.md` 5.1 and writes `pg_hba.conf`. A function of the shared file of ADR-0103 (l), (m) gives each of them.
- The script then compares the configuration files and the top-level names of the data directory with the state after `initdb` (ADR-0103 (o)).
- The script keeps the SHA-256 values and the name list of that state in shell variables. It writes no baseline into `/run/pgpass`, because uid 999 of the temporary server can write there (ADR-0105 (q)).
- It also compares the values of ADR-0103 (m) with the file `restore-roles.expected` of its image. The values are `pg_hba.conf`, the access lists, the role attributes, the role memberships, the role settings, and the grants. A storage test compares that file with a cluster of `01-roles.sh` and all migrations (ADR-0103 (m)). The file holds a placeholder for the subnet. The script puts `COMPOSE_SUBNET` into it before the comparison.
- A difference ends the run. The user accepts the residual risk of a catalog change that these comparisons cannot find (ADR-0103 (o)).
- Last, the script stops the server with a clean shutdown. Its last line holds the system identifier of the new cluster. After a failed run, the operator deletes the new volume.

Known limits of the manifest tag (ADR-0174 (ag) to (ak)):

- The tag protects against an offline writer of the backup disk. An online writer is a known limit (ADR-0174 (a), (b)).
- An online writer can defeat the tag at three points. It can change a temp file before the hash, write into the dump after the check, or change the scratch cluster of `restore-test` in `/backups/.scratch` (ADR-0174 (ag)). The project adds no measure for them.
- The key lies in the container where the SQL of a set runs as superuser. Code of the class of ADR-0084 can read the key, and a holder of the key can sign a crafted set (ADR-0174 (ah)). The operator rotates the key after such an incident (7.1).
- The tag does not cover the modification time of a file. `backup-health` and the adapter of `BackupDirectory` read the age from that time. The alert `backup_age` therefore gives no proof of a replay (ADR-0174 (ai)).
- An image from before ADR-0174 ignores the tag file of each set of its schema. This limit holds only from the release before ADR-0174 to the first release with it. 7.10 and ADR-0174 (aj) give the cases and the safeguards.
- The server of `pitr-check` and `pitr-volume` reads the configuration files and the catalog of a base backup. The base backup and the WAL archive get no tag, and an offline writer of `/wal` can change a base backup (ADR-0174 (d), (ak)).

WAL line after a switch (ADR-0103 (r) to (v)):

- Every switch starts a new WAL line before `app` starts. The rule also covers a switch back after the move of the old segments (ADR-0103 (g)).
- The operator moves the old segments, the `.partial` file, and every base backup of `/wal/base` into a target directory of ADR-0099 (c). It also moves `/wal/.system-identifier`. The file `old-system-identifier` there keeps the system identifier of the old cluster.
- The move also takes each timeline history file `^[0-9A-F]{8}\.history$` at the top of `/wal`. The file `old-system-identifier` also keeps the timeline of the old cluster (ADR-0106 (k)).
- The move also takes `/wal/base-backup.result`, because the result describes the base backups of the old cluster (ADR-0151 (q)). The move deletes nothing, so a killed first base backup of the new line gives a missing file, not an old `passed` result (ADR-0151 (q1)).
- `walarchive-entry` and `basebackup-once` read `/wal/.system-identifier`. When the file is missing and no segment exists, they write the identifier of `IDENTIFY_SYSTEM` into it. When the file is missing and a segment exists, they refuse to start. They also refuse to start when the file holds another identifier (ADR-0103 (s)).
- They also refuse to start when a segment at the top of `/wal` has a timeline other than the timeline of `IDENTIFY_SYSTEM` (ADR-0106 (m)).
- In a gap of the WAL stream (ADR-0099 (a)), `/wal/.system-identifier`, the history files, and `/wal/base-backup.result` stay in `/wal` (ADR-0151 (q2)). The cluster does not change in a gap, so its identifier stays the same (ADR-0105 (o), ADR-0106 (k)).
- An existing installation has segments and no file. It writes the file once, before `walarchive` first starts with the image of the first release with the guard. Step 2 of 7.10 gives this step. It runs before the replacement of `db` (ADR-0104 (a), ADR-0105 (n)).
- Then the operator starts `walarchive`. The operator runs the stream check, the base backup, the segment switch, the flush check, and the WAL check of ADR-0099 (a).
- The operator deletes the old `pgdata` volume and that target directory only after three conditions. A `restore-test` passed on a set of the new cluster. The flush check and the WAL check of ADR-0099 (a) passed on the new WAL line.
- The third condition is an age of the switch above `volume_switch.keep_min_age`. No script and no retention deletes them (ADR-0103 (t)).
- `restore_command` reads `/wal` only. The moved files are therefore no recovery source for the running stack (ADR-0103 (v)).
- A recovery of the old cluster needs a procedure that reads the target directory in a separate container. Never move the files back into `/wal` while `walarchive` writes there.

Recovery from the WAL archive (ADR-0106):

- A recovery of production from the WAL archive fills a new volume and uses the switch of 7.8. The old volume stays unchanged.
- The default target is the end of the archive with the `.partial` file. The operator can give one target time in UTC (ADR-0106 (a), (b)).
- The source of a target time is the audit log. For a manual statement as a superuser, the source is the start time in the change log of the site (ADR-0106 (b)).
- The one-shot service `pitr-volume` runs in a temporary container of `recipe-pgtools` with `network_mode: none`. It mounts `/wal` read-only and no secret (ADR-0106 (e)).
- Its image has the tag of the schema at the recovery point (ADR-0083 (a), ADR-0105 (a)).
- `basebackup-once` writes the file `backup_end_time` into each base backup. With a target time, the newest base backup that ended at or before the target wins (ADR-0106 (c)).
- The script copies the selected base backup into the new volume and checks the copy with `pg_verifybackup`. The system identifier of the copy must equal `/wal/.system-identifier` (ADR-0106 (c), (f)).
- After the copy, the free space of the target disk must stay at or above `disk.warn_percent` (ADR-0106 (f)).
- It holds the lock `/wal/.lock` to its exit. It passes each recovery setting with `pg_ctl -o` and writes none into a configuration file.
- It waits `pitr_volume.start_timeout` for the recovery and `pitr_volume.stop_timeout` for the clean stop of 7.11.
- After the promotion, the checks of ADR-0106 (g) are a gate. Without a target time, the recovery must end in the newest segment of `/wal`. A recovery that stops at a gap ends the run.
- A torn last record that crosses into an existing next segment also ends the run. ADR-0221 (d) names this known limit and the next step.
- The tail rule of check 2 passes a torn last record with one `WARN` line. It refuses a damaged record that has records after it (ADR-0217 (b), (d)). It runs only without a target time.
- At a record length of 0, the tail rule also requires only zero bytes to the end of the newest file. It refuses a newest file that is shorter than the segment size (ADR-0221 (a), (b)).
- When the operator gives `PITR_EXPECTED_LSN`, the end of the recovery must also lie at or after that position (ADR-0106 (g)).
- The other checks are the audit chain check of `data-model.md` 4.9, the optional marker entry, the configuration files, and the values of ADR-0103 (m).
- The last line holds the base backup, the system identifier, the new timeline, the newest audit entry, and `heartbeat.last_at`. The operator compares them before the switch (ADR-0106 (d)).
- The order of ADR-0106 (i) applies. The operator deletes the containers of `app` and `backup` and reads the marker entry when `db` runs (ADR-0175).
- Then the operator runs the flush check of ADR-0099 (a2) when `db` runs, and deletes the container of `walarchive` (ADR-0176). Then `pitr-volume` fills the new volume.
- After the switch, the operator sets the role passwords and starts the new WAL line.
- Then the operator truncates `session` and `login_attempt` and re-applies the user changes after the recovery point.
- Then the operator starts `app`. The wait of ADR-0102, `backup-now`, and `restore-test` end the recovery.
- The recovery drill runs `pitr-volume --drill --target-time <time>` on a drill volume while the stack runs. The file `pitr-drill` stops a switch to that volume (ADR-0106 (j), (o)).
- After each upgrade of 7.10, the operator records the time of the fill and of the last base backup, and deletes the drill volume.
- The CI job `pitr-recovery` kills `db` after the flush of a marker commit. A login with the password of that commit after the recovery proves the recovery point (ADR-0106 (p)).

### 7.8 Volumes, resources, disk full

| Volume | Content |
|---|---|
| `pgdata` | PostgreSQL data directory. An external volume. `RECIPE_PGDATA_VOLUME` of `deploy/.env` names it. Compose never creates or deletes it, and the operator creates it with `docker volume create` (ADR-0103 (c), (d)). Mounted read-only into `app` for the disk check and into `backup` for the filesystem check of 7.7 |
| `backups` | Dumps from 7.7. A named volume with a bind to a second disk (ADR-0066 (a)). Mounted read-only into `app` for the job `alerts` |
| `walarchive` | A named volume with a bind to a second disk. WAL segments and base backups. Mounted read-only into `app` for the job `alerts` |
| `caddy` | TLS state of Caddy, mounted on `/data` of `proxy`. The Caddyfile sets `persist_config off` (ADR-0070 (d)) |

Volume switch (ADR-0103 (e) to (g)):

- Each start of `db` or `app` on a data volume uses the `compose.yaml` and the tag that fit that volume (ADR-0105 (a)).
- A `compose.yaml` fits when its `db` image has the PostgreSQL major version of the volume. A tag fits when ADR-0083 permits its `app` image on the schema of the volume.
- A run can fail before the operator sets the new name. Before `app` and `backup` start again, the operator sets the tag of the old volume in `deploy/.env` (ADR-0105 (c)). After a failed upgrade, only `backup` starts again, by the rule of 7.10 step 6. `deploy/.env` keeps the previous tag. It keeps `COMPOSE_FILE` only when the probe finds no tag check (ADR-0174 (aj), ADR-0238 (q)).

- A new volume gets the name `recipe-editor_pgdata_<YYYYMMDD_HHMMSS>`. The time is UTC.
- The switch stops and deletes the containers of `proxy`, `app`, `backup`, `walarchive`, and `db`. It never runs `docker compose down` and never `docker compose start`.
- Then the operator runs `pg_controldata` on the old volume. The state must be `shut down`. Else the operator keeps the old name, starts `db` again, and then stops and deletes its container again. In a major upgrade, that start runs in the directory `deploy/` of the old release (ADR-0105 (f)).
- The operator writes the old name, the system identifier, and the tag of the old cluster into the change log (ADR-0105 (b)). Then the operator sets `RECIPE_PGDATA_VOLUME` to the new name.
- Before `up`, the operator runs `pg_controldata` on the new volume in a `recipe-pgtools` container with `--network none` and a read-only mount.
- The state must be `shut down`. The system identifier must equal the field `system_identifier` of the line `restore volume completed`. Else the operator stops, deletes no volume, and runs the switch back at once (ADR-0103 (f)).
- Then the operator runs `docker compose up -d --no-deps db`. `docker inspect` of `db` then shows the new volume. After the start of `app` and `backup`, `docker inspect` of each container shows the new volume (ADR-0103 (f)).
- A switch back uses the same steps with the old name. It needs no state of the volume that it leaves and never starts `db` on that volume. Its system identifier must equal the identifier that the first switch wrote into the change log (ADR-0103 (f), (g)).
- Before `db` starts, a switch back sets the tag of the volume that it returns to. The operator reads that tag from the change log (ADR-0105 (d)). When that tag has the tag check, that step also runs the exit of 7.10 step 6. The switch back creates no `backup` again, because its last step creates `backup` (ADR-0174 (aj)).
- After `db` starts, a switch back starts `walarchive` before `app`. After the move of the old segments, the new WAL line of 7.7 starts first (ADR-0103 (g)). Then the operator starts `app`, then `proxy` and `backup`. After a failed upgrade, the switch back starts only `backup` at its end, by the rule of 7.10 step 6. `app` and `proxy` stay stopped.
- After a failed upgrade, the check after the start inspects only `backup`. It checks the WAL stream in `db` and does not wait for the alert `replication`. The job `alerts` runs in `app`, and `app` stays stopped (ADR-0174 (aj)).
- The change log also holds the timeline of each volume that a switch leaves. A switch back compares the system identifier and the timeline (ADR-0106 (l)).
- A switch after a recovery from the WAL archive needs no state of the old volume and never starts `db` on it (ADR-0106 (j)).
- It compares the identifier and the timeline of the new volume with the line `pitr volume completed`. It refuses a drill volume.
- A change log entry from before ADR-0106 holds no timeline. A switch back to that volume compares the identifier only (ADR-0106 (l)).
- When the identifier check of a switch back fails, the operator starts no `db` and deletes no volume. The site stays down until the operator finds the cause. The switch back loses each write after the switch. After a major upgrade, it runs in the directory `deploy/` of the old release and needs the old images (ADR-0105 (e)).

Resource limits per container are the keys `container.*` of 7.11 (ADR-0070 (f) to (m), ADR-0081):

- Each service gets `mem_limit` equal to `memswap_limit`, so the limit is hard and has no swap. Each service gets `cpus`.
- `app` has `container.app_memory` and `container.app_cpus`. `db` has `container.db_memory` and `container.db_cpus`.
- `backup` and the temporary containers of `pitr-check`, `restore-volume`, and `pitr-volume` have `container.backup_memory`. `proxy` and `walarchive` have `container.small_memory`. `migrate` and `backup-premigrate` have `container.oneshot_memory`.
- `proxy`, `backup`, `walarchive`, `migrate`, and `backup-premigrate` have `container.small_cpus`. The temporary containers of `pitr-check`, `restore-volume`, and `pitr-volume` also have `container.small_cpus` (ADR-0081 (a), ADR-0103 (h), ADR-0106 (e)).
- `app` runs `runtime.worker_threads` Tokio workers, so a long render does not stop `/healthz` on one CPU (ADR-0061 (h)).
- ADR-0070 (m) gives the minimum host and the versions of Docker Engine and Compose.

The Argon2 semaphore keeps hashing memory at 4 × 19 MiB, which is 15 % of the `app` limit.

The permits of `http.value_body_permits` limit the buffered value bodies to four at one time (ADR-0211 (p)). ADR-0222 (e) defines the run statistic of a round.

CI run 45748785867 at commit bcb3824 measured two rounds on the musl leg. Sizes are in bytes:

| Round | Peak | Body length | Run statistic | 3 × body length |
|---|---|---|---|---|
| 1 | 352993280 | 16743514 | 80529408 | 50230542 |
| 2 | 268808192 | 3033541 | 59540480 | 9100623 |

The run statistic is above 3 × the body length in both rounds. It is about 1.6 times that value in round 1 and about 6.5 times in round 2. The run statistic also holds the parse and the save of the 4 096 `LDT` texts. That cost is mostly constant, so a small body gives a large ratio.

The job `load` checks the ceiling on round 2 of the musl leg and reports round 1 only (ADR-0222). The same run measured the report leg `cc-debian13` as follows. Round 1 had a peak of 400224256 bytes and a run statistic of 98621440 bytes. Round 2 had a peak of 293281792 bytes and a run statistic of 71759872 bytes.

The memory frame of the value routes and of the grid answers is the `memory.peak` reading of each round of the value leg. The job compares that reading with `soak.memory_ceiling`, which is 402653184 bytes (ADR-0225 (l)). The `dhat` pins of ADR-0223 bound one answer each. No sum of these pins stands against the ceiling.

Three dispatch runs measured the peak of both rounds on both legs. A margin is `soak.memory_ceiling` minus the peak. Sizes are in bytes:

| Run | Leg | Round 1 peak | Margin to the ceiling | Round 2 peak | Margin to the ceiling |
|---|---|---|---|---|---|
| 45748785867 | musl | 352993280 | 49659904 | 268808192 | 133844992 |
| 45748785867 | cc-debian13 | 400224256 | 2428928 | 293281792 | 109371392 |
| 45776554175 | musl | 365916160 | 36737024 | 269119488 | 133533696 |
| 45776554175 | cc-debian13 | 338546688 | 64106496 | 275632128 | 127021056 |
| 45805398657 | musl | 372977664 | 29675520 | 259321856 | 143331328 |
| 45805398657 | cc-debian13 | 388915200 | 13737984 | 279339008 | 123314176 |

The first two rows repeat the peaks of run 45748785867 from the table above. The largest round 2 peak is 269119488 bytes on musl and 293281792 bytes on `cc-debian13`.

Two other builds had a smaller round 1 margin than these runs:

- The highest round 1 reading on musl in all runs is 382672896 bytes. It comes from run 45768560058, a build that copies only the bodies below 16711680 bytes. Its margin is 19980288 bytes.
- The highest round 1 reading on `cc-debian13` in all runs is 402501632 bytes. It comes from run 45574974451 on the branch `diag/musl-round2`. Its margin is 151552 bytes.

Run 45805398657 records `overlap_margin` for each round. In round 1, the margin is 44334744 bytes on musl and 4538008 bytes on `cc-debian13`. In round 2, it is 588012 bytes on musl and 690412 bytes on `cc-debian13`.

No run measures parallel `GET` pages of a large grid. The frame therefore holds no reading for that load.

Disk space policy (Assumption A24):

- The job `disk_check` in `app` measures the free space of the `pgdata` volume with `statvfs` on its read-only mount every `health.disk_check_interval`. Its first run is in step 6 of the start, before the listeners open, so no command writes before the mode is set (ADR-0061).
- Warning threshold: `disk.warn_percent` free. The application writes a `WARN` event every `disk.warn_log_interval`, and the job `alerts` raises the condition.
- Hard threshold: `disk.readonly_percent` free. The application enters read-only mode. `Login`, `Logout`, every query, every export, `ExportPlcConnection`, the status report `ReportMachineState`, and the command `ReportLoadResult` continue (ADR-0227). Every other command returns `503 E-WEB-006`. The only audit actions in read-only mode are `UserLoggedIn`, `UserLoggedOut`, `VersionExported`, `PlcConnectionExported`, `RecipeLoadSucceeded`, and `RecipeLoadFailed` (ADR-0227). The `SettingChanged` entries of the startup comparison of 7.12 also stay (ADR-0061 (e)).
- In read-only mode `ReportMachineState` writes its link state and its lease with no audit entry. `ReportLoadResult` writes its `RecipeLoadSucceeded` or `RecipeLoadFailed` entry (ADR-0227).
- The gate layer of `recipe-web` refuses `ClaimLoadRequest` with `503 E-WEB-006` before the Basic check. A load therefore does not start in read-only mode (ADR-0227).
- The refused claim runs no hash, changes no `load_request` row, and writes no audit entry. Its answer is the JSON error body of `api.md` 10.
- `RequestRecipeLoad`, `CancelRecipeLoad`, and `ReleaseRecipeLoad` return `503 E-WEB-006` and write nothing (ADR-0227).
- In read-only mode `Login` keeps T1, which inserts the `login_attempt` row. A failed or throttled login also writes its `security_event` row, with the aggregation of `data-model.md` 3.8. The login throttle therefore works in read-only mode (`data-model.md` 6).
- Other writes to `session` and `security_event` continue, and so do the supervised jobs. These writes, the `Login` writes, and the writes of the status reports and the load results are small (ADR-0227). The margin of `disk.readonly_percent` is reserved for them. The UI shows the read-only banner. `design-system.md` 10.1 gives its place and its pages (ADR-0071).
- A failed measurement of `pgdata` (`DiskFault::Unreadable`) also turns the read-only mode on. This rule also holds for the first run in step 6 of the start, and the start continues (ADR-0073 (d)).
- One measurement waits at most `health.disk_check_interval`. A measurement that reaches this limit gives `DiskFault::Unreadable` and turns the read-only mode on, like any failed measurement (ADR-0133 (a), (b)).
- A call that reaches the limit marks its path as stalled. While that call still runs, a new measurement of the path gives `DiskFault::Unreadable` at once and starts no second blocking call (ADR-0133 (c)).
- Calls that have not reached the limit run side by side. The call that ends clears the mark of its path, so a call that ends at the limit leaves no mark (ADR-0133 (d), (e)).
- A path holds at most one stalled call for each pair of a job and an adapter that reads it. `pgdata` holds at most two, one of `disk_check` and one of `alerts`. All paths together hold at most seven blocked threads (ADR-0161).
- After a failed measurement the job writes one `WARN` line of the fault at most every `disk.warn_log_interval`.
- On a system without `statvfs` (`DiskFault::Unsupported`) the job writes one `WARN` line per process and does not change the mode. Only a development system on Windows has no `statvfs` (ADR-0073 (e)).
- The application leaves read-only mode without a restart when free space rises above `disk.resume_percent`. Only a measurement that succeeds can end the mode (ADR-0073 (d)).
- PostgreSQL itself stops at 0 % free. The hard threshold exists so that the application stops first.

### 7.9 Clock, logs, and alerts

- All containers use the host clock. The host runs NTP. A clock skew above `clock.skew_warn` between `app` and `db` produces a `WARN` event. The job `clock_check` compares the clocks with `SELECT now()` at startup and every `clock.check_interval`.
- Log rotation is the Docker driver from section 3.5.
- The supervised job `alerts` in `app` produces the alerts. Section 3.7 lists the conditions.
- The job `audit_chain_check` records `audit.last_check_seq` and `audit.last_check_at` in `app_setting` after each completed check (`data-model.md` 4.9). The job `alerts` raises an alert when `audit.last_check_at` is older than `audit.max_check_age` (3.7). The margin above the nightly interval prevents a false alert after a slow check.
- `data-model.md` 4.9 gives the catch-up check after a start, with `audit.catchup_age` and `audit.catchup_delay` (ADR-0060 (v), (w)).
- 3.7 gives the start grace of a new installation.

### 7.10 Upgrade procedure

Before step 1, check that the key file of the secret `backup_manifest_key` exists and is not empty (7.1, 7.7). A failed check stops the upgrade. Never replace an existing file, because a new key makes a restore refuse each set of the old key (ADR-0174 (x)). Only the upgrade from a release before 0.8.0 creates the file (ADR-0238 (m)).

1. Read the release notes. Note whether the migration follows the expand pattern. Note the new release tag. Only command 1 of the `_premigrate` restore in step 6 uses it, as `<new tag>` (ADR-0174 (aj)).
2. Load the new image files with `docker load`. Compare the SHA-256 of each file before the load and the image ID after it (ADR-0064 (j), (k)). Do not stop the running stack yet.
   - Install the files of the new release into a new directory `deploy/`. Copy `.env` of the running release into it, and keep the old directory (ADR-0105 (e), (i)).
   - Run every later command in the new directory. The `compose.yaml` of 0.1.0 ignores `RECIPE_PGDATA_VOLUME`, so the name check needs the new files.
   - `deploy/.env` must hold `RECIPE_PGDATA_VOLUME` before the first Compose command. The first upgrade to a release with ADR-0103 sets this value (ADR-0105 (j)).
   - The name check refuses the upgrade in three cases (ADR-0105 (j)):
     1. `docker compose config` shows no `external: true` for the volume `pgdata`.
     2. The name of `pgdata` in `docker compose config` differs from `RECIPE_PGDATA_VOLUME` in `deploy/.env`.
     3. That name differs from the volume of `/var/lib/postgresql/data` in `docker inspect` of the running `db` container.
   - After a refusal, run no Compose command that starts or replaces a container.
   - The first release with the guard of 7.7 then needs one step. The step runs only when `/wal/.system-identifier` is missing. It runs before command 1 of step 3 replaces `db` (ADR-0104 (a)).
   - Read the system identifier in `db`. Pipe it into a new container of the previous image: `docker compose run --rm --no-deps -T --entrypoint sh walarchive`. Never use `docker compose exec` into the old `walarchive` (ADR-0104 (b)).
   - That container compares the value with the system identifier in the page header of the newest complete segment in `/wal`. Without a complete segment, it reads the newest `.partial` file (ADR-0105 (h)).
   - A difference stops the step, and the step writes no file. Else the container writes `/wal/.system-identifier`. The release notes name this step (ADR-0105 (n)).
   - Without a complete segment and without a `.partial` file, the step writes no file. Then run `SELECT pg_switch_wal()` in `db`, wait for a complete segment, and run the step again (ADR-0104 (d)).
   - Then set `RECIPE_VERSION` in `deploy/.env` to the new release tag. The step therefore runs with the previous tag.
   - The edit that sets the new tag also deletes `COMPOSE_FILE` from `deploy/.env`. Then run `unset COMPOSE_FILE`. The copied `.env` can hold `COMPOSE_FILE` from a rollback (ADR-0174 (aj)).
   - The runbook section "Leave the file compose.previous.yaml" of `docs/ops/runbook.md` gives the commands of this exit.
   - This step does not create `backup` again. Command 1 of step 5 gives `backup` the new image and the key.
   - A new container in this step breaks the rule to keep the running stack. Its weekly `restore-test` checks the newest set, which has no tag, and can give a false alert `restore_test` (ADR-0174 (aj)).
3. The old image checks the newest set in a new container: `RECIPE_VERSION=<previous tag> docker compose run --rm --no-deps backup restore-test` (ADR-0105 (g)). Then five commands run in this order (ADR-0097 (h), (h4)):
   1. `docker compose up -d backup-premigrate`. It writes the rollback set `_premigrate`. Wait for exit code 0. In the first release with the mount of ADR-0103 (l), this command replaces `db` once on the same volume. `app` loses its connections for the start time of `db` (ADR-0105 (k)).
   2. `docker compose up -d --no-deps migrate`. Without `--no-deps`, Compose runs `backup-premigrate` a second time, and that dump fails in the same UTC minute (ADR-0082). Wait for exit code 0 of `migrate`.
   3. On failure of command 1 or 2, stop here. Set the previous tag in `deploy/.env`. When the probe finds no tag check, also set `COMPOSE_FILE` there. Then, for the same probe result, run `docker compose up -d --no-deps --force-recreate backup` (ADR-0174 (aj)). The old `app` keeps running on the old schema when the migration follows the expand pattern. A release with two or more migration files can fail after the first file, so use a forward correction or the `_premigrate` restore (ADR-0083). That restore uses the rollback bullet of step 6 with its command 1.
   4. The guard step: the superuser replaces `audit_guard.audit_objects_dropped()` with `CREATE OR REPLACE FUNCTION` of the new `01-roles.sh`. This step is the only place that replaces the function on an older volume.
   5. A query computes the SHA-256 of `pg_get_functiondef` of the function, with `search_path = pg_catalog`. It must equal field 4 of the line `FUNCTION|audit_guard audit_objects_dropped()` of the new `deploy/pgtools/restore-code.expected`. No `backup-now` runs before the hash matches. The release notes name commands 4 and 5 as a "manual superuser step".
   - A probe decides the overlay. The previous image has the tag check when it holds `/etc/pgtools/manifest-tag.pl`. When the probe finds no tag check, each Compose command of this step that runs `backup`, `backup-premigrate`, or `restore-volume` with the previous image adds `deploy/compose.previous.yaml` (ADR-0174 (aa)).
   - Without the edit of command 3, no Compose command creates `backup` in a failed upgrade. The running previous container keeps its weekly `restore-test`, and the signed `_premigrate` set of command 1 can be the newest set. The recreate of command 3 ends that test (ADR-0174 (aj)).
   - A failure of command 4 or 5 leaves the new schema and the old guard. The operator runs commands 4 and 5 again (`docs/ops/runbook.md`, section "Upgrade").
4. `docker compose up -d --no-deps app`. Docker replaces the container. Compose starts no one-shot service again, because step 3 ran them (ADR-0082 (a)). Downtime is the graceful shutdown window plus startup, under 60 s.
5. Check `/readyz` on the internal listener, log in, open one recipe, export one version and check its hash. Then run these four commands while the new `app` serves (ADR-0083 (b), ADR-0151 (m)):
   1. `docker compose up -d --no-deps backup walarchive`. Both services get the new `recipe-pgtools` image.
   2. `docker compose exec backup backup-now`. The new `_now` set holds the new schema.
   3. `docker compose exec backup restore-test`. Check that the test passes and names the `_now` set.
   4. `docker compose exec walarchive basebackup-once`. Check that the run writes `passed` to `/wal/base-backup.result`.
   - If the test names a `_premigrate` set of the same UTC minute, run commands 2 and 3 again in a later minute.
   - In the first release with the guard of 7.7, the new `walarchive` of command 1 needs the file of step 2. Without the file, it refuses to start (ADR-0104 (a)).
   - In the first upgrade to a release with ADR-0151, the alerts `restore_test` and `base_backup` can be active. This holds from step 4 until step 5 ends (ADR-0151 (n)).
6. Rollback: `RECIPE_VERSION=<previous tag> docker compose up -d --no-deps app`. Without `--no-deps`, the previous `migrate` runs against the newer schema and fails, and `app` does not start (ADR-0082 (b)). `deploy/.env` keeps the new tag, because the schema can be newer than the previous release (ADR-0083 (c)). A release without a migration leaves the schema equal (ADR-0238 (f)).
   - If the migration did not follow the expand pattern, restore the `_premigrate` dump into a new volume. Use the order of 7.7, "Restore into production" (ADR-0103 (b), (q)). When the probe finds no tag check, the previous image does not check the tag of that set. Three commands run first, in this order (ADR-0174 (aj)):
      1. In the new `deploy/`, run `env -u COMPOSE_FILE RECIPE_VERSION=<new tag> docker compose -f compose.yaml run --rm restore-volume --check-only <stamp>`.
      2. Only on exit code 0, set the previous tag in `deploy/.env`. When the probe finds no tag check, also set `COMPOSE_FILE` there.
      3. Run `restore-volume <stamp>` with the previous image, in the order of 7.7.
   - Command 1 runs in two states of `deploy/.env`. In the plain rollback, `deploy/.env` still holds the new tag.
   - After command 3 of step 3, `deploy/.env` holds the previous tag, and command 2 is already done.
   - The option `-f compose.yaml` and `env -u COMPOSE_FILE` ignore each `COMPOSE_FILE`. The variable `RECIPE_VERSION` selects the new image in both states.
   - Without these parts, the second state runs the check with the previous image. An image without the tag check stops with `usage: restore-volume <stamp>` (the usage check of `restore-volume`).
   - The order of the commands matters. The new image with `deploy/compose.previous.yaml` has no key, so its check stops. An image without the tag check has no mode `--check-only`.
   - Delete the container of `backup` with `docker compose rm -s -f backup` before command 1 (ADR-0176). Only after a pass of command 1, delete the container of `app` with `docker compose rm -s -f app`. Both steps come before `restore-volume <stamp>` (7.7). This order applies to both states of `deploy/.env`.
   - A weekly `restore-test` of a running `backup` can hold the lock that `take_lock` of `restore-volume` takes. Command 1 then stops with a fault that the set does not cause. A failed check leaves the running `app` unchanged.
   - `app` has `restart: always` in `compose.yaml`. A stopped container starts again after a reboot or a restart of Docker.
   - Its writes then make the lost period of the rollback longer, and no message shows them. That reason applies to the plain rollback too. There, the later `docker compose up -d --no-deps app` creates the container again.
   - A failed check stops the rollback. The bullets below give the next step of each state of `deploy/.env`.
   - In the plain rollback, a failed check or a failed `restore-volume` before the switch sets the new name needs this step. Set the new tag in `deploy/.env` again, delete `COMPOSE_FILE` from `deploy/.env`, and run `unset COMPOSE_FILE`. Then start `app` and `backup`. Create `backup` with `docker compose up -d --no-deps --force-recreate backup`. The old volume holds the newer schema (ADR-0105 (c), ADR-0174 (aj)).
   - This bullet and its exit apply only to the plain rollback. The runbook section "Leave the file compose.previous.yaml" gives the commands of the exit.
   - After the switch and the role passwords, `walarchive` starts with the previous tag of `deploy/.env`, and the new WAL line of 7.7 runs. Both happen before `app` starts (ADR-0103 (q), (s)).
   - Then the operator truncates `session` and `login_attempt`, re-applies the user changes, and records the values of ADR-0100 (c). Then run `docker compose up -d --no-deps app`, then `docker compose up -d --no-deps proxy backup` (ADR-0083 (d), ADR-0103 (b), (q)). `backup` and `walarchive` then run the image of the schema (7.7).
   - After a failed upgrade, a failed check or a failed `restore-volume <stamp>` keeps the previous tag in `deploy/.env`. It keeps `COMPOSE_FILE` there only when the probe finds no tag check (ADR-0238 (q)). No step then starts a container of the new image.
   - In both cases, start only `backup` again with `docker compose up -d --no-deps backup`. After a failed check, `app` keeps running. After a failed `restore-volume <stamp>`, `app` stays stopped.
   - After a failed `restore-volume <stamp>`, first run `docker compose rm -s -f app` again. It changes nothing after the delete above. The runbook section of that state then needs no earlier step.
   - The reason: a stopped container of the previous `app` starts again after a reboot, on the schema of the failed `migrate`.
   - After a failed check, `app` keeps running, so that state needs no change. The switch back needs no `rm`, because its step 1 deletes the containers (7.8).
   - `app` stays stopped until a forward correction of ADR-0083, a new restore, or a restore with `pitr-volume` (ADR-0106).
   - While `app` stays stopped, no job `alerts` runs. The operator runs two checks once a day, after `backup.time` plus `backup.max_age_alert` minus 24 h (7.11). With the values of 7.11, this time is 04:00 UTC.
      1. The stream check: a query of `pg_stat_replication` in `db` shows one row with the state `streaming` and a `flush_lsn`.
      2. The dump check: a complete daily set has a stamp with the current UTC day (ADR-0066 (e)).
   - The dump check lists `recipe_<day>_[0-9][0-9][0-9][0-9].dump.sha256` in `/backups`. The four digits follow ADR-0074 (c), so a foreign name such as `recipe_<day>_abcd.dump.sha256` does not count.
   - The dump check sets `LC_ALL=C` for the match, as ADR-0074 (c) requires. The runbook uses `docker compose exec -T -e LC_ALL=C backup` for this.
   - The check reads the stamp and not the age. `backup-health` takes the age from the modification time of the manifest (`stat -c %Y` in `backup-health`). An age check therefore hides a failed dump until 04:00 UTC plus the dump time.
   - The check time has one reason. An earlier check can run before the end of the dump of the day and give a false fault.
   - At the later start of `app`, wait until the alert `replication` is inactive (3.7).
   - The operator starts `app` earlier only after the operator checks that the schema of the old volume works with the previous image. An example is a migration of the expand pattern (step 3).
   - The owner chose this rule for three reasons (ADR-0174 (aj)):
      1. The old volume holds the schema of the failed `migrate`, and ADR-0083 warns of a schema that matches no image.
      2. Each write after a restart of `app` makes the lost period longer.
      3. The project gives data safety priority over availability.
   - The runbook section "Failed rollback restore after a failed upgrade" gives the commands of this state.
   - The exit of `deploy/compose.previous.yaml` has three places. They are step 2, the bullet above for the plain rollback, and the step of the switch back that sets the tag (7.8).
   - The exit writes the tag of its place. At step 2 and at that bullet, it writes the new release tag. At the switch back, it always writes the tag of the old volume.
   - After the plain rollback, the tag of the old volume is the new release tag. Only after a failed upgrade is it the previous tag.
   - After each exit, `docker compose --profile restore config` must show `backup_manifest_key` on `backup`, `backup-premigrate`, and `restore-volume`.
7. Concurrent index on an audit object (`data-model.md` 5.1). The operator connects as `recipe_migrator` and runs these statements in one `psql` session: `GRANT CREATE ON SCHEMA public TO audit_owner`, `SET ROLE audit_owner`, `CREATE INDEX CONCURRENTLY`, `RESET ROLE`, `REVOKE CREATE ON SCHEMA public FROM audit_owner`. The next migration records the index with `CREATE INDEX IF NOT EXISTS`. That migration needs an entry in the list `EXEMPT` of `deploy/ci/migration_rewrite.py` with the ADR that adds the index (ADR-0136).
8. Major PostgreSQL upgrade (at least twice in 10 years): follow `docs/ops/runbook.md` section "Major upgrade". It uses `pg_dumpall --globals-only` plus `pg_dump -Fc` and a restore test of that set. Then `restore-volume` of the new release fills a new `db` volume with the same `initdb` arguments. The switch of 7.8 follows (ADR-0103 (b), (p)). The rollback after the switch is a switch back to the old volume. There is no `pg_upgrade` (ADR-0020).
   - Each start of `db` on the old volume runs in the directory `deploy/` of the old release. That directory holds the `compose.yaml` of the old major version (ADR-0105 (e), (f)).

### 7.11 Settings

This table is the single source for every numeric setting. A key of the first column is a configuration key only when ADR-0062 or ADR-0031 lists it. Every other value of this table that `serve` uses is a code default (ADR-0062 (a), (f)). Other documents link here. A value repeated elsewhere must equal this table.

| Key | Value | Used by |
|---|---|---|
| `session.idle_timeout` | 30 min | 7.12, api.md 7.2 |
| `session.absolute_timeout` | 12 h | 7.12, api.md 7.2, data-model.md 3.6 |
| `session.cleanup_interval` | 10 min | 2.4, api.md 7.2, data-model.md 3.6 |
| `session.cookie_name` | `__Host-recipe_session`, Secure, HttpOnly, SameSite=Strict, Path=/. With `session.secure=false`: `recipe_session` without Secure (ADR-0171) | api.md 7.1 |
| `session.token_bits` | 128. The database stores SHA-256 of the token | api.md 7.1 |
| `session.secure` | `true`. `false` refuses to start without the `dev` feature. In a `dev` build, no cookie has Secure with `false` (ADR-0171). Then an `Origin` of `http://` and the `Host` header also passes (ADR-0220) | 7.12, api.md 7.1, api.md 7.3, api.md 8 |
| `login.delay_after_failures` | 3 failures per (login, client_ip) in 15 min | api.md 7.4, data-model.md 6 |
| `login.delay_formula` | `2^(n-3)` s, cap 60 s | api.md 7.4, data-model.md 6 |
| `login.ip_budget` | 100 failures per client_ip in 15 min, then 429 | api.md 7.4, data-model.md 6 |
| `login.attempt_retention` | 24 h | data-model.md 3.7 |
| `login.attempt_cleanup_interval` | 10 min | 2.4, data-model.md 3.7 |
| `login_attempt.purge_batch` | 5 000 rows per statement of the job `cleanup` | 2.4, data-model.md 3.7, data-model.md 6 |
| `argon2.m_cost` / `t_cost` / `p_cost` | 19 MiB / 2 / 1 | api.md 7.4 |
| `argon2.permits` / `argon2.acquire_timeout` | 4 / 2 s. `export.basic_permits` and `adapter.basic_permits` take at most 1 permit each. The UI logins therefore keep 2 permits (ADR-0227 (i)) | 7.4, 7.5, api.md 7.4, data-model.md 6 |
| `identity.detached_tasks` | 8, two times `argon2.permits`. The count of open detached tasks of `Login`, `ChangeOwnPassword`, `UnlockLogin`, and the Basic check. A slot wait uses `argon2.acquire_timeout` (ADR-0172 (u) to (w)) | 1.1, 2.4, 7.3, domain-model.md 5 |
| `password.min` / `password.max` | 12 / 128 characters, breached-password list | api.md 7.4 |
| `security.login_hmac_key_file` | `/run/secrets/login_hmac_key`. 32 bytes. HMAC-SHA256 key of `security_event.login_hmac` | 7.1, 7.12, data-model.md 3.8 |
| `security.csrf_signing_key_file` | `/run/secrets/csrf_signing_key`. 32 bytes. Signing key of the pre-session CSRF cookie | 7.1, 7.12, api.md 7.3 |
| `security.plc_credential_key_file` | `/run/secrets/plc_credential_key`. 32 bytes. AES-256-GCM key of the PLC password of the connection settings. The server does not start without a key of 32 bytes (ADR-0154). `app_setting` records the path (ADR-0155) | 1.1, 7.4, 7.12 |
| `security.key_rotation_overlap` | 24 h. The old and the new key are both accepted | 7.1 |
| `secrets.replicator_password_file` | `/run/secrets/replicator_password`. Password of `recipe_replicator`, read by the initdb script and by `walarchive` | 7.1, 7.7, data-model.md 5.1 |
| `secrets.migrator_password_file` | `/run/secrets/migrator_password`. Password of `recipe_migrator`, read by the initdb script and by `recipe-server migrate` (ADR-0031) | 5, 7.1, data-model.md 5.1 |
| `secrets.app_password_file` | `/run/secrets/app_password`. Password of `recipe_app`, read by the initdb script and by `recipe-server serve` (ADR-0031, ADR-0062) | 7.1, 7.12, data-model.md 5.1 |
| `secrets.backup_password_file` | `/run/secrets/backup_password`. Password of `recipe_backup`, read by the initdb script (ADR-0031) | 7.1, 7.7, data-model.md 5.1 |
| `secrets.postgres_password_file` | `/run/secrets/postgres_password`. Password of the superuser. Read by the image of `db` only (ADR-0069) | 7.1 |
| `secrets.backup_manifest_key_file` | `/run/secrets/backup_manifest_key`. The HMAC key file of the backup manifest, read by `backup-once`, `backup-entry`, `restore-test`, and `restore-volume` (ADR-0174 (m)) | 7.1, 7.7 |
| `i18n.lang_cookie_max_age` | 365 days. Cookie `recipe_lang` | api.md 8 |
| `approval.separation_of_duties` | `true` | 7.12, api.md 3.2, ADR-0022 (A34) |
| `http.request_timeout` | 30 s | 7.3, 7.4 |
| `htmx.request_timeout` | 45 s. The `timeout` of the HTMX configuration. The check `http.request_timeout < htmx.request_timeout` holds, so the answer `503 E-WEB-009` arrives first (ADR-0158 (j)) | api.md 9 |
| `http.body_read_timeout` | 10 s | 7.1, 7.4 |
| `http.accept_error_pause` | 1 s. The pause of the accept loop after a fault of `accept` that is not a connection fault, for example too many open files. A code default (ADR-0085) | ADR-0058 (a) |
| `http.body_limit.form` | 256 KiB | api.md 7.6 |
| `http.body_limit.value` | 16 MiB | api.md 7.6, ADR-0039 |
| `http.body_limit.translation` | 64 KiB | api.md 7.6 |
| `http.body_limit.adapter` | 64 KiB. The body limit of each route under `/adapter/v1/`. The form limit does not apply to these routes (ADR-0227 (l)) | 4.2, api.md 7.6, api.md 10 |
| `http.value_body_permits` | 4 requests on the four value routes that wait for, read, or hold a body at the same time (ADR-0211) | 7.4, 7.8, api.md 7.6 |
| `http.trusted_proxies` | CIDR list, default `172.28.0.2/32`, the address of `proxy` (ADR-0065 (j)) | 7.1, 7.12, api.md 7.1 |
| `http.public_port` / `http.internal_port` | 8080 / 9000. Configuration keys, recorded in `app_setting` (ADR-0062 (e)) | 7.1, 7.2, 7.12 |
| `proxy.upstream_keepalive` | 5 s. The idle time of an upstream connection of Caddy, below `http.body_read_timeout` (ADR-0065 (i)) | 7.1 |
| `http.retry_after` | 5 s. The `Retry-After` header of a 503 response | api.md 5.1 |
| `http.hsts_max_age` | 31536000 s (365 days), with `includeSubDomains` | api.md 7.1, api.md 9 |
| `static.cache_max_age` | 1 day. `Cache-Control: public, max-age` of `GET /static/*` | api.md 2.1, api.md 9 |
| `http.user_agent_max` | 256 characters | 3.2, data-model.md 1.3, data-model.md 3.8 |
| `log.session_ref_length` | 16 hex characters of the session id hash | 3.2, data-model.md 1.3, data-model.md 3.15 |
| `db.statement_timeout` | 10 s | 7.4 |
| `db.lock_timeout` | 2 s | 7.4 |
| `db.idle_in_transaction_timeout` | 15 s | 7.4 |
| `db.pool_acquire_timeout` | 5 s | 7.4 |
| `db.pool_size` / `db.health_pool_size` | 10 / 2 | 7.5 |
| `db.pool_idle_timeout` / `db.pool_max_lifetime` | 10 min / 30 min | 7.4 |
| `db.pool_wait_warn` | 1 s | 7.5 |
| `db.max_connections` | 50 (PostgreSQL `max_connections`) | 7.5 |
| `db.host` / `db.port` / `db.name` | `db` / 5432 / `recipe`. The Compose service and the database of `data-model.md` 5.1 (ADR-0031) | 5, 7.1, 7.12 |
| `db.migrator_user` | `recipe_migrator`. The role of `recipe-server migrate` (ADR-0031) | 5, data-model.md 5.1 |
| `db.app_user` | `recipe_app`. The role of `recipe-server create-admin` and of the application (ADR-0035) | 7.1, 7.12, data-model.md 5.1 |
| `db.stop_grace_period` / `db.shm_size` | 60 s / 256 MiB. `stop_grace_period` and `shm_size` of the service `db` (ADR-0070 (k)) | 7.1 |
| `db.slow_query` | 1 s (PostgreSQL `log_min_duration_statement = 1000`) | 3.3, 7.6 |
| `timeout.export` | 10 s | 7.4 |
| `timeout.validation` | 10 s | 4.4, 7.4 |
| `migrate.lock_timeout` / `migrate.retries` / `migrate.retry_pause` | 2 s / 10 / 5 s | 5, data-model.md 8 |
| `migrate.connect_timeout` | 10 s. The connect timeout of `recipe-server migrate` (ADR-0069 (d)) | 5 |
| `text.name_max` | 200 | 4.3, data-model.md 1.3 |
| `text.description_max` / `text.change_note_max` | 4 000 / 4 000 | 4.3, data-model.md 1.3 |
| `text.unit_name_max` / `text.tag_max` | 200 / 64 | 4.3 |
| `json.max_depth` | 32 | 4.4 |
| `type.max_dimensions` | 3 (A38) | 4.3, 4.4, domain-model.md 2.1, data-model.md 3.3 |
| `type.max_members` | 1024 | domain-model.md 2.1, data-model.md 3.4 |
| `type.s7_max_nesting` | 8. The nesting levels of a type on `S7_300`, `S7_1200`, and `S7_1500`, with the Siemens count (ADR-0179) | 4.3, 4.4, domain-model.md 2.1 |
| `budget.leaves_per_parameter` | 16 384 | 4.4 (A26) |
| `budget.leaves_per_version` | 262 144 | 4.4 (A26) |
| `budget.limit_rows_per_version` | 32 768 | 4.4 (A26) |
| `budget.parameters_per_version` | 4 000 | 4.4 (A26) |
| `budget.value_bytes` | 1 MiB per parameter value | data-model.md 3.12 |
| `budget.leaf_path_bytes` | 128 bytes | 4.4, domain-model.md 2.1 |
| `parameter.ordinal_max` | 100 000 | data-model.md 3.12, domain-model.md 2.2 |
| `setting.value_max` | 1 000 characters | data-model.md 3.17 |
| `page.parameters` | 100 rows | api.md 2.6 |
| `page.users` | 100 rows of `ListUsers` (ADR-0035) | api.md 2.8 |
| `page.machines` | 100 rows of `ListMachines` (ADR-0037) | api.md 2.2 |
| `page.type_usage` | 100 rows of `GetTypeUsage` (ADR-0037) | api.md 2.3 |
| `page.recipes` | 100 rows of `ListRecipes` and `ListDeletedRecipes` (ADR-0043) | api.md 2.4 |
| `page.versions` | 100 rows of the version list of `GetRecipe` and `ListVersions` (ADR-0043) | api.md 2.4, api.md 2.5 |
| `page.diff` | 50 parameters of one page of `DiffVersions` and `GetApprovalPreview`, over all its sections (ADR-0050) | api.md 2.5 |
| `diff.leaf_rows` | 1 000 rows of one parameter in one section of a diff (ADR-0050) | api.md 2.5 |
| `diff.permits` | 2 diffs that run at the same time in `spawn_blocking` (ADR-0050) | 7.4 |
| `export.permits` | 2 exports that run the read, the rebuild, the hash compare, and the writer at the same time (ADR-0056). The check of the version page of an `Approved` version takes a permit of the same gate (ADR-0122). The pre-check of `RequestRecipeLoad` takes a permit of the same gate (ADR-0227 (cg)) | 7.4 |
| `export.basic_permits` | 1. The Basic checks that wait for or hold an Argon2 permit at the same time. The UI logins keep the other 2 of `argon2.permits` (ADR-0109 (n)). `adapter.basic_permits` is the second Basic gate and takes 1 more permit (ADR-0227 (i)) | 7.4, api.md 7.7 |
| `export.basic_header_max` | 1 024 bytes. The longest `Authorization` header of a Basic route. The parser checks it before it decodes (ADR-0109 (ma)) | api.md 7.7 |
| `adapter.basic_permits` | 1. The Basic checks of the routes under `/adapter/v1/` that wait for or hold an Argon2 permit at the same time (ADR-0227 (i)) | api.md 7.7, api.md 10 |
| `machine_link.report_interval` | 10 s. The interval of the status reports that `api.md` 10 asks of the adapter. The editor does not enforce it (ADR-0227 (bn)) | api.md 10 |
| `machine_link.stale_after` | 30 s. This is three times `machine_link.report_interval`. A link state row of this age or older is stale (ADR-0227 (x)) | api.md 10, data-model.md 3.19 |
| `machine_link.claim_timeout` | 60 s. The time from a load request to its `claim_deadline` (ADR-0227 (af)) | api.md 10, data-model.md 3.20 |
| `machine_link.result_timeout` | 120 s. The time from a claim to its `result_deadline`, and the lease of each status report of the claimant (ADR-0227 (af), (ag)) | api.md 10, data-model.md 3.20 |
| `machine_link.report_max_machines` | 32. The largest number of entries of one status report, each machine code once (ADR-0227 (r)) | api.md 10 |
| `ui.link_poll_interval` | 5 s. The interval of the passive poll of the status part of the link panel. A template test compares it with the `hx-trigger` value (ADR-0227 (bf)) | api.md 7.2, api.md 9 |
| `page.audit` | 100 rows of `ListAuditEntries` (ADR-0051) | api.md 2.9 |
| `page.history` | 100 rows of `GetRecipeHistory` (ADR-0051) | api.md 2.9 |
| `page.security_events` | 100 rows of `ListSecurityEvents` (ADR-0051) | api.md 2.9 |
| `table.value_chars` | 64 characters of the text of one value in a cell of the parameter table. A longer text ends with `…` (ADR-0108) | api.md 2.5, api.md 2.6, design-system.md 10.4 |
| `form.array_chunk` | 100 elements per group of an array in the leaf grid (ADR-0039) | design-system.md 10.8 |
| `form.rebind_leaves` | 16 384 new member leaves in the rebind forms of one version page (ADR-0044) | api.md 2.5 |
| `form.limit_text_max` | 256 bytes. The longest `min`, `max`, or `max_length` text of a limit row that the reader accepts. The reader refuses a longer text before the grid copies it (ADR-0225) | api.md 2.6 |
| `i18n.translation_langs` | `pl`. The list of language tags of the translation rows (ADR-0012, ADR-0043) | 7.12, api.md 2.6 |
| `audit.unlock_rows` | 100. The newest deleted attempts in the row image of `LoginUnlocked` (ADR-0035) | data-model.md 10 |
| `health.readiness_cache` | 5 s | 7.2 |
| `health.db_check_timeout` | 2 s | 7.2 |
| `health.check_interval` / `health.check_failures` | 10 s / 3 | 7.1, 7.2 |
| `health.check_timeout` / `health.start_period` / `health.start_interval` | 5 s / 30 s / 1 s. `timeout`, `start_period`, and `start_interval` of each Compose healthcheck (ADR-0070 (o)) | 7.1 |
| `health.disk_check_interval` | 30 s | 2.4, 3.7, 7.8 |
| `disk.warn_percent` / `disk.readonly_percent` / `disk.resume_percent` | 15 / 5 / 10 | 3.7, 7.8, api.md 5.1, overview.md A24 |
| `disk.warn_log_interval` | 10 min | 7.8 |
| `watchdog.probe_interval` / `watchdog.failures` / `watchdog.window` | 10 s / 3 / 30 s | 2.4 |
| `watchdog.probe_timeout` | 3 s. The budget of the watchdog probe and of the subcommand `healthcheck`, above `health.db_check_timeout` (ADR-0059 (e)) | 2.4, 7.2 |
| `runtime.worker_threads` | 2 Tokio workers of `serve` (ADR-0061 (h)) | 7.8 |
| `job.restart_delay` | 10 s | 2.4 |
| `audit.check_time` | 03:00 UTC, every night | 2.4, data-model.md 4.9 |
| `audit.check_batch` | 10 000 rows per statement of the audit chain check | 2.4, data-model.md 4.9 |
| `audit.check_batch_bytes` | 8 MiB of `before_state` and `after_state` per statement of the audit chain check | 2.4, data-model.md 4.9 |
| `audit.check_statement_timeout` | 60 s. `statement_timeout` of the head read and of one batch of the audit chain check (ADR-0086 (a)) | 2.4, data-model.md 4.9 |
| `audit.max_check_age` | 26 h. The job `alerts` raises an alert when `audit.last_check_at` is older | 3.7, 7.9, data-model.md 4.9 |
| `audit.catchup_delay` / `audit.catchup_age` | 10 min / 24 h. The delay of the catch-up check after a start, and the age of `audit.last_check_at` that starts it (ADR-0060 (v)) | 2.4, 7.9, data-model.md 4.9 |
| `audit.last_check_seq` | State key in `app_setting`, not a configuration file key. The end of a clean prefix: the last `chain_seq` up to which a completed audit chain check read the chain without a break. The value never decreases. A head below it is a break. The job writes it before `audit.last_check_at` (ADR-0086 (e)) | 2.4, 7.9, 7.12, data-model.md 3.17, data-model.md 4.9 |
| `audit.last_check_at` | State key in `app_setting`, not a configuration file key. The end time of the last completed audit chain check. The job `alerts` compares it with `audit.max_check_age` | 2.4, 3.7, 7.9, 7.12, data-model.md 3.17, data-model.md 4.9 |
| `heartbeat.interval` | 5 min | 2.4, 7.7, data-model.md 3.17 |
| `heartbeat.last_at` | State key in `app_setting`, not a configuration file key. The time of the last write of the job `heartbeat` | 2.4, 7.7, 7.12, data-model.md 3.17 |
| `alerts.interval` | 60 s | 2.4, 3.7, 7.7 |
| `alerts.webhook_url` | The fingerprint `sha256:<64 hex>` of the URL in the file of `alerts.webhook_url_file`, or empty. A derived key of `app_setting`, not a configuration key (ADR-0063 (c)) | 3.7, 7.12, data-model.md 3.17 |
| `alerts.webhook_url_file` | `/run/secrets/alerts_webhook_url`. Optional. An empty key or an empty file means no webhook. A missing file at a set path stops the start (ADR-0063 (a)) | 3.7, 7.1, 7.12 |
| `alerts.webhook_ca_file` | empty, which means the webpki roots. A set file replaces the webpki roots with its certificates (ADR-0063 (j)) | 3.7, 7.12 |
| `alerts.webhook_timeout` | 10 s for all `POST` requests of one run of `alerts` (ADR-0063 (m)) | 3.7 |
| `alerts.panic_count` / `alerts.panic_window` | 3 / 10 min | 2.4, 3.7 |
| `alerts.not_ready_for` | 1 min | 3.7 |
| `alerts.failed_login_count` / `alerts.failed_login_window` | 50 / 15 min | 3.7 |
| `alerts.security_window` | 15 min | 3.7 |
| `backup.time` / `backup.retention` | 02:00 UTC / 30 days. The retention covers every set (ADR-0066 (k)) | 7.7 |
| `backup.max_age_alert` | 26 h | 3.7, 7.1, 7.7 |
| `backup_manifest.max_keys` | 2 lines in the file of `secrets.backup_manifest_key_file`. The first line holds the newest key (ADR-0174 (n)) | 7.7 |
| `backup_manifest.max_tag_bytes` | 4096 bytes. The read limit of `lib/manifest-tag.pl` for a tag file (ADR-0174 (k)) | 7.7 |
| `backup_manifest.max_file_bytes` | 65536 bytes. The read limit of `lib/manifest-tag.pl` for a manifest or a key file (ADR-0174 (k)) | 7.7 |
| `restore_test.time` | Sunday 05:00 UTC (ADR-0067 (a)) | 7.7 |
| `restore_test.max_age_alert` | 8 days. A weekly check needs a limit above 7 days (ADR-0151 (j)) | 3.7, 7.7 |
| `basebackup.time` / `basebackup.retention` | Sunday 03:30 UTC / 4 base backups (ADR-0068 (f), (i)) | 7.7 |
| `basebackup.max_age_alert` | 8 days. A weekly check needs a limit above 7 days (ADR-0151 (j)) | 3.7, 7.7 |
| `check_result.max_bytes` | 256 bytes. The largest size of a result file that the job reads (ADR-0151 (c)) | 3.7, 7.7 |
| `scratch.shared_buffers` / `scratch.maintenance_work_mem` / `scratch.max_connections` | 64 MB / 64 MB / 10. The scratch clusters of `restore-test` and `pitr-check`, and the temporary servers of `restore-volume` and `pitr-volume` (ADR-0067 (e), ADR-0103 (j), ADR-0106 (f)) | 7.7 |
| `scratch.max_parallel_workers_per_gather` / `scratch.max_parallel_maintenance_workers` | 0 / 0. The scratch clusters of `restore-test` and `pitr-check`, and the temporary servers of `restore-volume` and `pitr-volume` (ADR-0067 (e), ADR-0103 (j), ADR-0106 (f)) | 7.7 |
| `scratch.restore_fsync` / `scratch.restore_wal_level` / `scratch.restore_max_wal_senders` | `off` / `minimal` / 0, for the cluster of `restore-test` only (ADR-0067 (f)) | 7.7 |
| `scratch.pitr_hot_standby` | `off`, for the cluster of `pitr-check` and the temporary server of `pitr-volume` only. The lower `scratch.max_connections` then does not stop the recovery (ADR-0068 (o), ADR-0106 (f)) | 7.7 |
| `scratch.port` / `scratch.stop_timeout` | 5433 / 60 s. The port of the scratch servers of `restore-test`, `pitr-check`, and `pitr-volume`. The `pg_ctl stop` timeout of `restore-test` and `pitr-check` (ADR-0077 (g), ADR-0106 (f)) | 7.7 |
| `scratch.restore_start_timeout` / `scratch.pitr_start_timeout` | 60 s / 600 s. The `pg_ctl start` timeout of the cluster of `restore-test`, and of the cluster of `pitr-check` with its recovery, inside the recovery time objective of 1 h (ADR-0077 (g)) | 7.7 |
| `restore_test.detail_length` | 160 characters of a tool message in an `ERROR` line of `restore-test`, `restore-volume`, `wal-identity.sh`, and `pitr-volume` (ADR-0077 (g), ADR-0106 (f)) | 7.7 |
| `pitr_check.log_tail` | 20 lines of the server log on stderr after a failed start. The scratch cluster of `pitr-check` and the temporary server of `pitr-volume` use it (ADR-0077 (g), ADR-0106 (n)) | 7.7 |
| `pitr_check.ready_poll` | 1 s. The interval of the connection check while the scratch cluster of `pitr-check` or the temporary server of `pitr-volume` finishes its recovery. The checks stay inside `scratch.pitr_start_timeout` or `pitr_volume.start_timeout` (ADR-0106 (n)) | 7.7 |
| `restore_volume.start_timeout` / `restore_volume.stop_timeout` | 60 s / 600 s. The `pg_ctl start` and the `pg_ctl stop` timeout of the temporary server of `restore-volume`. The fast stop writes the shutdown checkpoint with `fsync` on. The wait stays inside the recovery time objective of 1 h (ADR-0103 (y)) | 7.7 |
| `pitr_volume.start_timeout` / `pitr_volume.stop_timeout` | 1800 s / 600 s. The `pg_ctl start` timeout of the temporary server of `pitr-volume` with its recovery, and its `pg_ctl stop` timeout. The start waits for the replay of up to one week of WAL. The stop equals `restore_volume.stop_timeout`. Both waits use 2400 s of the recovery time objective of 1 h (ADR-0106 (n)) | 7.7 |
| `volume_switch.keep_min_age` | 30 days, equal to `backup.retention`. The minimum age of a switch before the operator deletes the old `pgdata` volume and the moved WAL files (ADR-0103 (t), (y)) | 7.7 |
| `wal.max_lag_bytes` | 16 MiB. Replication lag `pg_current_wal_lsn() - sent_lsn` of `recipe_replicator` | 3.7, 7.1, 7.7 |
| `security_event.retention` | 400 days. A constant in `security_event_purge()`. A change needs a migration | 3.6, data-model.md 4.12 |
| `security_event.purge_interval` | 24 h | 2.4, data-model.md 4.12 |
| `security_event.purge_batch` | 5 000 rows per statement. A constant in `security_event_purge()`. A change needs a migration | 2.4, data-model.md 4.12 |
| `log.max_size` / `log.max_file` | 50m / 20 | 3.5 |
| `log.mode` / `log.max_buffer_size` | `non-blocking` / 4m. The delivery mode of the logging anchor (ADR-0070 (t)) | 3.5 |
| `soak.memory_ceiling` / container limit | 384 MiB / 512 MiB | 6, 7.8 |
| `container.app_memory` / `container.app_cpus` | 512 MiB / 1 | 7.8 |
| `container.db_memory` / `container.db_cpus` | 2 GiB / 2 | 7.8 |
| `container.small_memory` | 128 MiB each for `proxy` and `walarchive` (ADR-0070 (i)) | 7.8 |
| `container.small_cpus` | 0.5 each for `proxy`, `backup`, `walarchive`, `migrate`, `backup-premigrate`, and the temporary containers of `pitr-check`, `restore-volume`, and `pitr-volume` (ADR-0070 (j), ADR-0081 (a), ADR-0103 (h), ADR-0106 (e)) | 7.7, 7.8 |
| `container.backup_memory` | 512 MiB for `backup` and for the temporary containers of `pitr-check`, `restore-volume`, and `pitr-volume` (ADR-0067 (b), ADR-0103 (h), ADR-0106 (e)) | 7.7, 7.8 |
| `container.oneshot_memory` | 256 MiB each for `migrate` and `backup-premigrate` (ADR-0070 (h)) | 7.8 |
| `pg.max_wal_senders` | 3 | 7.6 |
| `pg.wal_keep_size` | 1 GB | 7.6 |
| `pg.checkpoint_timeout` | 5 min | 7.6 |
| `pg.shared_buffers` | 25 % of the `db` container memory | 7.6 |
| `shutdown.drain` / `app.stop_grace_period` | 30 s / 40 s | 7.3 |
| `shutdown.pool_close` / `shutdown.runtime_stop` | 5 s / 3 s. The close of both pools and the stop of the runtime after the drain (ADR-0058 (q)) | 7.3 |
| `shutdown.internal_drain` | 0 s. The drain of the internal listener after the pool close. The listener cuts its open connections at once. A code default (ADR-0087) | 7.3 |
| `clock.skew_warn` | 5 s | 7.9 |
| `clock.check_interval` | 1 h | 2.4, 7.9 |

Transaction isolation and retry are rules in the code, not settings. `SetUserRole` and `DeactivateUser` run in `READ COMMITTED` with no retry. They take the class-4 guard lock of the last Administrator first (ADR-0096).

Only the first-administrator operation of `create-admin` runs in `SERIALIZABLE`. It retries once on `40001`, then returns `E-DB-001`. Every other command runs in `READ COMMITTED` with no retry. `40P01` maps to `E-DB-001` and is logged at `ERROR` (section 1.1).

A query runs in `READ COMMITTED READ ONLY`. The draft queries of ADR-0042 and the queries `GetApprovalPreview` and `DiffVersions` of ADR-0050 run in `REPEATABLE READ READ ONLY`. A query never retries.

### 7.12 Stored settings

`app_setting` (`data-model.md` 3.17) stores the effective value of each of the 19 keys that `serve` reads and records (ADR-0022, ADR-0062 (a), ADR-0155). For a key file, the stored value is the path and never the key. The keys of `migrate` and `create-admin` stay out of `app_setting` (ADR-0062 (c)). For the derived key `alerts.webhook_url`, the stored value is the fingerprint of the URL and not the effective value (ADR-0063 (c), (d)).

The internal operation `CompareSettings` compares the values at startup, before the listeners open. It runs in step 7 of the start order of ADR-0061, also in read-only mode (ADR-0061 (e)):

1. The server reads its configuration and checks every value.
2. In one transaction it reads `app_setting` and compares each configured value with the stored value. A missing row counts as a difference with the old value `null`. `data-model.md` section 6 gives the locks and the statements (ADR-0079).
3. For each difference it writes one audit entry `SettingChanged` with `aggregate_type = 'app_setting'`, `actor = None`, and the old and the new value. All entries of one start share one `request_id`. Then it updates or inserts the row.
4. When the transaction fails, the server writes one `ERROR` line and does not start.

The state keys `audit.last_check_seq`, `audit.last_check_at`, and `heartbeat.last_at` are not configuration. The comparison skips them. The jobs `audit_chain_check` and `heartbeat` write them with no audit entry (2.4).

A change of `approval.separation_of_duties` therefore always has an audit entry with the old and the new value (A34). The audit log keeps the entry without a time limit.

## 8. Code conventions

- Code comments, identifiers, commit messages, documentation, and specifications are English (R42). Comments follow the ASD-STE100 structural rules in the same way as this document.
- Each design pattern in the code names the problem it solves in the doc comment of the type that implements it (R43). A review rejects a pattern with no named problem.
- `CONTRIBUTING.md` in the repository root repeats the rules of sections 2 and 8 and links to this document.
- `ste-lint.py` checks the structural ASD-STE100 rules of English text (R40). CI runs the copy `tools/ste-lint/ste-lint.py` on the Markdown files that ADR-0023 and ADR-0135 name. One hard violation fails the job. Hard violations:
  - a semicolon in prose,
  - a sentence of more than 25 words,
  - two verbs from one synonym group in one file, for example `check` and `verify`,
  - a soft phrasal verb, a marketing adjective, or a nominalization,
  - a list item that ends with `and` or `or`.

  Passive voice and compound tenses are advisory. They do not fail the job.
- `rustfmt` with the workspace `rustfmt.toml`. CI runs `cargo fmt --check`.
- CI runs `cargo clippy --all-targets --all-features -- -D warnings` with the workspace lints from section 2.1.
- The CI job `musl-unwind` also runs clippy with `--all-targets --all-features` on `recipe-server`
  for the target `x86_64-unknown-linux-musl`. So the code under `#[cfg(target_env = "musl")]` gets
  the same lints (ADR-0224 (p)).
- `cargo deny check` runs in CI. It fails on a denied license, a yanked crate, a security advisory, or a banned dependency edge. The allow list is in `deny.toml`.
- `cargo audit` runs nightly against the `Cargo.lock`.
- `Cargo.lock` is committed. Dependency updates happen once per month in one pull request, plus at once for a security advisory.
- Minimum supported Rust version is the current stable at release time, recorded in `rust-version` of each crate. The project targets edition 2024.
- No `unsafe`. No `static mut`. No global mutable state. Shared state is passed through axum `State` as `Arc<AppState>`. Interior mutability exists only in these places:
  - the connection pool and the Argon2 semaphore,
  - the semaphore of the value body permits in `crates/recipe-web/src/limits.rs` (ADR-0211 (n)),
  - the read-only mode flag (`AtomicBool`),
  - the atomic counters of the job `alerts` (3.7): the panic events of the panic hook and the `E-EXP-002` results,
  - the readiness state of 3.7, as an atomic that the health router and the job `alerts` share (ADR-0091 (c)),
  - the readiness cache of 7.2, as a `tokio::sync::Mutex` in the state of the health router. It holds one probe result. A request holds the lock across the probe call, so one probe call runs at a time (ADR-0091 (a)),
  - the flag `draining` of the health router (`AtomicBool`). `begin_shutdown()` sets it once, and no code clears it. A late probe result does not make the readiness state ready (ADR-0091 (b)),
  - the flag `gate_open` of the health router (`AtomicBool`). The start of `serve` opens it once, after the public listener is bound. No code closes it (ADR-0091 (e)),
  - the cancel tokens of the supervisor of the jobs and the flags of the watchdog handle (`arm`, `disarm`, `stop`),
  - the open-run counter of the supervisor of the jobs (`Arc<AtomicUsize>`, field `open`). A guard in the task of each run adds one when the run starts. It subtracts one when the run ends or panics, or when the drain aborts it. Many tasks write it, so it is atomic. The guard uses `AcqRel`. `drain` reads it once with `Acquire`, before `abort_all`. That value is the number of runs that the drain cut (ADR-0060 (aa)),
  - the maps of stalled paths in `recipe-server`, one for each of the three adapters that call `read_with_limit`: `SystemDiskSpace`, `FileBackupDirectory`, and `FileCheckResults`. The type `StalledPaths` of `limited_read.rs` is `Arc<parking_lot::Mutex<HashMap<PathBuf, usize>>>`. Each adapter owns one map. The free function `read_with_limit` of that file takes the map and the time limit (ADR-0151 (o), (p)). The value is the number of marks on the path. The jobs `disk_check` and `alerts` share `SystemDiskSpace`. A call that reaches the time limit adds one mark on its path. A call takes away only its own mark when its blocking task ends. The path stays stalled until the last mark goes (ADR-0133 (c), (e), (f)). A path holds at most one mark for each pair of a job and an adapter (ADR-0161),
  - the run state of a job between runs, as atomics in the job (ADR-0060 (aa)). It holds the start of the last security event purge of `cleanup` and the due times of its two other cadences (ADR-0088 (c)). It also holds the time of the last low-disk `WARN` line of `disk_check`, the time of its last read-fault `WARN` line, and its `Unsupported` flag (ADR-0073 (d)). For `alerts`, it holds the two counter totals of the last run and the times of the newest panics in `alerts.panic_count` + 1 slots (ADR-0073 (g)),
  - the slots of the detached tasks, as an owned semaphore (ADR-0172 (x)),
  - the `JoinSet` of the detached tasks behind a `parking_lot::Mutex` (ADR-0172 (y)),
  - the permits of the diff gate and of the export gate in `crates/recipe-app/src/blocking.rs` (ADR-0050 (g), ADR-0056 (a)),
  - the semaphore of `BasicGate` in `crates/recipe-app/src/identity/basic_permit.rs` (ADR-0109 (n)),
  - the counter of the layer `request_id` (`AtomicU64`, `crates/recipe-web/src/pipeline.rs`). The public router and the health router each own one counter (ADR-0213 (d)).
- The static `#[global_allocator]` of the musl build in `crates/recipe-server/src/main.rs` holds a
  unit value and no state of the project. The state of the allocator is in the C code of the
  dependency `mimalloc` (ADR-0224).
- Every public type and function in a library crate has a doc comment. `cargo doc --no-deps` runs in CI with `-D warnings` for broken links.
- A pull request needs: green CI, one review, and an entry in `CHANGELOG.md` when behavior changes.
