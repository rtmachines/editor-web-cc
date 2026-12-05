# Domain Model

Status: Accepted (design stage, revised after review, 2026-10-12)
Source of requirements: `general-draft.txt`
Related: `overview.md`, `data-model.md`, `api.md`, `reliability.md`, ADR-0006 to ADR-0022

This document defines the domain vocabulary. Rust code uses these names. SQL names come from `data-model.md`, which holds the mapping table between the two.

## 1. Bounded contexts

| Context | Responsibility | Aggregates |
|---|---|---|
| Plant Model | Machines, unit hierarchy, PLC platform, PLC type catalog, UDT revisions, derived types | `Machine`, `PlcType` |
| Recipe Management | Recipes, drafts, approval, limits, values, type rebind | `Recipe`, `Draft` |
| Identity and Access | Users, roles, sessions, login throttle, permission checks | `User`, `Session` |
| Audit | Append-only record of every mutating operation and every security event | `AuditEntry`, `SecurityEvent` (write-only from other contexts) |
| Export | Read model that serializes an `Approved` or `Retired` version to the export document. The module `export` builds the hashed body and computes `content_sha256` (ADR-0019) | none |
| Machine Link | The link state of each machine from the status reports of an external adapter, and the load requests of approved versions (A55, ADR-0227) | none of its own. The link state and `LoadRequest` are child rows of a `Machine` (section 2.5) |

The application is one deployable unit (modular monolith). A context is a Rust module in `recipe-domain`. A context does not import entities from another context. It uses only identifier types (`MachineId`, `UserId`) of the other context.

An error variant can carry a value object of another context, for example `reference` (`ReferenceNumber`) in `PlantError` or `login` (`Login`) in `RecipeError`. These fields are value types, not entities. The module layout follows `overview.md` sections 4 and 5.

Recipe Management reads the Plant Model through read-only ports (`TypeCatalog`, `UnitLookup`). A parameter request names its type with a `TypeExpr` (section 2.1). The use case passes it to `EnsureDerivedType` through a port. `EnsureDerivedType` returns the type and creates a missing `STRING(n)`, `WSTRING(n)`, or array type. It is an internal operation of the Plant Model, not a use case (section 5.1). Recipe Management never writes `plc_type` itself.

Domain methods take resolved values only: `&TypeTree`, `&TypeTrees`, `&PlatformTypes`, `&LiveUnits`, `&ApprovalPolicy`, `&DraftEditors`. No port and no I/O exist in `recipe-domain`.

## 2. Entities and value objects

### 2.1 Plant Model

**Machine** (entity, aggregate root)

| Field | Type | Rule |
|---|---|---|
| `id` | `MachineId` (UUID) | Stable identity |
| `code` | `MachineCode` | Pattern `M<n>`, `1 <= n <= 9999999`. Unique among live machines (Assumption A32) |
| `name` | `Text` | Not empty, max 200 chars |
| `plc_platform` | `PlcPlatform` | Exactly one per machine. Frozen after the first recipe |
| `db_number` | `Option<DataBlockNumber>` | The data block number of the machine. The data block rule below applies (A48, ADR-0156) |
| `string_encoding` | `StringEncoding` | `Latin1` or `Utf8`. The encoding rule below applies (ADR-0202) |
| `units` | `Vec<Unit>` | At least one live unit of depth 1 |
| `archived_at` | `Option<Timestamp>` | Soft delete |

`PlcPlatform` (value object, enum): `CodesysIec`, `TwinCat3`, `S7_1200`, `S7_1500`, `S7_300`. `S7_1200` is the classic S7-1200 family with firmware 4.1 or later (Assumption A49). The editor models the standard program only and never targets an F-DB (Assumption A50). A `TwinCat3` machine runs TwinCAT 3.1.4026.0 or later (Assumption A46). A `CodesysIec` machine runs CODESYS V3.5 SP16 or later and compiles `LREAL` as binary64 (Assumptions A51, A52).

`DataBlockNumber` (value object, module `plant`): `1..=65535`. Its reason type is `RangeReason`. The data block rule below narrows the range.

Rules:

- `plc_platform` cannot change after the machine has one recipe. A controller change is a new machine. The old machine is archived, and its code becomes free (Assumption A32).
- `ArchiveMachine` fails with `MachineHasDraft` when a recipe of the machine has a live draft. Recipes of an archived machine stay readable and exportable.

Data block rule (ADR-0156 (a), (b)):

- A live machine on `S7_300`, `S7_1200`, or `S7_1500` has one `db_number`. A machine on `CodesysIec` or `TwinCat3` has none. An archived S7 machine from before ADR-0156 may have none.
- The data block limit is the data block rule of `S7Address`. `PlcPlatform::max_data_block` holds the two limits and gives none on `CodesysIec` and `TwinCat3`.
- The free function `check_data_block(code, platform, Option<DataBlockNumber>)` applies this rule. `Machine::create`, `Machine::set_data_block`, and `TryFrom<StoredMachine>` call it.
- An S7 platform without a number is `E-PLT-050 DataBlockMissing`. A number on an IEC platform is `E-PLT-051 DataBlockNotOnPlatform`.
- A number above the limit of the platform is `E-PLT-024 DataBlockOutOfRange`.
- `TryFrom<StoredMachine>` permits no number only for an archived S7 machine.
- `db_number` is the default data block for a parameter without `s7_address`. It never changes the address of a parameter (ADR-0156 (c)).

`StringEncoding` (value object, enum, ADR-0202): `Latin1` or `Utf8`. It names the encoding of the `STRING` values of the PLC project of the machine.

Encoding rule (ADR-0202):

- A machine on `S7_300`, `S7_1200`, or `S7_1500` is always `Latin1`. `Utf8` on an S7 platform is `E-PLT-053 StringEncodingNotOnPlatform`.
- `CreateMachine` sets the encoding. `SetMachineStringEncoding` changes it only while no recipe of the machine has a version row. Each status counts, also a discarded draft and a version of a deleted recipe. Otherwise it is `E-PLT-054 StringEncodingFrozen`.
- The `StringLength` table and the value rules of section 2.1 read the encoding. Because the encoding never changes after the first version, the rule has no branch of `RuleSet`.

**Unit** (entity inside `Machine`)

| Field | Type | Rule |
|---|---|---|
| `id` | `UnitId` (UUID) | |
| `path` | `UnitPath` | `U<s1>[.<s2>[.<s3>[.<s4>[.<s5>]]]]`. Each segment is `1..=64`. One to five segments (Assumption A30) |
| `parent` | `Option<UnitId>` | Derived from `path`, not stored. The database derives it from the generated column `unit.parent_path` (`data-model.md` 3.2). `None` only when the path has one segment |
| `name` | `Text` | Not empty, max 200 chars |
| `archived_at` | `Option<Timestamp>` | Soft delete |

Rules:

- `UnitPath` is unique inside one machine. The parent of `U1.2.4` is `U1.2`. A unit cannot exist without its parent.
- A unit is never deleted. `ArchiveUnit` sets `archived_at` on the unit and on all its descendants.
- `ArchiveUnit` fails with `UnitReferencedByDraft` when the live draft of a recipe uses the unit. It fails with `UnitReferencedByApproved` when the `Approved` version of a recipe uses the unit.
- `ArchiveUnit` fails with `LastMainUnit` when the unit is the last live unit of depth 1.

**PlcType** (entity, aggregate root, immutable after creation)

| Field | Type | Rule |
|---|---|---|
| `id` | `PlcTypeId` (UUID) | |
| `kind` | `TypeKind` | `Primitive`, `Array`, `Struct` |
| `name` | `TypeName` | Primitives: IEC or S7 name (`INT`, `LREAL`, `S5TIME`). Structs: user name `[A-Za-z_][A-Za-z0-9_]{0,63}`, not a reserved word of ADR-0143 (c) in any case. Arrays: `None` |
| `revision` | `u32` | Starts at 1. Increases by one with each `supersedes` step of the same struct name |
| `platforms` | `BTreeSet<PlcPlatform>` | Platforms where this type exists. A global primitive has the platforms of `data-model.md` 7. A struct, an array, or a sized string of a machine has only the platform of its machine (`platforms = ARRAY[machine.plc_platform]` in SQL) |
| `size_bytes` | `Option<u32>` | Primitives only. S7 size of one element in bytes. `BOOL` is 1, its storage unit. `STRING(n)` is `n + 2`. `WSTRING(n)` is `2n + 4`. `None` for a struct and an array. `S7Layout` computes their size and does not store it |
| `string_length` | `Option<u16>` | Only for `STRING` and `WSTRING`. The `StringLength` table below gives the range per platform |
| `leaf_class` | `Option<LeafClass>` | Primitives only. The class of the leaf (`LeafClass` below). `None` for a struct and an array |
| `element_type` | `Option<PlcTypeId>` | Only when `kind = Array` |
| `dimensions` | `Vec<ArrayDimension>` | Only when `kind = Array`. `ArrayDimension { lower: i32, upper: i32 }`. One to 3 dimensions (Assumption A38). `lower <= upper`. `upper - lower < 65536` |
| `members` | `Vec<TypeMember>` | Only when `kind = Struct`. Ordered. 1 to 1024 members (`type.max_members`, `reliability.md` 7.11). On `CodesysIec`, 2 to 1024 members (ADR-0204). `TypeMember { name, type_id }` |
| `machine` | `Option<MachineId>` | `None` for the global primitive catalog. `Some` for a struct, an array, or a sized string. The seed default rows of `STRING` and `WSTRING` (`data-model.md` 7) are the one exception: they are sized strings with `None` |
| `supersedes` | `Option<PlcTypeId>` | Previous revision of the same struct |

Shape identity (one row per shape, `data-model.md` 3.3):

| Kind | Identity |
|---|---|
| Global primitive | `(machine = None, name)` |
| Sized string | `(machine, name, string_length)` |
| Struct | `(machine, name, revision)` |
| Array | `(machine, element_type, dimensions)` |

`StringLength` (value object): the length of a `STRING(n)` or a `WSTRING(n)`. On a `Latin1` machine, a `STRING` length counts characters, and each character is one Latin-1 byte. On a `Utf8` machine, a `STRING` length counts UTF-8 bytes (ADR-0202). Thus `n` is the payload capacity in bytes on both encodings. A `WSTRING` length counts UTF-16 code units (ADR-0137). This table is the only definition of the range per platform. The range `1..=255` on `CodesysIec` and `TwinCat3` is a deliberate narrowing of the vendor range (ADR-0141).

| Platform | `STRING(n)` | `WSTRING(n)` |
|---|---|---|
| `CodesysIec`, `TwinCat3` | `1..=255` | `1..=255` |
| `S7_300` | `1..=254` | not available |
| `S7_1200`, `S7_1500` | `1..=254` | `1..=16382` |

The database `CHECK plc_type_string_length_range` allows 1 to 16382 on every platform. The domain applies the range of the platform. The form proposes 80 on `CodesysIec` and `TwinCat3` and 254 on the S7 platforms.

Rules:

- A migration seeds the global primitives. The application creates only derived types through `EnsureDerivedType`. `EnsureDerivedType` returns the existing row when the shape exists.
- A struct is immutable. An edit of a struct creates a new `PlcType` with `supersedes = Some(old)` and `revision = old.revision + 1`. Parameters that reference the old revision keep it. The domain marks them `outdated_type` (Assumption A29).
- A struct cannot contain itself, directly or through members (no cycle). Two revisions of one struct are the same type for this rule (ADR-0038).
- The member names of a struct are unique without case. A duplicate name is `E-PLT-021 DuplicateMemberName`, also for `speed` and `Speed` (ADR-0024, ADR-0143 (b)).
- The struct names of a machine are unique without case. A new struct `st_zone` next to the stored `ST_Zone` is `E-PLT-015 DuplicateTypeName` (ADR-0143 (a)). A lookup of a struct uses the exact stored spelling.
- A struct name is not one of the 211 reserved words of ADR-0143 (c) to (e), in any case. The list holds the IEC keywords and the primitive names. A new struct row with such a name is `E-PLT-013 DerivedTypeInvalid` with the reason "reserved name".
- On `S7_300`, `S7_1200`, and `S7_1500`, a struct name is also not one of the 269 Siemens reserved names of ADR-0186 (d), in any case. It also does not match the family `PD_TEL<n>` of ADR-0186 (d3). The use case runs this rule, because the form does not know the platform. A stored struct with such a name stays readable (ADR-0186 (i)).
- On `CodesysIec` and `TwinCat3`, a struct name is also not one of the 15 names of ADR-0203 (c), in any case. These are `UNION`, `END_UNION`, and 13 native and library type names. The use case runs this rule. A new struct row with such a name is `E-PLT-013 DerivedTypeInvalid` with the reason "reserved name".
- On `CodesysIec` and `TwinCat3`, a member name is not one of the 184 keywords of ADR-0203 (d), in any case. A primitive name stays a valid member name. The use case runs this rule. A new struct row with such a member is `E-PLT-013 DerivedTypeInvalid` with the reason "reserved member name". On the S7 platforms, a member name can be a keyword (ADR-0143 (l)).
- On `CodesysIec`, a new struct row with one member is `E-PLT-013 DerivedTypeInvalid` with the reason "too few members" (ADR-0204). The use case runs this rule. A struct with no member is `E-PLT-016 StructHasNoMembers` on every platform.
- A stored struct with a name or a member of ADR-0203, or with one member on `CodesysIec`, stays readable. A stored parameter type keeps it (ADR-0203 (k), ADR-0204 (e)).
- A stored struct name with a reserved word passes the earlier rule set (ADR-0120, ADR-0143 (i)). The struct stays readable, and a stored parameter type keeps it. A new revision of it follows the current rule.
- All member types of a struct MUST exist on every platform of the struct.
- A derived type MUST exist on the platform of its machine.
- IEC derived types (`ENUM`, subrange, alias) are not supported (Assumption A39).

**TypeExpr** (value object): the text form of a type in a request. `AddParameter` and `UpdateParameterDefinition` carry it in the field `type`. `DefineUdt` carries it in the field `members[i].type`. Grammar:

```text
type_expr := primitive | string | udt | array
primitive := name of a primitive of data-model.md section 7, except STRING and WSTRING
string    := ("STRING" | "WSTRING") ["(" length ")"]
udt       := udt_name "@" revision
array     := "ARRAY[" dim ("," dim){0,2} "] OF " type_expr
dim       := bound ".." bound
bound     := -?[0-9]{1,10}
length    := [1-9][0-9]{0,4}
udt_name  := [A-Za-z_][A-Za-z0-9_]{0,63}
revision  := [1-9][0-9]{0,9}
```

Rules:

- Keywords and primitive names are upper case. The only spaces are the space before `OF` and the space after it.
- `TypeExpr::parse` maps four vendor aliases of a `primitive` to the catalog names: `TOD` to `TIME_OF_DAY`, `DT` to `DATE_AND_TIME`, `LTIME_OF_DAY` to `LTOD`, and `LDATE_AND_TIME` to `LDT` (ADR-0206). The mapping applies on every platform. The stored type and every document hold the catalog name. `DT@1` stays a `udt` text. `DT` is a keyword of ADR-0143 (d), so a written `DT@1` gives `E-PLT-013` with the reason "reserved name".
- A `bound` is inside the INTEGER range. Each `dim` follows the `ArrayDimension` rules of the `PlcType` table. An array has 1 to 3 dimensions (Assumption A38).
- A `length` follows the `StringLength` table for the platform of the machine.
- `STRING` without a length in a `TypeExpr` means the seed row of the platform of the machine: `STRING(254)` on `S7_300`, `S7_1200` and `S7_1500`, and `STRING(80)` on `CodesysIec` and `TwinCat3` (`data-model.md` 7). `WSTRING` without a length means the seed row of the platform of the machine: `WSTRING(254)` on `S7_1200` and `S7_1500`, `WSTRING(80)` on `CodesysIec` and `TwinCat3`.
- The element of an array is any `TypeExpr`, also another array. On `S7_300`, `S7_1200`, and `S7_1500`, a type text that a command writes cannot have an array as the element of an array (ADR-0148, ADR-0177). A stored type of this kind passes the earlier rule set of ADR-0120.
- On `S7_300`, `S7_1200`, and `S7_1500`, a written type has at most `type.s7_max_nesting` levels (`reliability.md` 7.11, ADR-0179). A struct counts 1 level, also the struct at the top. An array of a struct counts 3 levels in place of 1. An array of a primitive or a string counts no level. A type over the limit is `E-PLT-018 TypeTooLarge`. `RebindTypeRevision` also counts the type of each parameter that it moves (ADR-0179 (f)). A stored type over the limit passes the earlier rule set.
- A `udt` names a struct revision of the same machine. The lookup uses the exact stored spelling.
- A type text that a command writes follows the current name rule of ADR-0143 (c). Thus a new parameter, a changed parameter type, or a new member cannot name the stored struct `Int@1`. A stored parameter type uses the earlier rule of ADR-0143 (i) and keeps `Int@1`.
- On `CodesysIec` and `TwinCat3`, a type text that a command writes cannot name a stored struct that breaks a rule of ADR-0203. On `CodesysIec`, it cannot name a stored struct with one member (ADR-0204). The rule covers a named revision also as an array element or as a member type.
- The command use case of `recipe-app` runs the check of the previous rule on the stored revision (ADR-0203 (i), (l), ADR-0204 (c), (f)). `PlcType::from_stored` runs no rule of a platform on a struct row. A stored parameter type keeps such a struct while a command does not change the type.

Examples: `INT`, `STRING`, `STRING(20)`, `WSTRING(80)`, `ST_Zone@3`, `ARRAY[1..8] OF REAL`, `ARRAY[0..1,1..2] OF ST_Zone@3`, `ARRAY[1..4] OF STRING(16)`.

`EnsureDerivedType` (section 5.1) resolves a `TypeExpr`, the innermost element first. It finds a primitive by name and a struct by `(machine, name, revision)`. It returns the `STRING(n)`, `WSTRING(n)`, or array row of the machine, or it creates the row.

Errors. Every failure of this table is `E-PLT-013 DerivedTypeInvalid` with a reason:

| Reason | Example |
|---|---|
| Grammar error: the text does not match the grammar. More than 3 dimensions is a grammar error | `ARRAY[1..8] INT`, `ARRAY[1..2,1..2,1..2,1..2] OF INT` |
| The struct name or the revision does not exist on the machine | `ST_Zone@9` |
| The type does not exist on the platform of the machine | `WSTRING(10)` on `S7_300`, `ARRAY[1..2] OF ARRAY[1..3] OF BYTE` on `S7_1500` (ADR-0148) |
| A bound, a dimension, or a length is outside its range | `ARRAY[5..1] OF INT`, `STRING(300)` on `S7_1500` |
| Reserved name: a new struct row has a reserved name of ADR-0143 (c), ADR-0186, or ADR-0203. A type text that a command writes names such a struct | A new revision of the stored struct `Int`. `AddParameter` with the type `Int@1` |
| Reserved member name: on an IEC platform, a new struct row has a keyword of ADR-0203 (d) as a member. A written type text names such a struct | A member `END_STRUCT` or `R` on `TwinCat3` |
| Too few members: on `CodesysIec`, a new struct row has one member (ADR-0204). A written type text names such a struct | A struct with the one member `speed` on `CodesysIec` |

`DefineUdt` is the one exception. A member whose `TypeExpr` resolves to a type that is not on the platform is `E-PLT-006 MemberTypeNotOnPlatform`, because the member name is the useful detail. Every other consumer of a `TypeExpr` reports `E-PLT-013` for a type that is not on the platform.

A resolved type above a size limit is `E-PLT-018 TypeTooLarge`. The limits are 16 384 leaves (`budget.leaves_per_parameter`), `json.max_depth` levels, 1024 members of a struct (`type.max_members`), and `budget.leaf_path_bytes` bytes of a leaf path (ADR-0211). On the S7 platforms, a fifth limit is `type.s7_max_nesting` levels in the Siemens count (ADR-0179). `reliability.md` 7.11 holds the values.

`TypeTree` (value object): the fully resolved tree of one `PlcType`. The domain uses it to check a `ParameterValue`, the `leaf_path` of a `ProcessLimit`, and the S7 layout.

`TypeTrees` (value object): the `TypeTree` of every parameter type of one draft, keyed by `PlcTypeId`. The snapshot checks of a whole draft use it.

`LeafPath` (value object): a path to one scalar inside a type tree, or to every element of one array. Grammar:

```text
leaf_path := segment*
segment   := "." member | "[" index ("," index){0,2} "]" | "[*]"
member    := [A-Za-z_][A-Za-z0-9_]{0,63}
index     := -?[0-9]{1,10}
```

The empty path is the parameter itself when the type is a primitive. An index segment has one index per array dimension, at most 3 (Assumption A38). An index value is inside the INTEGER range `-2147483648..=2147483647`. `[*]` means every element of the array at that position. `[*]` never shares a segment with an index. The canonical text of a leaf path has at most `budget.leaf_path_bytes` bytes (`reliability.md` 7.11). `DefineUdt` and `EnsureDerivedType` refuse a longer path with `E-PLT-018` (ADR-0211). A stored type keeps its longer path.

Examples: `.setpoint`, `[3]`, `[1,2]`, `.zones[2].temp_max`, `.zones[*].temp_max`. This grammar is the only definition. `data-model.md` 3.13 and `reliability.md` 4.3 cite it.

**S7Address** (value object)

Grammar: `DB<db>.DBX<offset>.<bit>` when `width = X`, and `DB<db>.DB<width><offset>` when `width` is `B`, `W`, or `D`. `db` is `1..=65535`. `offset` is `0..=65535`. `bit` is `0..=7`. The bit is required with `X` and absent with every other width.

Width rule: the width MUST match the type. A mismatch is `E-RCP-054 S7AddressWidthMismatch` (ADR-0024).

| Type | Width |
|---|---|
| `BOOL` | `X` (bit address `DBX<byte>.<bit>`) |
| 1-byte primitive | `B` |
| 2-byte primitive | `W` |
| 4-byte primitive | `D` |
| 8-byte primitive, `DTL` (12 bytes), `STRING`, `WSTRING`, struct, array | `B` (address of the first byte) |

Alignment rule: every element wider than 1 byte, every `STRING` and `WSTRING`, every struct, and every array MUST start on an even byte. A 1-byte element (`BYTE`, `CHAR`, `SINT`, `USINT`) and a packed `BOOL` may start on any byte. `DB1.DBW3` is not valid.

End rule: the offset plus the S7 layout size of the type is at most 65 536 bytes (ADR-0116 (a)). A parameter that ends after byte 65535 of its data block gives `E-RCP-056 S7AddressPastBlockEnd`.

Data block rule: on `S7_300`, the data block number is at most 16 000 (ADR-0116 (c)). On `S7_1200` and `S7_1500`, it is at most 59 999 (ADR-0140). A higher number gives `E-RCP-057 S7DataBlockOutOfRange`. The earlier rule set of ADR-0120 has no data block rule.

Standard-access rule: on `S7_300`, `S7_1200`, and `S7_1500`, a parameter with an address has every array bound of its type tree in `-32768..=32767` (ADR-0178). Its type tree also holds no `BOOL` array with three dimensions (ADR-0187). A break gives `E-RCP-058 S7TypeNotAddressable`. The rule runs after the end rule. The export check and the version page check of an `Approved` version run it too (ADR-0119).

The three rules run for each parameter that a command writes or rebinds, and for every parameter at `ApproveVersion` (ADR-0116 (e)).

Overlap rule: inside one version, two parameters cannot occupy the same bit of one data block. A `BOOL` parameter occupies one bit. Every other parameter occupies all bits of the bytes `[offset, offset + layout size)`. A command that writes parameters reports only an overlap of a pair that holds a parameter that it writes (ADR-0149 (a), (b)). `ApproveVersion`, the export check, and the version page check of an `Approved` version check every pair (ADR-0149 (c), (e)).

Platform rule: an address is required on `S7_300`, optional on `S7_1200` and `S7_1500`, and not allowed on `CodesysIec` and `TwinCat3` (Assumption A31). The width, alignment, and overlap rules apply to every parameter with an address, on every platform.

**S7Layout** (value object): computes the layout size and the alignment of a `TypeTree` on S7. The layout size is computed, not stored. On `CodesysIec` and `TwinCat3`, the transfer system writes each leaf through its symbol, so the editor models no layout there (Assumption A53). Rules:

- The storage unit of a primitive is its `size_bytes`. A `BOOL` has the storage unit 1.
- In a struct, consecutive `BOOL` members pack 8 per byte. The next `BYTE` or `CHAR` member starts at the next byte. Every other non-`BOOL` member starts at the next even byte, also a `SINT` or `USINT` member (ADR-0147).
- In an array, `BOOL` elements pack 8 per byte and 1-byte elements pack one per byte. Wider elements start on even bytes. In a `BOOL` array with more than one dimension, each line of the last index starts at the next byte (ADR-0147 (d)). For three dimensions, this rule is interim (ADR-0147 (g)).
- A struct and an array start on an even byte. Their size is rounded up to an even number of bytes.

**LeafClass** (value object, enum): the class of a primitive leaf. The class sets the JSON form of a value, the stored text, and the process limit. The column `Class` of `data-model.md` 7 gives the class of every primitive.

| Class | Primitives | Value in a request | Stored and hashed text | Process limit |
|---|---|---|---|---|
| `Numeric` | `SINT`, `USINT`, `INT`, `UINT`, `DINT`, `UDINT`, `LINT`, `ULINT`, `BYTE`, `WORD`, `DWORD`, `LWORD`, `REAL`, `LREAL` | JSON number | Canonical decimal text | `min`, `max` |
| `String` | `STRING`, `WSTRING` | JSON string without `U+0000` (ADR-0137) | The string | `max_length` |
| `Bool` | `BOOL` | JSON `true` or `false` | The boolean | none |
| `Char` | `CHAR`, `WCHAR` | JSON string with one Unicode scalar from `U+0001` (ADR-0137) | The string | none |
| `Duration` | `TIME`, `LTIME`, `S5TIME` | JSON string with an `IecLiteral` | Canonical decimal text of the count of the base unit | `min`, `max` in the base unit |
| `Instant` | `DATE`, `LDATE`, `TIME_OF_DAY`, `LTOD`, `DATE_AND_TIME`, `LDT`, `DTL` | JSON string with an `IecLiteral` | Canonical decimal text of the count of the base unit | `min`, `max` in the base unit |

A form carries the text of each leaf (ADR-0039). The text of a `Numeric` leaf is decimal text with a dot. The text of a `Bool` leaf is `true` or `false`. The text of a `String` or `Char` leaf is the string, and the text of a `Duration` or `Instant` leaf is an `IecLiteral`. `recipe-domain` builds the JSON form of the table from the text. A page shows the text of each leaf in the same form, with the canonical decimal text and the canonical literal.

Significant digits (ADR-0117): a `REAL` number has at most 7 significant digits, and an `LREAL` number has at most 15. The count starts at the first digit that is not zero. A number with more digits gives `E-RCP-055 PrecisionExceeded`, and the domain does not round it. The earlier rule set of ADR-0120 (a) allows 28 significant digits for both types.

SQL values (`data-model.md` 3.3): `numeric`, `string`, `bool`, `char`, `duration`, `instant`. A `CHAR` value is one Unicode scalar in `U+0001..=U+00FF`. A `WCHAR` value is one Unicode scalar in `U+0001..=U+FFFF` (ADR-0137). On `S7_1200` and `S7_1500`, a `WCHAR` value is in `U+0001..=U+D7FF`, and each UTF-16 code unit of a `WSTRING` value is in `0x0001..=0xCFFF` (ADR-0180). On `CodesysIec` and `TwinCat3`, each UTF-16 code unit of a `WSTRING` value is in `0x0001..=0xD7FF` or `0xE000..=0xFFFF` (ADR-0201). The earlier rule set of ADR-0120 keeps the rule of ADR-0137 on every platform. On a `Latin1` machine, a `STRING` character is in `U+0001..=U+00FF` (ADR-0137 (b)). On a `Utf8` machine, a `STRING` character is any Unicode scalar except `U+0000` (ADR-0202). These ranges apply to a stored value. A value that a command receives also holds no LF (`U+000A`) and no CR (`U+000D`) on every platform (ADR-0210).

Base units (Assumption A43). A `Duration` or `Instant` value is an integer count of the base unit of its type. The domain stores, hashes, and limits this count. The stored and hashed value is the decimal text of the count, so a signed and an unsigned 64-bit range both fit. The domain holds each platform range in code.

| Type | Class | Base unit | Range of the count |
|---|---|---|---|
| `TIME` | `Duration` | milliseconds | Platform range: CODESYS and TwinCAT 0 to 4 294 967 295 (unsigned 32 bit). S7 -2 147 483 648 to 2 147 483 647 (signed 32 bit). The range is held in code |
| `LTIME` | `Duration` | nanoseconds | Platform range: CODESYS and TwinCAT 0 to 2^64-1 (unsigned 64 bit). `S7_1500` -2^63 to 2^63-1 (signed 64 bit) |
| `S5TIME` | `Duration` | milliseconds | 0 ms to 9 990 s. `S5T#0ms` is valid. The step depends on the value. It is 10 ms up to 9 990 ms and 100 ms up to 99 900 ms. It is 1 s up to 999 s and 10 s up to 9 990 s |
| `DATE` | `Instant` | days since 1970-01-01 | `CodesysIec` and `TwinCat3`: 1970-01-01 to 2106-02-07. `S7_300`, `S7_1200`, and `S7_1500`: 1990-01-01 to 2168-12-31 (ADR-0114) |
| `LDATE` | `Instant` | nanoseconds since 1970-01-01 | `CodesysIec` and `TwinCat3`: 0 to 2^63-1 in whole days, which is 1970-01-01 to 2262-04-11 (ADR-0139). The earlier rule set of ADR-0120 keeps 0 to 2^64-1. `LDATE` does not exist on S7 platforms |
| `TIME_OF_DAY` | `Instant` | milliseconds since midnight | `0..=86_399_999` |
| `LTOD` | `Instant` | nanoseconds since midnight | `CodesysIec`, `TwinCat3`, and `S7_1500`: below one day, `0..=86_399_999_999_999` (ADR-0139) |
| `DATE_AND_TIME` | `Instant` | seconds since 1970-01-01 | `S7_1500` and `S7_300`: 1990-01-01-00:00:00 to 2089-12-31-23:59:59. `CodesysIec` and `TwinCat3`: 1970-01-01-00:00:00 to 2106-02-07-06:28:15 (ADR-0026). The count has whole seconds only (ADR-0115) |
| `LDT` | `Instant` | nanoseconds since 1970-01-01 | `CodesysIec`, `TwinCat3`, and `S7_1500`: 0 to 2^63-1, which is 1970-01-01-00:00:00 to 2262-04-11-23:47:16.854775807 (ADR-0139). The earlier rule set of ADR-0120 keeps 0 to 2^64-1 on `CodesysIec` and `TwinCat3` |
| `DTL` | `Instant` | nanoseconds since 1970-01-01 | `S7_1200` and `S7_1500`: 1970-01-01 to 2262-04-11-23:47:16.854775807 (ADR-0115). The count is never negative |

The domain holds each range of this table in code, as it does for the `Numeric` types. An `Instant` has no time zone. The domain applies no offset.

**IecLiteral** (value object): the text form of a `Duration` or `Instant` value in a request, on a page, and in an error message. `IecLiteral::parse(type, text)` returns the count of the base unit. `Display` writes the canonical literal. The parser is code of `recipe-domain`. It uses no external crate. Grammar:

```text
literal  := duration | date_lit | tod_lit | dt_lit
duration := ("T#" | "LT#" | "S5T#") ["-"] part+
part     := digits unit
unit     := "d" | "h" | "m" | "s" | "ms" | "us" | "ns"
date_lit := ("D#" | "LD#") date
tod_lit  := ("TOD#" | "LTOD#") tod
dt_lit   := ("DT#" | "LDT#" | "DTL#") date "-" tod
date     := [0-9]{4} "-" [0-9]{2} "-" [0-9]{2}
tod      := [0-9]{2} ":" [0-9]{2} ":" [0-9]{2} ["." [0-9]{1,9}]
digits   := [0-9]{1,19}
```

Rules:

- The prefix names the type: `T#` is `TIME`, `LT#` is `LTIME`, `S5T#` is `S5TIME`, `D#` is `DATE`, and `LD#` is `LDATE`. `TOD#` is `TIME_OF_DAY`, `LTOD#` is `LTOD`, `DT#` is `DATE_AND_TIME`, `LDT#` is `LDT`, and `DTL#` is `DTL`.
- The prefixes `TOD#` and `DT#` are literal syntax, not type names.
- The parser also accepts 8 long prefixes as aliases (ADR-0205). `TIME#` is `T#`, `LTIME#` is `LT#`, `DATE#` is `D#`, and `LDATE#` is `LD#`. `TIME_OF_DAY#` is `TOD#`, `LTIME_OF_DAY#` is `LTOD#`, `DATE_AND_TIME#` is `DT#`, and `LDATE_AND_TIME#` is `LDT#`. An alias gives the same count on every platform. A prefix is upper case.
- The parts of a duration follow the unit order `d`, `h`, `m`, `s`, `ms`, `us`, `ns`. Each unit occurs at most once.
- The first part has no upper bound. Every later part is less than one unit of the part before it, for example `m` less than 60.
- `TIME` accepts the units `d` to `ms`. `S5TIME` accepts `h` to `ms`. `LTIME` accepts every unit. Only `TIME` and `LTIME` accept the sign `-`.
- A fraction of a second has at most 3 digits for `TIME_OF_DAY`. `DATE_AND_TIME` has no fraction. `LTOD`, `LDT`, and `DTL` accept up to 9 digits.
- The date exists in the calendar. The hour is `00..=23`.
- The count is inside the range of the base-unit table.
- The canonical literal writes every part that is not zero. Zero is `T#0ms`, `LT#0ns`, or `S5T#0ms`, and its count is `0`. A fraction has no trailing zeros.
- `Display` writes the short prefix. A canonical literal round-trips through `parse` and `Display`. A literal with a long prefix gives the canonical literal with the short prefix.
- A text that does not parse, or a count outside the range, is `E-RCP-005 ValueShapeMismatch` for a value. For a limit it is `E-RCP-006 LimitOutsideTypeRange`.
- Pages and error messages show a `Duration` or `Instant` value and its limits as the canonical literal.

Examples: `T#1d2h3m4s5ms` is the count `93784005`. `TOD#12:30:00.500` is `45000500`. `D#2026-10-12` is `20738`. `DT#2026-10-12-12:30:00` is `1791808200`.

**PLC connection record** (entity inside `Machine`, ADR-0154)

A machine has at most one PLC connection record. The record holds the settings that an external adapter needs for the controller of the machine. The editor never opens a connection to a PLC (Assumption A47).

| Field | Type | Rule |
|---|---|---|
| `machine` | `MachineId` | One record per machine. The platform of the record is the platform of the machine |
| `connection` | `PlcConnection` | The fields of the platform (below) |
| `password` | sealed `PlcPassword` or none | AES-256-GCM ciphertext, with the machine id as the associated data (ADR-0154 (g)). Only a record with credentials holds it |
| `row_version` | `i64` | Starts at 1. A machine without a record has `row_version` 0 (ADR-0154 (i)) |

Value objects of the record. Each one has one `parse`. A reason type owns no code. `recipe-web` wraps a reason into `E-WEB-008` with a line under the field (`reliability.md` 1.1).

| Value object | Grammar | Reason type |
|---|---|---|
| `PlcHost` | An IPv4 address in dotted decimal form, or an RFC 1123 host name of at most 253 characters. A text of digits and dots only must be an IPv4 address | `HostReason` |
| `Rack` | `0..=7` | `RangeReason` |
| `Slot` | `0..=31` | `RangeReason` |
| `TcpPort` | `1..=65535` | `RangeReason` |
| `PlcAddress` | 1 to 200 characters, no control character. With `RestApi`, the grammar of the `RestApi` address below also applies | `ConnectionTextReason` |
| `PlcAddress` with mode `RestApi` | The form `scheme "://" host [":" port] [path]` of the `RestApi` address below | `RestUrlReason` |
| `AmsNetId` | Six numbers `0..=255` with a dot between two numbers. A number has no leading zero | `AmsNetIdReason` |
| `CommMode` | `S7Comm`, `Ads`, `OpcUa`, `CodesysV3`, `ModbusTcp`, `RestApi` | `ModeReason` |
| `PlcLogin` | 1 to 64 characters, no control character | `ConnectionTextReason` |
| `PlcPassword` | 1 to 128 characters | `ConnectionTextReason` |

Rules of the value objects:

- `PlcHost` refuses an IPv6 address and an IPv4 number with a leading zero (`010.0.0.1`). It also refuses fewer than four numbers (`1.2.3`) and a trailing dot (`plc.local.`).
- A label of a host name has at most 63 characters. It does not start or end with a hyphen.
- The address of `RestApi` is the base URL of the API (ADR-0230 (i)). Its form is `scheme "://" host [":" port] [path]`.
  - The scheme is `http` or `https` in lower case only.
  - The host follows `PlcHost`. An IPv6 literal is not in the grammar.
  - The port is optional. It is a decimal number from 1 to 65535 without a leading zero.
  - The path is optional. It starts with `/` and holds only letters, digits, `-`, `.`, `_`, `~`, `/`, and `%` with two hex digits.
  - The characters `@`, `?`, and `#` are not in the grammar. The address holds no userinfo, no query, and no fragment.
  - An address outside the grammar is `E-PLT-055 AddressNotHttpUrl`. The variant and its message hold no address text.
  - `PlcAddress` holds the form as one `static` regex and parses its first group with `PlcHost::parse`:

```text
^https?://([^:/]+)(:(6553[0-5]|655[0-2][0-9]|65[0-4][0-9]{2}|6[0-4][0-9]{3}|[1-5][0-9]{4}|[1-9][0-9]{0,3}))?(/([A-Za-z0-9._~/-]|%[0-9A-Fa-f]{2})*)?$
```

- `PlcLogin` is not a secret. The page and the audit entry show it.
- `PlcPassword` has a hand-written `Debug` that prints `PlcPassword(<redacted>)`. It has no `Display`, no `Serialize`, and no `Clone`. It clears its buffer on drop.
- The password never appears in HTML, a form value, an audit entry, a log line, an error, or `Debug` output (ADR-0154 (h)). Only the connection document of `api.md` 6.5 holds it.

`PlcConnection` (value object, enum) has one shape for each platform family (ADR-0154 (c)):

| Shape | Platforms | Fields |
|---|---|---|
| `S7Comm` | `S7_300`, `S7_1200`, `S7_1500`, with the mode `S7Comm` | `host`, `rack`, `slot` |
| `Endpoint` | Every platform, with a mode other than `S7Comm` | `host`, `port`, `address`, `mode`, optional `login`, and the password |

`Endpoint` never holds the mode `S7Comm`. The shape `S7Comm` holds no mode field, because its mode is always `S7Comm`.

`PlcConnection::for_platform(machine, platform, fields, stored)` is the one constructor. `machine` names the machine in each error. `fields` holds an optional parsed value of each field. `stored` tells whether the record holds a password. A stored password comes with the connection target of the stored record (ADR-0235 (g)). The result holds the `PlcConnection` and a `PasswordPlan`.

The constructor checks in this order and lists every fault in one `PlantErrors` (ADR-0041, ADR-0230 (e)):

1. A field with a value that no mode of the platform uses is `E-PLT-022 ConnectionFieldNotOnPlatform`. This is a rack or a slot on `CodesysIec` or `TwinCat3`.
2. A required field without a value is `E-PLT-023 ConnectionFieldMissing`.
3. A mode that the platform does not permit is `E-PLT-025 CommModeNotOnPlatform`. The mode `Ads` with an address that is not an `AmsNetId` is `E-PLT-026 AddressNotAmsNetId`. The mode `RestApi` with an address outside its grammar is `E-PLT-055 AddressNotHttpUrl`.
4. A field that the platform has and the mode does not use is `E-PLT-028 ConnectionFieldNotInMode`. On an S7 platform, the rack and the slot with `OpcUa` give it. The port, the address, the login, and the password with `S7Comm` also give it. On every platform, a login or a password that the mode does not permit gives it.

`OpcUa` on an S7 platform never gives `E-PLT-025`.

Rules of the platform shape:

- An empty field text is no value. `recipe-web` turns it into no value before `parse`. An empty field that the mode does not use gives no error.
- The request field `comm_mode` on an S7 platform accepts `S7Comm`, `OpcUa`, or an empty text. An empty text means `S7Comm` (ADR-0230 (c)).
- The database stores `S7Comm` as `comm_mode` `NULL` on an S7 row. The system reads such a row as a record in `S7Comm`. No row of release 0.9.0 changes.
- The record holds no data block number. The machine holds it (ADR-0156 (f)). The data block rule of the machine part applies.
- Modes of the platform (ADR-0154 (e), ADR-0230 (b)). The table below lists them. The three S7 platforms have the same modes and the same fields.

| Platform | Modes |
|---|---|
| `S7_300`, `S7_1200`, `S7_1500` | `S7Comm`, `OpcUa` |
| `CodesysIec` | `OpcUa`, `CodesysV3`, `ModbusTcp`, `RestApi` |
| `TwinCat3` | `Ads`, `OpcUa`, `ModbusTcp`, `RestApi` |

- The mode list only grows. The platform `Generic` is not in this table.
- I5 and A31 do not change. An `S7_300` parameter still needs `s7_address`, also when the record has the mode `OpcUa`. No draft rule reads the mode.

Credentials of the mode (ADR-0154 (ea)):

The rules follow the mode and not the platform (ADR-0230 (f)).

| Mode | Login | Password |
|---|---|---|
| `S7Comm` | Refused, `E-PLT-028` | Refused, `E-PLT-028` |
| `OpcUa`, `CodesysV3` | Required, `E-PLT-023` | Required: a new password or a stored one, `E-PLT-023` |
| `Ads`, `RestApi` | Optional | With a login: as `OpcUa`. Without a login: refused, `E-PLT-023` for `login` |
| `ModbusTcp` | Refused, `E-PLT-028` | Refused, `E-PLT-028` |

An S7 record in `OpcUa` reads, keeps, replaces, and clears its password like an IEC record. The editor accepts credentials with an `http://` address of `RestApi`. The adapter decides the transport.

`PasswordPlan` (value object, enum) is `Keep`, `Replace(PlcPassword)`, or `Clear`:

- An empty password field with a stored password gives `Keep` when the connection target does not change. A new password gives `Replace`.
- The connection target is the mode, the host, the port, and the address. The login is not part of it. The constructor compares these four values and never the whole shape `Endpoint` (ADR-0235 (f)).
- The constructor applies the rule where the mode and the login decide that the record uses a password. There, a changed connection target with an empty password field and a stored password gives `E-PLT-058 PasswordForNewTarget` (ADR-0235 (g)).
- A reader of a stored row passes the connection target of that row, so the rule never refuses a stored row (ADR-0235 (i)).
- A mode without credentials gives `Clear`. These modes are `S7Comm` and `ModbusTcp`. The command then deletes the stored ciphertext.
- A change of an S7 record from `OpcUa` to `S7Comm` therefore deletes the stored password. A record in `S7Comm` never holds a password.

### 2.2 Recipe Management

**Recipe** (entity, aggregate root)

| Field | Type | Rule |
|---|---|---|
| `id` | `RecipeId` (UUID) | |
| `machine` | `MachineId` | Exactly one machine (ADR-0010) |
| `reference_number` | `ReferenceNumber` | `[A-Z0-9][A-Z0-9_-]{0,49}`. Folded to upper case. Unique (Assumption A27) |
| `name` | `Text` | Not empty, max 200 chars |
| `versions` | `Vec<VersionHeader>` | Ordered by `number`. `VersionHeader { id, number, state, row_version }`. `state` is a `VersionState`: `LiveDraft`, `Discarded`, `Approved`, or `Retired`. The status and `deleted_at` of the version give it (ADR-0028) |
| `deleted_at` | `Option<Timestamp>` | Soft delete (ADR-0021) |

The root holds headers only. It never loads parameters. `Recipe::approve()`, `Recipe::retire()`, and `Recipe::discard()` change headers and return the outcome. They take the expected row version and return `Optimistic::Conflict` on a mismatch (ADR-0028). The use case persists the outcome through intent methods of the repository.

**Draft** (aggregate)

A `Draft` is the one `RecipeVersion` of a recipe with `status = Draft` and `deleted_at = None`, together with its `Vec<Parameter>`, its creator, and its `DraftEditors`. A recipe has at most one `Draft` (Assumption A7). The parameter commands load and save the `Draft` only. `Draft::load` trusts the stored values and limits. A command checks the parameter that it changes (ADR-0028).

**ApprovedVersion**, **RetiredVersion** (read models)

Immutable views of a version and its parameters. They carry `row_version` so `RetireVersion` keeps its optimistic check.

**RecipeVersion** (entity)

| Field | Type | Rule |
|---|---|---|
| `id` | `RecipeVersionId` (UUID) | |
| `number` | `u32` | Starts at 1. Unique per recipe. Never reused |
| `status` | `VersionStatus` | `Draft`, `Approved`, `Retired` |
| `based_on` | `Option<RecipeVersionId>` | Version of the same recipe that was copied |
| `change_note` | `Text` | Given by the user, also for version 1. Max 4 000 chars |
| `row_version` | `i64` | Optimistic lock token (ADR-0008). The database increments it |
| `content_sha256` | `Option<Sha256>` | Set once at approval over the canonical export content (ADR-0019) |
| `created_by`, `created_at` | `UserId`, `Timestamp` | |
| `updated_at` | `Timestamp` | Last change of the version or of any parameter |
| `approved_by`, `approved_at` | `Option<(UserId, Timestamp)>` | Set once |
| `retired_at` | `Option<Timestamp>` | Set once |
| `deleted_at` | `Option<Timestamp>` | Set once, only on a `Draft` (discard) |

**Parameter** (entity inside `Draft`, snapshot row in every version)

| Field | Type | Rule |
|---|---|---|
| `id` | `ParameterId` (UUID) | Identity of this row in this version |
| `key` | `ParameterKey` (UUID) | The unique identifier of the draft requirement. The server generates it at `AddParameter`. Unique inside a version and stable across the versions of one recipe. Copied when a version is copied (Assumption A40) |
| `unit` | `UnitId` | Live unit of the machine of the recipe |
| `tag` | `ParameterTag` | `[A-Z][A-Z0-9_]{0,63}`. Unique inside one version |
| `name_en` | `Text` | Not empty, max 200 chars |
| `description_en` | `Text` | Not empty, max 4 000 chars |
| `translations` | `Vec<Translation>` | `Translation { lang: LangCode, name, description }`. One per language (ADR-0012) |
| `plc_type` | `PlcTypeId` | Type MUST exist on the platform of the machine. The request names it with a `TypeExpr` (section 2.1) |
| `outdated_type` | `bool` | Derived, not stored. A parameter is outdated when any `plc_type` in its resolved type tree has a successor revision. The tree holds the type itself, every member, and every element type, at any depth |
| `s7_address` | `Option<S7Address>` | Required on `S7_300`. Optional on `S7_1200` and `S7_1500`. Not allowed on `CodesysIec` and `TwinCat3` (Assumption A31) |
| `plc_symbol` | `Option<PlcSymbol>` | Optional on every platform. Unique inside one version when case does not count (I29, Assumption A56) |
| `limits` | `Vec<ProcessLimit>` | At most one per `leaf_path` |
| `value` | `ParameterValue` | JSON tree that matches the `TypeTree` |
| `ordinal` | `u32` | Sort order of the UI inside the unit, `0..=100000`. Not unique. UI only, not exported (`api.md` 6.3) |

`LangCode` (value object): `^[a-z]{2,3}(-[A-Z]{2})?$`, not `en` (Assumption A17). The grammar is the same in every document.

**PlcSymbol** (value object, ADR-0231)

A `PlcSymbol` is the name of the PLC variable of one parameter. The adapter uses it with the modes that address a variable by name, such as `OpcUa` and `Ads`. The editor never checks it against a PLC (R03).

Grammar: 1 to 255 characters. Each character is printable ASCII, from 0x20 to 0x7E. The first character and the last character are not a space. This is the pattern:

```text
^[!-~](?:[ -~]{0,253}[!-~])?$
```

- The reason type is `SymbolReason`. A bad text gives `422 E-WEB-008` for the field `plc_symbol`, as for every value object.
- An empty field text means no symbol. `recipe-web` turns it into no value before `parse`.
- The editor does not parse the parts of a symbol. The grammar holds an ADS symbol such as `MAIN.fbRecipe.nSpeed`. It also holds an OPC UA node text such as `ns=4;s=MAIN.Recipe.Speed`.
- A parameter has one symbol. The adapter derives the member names and the array indexes below it (Assumption A53).
- The symbol is ASCII, so the case rule of the domain equals `lower()` of the unique index (I29).
- No draft rule and no approval rule reads the mode of the connection record. The mode is mutable and outside the version (ADR-0154 (k)).
- `AddParameter` sets the symbol. `UpdateParameterDefinition` sets, changes, or deletes it in a live draft. An empty field text deletes it. `CreateVersion` copies it and `RebindTypeRevision` keeps it.

**ProcessLimit** (value object)

| Field | Type | Rule |
|---|---|---|
| `leaf_path` | `LeafPath` | Resolves to a scalar leaf, or with `[*]` to every element of an array |
| `min` | `Option<Decimal>` | `Numeric`, `Duration`, and `Instant` leaves only. A `Duration` or `Instant` limit is a count of the base unit (section 2.1) |
| `max` | `Option<Decimal>` | Same classes as `min`. `min <= max` when both are set |
| `max_length` | `Option<u16>` | `String` leaves only. `<=` type length |

Rules per class (`LeafClass`, section 2.1):

- A `Numeric`, `Duration`, or `Instant` leaf takes `min` and `max`. A `String` leaf takes `max_length`.
- A `Bool` or `Char` leaf has no limit (Assumption A36). A limit on such a leaf is `LimitNotApplicable`.
- A limit field that does not match the class is also `LimitNotApplicable`, for example `max_length` on an `INT` leaf.
- A process limit MUST be inside the range of the data type. The data type range is not a process limit.
- At approval, every `Numeric`, `String`, `Duration`, and `Instant` leaf MUST have a limit, directly or through `[*]` (Assumption A36). A missing limit is `LimitMissing`.

**ParameterValue** (value object)

A JSON value with the same shape as the `TypeTree`:

- primitive: the JSON form of its `LeafClass` (section 2.1)
- array: JSON array with exactly `(upper - lower + 1)` elements per dimension. The first dimension is the outer JSON level, and the last index changes fastest (ADR-0209 (e)). `ARRAY[1..2,1..3] OF INT` is a JSON array of 2 arrays of 3 elements, and the leaf `[2,1]` is at the JSON position `[1][0]`
- struct: JSON object with exactly the member names

Canonical text per class:

| Class | Canonical text |
|---|---|
| `Numeric` | The decimal text of `Decimal`: no exponent, no trailing zeros, `-0` becomes `0`. `1.5e2` becomes `150` |
| `Duration`, `Instant` | `IecLiteral` converts the literal to the count. The canonical text is the decimal text of the count, for example `93784005` for `T#1d2h3m4s5ms` |
| `String`, `Char` | The string |
| `Bool` | `true` or `false` |

The domain stores a `Numeric`, `Duration`, or `Instant` leaf as a JSON number with its canonical text. The export writes the same text as a JSON string (`api.md` 6.1).

The domain checks every leaf against the data type range and then against the `ProcessLimit` for that leaf.

Size budget (Assumption A26): at most 16 384 leaves per parameter and 262 144 leaves per version. At most 32 768 limit rows and 4 000 parameters per version.

**ApprovalPolicy** (value object)

| Field | Type | Rule |
|---|---|---|
| `separation_of_duties` | `bool` | Default `true` (Assumption A34). The approver cannot be `created_by` of the draft or a member of `DraftEditors` |

`DraftEditors` (value object): the set of users who ran a draft command on the version. The `Draft` loads it with the version. `Draft::check_for_approval` copies the creator and the editors into the token `ApprovalReady`, and `Recipe::approve` checks the rule against the token (ADR-0028).

`Approver` (value object): the identifier and the `Login` of the approving user. `E-RCP-015` names this login.

A draft command is one of the eight parameter commands of section 5.2: `AddParameter`, `UpdateParameterDefinition`, `SetParameterValue`, `ReplaceLimits`, `UpsertTranslation`, `RemoveTranslation`, `RemoveParameter`, and `RebindTypeRevision`. Only these eight commands write `draft_editor`.

### 2.3 Identity and Access

**User** (entity, aggregate root)

| Field | Type | Rule |
|---|---|---|
| `id` | `UserId` (UUID) | |
| `login` | `Login` | Unique, case-insensitive, `[a-z0-9._-]{3,64}` |
| `password_hash` | `PasswordHash` | Argon2id PHC string. Never logged. `Debug` redacts it |
| `role` | `Role` | `Administrator`, `ProcessEngineer`, `Operator`, `ExportClient`. `ExportClient` is the role of a technical account and holds only `VersionExport` and `MachineLinkReport` (A45, ADR-0109 (a), (b), ADR-0227) |
| `is_active` | `bool` | Inactive users cannot log in |
| `session_epoch` | `i64` | Starts at 0. Every increment ends all sessions of the user |
| `must_change_password` | `bool` | `true` after `create-admin`, `CreateUser`, and `ResetPassword`. It stays `false` for an `ExportClient` account (ADR-0109 (d), (e)). Until the user changes the password, the session reaches only the routes listed in `api.md` 7.4 |

**Session** (entity, aggregate root, owned by the application)

| Field | Type | Rule |
|---|---|---|
| `id` | `SessionId` | SHA-256 of the 128-bit cookie token. The token itself is never stored |
| `user` | `UserId` | |
| `epoch` | `i64` | Copy of `session_epoch` at login. Column `session.epoch` (`data-model.md` 3.6) |
| `csrf_token` | `CsrfToken` | New token at login |
| `created_at`, `last_seen_at`, `expires_at` | `Timestamp` | Idle 30 min, absolute 12 h (`reliability.md` 7.11) |

Session rules:

- `Login` creates a new session with a new token and a new id. A session that existed before login is discarded. The use case returns the token, and `recipe-web` sets the cookie.
- Every request loads `role`, `is_active`, `session_epoch`, and `must_change_password` from the user. The request fails with `Unauthenticated` when the user is inactive or when `session.epoch != user.session_epoch`. The session never caches the role.
- `DeactivateUser`, `ResetPassword`, and `SetUserRole` increment `session_epoch`. `ChangeOwnPassword` increments it and then creates a new session for the current request.
- `Logout` deletes the session row.

**LoginThrottle** (value object, `reliability.md` 7.11, Assumption A22)

- After 3 failures per `(login, client_ip)` in 15 minutes, an attempt within `2^(n-3)` seconds after the last failure is `LoginThrottled`. The delay is capped at 60 seconds.
- After 100 failures per `client_ip` in 15 minutes, every attempt from that address is `LoginThrottled`.
- There is no permanent lockout. `UnlockLogin` (Administrator) clears the counters of one login.
- `ThrottlePolicy` is the value object of the four values. It has one constructor `ThrottlePolicy::parse(free_failures, delay_cap, window, address_budget)` and no public `new` (ADR-0215).
- The grammar has three rules. `free_failures` is from 1 to `address_budget` − 1. `delay_cap` is from 1 s to `window`. `window` is from 1 s to 24 h. Each range includes both bounds.
- A value that breaks the grammar returns `E-IDN-012` (`IdentityError::ThrottlePolicyInvalid { field }`). `field` names the field that breaks the grammar.
- Order (ADR-0014): the use case takes an Argon2 permit. A permit timeout returns `E-WEB-009`. T1, under the advisory lock of class 1 on the login (`data-model.md` 1.4), counts the failures, inserts the attempt row with `succeeded = false`, and commits.
- T1 inserts the attempt row only while the per-IP budget is not reached. After that, T1 inserts nothing, and the use case returns `LoginThrottled` from the count alone.
- When the attempt is throttled, the use case releases the permit and returns `LoginThrottled`. Otherwise it runs the password check and releases the permit.
- T2 sets `succeeded = true` and creates the session, or writes a `SecurityEvent`. A failed attempt below the per-IP budget therefore always counts (`data-model.md` 6).
- In read-only mode (Assumption A24), `Login` runs in the same way. T1 inserts the attempt row, and a failed or throttled login writes its `SecurityEvent`. These writes are small and stay inside the reserved margin of `reliability.md` 7.8.
- The response and the timing are the same for an unknown login, an inactive user, and a wrong password (Assumption A42).

`Permission` (value object, enum) lives in `recipe-domain`. The full matrix is in `api.md` section 3. Every use case, also every query use case, checks its permission as its first statement (ADR-0013).

`LastAdministrator` rule: the last active `Administrator` cannot be deactivated or demoted.

### 2.4 Audit

**AuditEntry** (write-only record)

| Field | Type |
|---|---|
| `id` | `i64` (identity) |
| `occurred_at` | `Timestamp` |
| `chain_seq` | `i64` (position in the hash chain, written by the database) |
| `actor` | `Option<UserId>` (`None` only for `create-admin`, the startup settings comparison, and a data migration that changes catalog rows) |
| `action` | `AuditAction` |
| `aggregate_type`, `aggregate_id` | `Text`, `UUID` (the root: `machine`, `recipe`, `app_user`, `app_setting`, or `plc_type` for a global primitive row that a data migration changes) |
| `entity_type`, `entity_id` | `Text`, `UUID` (the changed row) |
| `before`, `after` | `Option<Json>` (a diff object or the full row, by action. See the state rule below) |
| `request_id` | `Uuid` |
| `client_ip`, `session_ref` | `Option<IpAddr>`, `Option<Text>` (prefix of the session id hash) |
| `prev_hash`, `entry_hash` | `Option<Sha256>`, `Sha256` (hash chain, written by the database. `prev_hash` is `None` only for the first row) |

The trigger function `audit_hash_chain` locks the single row of `audit_chain_head`, assigns `chain_seq`, and computes `entry_hash` over a fixed canonical text (ADR-0022, `data-model.md` 4.9).

State rule for `before` and `after` (the same rule as ADR-0005 and `data-model.md` 10):

- Five actions store a diff object of the changed fields: `ParameterDefinitionUpdated`, `ParameterValueSet`, `LimitsReplaced`, `TranslationUpserted`, and `TypeRevisionRebound`. One exception applies. When `ParameterDefinitionUpdated` replaces a type without a tree, it writes both value sections, also for equal sides (ADR-0195).
- Every other action stores the full row of the changed entity as JSON, without `password_hash`. This includes `ParameterAdded` and `ParameterRemoved`. A create stores the row in `after`, a delete stores it in `before`, and an update stores it in both.
- The full row of a parameter holds its limit rows and its translation rows. The full row of a struct holds its member rows (ADR-0029).
- Four actions store a specific state object instead of a row. `UserLoggedIn` and `UserLoggedOut` store `session_ref`. `VersionExported` stores the version id, the schema version, and `content_sha256`. `PlcConnectionExported` stores `machine_id`, `row_version`, the schema version, and the reference number of the recipe (ADR-0154 (j)). The actor of `VersionExported` can be an `ExportClient` account (ADR-0109 (ab)).
- `VersionApproved` adds `allow_outdated` to the full row.

Migrations. Schema migrations and the seed migration `0004_seed_plc_types.sql` write no audit row. `_sqlx_migrations` is the record of schema and seed changes. A later data migration that changes catalog rows writes one audit row per changed row under `SET ROLE audit_owner`. The row has `actor = None` and `request_id` = the UUID of the migration version (`data-model.md` 5.1 and 10).

`AuditAction` (enum): one name per command result, plus `DerivedTypeCreated` for the internal operation and `SettingChanged` for the startup settings comparison. 46 names:

| Context | Actions |
|---|---|
| Plant Model | `MachineCreated`, `MachineRenamed`, `MachineDataBlockSet`, `MachineStringEncodingSet`, `MachineArchived`, `UnitAdded`, `UnitRenamed`, `UnitArchived`, `UdtDefined`, `DerivedTypeCreated`, `PlcConnectionSet` |
| Recipe Management | `RecipeCreated`, `RecipeRenamed`, `RecipeDeleted`, `RecipeRestored`, `VersionCreated`, `DraftDiscarded`, `VersionApproved`, `VersionRetired`, `ParameterAdded`, `ParameterDefinitionUpdated`, `ParameterValueSet`, `LimitsReplaced`, `TranslationUpserted`, `TranslationRemoved`, `ParameterRemoved`, `TypeRevisionRebound` |
| Identity and Access | `UserLoggedIn`, `UserLoggedOut`, `UserCreated`, `UserRoleSet`, `UserDeactivated`, `UserActivated`, `PasswordReset`, `OwnPasswordChanged`, `LoginUnlocked` |
| Export | `VersionExported`, `PlcConnectionExported` |
| Machine Link | `RecipeLoadRequested`, `RecipeLoadClaimed`, `RecipeLoadSucceeded`, `RecipeLoadFailed`, `RecipeLoadCancelled`, `RecipeLoadExpired`, `RecipeLoadReleased` |
| Configuration | `SettingChanged` |

The use case writes the `AuditEntry` in the same transaction as the change (ADR-0005). The `UnitOfWork::commit` method takes a `NonEmpty<AuditEntry>`, so a command without an audit entry does not compile. Section 5 lists the other commit paths. The application role `recipe_app` cannot update or delete audit rows.

**SecurityEvent** (write-only record, Assumption A33)

| Field | Type |
|---|---|
| `id` | `i64` (identity) |
| `occurred_at` | `Timestamp` |
| `kind` | `SecurityEventKind`: `LoginFailed`, `LoginRejectedInactive`, `LoginThrottled`, `CsrfRejected`, `Forbidden`, `Unlock`, `AuditChainBroken` (written by the job `audit_chain_check`). SQL values (`data-model.md` 3.8): `login_failed`, `login_rejected_inactive`, `login_throttled`, `csrf_rejected`, `forbidden`, `unlock`, `audit_chain_broken` |
| `login_hmac` | `Option<Hmac>` (HMAC of the login field, never the plain text. Set when no account matches, and always for `LoginThrottled`) |
| `user` | `Option<UserId>` |
| `client_ip`, `user_agent` | `Option<IpAddr>` (`None` only for `AuditChainBroken`), `Option<Text>` |
| `request_id` | `Uuid` |
| `detail` | `Option<Json>` |
| `count` | `u32` (number of events in the row, at least 1) |

A `SecurityEvent` is written in its own short transaction. It is kept when the request fails.

Events of the kinds `LoginFailed`, `LoginThrottled`, and `CsrfRejected` aggregate per `(client_ip, kind, minute)`. The first event of a minute inserts the row. Each later event of that minute increments `count` (`data-model.md` 3.8). The table is append-only for `recipe_app`, except this increment. Rows are kept 400 days. Then the function `security_event_purge()` deletes them in batches (ADR-0022, `data-model.md` 4.12).

A change of a configuration value, for example `approval.separation_of_duties`, is not a security event. The startup settings comparison writes it as the audit action `SettingChanged` (`reliability.md` 7.12).

### 2.5 Machine Link

The module `machine_link` of `recipe-domain` holds the types of the adapter link (Assumption A55, ADR-0227). An external adapter sends status reports and claims load requests over HTTPS. The editor opens no connection to an adapter or to a PLC (Assumptions A47, A55). The PLC interlock decides each load.

The link state and the load request are child rows of the machine. `data-model.md` 3.19 and 3.20 give their columns and the rules of their writes. The errors of this module are variants of `LinkError` with the prefix `E-LNK` (`reliability.md` 1.2).

**Link state** (record, one per machine)

The link state holds the last applied status report for one machine. It is operational state, not plant or recipe data, so a status report writes no audit entry (ADR-0227). The effective link state is `no_link` when the machine has no row or a stale row. Otherwise it is the stored `MachineState`. Only queries compute the effective link state.

`MachineState` (value object, enum): `ReadyForChangeover`, `Running`, `Stopped`, `Fault`. The text forms are `ready_for_changeover`, `running`, `stopped`, and `fault`. `MachineState::parse` accepts only these four texts. `no_link` is an effective link state, not a variant, and no write stores it.

`AdapterRunId` (value object): the UUID of one run of the adapter. The adapter makes a new value at each start. `AdapterRunId::parse` accepts only a UUID.

`ReportSeq` (value object): the number of a status report in one run of the adapter. The range is 0 to `i64::MAX`. The adapter adds one for each sent report, also for a resent report. `ReportSeq::parse` refuses a negative value and a value above `i64::MAX`.

**LoadRequest** (entity, child of `Machine`)

A `LoadRequest` asks the adapter to load one whole approved version into the PLC of one machine. A person makes it with `RequestRecipeLoad`. The adapter claims it and reports its result. A request is business history, and no command deletes it (ADR-0227).

`LoadRequestId` (value object): the UUID of one load request. The server makes a new value at each render of the load form. `RequestRecipeLoad` stores it as the primary key, so a retry of a lost answer finds the stored request. `LoadRequestId::parse` accepts only a UUID. A malformed or unknown path value `{request_id}` gives `404 E-LNK-004` on an adapter route and `404 E-WEB-005` on a UI route (`api.md` section 1).

`LoadRequestState` (value object, enum): the seven stored states `Pending`, `Claimed`, `Succeeded`, `Failed`, `Cancelled`, `Expired`, `Released`. The text forms are the names in snake_case. Section 3 holds the transition table.

Effective states of a load request:

- A stored `Pending` request is in the effective state `expired` from its `claim_deadline`. `expired` means that the load did not start.
- A stored `Claimed` request is in the effective state `unknown` from its `result_deadline`. This `unknown` means that the result did not come. No write stores it.
- Every other effective state equals the stored state.
- A deadline is in the past when `now()` of the transaction is equal to or later than the deadline (`data-model.md` 1.1).
- An active request is a request in the effective state `pending`, `claimed`, or `unknown`. A request with an unknown result therefore blocks the machine.
- A finished request is a request in the stored state `Succeeded`, `Failed`, `Cancelled`, `Expired`, or `Released`, or in the effective state `expired`.
- The finish time is `reported_at` for `Succeeded` and `Failed`, `ended_at` for `Cancelled` and a stored `Expired`, and `released_at` for `Released`.
- The finish time of a request in the effective state `expired` is its `claim_deadline`.
- The last finished request of a machine has the latest finish time. A tie takes the later `requested_at`, then the higher `LoadRequestId`.

Result of a load:

- A success carries the outcome `succeeded` and a `content_sha256`. The hash is a `Sha256` of the module `export`.
- A failure carries a `LoadFailureReason`, a `WrittenExtent`, and an optional `VendorCode`. The result holds no free text.
- A success with a `content_sha256` other than the hash of the request becomes a failure with `HashMismatch` and `WrittenExtent::All`.

`LoadFailureReason` (value object, enum): `MachineNotReady`, `InterlockRefused`, `PlcUnreachable`, `WriteFailed`, `VerifyFailed`, `DocumentChanged`, `AdapterRestarted`, `Other`, `HashMismatch`. The text forms are the names in snake_case. `LoadFailureReason::parse` accepts the eight reasons of the adapter and refuses `hash_mismatch`. Only the editor sets `HashMismatch`.

`WrittenExtent` (value object, enum): `None`, `Partial`, `All`, `Unknown`. The text forms are `none`, `partial`, `all`, and `unknown`. It states how much of the version the adapter wrote before the failure.

`WrittenExtent::Unknown` states that the adapter does not know how much it wrote, for example after a crash during a write. It is not the effective state `unknown` of a load request.

`VendorCode` (value object): the error code of the PLC or of its protocol library, a `u32` from 0 to 4294967295. `VendorCode::parse` refuses a negative value and a value above 4294967295. The panel shows it as a number.

## 3. Invariants and their mechanism

| # | Invariant | Mechanism in domain | Mechanism in database |
|---|---|---|---|
| I1 | A recipe has at most one `Approved` version | `Recipe::approve()` retires the current approved header in the same call | Partial unique index `recipe_version_one_approved` on `(recipe_id) WHERE status = 'approved'` |
| I2 | `Approved -> Retired` when another version becomes `Approved` | Same call as I1. One domain operation | Both updates and the audit rows are in one transaction |
| I3 | A change of type, limit, revision, address, PLC symbol, unit, translation, or value happens only in a live `Draft` | `Draft` is the only aggregate with parameter methods. A command on a non-draft version returns `VersionNotEditable` | Trigger function `enforce_version_mutable` on `parameter`, `parameter_limit`, `parameter_translation` (`E-RCP-030`, `E-RCP-031`). It takes `FOR SHARE` on the version |
| I4 | A new version is a live `Draft`. A version that is not `Draft` changes only its status fields | `Recipe::create_version()` adds a live draft with `row_version` 1. `Recipe::retire()` changes `status` and `retired_at` only | Trigger function `recipe_version_insert_draft` (`E-RCP-037`, ADR-0169) refuses a new version with a status other than `draft`, a `row_version` other than 1, or a `deleted_at`. Trigger function `recipe_version_transition` (`E-RCP-033`): allows `draft -> approved`, `approved -> retired`, `deleted_at` on a draft. It always freezes `id`, `recipe_id`, `plc_platform`, `number`, `based_on_version_id`, `created_by`, `created_at`. After approval it also freezes `approved_by`, `approved_at`, `change_note`, `content_sha256` |
| I5 | An `S7_300` parameter has an address. An `S7_1200` or `S7_1500` parameter may have one. A `CodesysIec` or `TwinCat3` parameter has none. A PLC symbol does not change this rule (I29) | `Draft::add_parameter()` and `Draft::set_definition()` return `S7AddressRequired` or `S7AddressNotAllowed` (ADR-0028) | `CHECK parameter_s7_address_platform` enforces the three cases. Composite FK `parameter_version_platform` copies the platform |
| I6 | The type of a parameter exists on the platform of the machine | `EnsureDerivedType` returns `E-PLT-013 DerivedTypeInvalid` for a `TypeExpr` that is not on the platform. `DefineUdt` is the exception: it reports a member type that is not on the platform as `E-PLT-006 MemberTypeNotOnPlatform`. ADR-0148 and ADR-0177 refuse an array of an array on the S7 platforms. The rule runs only on a type text that a command writes (ADR-0148 (c)). The nesting limit of ADR-0179 and the Siemens reserved names of ADR-0186 run the same way. `EnsureDerivedType`, the snapshot check, and the export accept a stored type of this kind (ADR-0148 (e) to (g)). `E-RCP-013 TypeNotOnPlatform` is only an item inside `E-RCP-020 ValidationFailed`: the snapshot check reports a stored parameter whose type is no longer on the platform | Trigger function `enforce_type_platform` on `parameter` (`E-PLT-031`, `E-PLT-032`) |
| I7 | A value matches its type tree and its limits | `ParameterValue::parse(json, &TypeTree)` builds the value. `ParameterValue::check(&TypeTree, &[ProcessLimit])` checks the limits | Not enforced. JSONB is opaque. `CHECK parameter_value_size` bounds the size |
| I8 | A struct has no cycle. Two revisions of one struct are the same type (ADR-0038) | `TypeTree::resolve()` returns `TypeCycle` for a cycle of identifiers. `DefineUdt` also returns it when a struct name occurs twice on one path of the new tree | Not enforced |
| I9 | Unit path has 1 to 5 segments, each `1..=64` | `UnitPath::parse()` | `CHECK unit_path_format` |
| I10 | A unit has its parent in the same machine, and the parent path exists | `Machine::add_unit()` | Composite FK `unit_parent_exists (machine_id, parent_path) REFERENCES unit (machine_id, path)`. `parent_path` is a generated column. There is no `parent_id` column |
| I11 | `reference_number` is unique. `machine.code` is unique among live machines | Repository returns `DuplicateReference` or `DuplicateMachineCode` | `UNIQUE recipe_reference_unique`. Partial unique index `machine_code_live_unique` on `(code) WHERE archived_at IS NULL` |
| I12 | Two users cannot overwrite the same `Draft` | Use case compares `row_version` after `recipe_version FOR UPDATE` and returns `ConcurrentEdit` on a mismatch. Then, after the domain check, it runs the touch statement (`data-model.md` section 6). `Recipe::approve()`, `retire()`, and `discard()` also compare it and return `Optimistic::Conflict` (ADR-0028) | Lock order `recipe FOR UPDATE -> recipe_version FOR UPDATE`. Compare after `FOR UPDATE`, then touch. The trigger function `bump_row_version` increments the token |
| I13 | Every command has an audit entry, except the cases of section 5. An `ApproveVersion` that returns `AlreadyApproved` and a failed or throttled `Login` write none. A repeated `RequestRecipeLoad`, `ClaimLoadRequest`, `ReportLoadResult`, `CancelRecipeLoad`, or `ReleaseRecipeLoad` changes nothing and writes none (section 5.6). The status report `ReportMachineState` with its lease is not a command and writes no entry (ADR-0227) | `UnitOfWork::commit(NonEmpty<AuditEntry>)`. A path without an entry makes no `UnitOfWork` commit. `ReportMachineState` writes through `MachineLinkStore::record` (section 5) | `recipe_app` has `SELECT` on `audit_log` and column `INSERT` on eleven columns of it (ADR-0098). Hash chain trigger function `audit_hash_chain` with the row lock on `audit_chain_head`. The nightly check recomputes every hash and reports a break as `E-AUD-002` |
| I14 | Deleting a recipe does not destroy history | `Recipe::delete()` sets `deleted_at`. `RecipeHasApprovedVersion` when an approved version exists | No `DELETE` grant on `recipe`, `recipe_version` for `recipe_app` |
| I15 | The unit of a parameter is in the machine of the recipe | `Draft::add_parameter()` and `Draft::set_definition()` take a `LiveUnit`, which only `LiveUnits::require()` creates. A unit of another machine gives `E-PLT-020` (ADR-0028) | Trigger function `enforce_unit_machine` on `parameter` (`E-RCP-032`) |
| I16 | Separation of duties at approval | `Recipe::approve(ApprovalReady, expected_row_version, &Approver, &ApprovalPolicy)` returns `ApproverEditedDraft`. The token holds the creator and the `DraftEditors` (ADR-0028) | Table `draft_editor` written by every draft command. Not enforced by trigger |
| I17 | At approval every numeric, string, duration, and instant leaf has a limit. A bool or char leaf has none | `Draft::check_for_approval()` returns one `LimitMissing` entry for each leaf in the `RecipeErrors` of a `DraftError` (ADR-0027) | Not enforced |
| I18 | Size budgets (A26) | `Draft::set_value()` and `Draft::add_parameter()` return `SizeBudgetExceeded` | Statement trigger function `version_size_budget` on `parameter` and `parameter_limit` (`E-RCP-035`, `E-RCP-036`) |
| I19 | A draft references only live units, a live machine, and a non-deleted recipe | The whole-snapshot check `VersionSnapshot::check(&Recipe, &LiveUnits, &TypeTrees)` runs in `CreateVersion`, and `Draft::check_for_approval(&LiveUnits, &TypeTrees, allow_outdated)` runs it in `ApproveVersion` (ADR-0028). It returns `E-RCP-020 ValidationFailed` with the list. The eight draft commands check one parameter and return the specific code, for example `E-PLT-009 UnitArchived`, `E-PLT-013 DerivedTypeInvalid`, or `E-RCP-012 RecipeDeleted` | `SELECT ... FROM recipe FOR UPDATE` with `deleted_at IS NULL`. It is the first statement after the `machine` lock when the command takes a `machine` lock. Otherwise it is the first statement. `AddParameter` and `UpdateParameterDefinition` take `FOR SHARE` on the unit row. `CreateVersion` takes `FOR SHARE` on the unit rows of the base version and checks `archived_at` again. `ArchiveUnit` takes `machine FOR NO KEY UPDATE`, then `FOR UPDATE` on the unit rows. Every command that adds a reference to a unit takes `machine FOR SHARE` first (ADR-0015) |
| I20 | S7 addresses do not overlap and are aligned, on every platform that has an address (A31) | `Draft::check_s7_layout(&TypeTrees, &[ParameterKey])` returns `S7AddressOverlap` or `S7AddressMisaligned`. A command reports only an overlap that holds a parameter that it writes (ADR-0149). The export check reports every overlap as a rule fault | `CHECK parameter_s7_address_format` checks the grammar only |
| I21 | The platform of a machine does not change after its first recipe | No command changes `plc_platform` of a machine with a recipe | Trigger function `machine_platform_frozen` (`E-PLT-030`). Composite FK `recipe_machine_platform` |
| I22 | A `PlcType` row and its members never change. A struct has at least one member | `DefineUdt` creates a new revision. It returns `StructHasNoMembers` for an empty struct | Trigger function `plc_type_immutable` (`E-PLT-033`, `E-PLT-034`, `E-PLT-035`). Constraint trigger function `plc_type_struct_has_member` (`E-PLT-036`) |
| I23 | A machine code, a unit path, and a reference number do not change while a non-draft version references them | No command changes these identifiers | Trigger function `freeze_identifiers` (`E-PLT-037`, `E-PLT-038`, `E-RCP-034`). Column grants withhold `UPDATE` on these columns |
| I24 | A machine has at most one active load request. A request in the effective state `unknown` is active, so it blocks the machine (ADR-0227) | `RequestRecipeLoad` computes the effective state under the `machine` lock and returns `E-LNK-003` for an active request. `ArchiveMachine` returns `E-LNK-003` for a request in the effective state `claimed` or `unknown` (section 5.6) | Partial unique index on `load_request (machine_id)` for the stored states `pending` and `claimed` (`data-model.md` 3.20). A second such row gives `23505`. The effective state `unknown` is a stored `claimed`, so the index covers it |
| I25 | A load request changes its stored state only along the transition table below | Each use case of section 5.6 reads the request under its lock and computes the effective state with `now()` of its transaction. It then applies the first rule that matches. No write stores `unknown` | Trigger function `load_request_insert` requires a new row in `pending` (`E-LNK-031`). Trigger function `load_request_transition` refuses a pair outside the table (`E-LNK-030`). It checks no deadline (`data-model.md` 4.15, 4.16) |
| I26 | A load request is business history. Its identity columns (`data-model.md` 3.20) never change. Its claimant columns never change after the claim, and its release columns never change after the release | No command deletes a request or writes an identity column. `ClaimLoadRequest` sets the claimant columns once. `ReleaseRecipeLoad` sets the release columns once, and a late result keeps them | No `DELETE` grant on `load_request` and no `UPDATE` grant on an identity column for `recipe_app`, so such an update gives `42501`. Trigger function `load_request_transition` covers a writer with the grant (`E-LNK-033`, `E-LNK-037`) |
| I27 | The columns of a load request fit its stored state. A stored outcome fits its received body. A lease never makes `result_deadline` earlier | Each transition of section 5.6 sets only the columns of its new state. `ReportLoadResult` stores a success with another `content_sha256` as a failure with `HashMismatch` and `WrittenExtent::All` (section 2.5). A lease writes `GREATEST(result_deadline, now() + machine_link.result_timeout)` | Trigger function `load_request_insert` (`E-LNK-031`). Trigger function `load_request_transition` (`E-LNK-034`, `E-LNK-035`, `E-LNK-036`). `CHECK` constraints limit `reason`, `written`, and the received body (`data-model.md` 3.20) |
| I28 | The version of a load request belongs to a recipe of the machine of the request | `RequestRecipeLoad` takes the machine of the request from the recipe of the version (section 5.6) | Trigger function `load_request_insert` (`E-LNK-032`). It runs after the check of `E-LNK-031` (`data-model.md` 4.15) |
| I29 | Two parameters of one version never have the same PLC symbol when case does not count (ADR-0231 (d), (e)) | `Draft::add_parameter()` and `Draft::set_definition()` return `DuplicatePlcSymbol` (`E-RCP-059`). The check ignores the case of the letters `A` to `Z` | Unique index `parameter_plc_symbol_ci_unique` on `parameter (recipe_version_id, lower(plc_symbol)) WHERE plc_symbol IS NOT NULL`. `CHECK parameter_plc_symbol_format` holds the grammar of `PlcSymbol` |

Transition table of a load request (I25, ADR-0227). Section 2.5 defines the stored states and the effective states. `data-model.md` 4.16 gives the columns of each stored state and the order of the trigger rules.

| From | To | By |
|---|---|---|
| (new) | `Pending` | `RequestRecipeLoad` |
| `Pending` | `Claimed` | `ClaimLoadRequest`, before `claim_deadline` |
| `Pending` | `Cancelled` | `CancelRecipeLoad` or `ArchiveMachine` of the machine, before `claim_deadline` |
| `Pending` | `Expired` | `RequestRecipeLoad` or `ArchiveMachine` of the machine, from `claim_deadline` |
| `Claimed` | `Claimed` with a new `result_deadline` | A lease: a status report of the claimant that names the claim |
| `Claimed` | `Succeeded`, `Failed` | `ReportLoadResult` |
| `Claimed` | `Released` | `ReleaseRecipeLoad`, from `result_deadline` |
| `Released` | `Succeeded`, `Failed` | A late `ReportLoadResult` |

- No other pair exists. `Succeeded`, `Failed`, `Cancelled`, and `Expired` are end states.
- A `Released` request is not active. A late result still moves it to `Succeeded` or `Failed` and keeps its release columns.
- The deadlines are rules of the use cases, not of the trigger. "From a deadline" means that `now()` of the transaction is equal to or later than the deadline (section 2.5).

## 4. Version state machine

```mermaid
stateDiagram-v2
    [*] --> Draft : CreateVersion(based_on?)
    Draft --> Draft : AddParameter / SetParameterValue / ReplaceLimits / RebindTypeRevision / ...
    Draft --> Approved : ApproveVersion (Administrator or ProcessEngineer, not an editor)
    Draft --> Discarded : DiscardDraft / DeleteRecipe
    Approved --> Retired : ApproveVersion(other draft) / RetireVersion (Administrator)
    Retired --> [*]
    Discarded --> [*]
    note right of Approved
        Immutable.
        0 or 1 per recipe.
        content_sha256 set.
        Loadable export.
    end note
    note right of Retired
        Immutable.
        Any version can be
        copied into a new Draft.
    end note
```

Rules:

- Transitions that do not exist: `Retired -> Approved`, `Approved -> Draft`, `Retired -> Draft`. The trigger function `recipe_version_transition` rejects them.
- `Discarded` is `Draft` with `deleted_at` set. It is not a status value. `VersionState` names the four states `LiveDraft`, `Discarded`, `Approved`, and `Retired`. `VersionState::apply` is the one transition function (ADR-0028).
- `RetireVersion` without a replacement exists for the Administrator (Assumption A28).
- `CreateVersion` accepts any version of the recipe as its base, also a discarded draft. Without a base, the draft has no parameters (ADR-0028).
- Idempotent approve: when the version is already `Approved` and `row_version == expected + 1`, `ApproveVersion` returns `AlreadyApproved` and writes no audit entry. The check of the draft before the transaction gives its own code, also with a stale `row_version`. Under the locks, `Recipe::approve()` checks the deleted recipe (`E-RCP-012`), then the idempotent case, then the row version, then the transition (`api.md` section 4).
- Outdated type: A parameter is outdated when any `plc_type` in its resolved type tree has a successor revision. The tree holds the type itself, every member, and every element type, at any depth. The parameter shows `outdated_type = true`. The engineer creates a draft and runs `RebindTypeRevision`. Approved and Retired versions keep the old revision (Assumption A29).
- Approval of outdated parameters: `ApproveVersion` returns `TypeRevisionOutdated` when a parameter of the draft is outdated, unless the request carries `allow_outdated = true`. The check runs before the transaction and again after the locks inside it. A revision that commits between the two runs therefore also stops the approval. The audit entry `VersionApproved` records the flag (Assumption A29, ADR-0018).

## 5. Domain operations

Each command is one use case in `recipe-app`. There are 42 command use cases in sections 5.1 to 5.4 and 5.6. The status report `ReportMachineState` of section 5.6 is an adapter report, not a command. It is a use case and checks its permission first (ADR-0227). `EnsureDerivedType` is an internal operation, not a use case (section 5.1). The six supervised jobs and the startup settings comparison `CompareSettings` are internal operations too (`api.md` 3.2, ADR-0060).

Each command writes one or more `AuditEntry` rows, except on these paths (I13). An `ApproveVersion` that returns `AlreadyApproved` writes none (section 4). A failed or throttled `Login` writes a `SecurityEvent` and no `AuditEntry`. A repeated `RequestRecipeLoad`, `ClaimLoadRequest`, `ReportLoadResult`, `CancelRecipeLoad`, or `ReleaseRecipeLoad` changes nothing and writes none (section 5.6).

In read-only mode (Assumption A24), every command except `Login`, `Logout`, `ExportVersion`, `ExportPlcConnection`, and `ReportLoadResult` returns `E-WEB-006` and writes nothing (ADR-0154 (l), ADR-0227). The adapter report `ReportMachineState` also applies, with its lease and no audit entry. The gate layer of `recipe-web` refuses `ClaimLoadRequest` with `E-WEB-006` before the Basic check, so a load does not start (ADR-0227).

Every command except `Login` returns `E-WEB-002 Forbidden` when the matrix of `api.md` 3.3 denies the role of the user. Every command can return `E-AUD-001 AuditWriteFailed` from the audit insert at the commit, except on a path without an `AuditEntry`. A command can read random bytes for an identifier, a session token, a CSRF token, or a one-time password. A failed read gives `E-WEB-011 TaskFailed`. The identifier includes the identifier of `EnsureDerivedType` (ADR-0195).

A path value or a request field that fails its parse gives its error before the use case (`reliability.md` 4.3). `api.md` 1 gives the code of each path value. The field `unit_path` gives `E-PLT-017` for a malformed text and `E-PLT-002` for more than five segments.

A draft command can read a stored part that it does not write. When that part fails the earlier rule set, it is a storage defect (ADR-0120 (j)). The command then gives `E-DB-008` and writes nothing (ADR-0195). The part of the request keeps the code of its rule. `ApproveVersion` and the query `GetApprovalPreview` load the draft too. Two stored parameters with one tag, key, or identifier give `E-DB-008` there (ADR-0195).

Each command runs in one READ COMMITTED transaction, except `Login` and `ChangeOwnPassword`. `Login` and `ChangeOwnPassword` use two transactions, T1 and T2 (ADR-0035 (b)). The bootstrap of `create-admin` is the one SERIALIZABLE command (ADR-0096 (h)). Before its transaction, `RequestRecipeLoad` reads its `load_request_id` in a short `READ COMMITTED READ ONLY` read (section 5.6).

Lock order (ADR-0015): `machine` → `recipe` → `recipe_version` → `unit` → children. A command takes only the locks that it needs, always in this order:

- `RenameMachine`, `SetMachineDataBlock`, `SetMachineStringEncoding`, `ArchiveMachine`, `RenameUnit`, `ArchiveUnit`, and `SetPlcConnection` take `machine FOR NO KEY UPDATE` first.
- `SetPlcConnection` then takes `plc_connection FOR UPDATE`. `ExportPlcConnection` takes `machine FOR SHARE` and then `plc_connection FOR SHARE` (ADR-0154).
- `ArchiveMachine` then takes every recipe of the machine `FOR UPDATE`, and then the active `load_request` `FOR UPDATE` (ADR-0227).
- `machine_link_state` and `load_request` are child rows of the machine. `machine_link_state` comes before `load_request` (ADR-0227).
- `RequestRecipeLoad`, `CancelRecipeLoad`, and `ReleaseRecipeLoad` take `machine FOR NO KEY UPDATE` first. `ClaimLoadRequest` takes `machine FOR SHARE` first. `ReportLoadResult` takes no machine lock. Section 5.6 gives their other locks.
- `AddUnit`, `CreateRecipe`, `RestoreRecipe`, `CreateVersion`, `AddParameter`, `UpdateParameterDefinition`, `RebindTypeRevision`, and `DefineUdt` take `machine FOR SHARE` first. `DefineUdt` then takes the advisory locks of section 5.1.
- A recipe command reads `recipe.machine_id` without a lock before it locks the machine. The column never changes.
- Every recipe command except `CreateRecipe` then takes `recipe FOR UPDATE` and requires `deleted_at IS NULL`. `RestoreRecipe` requires `deleted_at IS NOT NULL`. A draft command then takes `recipe_version FOR UPDATE`.
- `AddParameter` and `UpdateParameterDefinition` then take `FOR SHARE` on the unit row. Every caller of `EnsureDerivedType` takes its class-2 advisory locks last, before its first `plc_type` insert (section 5.1). `CreateVersion` takes `FOR SHARE` on the unit rows of the base version after the recipe lock and checks `archived_at` again (I19).
- The foreign key `plc_type.machine_id` takes `FOR KEY SHARE` on a machine row that the command already holds. The insert of a derived type therefore waits for no other transaction.
- A statement that locks several rows of one table orders them by `id`, and `app_user` rows are locked `FOR NO KEY UPDATE` (`data-model.md` 6).

Every draft command also writes `draft_editor` and compares `row_version`. Every draft command can also return `E-WEB-005 NotFound` (a malformed `{ref}`, `{n}`, or `{key}`, or no recipe or version for the URL).

The touch, the `SELECT` of the parameter identifier, and a write of a `parameter` or `parameter_translation` row give `E-DB-008` when they find no row. The locks of the machine, the recipe, and the version, and the read of the live units, also give `E-DB-008` when they find no row (ADR-0195). `INSERT parameter` without a version row gives `E-DB-007` instead (`data-model.md` 6). The error column and the shared sentences of this section give the complete error set of each command. The exception is the code of a storage defect at a site of the section "Gaps outside this ADR" of ADR-0195.

Commit paths. Each write goes through one port of `recipe-app` (ADR-0015, ADR-0227):

| Port | Operations |
|---|---|
| `UnitOfWork::commit(NonEmpty<AuditEntry>)` | Every command of sections 5.1 to 5.4 and 5.6, except the `Login` steps and the `UnlockLogin` step below. `Login` T2 on success (`UserLoggedIn`). `Logout` (`UserLoggedOut`). `ExportVersion` (`VersionExported`). `ExportPlcConnection` (`PlcConnectionExported`). The startup settings comparison `CompareSettings` (`SettingChanged`, `actor = None`). It writes the rows of `app_setting` through `SettingRepository` of the transaction, also in read-only mode (ADR-0061 (e)). The subcommand `create-admin` (`UserCreated`, `actor = None`) |
| `SecurityEventSink::record(SecurityEvent)` | Its own short transaction, with no audit entry. `Login` T2 on failure, a throttled `Login`, a `Forbidden` result, a CSRF rejection, the `unlock` event after the commit of `UnlockLogin`, and the job `audit_chain_check`. A failed or throttled Basic check also writes its row (ADR-0109 (m)). The row `audit_chain_broken` of that job holds the `request_id` of the run (ADR-0060 (s)). An aggregated kind increments `count` (section 2.4). A failed or throttled `Login` writes its row also in read-only mode. A lost event of the detached span below fails none of the four use cases (ADR-0130 (a), ADR-0172 (p), (q)). |
| `LoginAttemptStore` | `Login` T1 counts the failures and inserts the attempt under the advisory lock, below the per-IP budget, also in read-only mode. `Login` T2 on success marks the attempt inside the `UnitOfWork` transaction. T2 of the Basic check (`confirm_basic`) marks the attempt without a `UnitOfWork`. It writes no audit entry, creates no session, and runs also in read-only mode (ADR-0109 (m)). A wrong current password in `ChangeOwnPassword` also inserts an attempt |
| `MachineLinkStore::record` | The adapter report `ReportMachineState`, in its own short transaction, with no audit entry, also in read-only mode. It upserts the link state of each applied entry and writes the lease of each named claim (section 5.6). It is the fifth write port. It is a store write like `LoginAttemptStore`, not a `UnitOfWork` commit (ADR-0227) |
| `MaintenanceStore` | The job `cleanup`. It deletes expired sessions and old `login_attempt` rows in batches of `login_attempt.purge_batch`, and it calls `security_event_purge()` once per batch. `reliability.md` 2.4 gives the interval of each delete (ADR-0060 (l)). The job `audit_chain_check` records `audit.last_check_seq` and `audit.last_check_at` in `app_setting`. The job `heartbeat` records `heartbeat.last_at` in `app_setting`. No audit entry |

Detached span (ADR-0172). `Login`, `ChangeOwnPassword`, `UnlockLogin`, and the Basic check of `AuthenticateBasic` can commit a step and then write a security event. A dropped request future does not lose that event:

1. The request future takes the `HashGate` permit or the Basic permit, so the gate wait stays cancellable. `UnlockLogin` takes no permit (ADR-0172 (h)).
2. After the permit and before the first transaction, the request future takes a slot of `identity.detached_tasks` (ADR-0173 (s)). A late slot gives `E-WEB-009`, and nothing commits (`reliability.md` 1.1, ADR-0172 (w)).
3. The request future moves the permit and the slot into a detached task (ADR-0172 (i)).
4. The task runs the span from the first transaction to the write of the security event. For `UnlockLogin`, the span is the commit of `LoginUnlocked` and the event `unlock`.
5. The task sends its judge result through a `oneshot`. Then the request future runs T2 of `Login`, `replace` of `ChangeOwnPassword`, or the step after the judge of the Basic check (ADR-0172 (j), (k)).
6. After a passed judge of `Login` or of the Basic check, the task keeps its slot and waits for the verdict of T2 (ADR-0173 (c), (d)).
7. On a T2 refusal, the request future sends the event to the task and waits for the end of the write. On a grant, the task ends with no write (ADR-0173 (e) to (g)).
8. When the receiver is closed, the task skips that step, because no future waits for it. An `Err` result then gives one `WARN` line (ADR-0172 (l), ADR-0173 (m)).

The four use cases share one function that writes the event. A failed write gives the one `WARN` line of the task (`reliability.md` 1.1). The use case then gives the answer that it gives without the fault (ADR-0172 (m) to (q)). A panic of the task gives `E-WEB-011` (`reliability.md` 2.4 rule 7). A drop during an await of T2 before its decision writes no event (ADR-0173 (k)).

The jobs and the health router also use ports that write nothing to the database (ADR-0060 (a) to (f)):

| Port | Adapter | Operations |
|---|---|---|
| `AuditChainReads` | `recipe-db` | The job `audit_chain_check` reads the head and the batches of `data-model.md` 4.9 |
| `OperationsReads` | `recipe-db` | The job `alerts` reads every value of one run in one `READ ONLY` transaction |
| `ReadinessProbe` | `recipe-db`, on the health pool | `/readyz` runs the readiness check of `reliability.md` 7.2 |
| `DiskSpace` | `recipe-server` | The job `disk_check` reads the free space of a volume |
| `BackupDirectory` | `recipe-server` | The job `alerts` reads the time of the newest complete backup set |
| `CheckResults` | `recipe-server` | The job `alerts` reads the newest result of each weekly check (ADR-0151 (r)) |
| `AlertWebhook` | `recipe-server` | The job `alerts` sends one `POST` for each active condition (ADR-0063) |
| `ReadOnlySwitch` | `recipe-web::ReadOnlyMode` | The job `disk_check` turns read-only mode on and off |

Each port has an in-memory adapter for the tests. Each job is one iteration `run_once` in `recipe-app`. `recipe-server` runs the loop.

### 5.1 Plant Model

| Command | Aggregate | Result | Errors |
|---|---|---|---|
| `CreateMachine` | Machine | New machine with unit `U1`, the `db_number`, and the `string_encoding` of the request (section 2.1) | `E-PLT-001 DuplicateMachineCode`, `E-PLT-024 DataBlockOutOfRange`, `E-PLT-050 DataBlockMissing`, `E-PLT-051 DataBlockNotOnPlatform`, `E-PLT-053 StringEncodingNotOnPlatform` |
| `RenameMachine` | Machine | New `name`. The id of the live machine must equal the sent `machine_id` (ADR-0239 (b)) | `E-PLT-010 MachineArchived`, `E-PLT-059 MachineFormMismatch` |
| `SetMachineDataBlock` | Machine | New `db_number` of a live S7 machine. The id of the live machine must equal the sent `machine_id` (ADR-0239 (b)). No `row_version` compare, as `RenameMachine`. Locks: `machine FOR NO KEY UPDATE`. Audit entry `MachineDataBlockSet` (ADR-0156 (e)) | `E-PLT-010 MachineArchived`, `E-PLT-024 DataBlockOutOfRange`, `E-PLT-050 DataBlockMissing`, `E-PLT-051 DataBlockNotOnPlatform`, `E-PLT-059 MachineFormMismatch` |
| `SetMachineStringEncoding` | Machine | New `string_encoding` of a live machine without a version row (section 2.1, ADR-0202). The id of the live machine must equal the sent `machine_id` (ADR-0239 (b)). No `row_version` compare, as `RenameMachine`. Locks: `machine FOR NO KEY UPDATE`. Audit entry `MachineStringEncodingSet` | `E-PLT-010 MachineArchived`, `E-PLT-053 StringEncodingNotOnPlatform`, `E-PLT-054 StringEncodingFrozen`, `E-PLT-059 MachineFormMismatch` |
| `ArchiveMachine` | Machine | `archived_at` set. A `Pending` load request of the machine becomes `Cancelled` before its `claim_deadline` and `Expired` from it, with its own audit entry (section 5.6). The id of the live machine must equal the sent `machine_id` (ADR-0239 (b)). | `E-PLT-011 MachineHasDraft`, `E-LNK-003` (a load request in the effective state `claimed` or `unknown`), `E-PLT-059 MachineFormMismatch` |
| `AddUnit` | Machine | New unit under a live parent. Locks: `machine FOR SHARE`, then the parent `unit FOR SHARE`. The id of the live machine must equal the sent `machine_id` (ADR-0239 (b)). | `E-PLT-002 UnitDepthExceeded`, `E-PLT-003 ParentNotFound` (the foreign key `unit_parent_exists`, second line), `E-PLT-004 DuplicateUnitPath`, `E-PLT-009 UnitArchived` (parent), `E-PLT-010 MachineArchived`, `E-PLT-017 InvalidUnitPath` (`parent_path` or `segment`), `E-PLT-059 MachineFormMismatch` |
| `RenameUnit` | Machine | New `name`. Locks: `machine FOR NO KEY UPDATE`, then the unit `FOR UPDATE`. The id of the live machine must equal the sent `machine_id` (ADR-0239 (b)). | `E-PLT-009 UnitArchived`, `E-PLT-059 MachineFormMismatch` |
| `ArchiveUnit` | Machine | `archived_at` on the unit and its descendants. Locks: `machine FOR NO KEY UPDATE`, then the unit rows `FOR UPDATE` in `id` order. Two archives on one machine therefore run one after the other. The id of the live machine must equal the sent `machine_id` (ADR-0239 (b)). | `E-PLT-008 LastMainUnit`, `E-PLT-009 UnitArchived` (the unit is already archived, ADR-0029), `E-PLT-012 UnitReferencedByDraft`, `E-PLT-014 UnitReferencedByApproved`, `E-PLT-059 MachineFormMismatch` |
| `DefineUdt` | PlcType | New struct, or new revision with `supersedes`. Each member carries a `TypeExpr` in `members[i].type`. Locks: `machine FOR SHARE`, then the advisory locks of class 2 in the order below. The id of the live machine must equal the sent `machine_id` (ADR-0239 (b)). | `E-PLT-005 TypeCycle`, `E-PLT-006 MemberTypeNotOnPlatform`, `E-PLT-013 DerivedTypeInvalid`, `E-PLT-015 DuplicateTypeName`, `E-PLT-016 StructHasNoMembers`, `E-PLT-018 TypeTooLarge`, `E-PLT-021 DuplicateMemberName`, `E-PLT-052 RevisionUnchanged`, `E-PLT-059 MachineFormMismatch` |
| `SetPlcConnection` | Machine | New or changed PLC connection record (section 2.1). The id of the live machine must equal the sent `machine_id` (ADR-0235 (b)). The `row_version` compare treats no record as 0. The locked `row_version` must also equal the value of the unlocked read (ADR-0235 (h)). Locks: `machine FOR NO KEY UPDATE`, then `plc_connection FOR UPDATE`. Audit entry `PlcConnectionSet` without the password and the ciphertext | `E-PLT-010 MachineArchived`, `E-PLT-022 ConnectionFieldNotOnPlatform`, `E-PLT-023 ConnectionFieldMissing`, `E-PLT-025 CommModeNotOnPlatform`, `E-PLT-026 AddressNotAmsNetId`, `E-PLT-028 ConnectionFieldNotInMode`, `E-PLT-055 AddressNotHttpUrl`, `E-PLT-057 ConnectionMachineMismatch`, `E-PLT-058 PasswordForNewTarget`, `E-WEB-011 TaskFailed` (seal of the password), `E-WEB-013 ConnectionConcurrentEdit` |

`SetPlcConnection` runs `PlcConnection::for_platform` and seals a new password before its transaction (`reliability.md` 7.4). The modes `S7Comm` and `ModbusTcp` give the password plan `Clear`, so the command deletes a stored password. It reads the platform and the password state without a lock, because the platform of a machine never changes. The `row_version` compare inside the transaction proves that the password state did not change (ADR-0154 (i)).

`CreateMachine` and `SetMachineStringEncoding` check the encoding against the platform before their transaction. `SetMachineStringEncoding` checks the version rows under its machine lock. The lock conflicts with the `FOR SHARE` lock of `CreateRecipe`, `RestoreRecipe`, and `CreateVersion` (ADR-0202 (d3)).

`CreateMachine` and `SetMachineDataBlock` call `check_data_block` before their transaction (`reliability.md` 7.4). `SetMachineDataBlock` reads the platform without a lock, because the platform of a machine never changes. Two runs at the same time give the last write, and the audit log holds both entries (ADR-0156).

`EnsureDerivedType` is an internal operation of the Plant Model, not a use case. It resolves a `TypeExpr` (section 2.1) to a `PlcTypeId`, the innermost element first. It finds a primitive by name and a struct by `(machine, name, revision)`. It returns the existing `STRING(n)`, `WSTRING(n)`, or array row of the machine, or it creates the row.

`AddParameter`, `UpdateParameterDefinition`, and `DefineUdt` call it with the `TypeExpr` of the request. `RebindTypeRevision` calls it with the new array type of each moved parameter. Each caller calls it inside its own transaction. It has no permission of its own, because the calling use case checks its permission first. Its errors are `E-PLT-013 DerivedTypeInvalid`, `E-PLT-018 TypeTooLarge`, and `E-WEB-011 TaskFailed` (the random bytes of the identifier of a `STRING(n)`, `WSTRING(n)`, or array row).

A new array type of `RebindTypeRevision` comes from a valid tree, so its only domain error is `E-PLT-018` (ADR-0029). `DefineUdt` reports a member type that is not on the platform as `E-PLT-006 MemberTypeNotOnPlatform` instead (section 2.1). It writes the audit action `DerivedTypeCreated` only when it creates a row. A new row has only the platform of its machine in `platforms`.

Advisory locks of class 2, the class of derived types (`data-model.md` 1.4). The key is `pg_advisory_xact_lock(2, hashtext(machine_id::text || ':' || name))`. `name` is the struct name, `STRING`, or `WSTRING`. An array row has no name, so its key uses the text `ARRAY`.

A command first parses every `TypeExpr` that it carries and collects the keys that it needs. `RebindTypeRevision` computes the new array types instead. The command takes the locks in the ascending order of their key values, each value once (ADR-0144). It takes all these locks before the first `plc_type` insert.

`EnsureDerivedType` then takes no lock of its own. No command takes a row lock on `plc_type`. The unique indexes of `plc_type` stay as the second line.

### 5.2 Recipe Management

| Command | Aggregate | Result | Errors |
|---|---|---|---|
| `CreateRecipe` | Recipe | Recipe with version 1 as empty `Draft` | `E-RCP-001 DuplicateReference`, `E-PLT-010 MachineArchived`, `E-PLT-019 MachineNotFound` (`machine_id`, ADR-0239 (k)) |
| `RenameRecipe` | Recipe | New `name` | `E-RCP-012 RecipeDeleted` |
| `DeleteRecipe` | Recipe | `deleted_at` set. The live draft is discarded in the same transaction | `E-RCP-010 RecipeHasApprovedVersion`, `E-RCP-026 RecipeHasRetiredVersion` (ProcessEngineer only), `E-RCP-012 RecipeDeleted` |
| `RestoreRecipe` | Recipe | `deleted_at` cleared (Administrator) | `E-RCP-025 RecipeNotDeleted`, `E-PLT-010 MachineArchived` (the machine of the recipe) |
| `CreateVersion` | Recipe, Draft | New `Draft`, a copy of `based_on`. The snapshot check runs first and reads the base with the earlier rule set. ADR-0120 (g) and (h), ADR-0139 (f), and ADR-0140 (e) name the faults that do not stop the copy. A failed check returns `E-RCP-020` with the items and creates no draft. A successful result lists only the outdated parameters | `E-RCP-011 DraftAlreadyExists`, `E-RCP-012 RecipeDeleted`, `E-RCP-020 ValidationFailed`, `E-RCP-021 SizeBudgetExceeded`, `E-PLT-010 MachineArchived`, `E-WEB-009 Timeout` (validation), `E-WEB-011 TaskFailed` (validation) |
| `DiscardDraft` | Draft | `deleted_at` set | `E-RCP-007 VersionNotDraft`, `E-RCP-012 RecipeDeleted`, `E-WEB-001 ConcurrentEdit` |
| `ApproveVersion` | Recipe, Draft | `Approved`, previous approved `Retired`, `content_sha256` set. The request carries the flag `allow_outdated` | `E-RCP-007 VersionNotDraft`, `E-RCP-008 DraftHasNoParameters`, `E-RCP-012 RecipeDeleted`, `E-RCP-015 ApproverEditedDraft`, `E-RCP-016 LimitMissing`, `E-RCP-020 ValidationFailed`, `E-RCP-022 S7AddressOverlap`, `E-RCP-023 S7AddressMisaligned`, `E-RCP-024 TypeRevisionOutdated` (only when `allow_outdated` is false), `E-RCP-056 S7AddressPastBlockEnd`, `E-RCP-057 S7DataBlockOutOfRange`, `E-RCP-058 S7TypeNotAddressable`, `E-EXP-004 Serialize` (hashed body), `E-WEB-001 ConcurrentEdit`, `E-WEB-009 Timeout` (validation), `E-WEB-011 TaskFailed` (validation) |
| `RetireVersion` | Recipe | `Retired` without replacement | `E-RCP-009 VersionNotApproved`, `E-RCP-012 RecipeDeleted`, `E-WEB-001 ConcurrentEdit` |
| `AddParameter` | Draft | New parameter row, with an optional `plc_symbol`. The server generates `key` (Assumption A40). `EnsureDerivedType` resolves the `TypeExpr` of `type`. The request carries the required `value` and the list `limits[]`, which can be empty | `E-RCP-002 VersionNotEditable`, `E-RCP-003 S7AddressRequired`, `E-RCP-004 ValueOutOfLimit`, `E-RCP-005 ValueShapeMismatch`, `E-RCP-006 LimitOutsideTypeRange`, `E-RCP-012 RecipeDeleted`, `E-RCP-014 DuplicateTag`, `E-RCP-017 LeafPathNotFound`, `E-RCP-018 MinGreaterThanMax`, `E-RCP-019 LimitNotApplicable`, `E-RCP-021 SizeBudgetExceeded`, `E-RCP-022 S7AddressOverlap`, `E-RCP-023 S7AddressMisaligned`, `E-RCP-053 S7AddressNotAllowed`, `E-RCP-054 S7AddressWidthMismatch`, `E-RCP-055 PrecisionExceeded`, `E-RCP-056 S7AddressPastBlockEnd`, `E-RCP-057 S7DataBlockOutOfRange`, `E-RCP-058 S7TypeNotAddressable`, `E-RCP-059 DuplicatePlcSymbol`, `E-PLT-009 UnitArchived`, `E-PLT-013 DerivedTypeInvalid`, `E-PLT-018 TypeTooLarge`, `E-PLT-020 UnitNotFound` (`unit_path`), `E-WEB-001 ConcurrentEdit` |
| `UpdateParameterDefinition` | Draft | New unit, tag, name, description, type, address, PLC symbol, ordinal. When the type changes, the request carries a new `value` and a new `limits[]`, and both are required. Without a type change, the request can carry both, and they replace the value and the limits. Without them, the value and the limits stay unchanged (ADR-0029). | A missing `value` after a type change is `E-RCP-005`. `E-RCP-002 VersionNotEditable`, `E-RCP-003 S7AddressRequired`, `E-RCP-004 ValueOutOfLimit`, `E-RCP-005 ValueShapeMismatch`, `E-RCP-006 LimitOutsideTypeRange`, `E-RCP-012 RecipeDeleted`, `E-RCP-014 DuplicateTag`, `E-RCP-017 LeafPathNotFound`, `E-RCP-018 MinGreaterThanMax`, `E-RCP-019 LimitNotApplicable`, `E-RCP-021 SizeBudgetExceeded`, `E-RCP-022 S7AddressOverlap`, `E-RCP-023 S7AddressMisaligned`, `E-RCP-051 ParameterNotFound`, `E-RCP-053 S7AddressNotAllowed`, `E-RCP-054 S7AddressWidthMismatch`, `E-RCP-055 PrecisionExceeded`, `E-RCP-056 S7AddressPastBlockEnd`, `E-RCP-057 S7DataBlockOutOfRange`, `E-RCP-058 S7TypeNotAddressable`, `E-RCP-059 DuplicatePlcSymbol`, `E-PLT-009 UnitArchived`, `E-PLT-013 DerivedTypeInvalid`, `E-PLT-018 TypeTooLarge`, `E-PLT-020 UnitNotFound` (`unit_path`), `E-WEB-001 ConcurrentEdit` |
| `SetParameterValue` | Draft | New value. Limits and translations unchanged. The stored limits are checked with the earlier rule set (ADR-0120 (d)) | `E-RCP-002 VersionNotEditable`, `E-RCP-004 ValueOutOfLimit`, `E-RCP-005 ValueShapeMismatch`, `E-RCP-012 RecipeDeleted`, `E-RCP-021 SizeBudgetExceeded`, `E-RCP-022 S7AddressOverlap` (a stored overlap with the parameter, ADR-0149), `E-RCP-051 ParameterNotFound`, `E-RCP-055 PrecisionExceeded`, `E-WEB-001 ConcurrentEdit`. `E-PLT-013 DerivedTypeInvalid` covers a parameter type, or a type in its tree, that is not on the platform of the draft (ADR-0028) |
| `ReplaceLimits` | Draft | The limit set of one parameter replaced. Value and translations unchanged. The stored value is checked with the earlier rule set (ADR-0120 (d)) | `E-RCP-002 VersionNotEditable`, `E-RCP-004 ValueOutOfLimit` (the current value is outside the new limit), `E-RCP-006 LimitOutsideTypeRange`, `E-RCP-012 RecipeDeleted`, `E-RCP-017 LeafPathNotFound`, `E-RCP-018 MinGreaterThanMax`, `E-RCP-019 LimitNotApplicable`, `E-RCP-021 SizeBudgetExceeded`, `E-RCP-022 S7AddressOverlap` (a stored overlap with the parameter, ADR-0149), `E-RCP-051 ParameterNotFound`, `E-RCP-055 PrecisionExceeded`, `E-WEB-001 ConcurrentEdit`. `E-PLT-013 DerivedTypeInvalid` covers a parameter type, or a type in its tree, that is not on the platform of the draft (ADR-0028) |
| `UpsertTranslation` | Draft | One translation set | `E-RCP-002 VersionNotEditable`, `E-RCP-012 RecipeDeleted`, `E-RCP-027 InvalidLangCode`, `E-RCP-051 ParameterNotFound`, `E-WEB-001 ConcurrentEdit` |
| `RemoveTranslation` | Draft | One translation deleted | `E-RCP-002 VersionNotEditable`, `E-RCP-012 RecipeDeleted`, `E-RCP-027 InvalidLangCode` (the path value `{lang}`), `E-RCP-050 TranslationNotFound`, `E-RCP-051 ParameterNotFound`, `E-WEB-001 ConcurrentEdit` |
| `RemoveParameter` | Draft | Parameter, its limits, and its translations deleted | `E-RCP-002 VersionNotEditable`, `E-RCP-012 RecipeDeleted`, `E-RCP-051 ParameterNotFound`, `E-WEB-001 ConcurrentEdit` |
| `RebindTypeRevision` | Draft | `{ draft, from_type_id, to_type_id, new_member_values }`. `new_member_values` is a map from `(parameter_key, leaf_path)` to the text of the leaf (ADR-0039). The class of the leaf converts the text as for a value (section 2.1). Every parameter of the draft whose type uses `from_type_id` moves to `to_type_id`. Values and limits are mapped by member name and type shape (ADR-0146). A new member takes its value from `new_member_values`. A missing entry gives `E-RCP-028` | `E-RCP-002 VersionNotEditable`, `E-RCP-005 ValueShapeMismatch` (a sent value of a new member), `E-RCP-012 RecipeDeleted`, `E-RCP-021 SizeBudgetExceeded`, `E-RCP-022 S7AddressOverlap` (a larger revision, ADR-0028), `E-RCP-028 RebindNeedsValue`, `E-RCP-029 RebindDropsLimit`, `E-RCP-052 RebindTargetInvalid`, `E-RCP-055 PrecisionExceeded`, `E-RCP-056 S7AddressPastBlockEnd`, `E-RCP-057 S7DataBlockOutOfRange`, `E-RCP-058 S7TypeNotAddressable`, `E-PLT-018 TypeTooLarge`, `E-WEB-001 ConcurrentEdit`. `E-PLT-018` covers a new array type and the type of a moved parameter over `type.s7_max_nesting` on S7 (ADR-0179 (f)). It also covers the type of a moved parameter with more leaves or levels than the size limits of section 2.1 |

`RebindTypeRevision` rules (ADR-0018):

- `to_type_id` is a newer revision of the struct of `from_type_id` on the same machine. Otherwise the command returns `RebindTargetInvalid`. It also returns `RebindTargetInvalid` when no parameter of the draft uses `from_type_id`.
- A parameter uses `from_type_id` when it is the parameter type, or the element type of an array type at any depth. `EnsureDerivedType` gives each new array type.
- A struct that has `from_type_id` as a member keeps its revision. The engineer defines a new revision of that struct and rebinds it with a second command.
- A member keeps its value and its limits under two conditions (ADR-0146). Both revisions have a member of that name, and the two member types have one type shape. The names compare with their exact spelling. Every other member of the target is new.
- Two leaf types have one type shape with the same primitive and the same string length. The seed rows store the default length, so `STRING` and `STRING(80)` on `CodesysIec` have one shape. Two array types need the same dimensions and element types of one shape. Two struct types need the same row.
- The command checks every affected parameter first. It returns one `RebindNeedsValue` or `RebindDropsLimit` entry per failing parameter and leaf in one list, and it changes nothing. A stored defect of a value, a limit, or the I7 check gives `E-DB-008` and no list (ADR-0195). An address fault of a moved parameter comes after a plan without entries.

`AddParameter`, `UpdateParameterDefinition`, `SetParameterValue`, and `ReplaceLimits` check every leaf of the value and every limit row. They return every fault of one parameter in one `RecipeErrors` (ADR-0027, ADR-0041). The faults of the leaves come first in preorder, and the faults of the limit rows follow in their order. A check of the unit, the type, the tag, the S7 address, or a budget keeps its single error. A stored part that the command reads and does not write gives one `E-DB-008` and no list when it fails the earlier rule set (ADR-0195).

`ValidationFailed { items }` lists the problems of the snapshot check. A parameter item names an archived unit, a value out of limit, or a type that is no longer on the platform (the item `E-RCP-013 TypeNotOnPlatform`). It can also name a stored value that no longer fits its type (`E-RCP-005`, ADR-0028). A version item names a deleted recipe or an archived machine.

`CreateVersion` returns `ValidationFailed` when the base version references an archived unit, an archived machine, or a type that is not on the platform. Then it creates no draft. The `303` of a successful `CreateVersion` lists only the outdated parameters.

### 5.3 Identity and Access

| Command | Aggregate | Result | Errors |
|---|---|---|---|
| `Login` | User, Session | New session, new CSRF token. Argon2 permit, then the transactions T1 and T2 (section 2.3, `data-model.md` 6). T1 holds `pg_advisory_xact_lock(1, hashtext(login))`, class 1 of `data-model.md` 1.4. T2 checks under the lock of the user row that the active state, the epoch, and the hash did not change after the check (ADR-0035). It refuses an `ExportClient` account with the same code (ADR-0109 (c)) | `E-IDN-003 InvalidCredentials` (also unknown and inactive users, A42), `E-IDN-004 UserInactive` (only in the event log and `security_event`), `E-IDN-005 LoginThrottled`, `E-IDN-007 MustChangePassword` (session limited to the routes of `api.md` 7.4). `E-WEB-009 Timeout` (Argon2 permit, detached slot), `E-WEB-011 TaskFailed` (password hash, detached task, random bytes of the session) |
| `Logout` | Session | Session deleted | - |
| `CreateUser` | User | New user. The request has no password. The server generates a one-time password, shows it once, and sets `must_change_password = true`. For the role `ExportClient`, it keeps `must_change_password = false` (ADR-0109 (d)) | `E-IDN-001 DuplicateLogin`, `E-WEB-009 Timeout` (Argon2 permit), `E-WEB-011 TaskFailed` (password hash, random bytes of the one-time password) |
| `SetUserRole` | User | New role. `session_epoch` incremented | `E-IDN-002 LastAdministrator`, `E-IDN-011 TechnicalRoleChange` (a change to or from `ExportClient`, ADR-0109 (f)), `E-WEB-005 NotFound` (unknown login) |
| `DeactivateUser` | User | `is_active = false`. `session_epoch` incremented | `E-IDN-002 LastAdministrator`, `E-IDN-010 UserAlreadyInactive` (ADR-0035), `E-WEB-005 NotFound` (unknown login) |
| `ActivateUser` | User | `is_active = true` | `E-IDN-009 UserAlreadyActive`, `E-WEB-005 NotFound` (unknown login) |
| `ResetPassword` | User | One-time password, generated by the server and shown once. `must_change_password = true`, except for the role `ExportClient` (ADR-0109 (e)). `session_epoch` incremented | `E-WEB-009 Timeout` (Argon2 permit), `E-WEB-011 TaskFailed` (password hash, random bytes of the one-time password), `E-WEB-005 NotFound` (unknown login) |
| `ChangeOwnPassword` | User, Session | New hash. `session_epoch` incremented. New session for the current request. The login throttle applies to the own login and the client address (ADR-0035) | `E-IDN-008 InvalidCurrentPassword`, `E-IDN-005 LoginThrottled`, `E-WEB-004 Unauthenticated` (the epoch, the hash, or the active state changed after the check). `E-WEB-009 Timeout` (Argon2 permit, detached slot), `E-WEB-011 TaskFailed` (password hash, detached task, random bytes of the session) |
| `UnlockLogin` | User | Throttle counters of one login cleared | `E-WEB-009 Timeout` (detached slot), `E-WEB-011 TaskFailed` (detached task), `E-WEB-005 NotFound` (unknown login) |

`SetUserRole` and `DeactivateUser` run in READ COMMITTED. They first take the guard lock of the last Administrator (class 4, `data-model.md` 1.4), so two such commands run one after the other. They have no retry (ADR-0096). All other commands run in READ COMMITTED with no retry.

### 5.4 Export

| Command | Aggregate | Result | Errors |
|---|---|---|---|
| `ExportVersion` | read model | Export document. `loadable` is `true` only when the version is `Approved` and no value, limit, or address breaks a current rule (ADR-0119 (c)). Audit entry `VersionExported` | `E-EXP-001 NoApprovedVersion`, `E-EXP-002 ContentHashMismatch`, `E-EXP-003 VersionNotExportable` (draft or discarded), `E-EXP-004 Serialize`, `E-EXP-005 EmptyScope` (unit scope, ADR-0109 (x)), `E-RCP-012 RecipeDeleted` (`/versions/{n}` of a deleted recipe), `E-WEB-009 Timeout` (export), `E-WEB-011 TaskFailed` (export) |
| `ExportPlcConnection` | read model | Connection document with the password (`api.md` 6.5). The recipe must belong to the machine. The audit entry `PlcConnectionExported` commits before the answer and holds no password (ADR-0154 (j) to (jb)). The v1 call checks `E-PLT-056` after `E-PLT-027` and before `cipher.open`, so a refused record never opens its ciphertext and writes no audit entry. The v2 call never gives `E-PLT-056` (ADR-0232) | `E-PLT-010 MachineArchived`, `E-PLT-027 ConnectionNotConfigured`, `E-PLT-029 ConnectionRecipeMismatch`, `E-PLT-056 ConnectionNeedsDocumentV2`, `E-WEB-009 Timeout` (export), `E-WEB-014 SecretUnreadable` |

### 5.5 Queries

A query is a use case. It checks its permission first and writes no audit entry.

| Query | Permission |
|---|---|
| `ListMachines`, `GetMachine`, `GetUnitTree`, `GetUnit`, `ListTypes`, `GetTypeTree`, `GetTypeUsage` | `RecipeView` |
| `GetMachineLink` (section 5.6, ADR-0227) | `RecipeView` |
| `ListRecipes`, `GetRecipe`, `ListVersions`, `GetVersion`, `DiffVersions`, `GetRecipeHistory` | `RecipeView` |
| `ListDeletedRecipes` (`ListRecipes` with `show_deleted`, ADR-0043) | `RecipeRestore` |
| `ListParameters`, `GetParameter`, `GetLimits`, `GetTranslations` | `RecipeView` |
| `ListExportableRecipes` (ADR-0109 (g)) | `VersionExport` |
| `ListUsers`, `GetUser` | `UserManage` |
| `ListAuditEntries`, `GetAuditEntry` | `AuditView` (Administrator) or `AuditViewRecipes` (ProcessEngineer, only entries with `aggregate_type = 'recipe'`) |
| `ListSecurityEvents` | `AuditView` |
| `GetOwnProfile` (`/me`) | authenticated |
| `GetMachineForm` | `MachineManage` |
| `GetPlcConnectionForm` (ADR-0154) | `MachineManage` |
| `GetUnitForm` | `UnitManage` |
| `GetUdtForm` | `UdtManage` |
| `GetRecipeForm` | `RecipeCreate` for the purpose `CreateRecipe`, `RecipeEdit` for the purpose `RenameRecipe` (ADR-0046) |
| `GetVersionForm` | `VersionCreate` |
| `GetParameterForm` | `ParameterEdit` |
| `GetApprovalPreview` | `VersionApprove` |
| `GetUserForm` | `UserManage` |
| `GetLoginForm` (`/login`) | none. It needs no session, like `Login` |
| `GetOwnPasswordForm` (`/me/password`) | authenticated, like `ChangeOwnPassword` |

Every form and preview route is a query with the permission of the command that it prepares. The last eleven rows are these queries. The HTTP layer still only authenticates (`api.md` 3.2).

The input of a form query names the command that it serves, the purpose. The query checks the permission of that command (ADR-0046).

### 5.6 Machine Link

The five commands and the adapter report of this section serve the adapter link (section 2.5, Assumption A55, ADR-0227). `data-model.md` 3.19 and 3.20 give the two tables. `api.md` 10 gives the JSON contract of the adapter routes.

`ReportMachineState`, `ClaimLoadRequest`, and `ReportLoadResult` check `MachineLinkReport` first. `RequestRecipeLoad`, `CancelRecipeLoad`, and `ReleaseRecipeLoad` check `RecipeLoadRequest` first (`api.md` 3). The adapter routes run the Basic check of `api.md` 7.7 before the use case.

| Command | Aggregate | Result | Errors |
|---|---|---|---|
| `RequestRecipeLoad` | Machine (`LoadRequest`) | A `Pending` request for the `Approved` version of the URL. Its primary key is the `load_request_id` of the form. Its `claim_deadline` is `requested_at + machine_link.claim_timeout`. Locks: `machine FOR NO KEY UPDATE`, `recipe FOR KEY SHARE`, the approved `recipe_version FOR SHARE`, then the active `load_request FOR UPDATE`. Audit entry `RecipeLoadRequested`, and `RecipeLoadExpired` when it ends an overdue `Pending` request | `E-PLT-010 MachineArchived`, `E-LNK-001`, `E-LNK-002`, `E-LNK-003`, `E-LNK-014`, `E-LNK-015`, `E-LNK-018` (the rule order below). `E-WEB-005 NotFound` covers a malformed `{ref}` or `{n}`, or no recipe or version for the URL. `E-WEB-009 Timeout` and `E-WEB-011 TaskFailed` come from the pre-check |
| `ClaimLoadRequest` | Machine (`LoadRequest`) | The request `Claimed` by this account. The claim sets `claimed_by`, `claimed_at`, and `result_deadline = claimed_at + machine_link.result_timeout`. Locks: `machine FOR SHARE`, `recipe_version FOR SHARE`, then `load_request FOR UPDATE`. Audit entry `RecipeLoadClaimed` | `E-LNK-004` (no request for `{request_id}`), `E-LNK-005` (the claim deadline passed), `E-LNK-006` (the request is not `Pending`), `E-LNK-014` (the version is no longer `Approved`), `E-PLT-010 MachineArchived` |
| `ReportLoadResult` | Machine (`LoadRequest`) | The stored outcome of section 2.5 on a `Claimed` or `Released` request, also after `result_deadline`. The first result sets `reported_at`, the received body, `reason`, and `written`. Locks: `load_request FOR UPDATE` only. Audit entry `RecipeLoadSucceeded` or `RecipeLoadFailed` | `E-LNK-004` (no request for `{request_id}`), `E-LNK-007` (a second result differs from the received body), `E-LNK-008` (the request was never claimed), `E-LNK-013` (the account did not claim the request) |
| `CancelRecipeLoad` | Machine (`LoadRequest`) | `Cancelled` with `ended_at`. Locks: `machine FOR NO KEY UPDATE`, then `load_request FOR UPDATE`. Audit entry `RecipeLoadCancelled`. The result holds the active request of the machine after the change, read in the same transaction | `E-WEB-005 NotFound` (a request of another machine than `{code}`), `E-LNK-005` (the claim deadline passed), `E-LNK-006` (the request is not `Pending`) |
| `ReleaseRecipeLoad` | Machine (`LoadRequest`) | `Released` with `released_by` and `released_at`. A person releases a request after a check of the machine. Locks: `machine FOR NO KEY UPDATE`, then `load_request FOR UPDATE`. Audit entry `RecipeLoadReleased`. The result holds the active request of the machine after the change, read in the same transaction | `E-WEB-005 NotFound` (a request of another machine than `{code}`), `E-LNK-017` (the request has no unknown result) |

`ClaimLoadRequest` reads `load_request.machine_id` without a lock before it locks the machine. The column never changes (I26). `ReportLoadResult` reads and writes only its `load_request` row, and no rule of the result reads a machine column.

Pre-check of `RequestRecipeLoad` (ADR-0122, ADR-0227):

1. After the permission check, the use case reads the `load_request_id` in a short `READ COMMITTED READ ONLY` read through a read port.
2. A known id gives the answer of rule 1 or 2 below at once. The use case then takes no permit and runs no pre-check.
3. For a new id, the use case runs the `loadable` check of ADR-0119 (j), (k) before its transaction, as the version page does (ADR-0119 (l)).
4. The check runs in `spawn_blocking` with a permit of `export.permits` and the bound `timeout.export`. A busy gate or the timeout gives `E-WEB-009` and writes nothing.
5. The transaction uses the result of the check in rule 4.

Rule order. Each write reads its rows under its locks and computes the effective state first, with `now()` of its transaction. It then applies the first rule that matches. Each row of the table is one rule.

| Use case | # | Rule | Answer and write |
|---|---|---|---|
| `RequestRecipeLoad` | 1 | A known `load_request_id` with the same machine, recipe, and version | The stored request with its state. Writes nothing |
| | 2 | A known `load_request_id` with another machine, recipe, or version | `E-LNK-018` |
| | 3 | An archived machine, or a version that is not `Approved` | `E-PLT-010`, or `E-LNK-014` |
| | 4 | The pre-check gave `loadable = false` | `E-LNK-015` |
| | 5 | No fresh link state, or a state other than `ReadyForChangeover` | `E-LNK-001`, or `E-LNK-002` |
| | 6 | An active request, also in the effective state `unknown` | `E-LNK-003`. An overdue `Pending` request becomes `Expired` first |
| | 7 | Otherwise | A `Pending` request with the `load_request_id` as its primary key |
| `ClaimLoadRequest` | 1 | The stored state `Claimed` by this account | The stored claim. Writes nothing, also after the claim deadline |
| | 2 | A stored state other than `Pending` | `E-LNK-006` |
| | 3 | A `Pending` request from its claim deadline | `E-LNK-005` |
| | 4 | An archived machine, or a version that is no longer `Approved` | `E-PLT-010`, or `E-LNK-014` |
| | 5 | Otherwise | `Claimed` by this account |
| `CancelRecipeLoad` | 1 | A request of another machine than `{code}` | `E-WEB-005` |
| | 2 | The stored state `Cancelled` | Success. Writes nothing |
| | 3 | A stored state other than `Pending` | `E-LNK-006` |
| | 4 | A `Pending` request from its claim deadline | `E-LNK-005`. Writes nothing |
| | 5 | Otherwise | `Cancelled` |
| `ReleaseRecipeLoad` | 1 | A request of another machine than `{code}` | `E-WEB-005` |
| | 2 | A request with `released_at`, also after a late result | Success. Writes nothing |
| | 3 | An effective state other than `unknown` | `E-LNK-017` |
| | 4 | Otherwise | `Released` |
| `ReportLoadResult` | 1 | A request that was never claimed (`Pending`, `Cancelled`, `Expired`) | `E-LNK-008` |
| | 2 | A request of another claimant | `E-LNK-013` |
| | 3 | A request in `Succeeded` or `Failed` | The stored outcome when the parsed body equals the received body. Writes nothing. Otherwise `E-LNK-007` |
| | 4 | A request in `Claimed` or `Released` | The outcome of section 2.5, also after `result_deadline` |

Insert of a load request:

- `RequestRecipeLoad` inserts with `ON CONFLICT (id) DO NOTHING`, then reads the stored row and applies rule 1 or 2. Two parallel requests with one id for two machines thus get `E-LNK-018`, not `23505`.
- Rule 1 also runs after the `machine` lock, so a parallel retry for the same machine waits for the first commit.
- When the insert finds a conflict, the command reads the stored row in the same transaction. It then rolls the transaction back, also a `RecipeLoadExpired` write of rule 6.
- The command then gives the answer of rule 1 or 2. The answer of rule 1 names the stored state, for example `Succeeded`. A second press of an old form thus does not look like a new request.
- `ClaimLoadRequest` does not run the `loadable` check. The adapter checks `loadable` of the document (`api.md` 6.3). For a document with `loadable = false`, it sends a failure with `DocumentChanged` and `WrittenExtent::None`.

`ArchiveMachine` and the load requests of its machine:

- A live `Pending` request (before its claim deadline) becomes `Cancelled`. The commit holds one `RecipeLoadCancelled` entry next to `MachineArchived`. Its actor is the person who runs `ArchiveMachine`.
- An overdue `Pending` request becomes `Expired`. The commit holds one `RecipeLoadExpired` entry next to `MachineArchived`.
- A request in the effective state `claimed` or `unknown` gives `E-LNK-003`. The archive then writes nothing.
- A `Released` request is not active, so `ArchiveMachine` accepts the machine. A late result can then land on a request of an archived machine. It applies, because `ReportLoadResult` reads no machine column.

`ReportMachineState` (adapter report):

- It is not a command and writes no audit entry. The link state is operational state, not plant or recipe data (R20, ADR-0227).
- It writes through `MachineLinkStore::record` in its own short transaction, also in read-only mode.
- The transaction sorts the entries once by machine id. It takes each `machine FOR SHARE`, then runs each `machine_link_state` upsert, then each lease update of `load_request`, each step in that order.
- It runs every upsert, also a first insert, in the sorted order. A second report thus waits on the first row and cannot deadlock.
- An empty entry list, a list above `machine_link.report_max_machines`, or a code twice gives `E-LNK-010`. The entry results `E-PLT-019`, `E-PLT-010`, `E-LNK-012`, and `E-LNK-016` stay inside the answer (`api.md` 10).
- `data-model.md` 3.19 gives the run rule and the freshness rule of the upsert. `api.md` 10 gives the fields `pending`, `claimed`, and `claim_lost` of each entry result.

`GetMachineLink` (query):

- It checks `RecipeView` first and writes nothing (section 5.5).
- It reads the link state, the active request, and the last finished request of one machine in one statement. They thus come from one snapshot.
- Section 2.5 defines the effective link state, the active request, and the last finished request.

Audit entries of a load request:

- `aggregate_type` is `machine`, with the id of the machine. `entity_type` is `load_request` (`data-model.md` 10).
- Each entry stores the full `load_request` row (section 2.4, ADR-0005). `RecipeLoadRequested` is a create and stores only `after`. Every other action stores `before` and `after`.
- The row holds no secret. It holds account ids, not passwords or tokens.
- The status of the editor is always older than the PLC state. The checks of `RequestRecipeLoad` only prevent a useless request. The adapter and the PLC interlock make the final decision (`api.md` 10).

## 6. Rust type signatures (reference only)

```rust
pub enum VersionStatus { Draft, Approved, Retired }
pub enum VersionState { LiveDraft, Discarded, Approved, Retired }
pub enum Optimistic<T> { Applied(T), Conflict { expected: i64, actual: i64 } }

pub enum ApprovalOutcome {
    Approved { approved: RecipeVersionId, retired: Option<RecipeVersionId> },
    AlreadyApproved,
}

impl Recipe {
    pub fn approval_replay(&self, number: u32, expected_row_version: i64) -> Option<ApprovalOutcome>;
    pub fn approve(&mut self, ready: ApprovalReady, expected_row_version: i64, approver: &Approver,
                   policy: &ApprovalPolicy) -> Result<Optimistic<ApprovalOutcome>, RecipeError>;
}

impl Draft {
    pub fn set_value(&mut self, key: ParameterKey, json: &str, trees: &TypeTrees)
        -> Result<ParameterChange, DraftError>;
    pub fn check_for_approval(self, units: &LiveUnits, trees: &TypeTrees,
                              allow_outdated: bool) -> Result<ApprovalReady, DraftError>;
}

impl Draft {
    // The separation of duties for the preview. It runs before `check_for_approval` (ADR-0049).
    pub fn check_approver(&self, approver: &Approver, policy: &ApprovalPolicy) -> Result<(), RecipeError>;
}

// The rule of the separation of duties (I16). `Draft::check_approver` and `Recipe::approve` call it.
// `Recipe::approve` passes the creator and the editors of the `ApprovalReady` token (ADR-0049).
pub fn breaks_separation_of_duties(creator: UserId, editors: &BTreeSet<UserId>,
                                   approver: &Approver, policy: &ApprovalPolicy) -> bool;

// The diff of the parameter pairs of one page (ADR-0050). Pure. No port, no page.
pub fn diff_pairs(pairs: &[DiffPair], trees: &TypeTrees, leaf_rows: u32) -> DiffRows;
```

## 7. Glossary (ubiquitous language)

| Term | Meaning |
|---|---|
| Machine | One production machine with one PLC controller |
| Unit | A part of a machine. Units form a tree of at most 5 levels |
| PLC platform | The controller family that defines which data types exist |
| Data block number | The default data block of a machine on `S7_300`, `S7_1200`, or `S7_1500`. The adapter uses it for a parameter without `s7_address` (A48, ADR-0156) |
| PLC connection record | The settings that an external adapter needs for the controller of one machine. At most one per machine. The editor stores them and never connects to a PLC (ADR-0154) |
| Connection target | The communication mode, the host, the port, and the address of a PLC connection record. The login is not part of it. A stored PLC password stays only on the same connection target (ADR-0235) |
| Communication mode | The way that the adapter reaches the PLC of one machine, a stored setting of the PLC connection record (`CommMode`). The editor opens no connection in any mode (ADR-0230) |
| PLC symbol | The name of the PLC variable of one parameter (`PlcSymbol`). The adapter uses it with the modes that address a variable by name (A56, ADR-0231) |
| Struct (UDT) | User-defined type. Immutable per revision |
| Derived type | A sized string or an array type created on demand for one machine |
| Revision | One immutable version of a struct. A new revision supersedes the old one |
| Parameter | One named, typed value in a recipe version, attached to a unit. Its `key` is its identifier |
| Process limit | The range a process engineer allows for a value. Inside the data type range |
| Recipe | A named set of parameters for one machine, identified by a reference number |
| Version | A snapshot of all parameters of a recipe at one point in time |
| Draft | The one editable version of a recipe |
| Approve | Make a version the active one. At most one per recipe |
| Retire | Mark an approved version as no longer active. Terminal |
| Rebind | Move every parameter of a draft that uses one struct revision to a newer revision of the same struct |
| Type shape | The part of a type that a rebind compares. A leaf: the primitive and the string length. An array: the dimensions and the element shape. A struct: its row. A rebind keeps a member whose old and new type have one type shape (ADR-0146) |
| Export | Serialize an approved or retired version to the JSON export document (ADR-0019) |
| Security event | A record of a failed or rejected security action, kept outside the audit chain |
| Diff | The list of changes between two versions of one recipe. Parameters match by `key` (ADR-0050) |
| Approval preview | The page that shows the diff, the outdated parameters, and the blockers before an approval (ADR-0049) |
| Recipe history | The audit entries of one recipe without their states, newest first (ADR-0051) |
| Guard lock of the last Administrator | The advisory lock of class 4 and key 0. `SetUserRole` and `DeactivateUser` take it first, so two such commands run one after the other (ADR-0096). |
| Role grammar | The five statement forms that the restore test accepts in the globals file (ADR-0095). |
| Adapter | The external program that sends the status reports of the machines and loads approved versions into their PLCs. It uses an `ExportClient` account and starts every connection (A45, A55) |
| Status report | The message of the adapter with the state and the loaded recipe of one or more machines (`ReportMachineState`). It is not the supervised job `heartbeat` (ADR-0227) |
| Link state | The last applied status report of one machine (section 2.5). The effective link state is `no_link` when the machine has no row or a stale row |
| Stale | A link state row is stale when `now()` is equal to or later than `received_at + machine_link.stale_after`. Otherwise the row is fresh (`data-model.md` 3.19) |
| Load request | A request of a person to load one whole approved version into the PLC of one machine (`LoadRequest`). The adapter claims it and reports its result (ADR-0227) |
| Lease | A status report of the claimant that names its claim. It sets the `result_deadline` of the request to at least `now()` plus `machine_link.result_timeout` (`data-model.md` 3.20) |
| Lost claim | A claim in a status report whose id names no request of this machine in the stored state `Claimed` by this account. The answer names it in `claim_lost`, and the adapter stops every write of that request |
| Release | A person ends a load request in the effective state `unknown` after a check of the machine (`ReleaseRecipeLoad`). A late result still applies to a released request |

## 8. Assumptions used here

`overview.md` section 9 is the authority for the number and the text of each assumption. This table lists the assumptions that this document uses.

| # | Assumption |
|---|---|
| A7 | A recipe has at most one `Draft` at a time |
| A17 | The UI supports `pl` and `en`. The plain cookie `recipe_lang` stores the UI language. The session does not store it. `POST /lang` sets the cookie, also before login. Parameter translations accept language codes `^[a-z]{2,3}(-[A-Z]{2})?$` |
| A22 | Login throttling is a progressive delay per (login, client IP) and a per-IP budget. There is no permanent lockout. An Administrator can unlock a login |
| A24 | When free space on the data volume is below 5 %, the application enters read-only mode. A failed measurement of the free space also turns the mode on. `Login`, `Logout`, every query, every export, the adapter report `ReportMachineState`, and the adapter command `ReportLoadResult` continue (A55). Every other command returns 503 `E-WEB-006`. The only audit actions in read-only mode are `UserLoggedIn`, `UserLoggedOut`, `VersionExported`, `PlcConnectionExported`, `RecipeLoadSucceeded`, `RecipeLoadFailed`, and the `SettingChanged` entries of the startup settings comparison. `Login` keeps its `login_attempt` rows and the `security_event` rows of a failed or throttled login, so the login throttle still works. The mode ends above 10 %. Only a measurement that succeeds can end the mode |
| A25 | One installation serves one production line. The draft's "production line" has no entity |
| A26 | Size budgets: 16 384 leaves per parameter, 262 144 leaves and 32 768 limit rows per version, 4 000 parameters per version. A leaf path has at most 128 bytes (`budget.leaf_path_bytes`). |
| A27 | A reference number matches `[A-Z0-9][A-Z0-9_-]{0,49}`. Input is folded to upper case |
| A28 | A Draft can be discarded. An Administrator can retire an Approved version without a replacement |
| A29 | A new UDT revision does not create versions. It marks parameters as outdated. The engineer rebinds them in a new Draft. An approval with outdated parameters needs the request flag `allow_outdated`, and the audit entry records the flag |
| A30 | A unit path has at most five segments. The draft example `U1.2.4.5.6` has five |
| A31 | A parameter on S7-1200 or S7-1500 may have an address. Only S7-300 requires one. A CODESYS or TwinCAT 3 parameter has no address. The PLC symbol is optional on every platform and is not an address |
| A32 | A machine code is unique among live machines. After archive the code can be used for a new machine with a new controller. The draft term "PLC controller" is the `plc_platform` value of the machine |
| A33 | Authentication and authorization failures (failed login, inactive login, throttling, CSRF rejection, Forbidden, unlock, audit chain break) are recorded in `security_event`. A successful login and a logout are audit actions `UserLoggedIn` and `UserLoggedOut`. A setting change is the audit action `SettingChanged` |
| A34 | Separation of duties on approval is on by default and can be turned off per plant through an audited configuration value |
| A36 | At approval every numeric, string, duration and instant leaf has a process limit. BOOL, CHAR and WCHAR leaves have none. `description_en` is never empty. The draft says "must have", the documents enforce it at approval |
| A38 | An array has at most 3 dimensions on every platform |
| A39 | IEC derived types (ENUM, subrange, alias) are not supported. A parameter uses a primitive, an array, or a UDT |
| A40 | The server generates the parameter `key`. It is unique inside a version and stable across the versions of one recipe |
| A42 | Authentication failures (unknown login, wrong password, inactive user) return one client message and code `E-IDN-003`. A Basic check of a person account also returns it. The event log and `security_event` carry the exact reason |
| A43 | A time value is an integer count of a base unit. TIME, S5TIME and TIME_OF_DAY count milliseconds. LTIME, LDATE, LTOD, LDT and DTL count nanoseconds. DATE counts days, and DATE_AND_TIME counts whole seconds. DATE, LDATE, DATE_AND_TIME, LDT and DTL count from 1970-01-01. TIME_OF_DAY and LTOD count from midnight. The UI shows IEC literals |
| A45 | A technical account with the role `ExportClient` exports `Approved` versions for a transfer client with HTTP Basic. The same account sends the status reports and the load results of an adapter and claims its load requests (A55). It holds only `VersionExport` and `MachineLinkReport`. It cannot log in to the UI, and no person uses it. The three roles of R22 stay the roles of persons |
| A46 | Every `TwinCat3` machine runs TwinCAT 3.1.4026.0 or later. `LDATE`, `LTOD`, and `LDT` need this version. The editor does not check the version. The runbook names the check before a plant adds a `TwinCat3` machine |
| A47 | The editor stores the PLC connection settings of each machine for an external adapter. It never opens a connection to a PLC. No crate holds a PLC protocol client. AES-256-GCM encrypts the password at rest |
| A48 | Each live machine on `S7_300`, `S7_1200`, or `S7_1500` has one data block number. A `CodesysIec` or `TwinCat3` machine has none. The number is the default data block for a parameter without `s7_address`. It never changes the address of a parameter |
| A49 | `S7_1200` is the classic S7-1200 family with firmware 4.1 or later. The S7-1200 G2 is not in scope. The editor does not check the firmware |
| A50 | The editor models the standard program of an S7 CPU only. A recipe parameter never targets an F-DB. F data types, F-UDTs, F arrays, F open arrays, and F named value types are not in scope |
| A51 | Every `CodesysIec` machine compiles `LREAL` as an eight-byte binary64 number. The 15 significant digits of `LREAL` need it. The editor does not check the compiler. The runbook names the check before a plant adds a `CodesysIec` machine |
| A52 | Every `CodesysIec` machine runs CODESYS V3.5 SP16 or later. `LDATE`, `LTOD`, and `LDT` need this version. The editor does not check the version. The runbook names the check before a plant adds a `CodesysIec` machine |
| A53 | On `CodesysIec` and `TwinCat3`, the transfer system writes each leaf below the PLC symbol of a parameter (A56). It derives the member names and the array indexes. The editor therefore models no layout, no `pack_mode`, and no `EXTENDS` on these platforms |
| A55 | An external adapter sends the state of each machine and claims the load requests of the editor over HTTPS. The adapter starts every connection. The PLC interlock decides each load |
| A56 | A parameter may hold one PLC symbol. The adapter uses it with the communication modes that address a variable by name |
