# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Purpose

The recipe editor is a Rust web application that edits and versions the recipes of the machines of one production line.
It stores typed parameters with process limits in PostgreSQL, records every change, and exports an approved version as hashed JSON.
It runs 24/7 on one on-premises Docker host, never communicates with a PLC, and gives data safety priority over performance.

Start with [docs/architecture/overview.md](docs/architecture/overview.md).
The build order is in [docs/plan/implementation-prompts.md](docs/plan/implementation-prompts.md), one prompt per step.

## Language rules

- Chat with the user in Polish.
- Write every artifact in English: code, identifiers, comments, docs, specs, and commit messages.
- The UI has a Polish `pl` bundle (default) and an English `en` bundle (ADR-0012).
- All English text follows the ASD-STE100 structural rules (R40). Load the skill `asd-ste100` before you write prose.
- A sentence has at most 25 words. Use the active voice. Do not use semicolons. Use one verb for one action in one file.
- `tools/ste-lint/ste-lint.py` must report 0 hard violations on the scope of ADR-0023 and ADR-0135. Passive voice and compound tenses are advisory.
- Exception: `docs/plan/implementation-prompts.md` is an operator file in Polish.

## Source of truth and change rule

- `docs/architecture/*.md` and `docs/adr/*.md` are normative. Code, specs, and tests follow them.
- A new design decision is a new ADR. Change `docs/architecture/` only in the same change as that ADR.
- An accepted ADR changes only by its Status line and an "Amended by" note. A full replacement is a new ADR.
- The decision map of `docs/adr/README.md` names the current ADR of each topic. Do not apply a superseded ADR.
- `general-draft.txt` holds the requirements. `overview.md` §7 maps them to R01 to R45. §9 lists the Assumptions, starting at A1.
- `docs/plan/review/` holds the review history. It is not normative.
- When two documents disagree, or a request disagrees with a document, stop and ask the user.

## Workspace map

Six crates in `crates/` (`overview.md` §5). Every crate has `#![forbid(unsafe_code)]` and `[lints] workspace = true`.

| Crate | Kind | Role | Error type |
|---|---|---|---|
| `recipe-domain` | lib | Entities, value objects, invariants, `Permission`, error codes, module `export` (hashed body, content hash). No I/O, no port trait | `PlantError`, `RecipeError`, `IdentityError`, `ExportError`, `LinkError` (the fifth enum, prefix `E-LNK`, ADR-0227) |
| `recipe-app` | lib | Use cases, ports (traits), permission checks, audit entries | `AppError`, `AuditError`, `StorageError` |
| `recipe-db` | lib | PostgreSQL adapters (`sqlx`), session store, unit of work | None public |
| `recipe-export` | lib | Export JSON Schema, JSON writer of the HTTP response, golden tests | None. It returns `ExportError` |
| `recipe-web` | lib | axum routers, askama templates, HTMX fragments, i18n, security headers, session cookie | `WebError` |
| `recipe-server` | bin + lib | Configuration, wiring, subcommands `serve`, `migrate`, `create-admin`, `healthcheck` | `anyhow::Error` |

Dependency rule:

- Among the workspace crates, `recipe-app` depends on `recipe-domain` only. It never uses `sqlx` or `axum`.
- `recipe-db` implements the ports of `recipe-app`. It has no public error type. It maps `sqlx::Error` by SQLSTATE into `StorageError`.
- Only `recipe-web` uses `recipe-export`. `recipe-server` does not depend on it.
- `recipe-web` uses no `sqlx` and no session library. The `session` table and its adapter belong to the project (ADR-0014).
- Other paths: `migrations/` (forward-only SQL), `deploy/` (Compose, Caddy, `db/initdb/01-roles.sh`), `openspec/` (specs and changes), `e2e/` (Playwright browser regression suite, ADR-0048), `tools/` (STE lint, coverage gate).

## Hard rules

- No panic paths. Outside tests the lints deny `unwrap`, `expect`, `panic!`, indexing, lossy casts, and unchecked arithmetic (`reliability.md` §2).
- Library crates use `thiserror`. Only `recipe-server` uses `anyhow`, and `main` returns `anyhow::Result<std::process::ExitCode>` (`reliability.md` §1.1, §2.3, A37, ADR-0125 (d)).
- A command runs in one transaction, after `READ ONLY` pre-reads that take no lock (ADR-0168, ADR-0213 (a)). `Login` and `ChangeOwnPassword` use the two transactions T1 and T2 (ADR-0035 (b)). The Basic check of the export routes and of the adapter routes also uses T1 and T2 (ADR-0109 (m), ADR-0227). A command locks rows in the order `machine` → `recipe` → `recipe_version` → `unit` → children (ADR-0015).
- Inside a transaction, no use case waits for I/O or for a lock that it does not hold. The parsing of the request and of its value objects runs before the transaction. The conversion of a value against the locked type tree and each other check of the locked state run under the lock. They use the CPU only and wait for no I/O (`reliability.md` §7.4).
- A command writes its audit entries through `UnitOfWork::commit(NonEmpty<AuditEntry>)`. `domain-model.md` §5 gives each commit path and the cases without an entry (I13).
- Security events go through `SecurityEventSink` in their own short transaction (ADR-0015, ADR-0022).
- The permission check is the first statement of every command use case and every query use case. HTTP only authenticates (ADR-0013).
- In read-only mode, every command except `Login`, `Logout`, `ExportVersion`, `ExportPlcConnection`, and `ReportLoadResult` returns `503 E-WEB-006` and writes nothing (A24, ADR-0154, ADR-0227).
- In read-only mode, the adapter report `ReportMachineState` also continues. It writes its link state and its lease with no audit entry. `ReportLoadResult` writes its audit entry (ADR-0227).
- In read-only mode, the gate layer refuses `ClaimLoadRequest` with `503 E-WEB-006` before the Basic check. The claim thus runs no hash and writes nothing (ADR-0227).
- The adapter routes under `/adapter/v1/` read no cookie and need no CSRF token and no `Origin` header. The CSRF layer and the `Origin` check skip each route of the class `Access::Adapter`. They never compare the path text (ADR-0227).
- Every answer of an adapter route is JSON and sets no `HX-*` header. Only the backstop panic layer keeps its plain `text/plain` `500` (ADR-0057, ADR-0227). `.claude/rules/web.md` gives the other rules of these routes.
- A passive request of the machine page checks the session and moves neither `last_seen_at` nor `expires_at` (ADR-0227).
- A passive request that fails in the error layer or in the inner panic layer gets `204`. `E-WEB-004` keeps `HX-Redirect: /login`, and the backstop panic layer keeps its plain `500` (ADR-0227).
- Every error code has exactly one row in `reliability.md` §1.2. Add the row before the variant that returns the code. Never reuse a code.
- Every error type has `code()`, except the marker `AcceptLoopEnded` of `recipe-server` (`reliability.md` §1.1, ADR-0125 (c)). An error variant never carries a password, a hash, a session token, or a cookie value (`reliability.md` §1.1).
- Log each error once: in the `WebError` to HTTP mapping, in the backstop panic layer, or in the supervisor of a background job. A job logs a handled fault once at `WARN` (`reliability.md` §1.1). The detached task of `Login`, `ChangeOwnPassword`, `UnlockLogin`, and the Basic check logs a lost security event once at `WARN`. The handler never logs it (ADR-0172). The drop of a detached result logs an error that no request received once at `WARN` (ADR-0173 (m)). A handler logs a failed read after a committed command once at `WARN` and gives a success answer (ADR-0163).
- Every numeric setting comes from `reliability.md` §7.11. A value repeated elsewhere must equal that table.
- A value object has one `parse` constructor and no public `new`. Exception: stored data has a `from_stored` constructor ([ADR-0166](docs/adr/0166-constructor-for-stored-data.md)). Code does not check it again after construction (`reliability.md` §4.3).
- This applies to `UnitPath`, `S7Address`, `TypeExpr`, `IecLiteral`, `LeafPath`, and every other value object.
- A numeric, duration, or instant leaf in JSONB is canonical decimal text. A time leaf is an integer count of its base unit (`reliability.md` §4.4, A43).

## Workflow

Each OpenSpec change follows this cycle. The names in backticks are skills.

1. Propose with `openspec-propose` (Opus).
2. Review the plan with `plan-eng-review` (Opus). Apply the findings with `openspec-update-change`.
3. Apply with `openspec-apply-change` and `superpowers:test-driven-development` (Sonnet, Haiku for mechanical tasks). Write the failing test first.
4. Review the code with `code-review` (Opus). Fix every CRITICAL and HIGH finding.
5. Run `superpowers:verification-before-completion`. Show the passing clippy, test, and fmt output before you report success.
6. Archive with `openspec-archive-change` after `cargo test` and `openspec validate` pass.

- Do not start an implementation before the user approves `tasks.md` of the change.
- Name the model in every `Agent()` call: Haiku for mechanical work, Sonnet for implementation, Opus for design and review.
- A PreToolUse hook runs `cargo test --workspace` before `openspec archive`. A failed test run blocks the archive.
- Commit messages follow Conventional Commits in English, for example `feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`.

## Commands

```bash
cargo clippy --all-targets --all-features -- -D warnings  # lint gate of CI
cargo test --workspace --all-features --locked            # every test of the workspace, as in CI
cargo test -p recipe-domain unit_path                      # one crate, tests whose name contains "unit_path"
cargo fmt --check
cargo deny check                                           # licenses, advisories, yanked crates, banned dependency edges
cargo llvm-cov --workspace                                 # coverage. CONTRIBUTING.md gives the gate of 80 % lines per crate
docker volume create "$RECIPE_PGDATA_VOLUME"  # once: the external data volume, name from deploy/.env (ADR-0103)
docker compose -f deploy/compose.yaml -f deploy/compose.build.yaml -f deploy/compose.dev.yaml up -d --build  # dev stack, needs deploy/.env and the secret files, start order in reliability.md 7.1
openspec validate --all
openspec list
cd e2e && npm ci && E2E_PASSWORD=<12 to 128 characters> npm test  # browser regression suite (ADR-0048), Node 22
bash -O globstar -O nullglob -c 'python -I tools/ste-lint/ste-lint.py docs/{architecture,adr,ops,user}/**/*.md openspec/specs/**/*.md README.md CONTRIBUTING.md CHANGELOG.md'  # scope of ADR-0023 and ADR-0135
```

- The `recipe-db` tests need Docker. They start their own PostgreSQL container with `testcontainers` (`reliability.md` §6, ADR-0101).
- Run `ste-lint.py` from Bash. The command sets `globstar` and `nullglob` like the CI job. Without `globstar`, Bash expands `**` to `*`.

## Where to look

| Question | Document and section |
|---|---|
| Which code does this error get? | `reliability.md` §1.2 |
| Which error type owns this variant? | `reliability.md` §1.1 |
| Which lock comes first? | `data-model.md` §6 intro, ADR-0015 |
| Which advisory lock class and key? | `data-model.md` §1.4 |
| What is in the export hash? | `api.md` §6 |
| Is this an Assumption? | `overview.md` §9 |
| Which requirement does this satisfy? | `overview.md` §7 |
| Which trigger enforces I-n? | `domain-model.md` §3 |
| Which errors and audit entries does a command have? | `domain-model.md` §5, `data-model.md` §6 |
| Which permission does a use case need? | `api.md` §3, `domain-model.md` §5.5 |
| Which value has this timeout, limit, or budget? | `reliability.md` §7.11 |
| What is the grammar of a value object? | `domain-model.md` §2, `reliability.md` §4.3 |
| What is the SQL name of a Rust field? | `data-model.md` §1.2 |
| Which grants does `recipe_app` have? | `data-model.md` §5.2 |
| Which status and fragment does an error get? | `api.md` §5 |
| How does the `row_version` protocol work? | `api.md` §4, ADR-0008 |
| What do the CSP and the HTMX configuration permit? | `api.md` §9 |
| Which lints and panic exceptions apply? | `reliability.md` §2 |
| Which tests does each level need? | `reliability.md` §6 |
| Which ADR is current for a topic? | `docs/adr/README.md`, decision map |
| What does a domain term mean? | `domain-model.md` §7 |
