# Plan 001 — MamuteSQL core (DRAFT, awaiting approval). Spec: ../specs/001-core.md

## Architecture delta (greenfield)
Cargo workspace under MamuteSQL/: `crates/mamutesql-core` (domain, no I/O), `crates/mamutesql-pg` (Postgres driver behind `Driver` trait), `crates/mamutesql-export`, `crates/mamutesql-ai`, `app/` (Tauri 2 + TS/CodeMirror 6). Third-party libs wrapped behind own traits; dependencies injected. Logs in TOON/JSON.

## Risks
- R1 WebKitGTK grid lag on huge results -> virtualized grid, stream rows in pages (verify with AC8-style benchmark in T6).
- R2 AI: `AiProvider` trait with two backends, CLI (default, zero marginal cost, uses owner's logged-in Claude Code / Codex) and API (optional, off by default). Dev/tests use a `FakeAiProvider`, never real calls. Spike before T11 to learn how DataGrip-style CLI integration works (ACP or plain subprocess).
- R3 Credentials: keyring crate behavior differs per OS; fall back to explicit encrypted file only with owner OK.
- R4 Irreversible: publishing repo/license (Apache-2.0 header policy). No publish before owner says so.
- R5 Minimum server is PostgreSQL 9.6 (Embras runs 9.6.22, validated 2026-12-14). Catalog queries must be version-aware: no pg_sequence/procedures/generated cols before 10/11/12. Integration tests run PG 9.6 AND a current PG in Docker.
- R6 (resolved 2026-12-14) Rust 1.100.1 installed via rustup in ~/.cargo (owner must have ~/.cargo/bin in PATH).

## Tasks (one task = one commit; mark [x] when done)
- [x] T1 Scaffold: workspace, LICENSE (Apache-2.0), DESIGN.md (pure-black tokens), fmt/clippy/prettier, `cargo test` green. Files: Cargo.toml, LICENSE, DESIGN.md, crates/*. Done: lint+test pass on empty crates.
- [x] T2 Param parser: `:name` with configurable prefix; ignores `::`, strings, comments, dollar-quotes. Files: mamutesql-core/src/params.rs. Done: AC3 tests incl. edge cases.
- [x] T3 Connection model + alias (server and database) + store + keyring wrapper. Files: mamutesql-core/src/connection*.rs. Done: round-trip test; no plaintext password on disk.
- [x] T4 Postgres driver (concrete `PgSession` in mamutesql-pg; shared types in mamutesql-core/driver.rs): connect (TLS prefer/require/disable), list dbs/schemas/objects, run, cancel. Own catalog queries. Done: Docker tests on PG 9.6 and 17 (scripts/test-integration.sh) + read-only smoke on Embras 9.6.22.
- [x] T5 Tauri 2 shell (app/src-tauri) + Svelte 5 UI + registration dialog (several DBs per server, aliases, load databases, env, SSL, read-only). Done: AC1 checked visually in browser with mock backend (service logic unit-tested); real Tauri debug binary built and launched 8 s without errors (window not inspected).
- [x] T6 Query tabs (add/close/reorder state in tabs.ts, localStorage restore), CodeMirror 6 editor with DESIGN.md colours, `:param` dialog, virtualized grid, run/cancel via per-tab sessions, row cap 50k. Done: AC2 + AC3 UI checked in browser with mock backend (5 tabs restored, 100k rows render ~15 DOM rows); drag-reorder covered by unit tests only, not exercised by hand.
- [x] T7 search_path picker (2 clicks, per-tab session) + schema-aware autocomplete (tables/columns of path schemas, qualified and unqualified). Done: AC6 checked in browser with mock; driver tested on PG 9.6 and 17.
- [x] T8 Safety: statement guard (DELETE/UPDATE without WHERE, DROP, TRUNCATE; also inside CTEs and EXPLAIN ANALYZE) with confirm dialog, env colour dot on tabs + top bar for prod/staging, read-only sessions (SET default_transaction_read_only). Done: AC7 checked in browser with mock; read-only verified on PG 9.6 and 17. Env colours not yet seen with a real registered server.
- [x] T9 Export of query results: mamutesql-export (XLSX, CSV, JSON, SQL INSERTs, HTML, XML; 100k-row XLSX tested structurally), export_query command re-runs the statement uncapped, native save dialog, UI dialog. Done: AC4 covered by tests on the zip/sheet XML; NOT opened in Excel/LibreOffice (none installed here) and the real save dialog was not exercised by hand.
- [x] T10 Object tree (schemas → grouped objects, filter), DDL view (table, view, matview, function, procedure) opened in a new tab, Duplicate table (same/other schema, structure or +data, FKs optional) as a reviewable script. Done: AC5 verified on PG 9.6 and 17 (copy DDL == source DDL after name normalisation; data and identity continue). Gaps: sequence/foreign-table DDL, triggers/grants/comments not copied (stated in the script header); UI seen only with mock backend.
- [x] T11 AI: spike (docs/ai-spike.md), mamutesql-ai (AiProvider trait, Claude Code + Codex CLI providers, injectable runner, FakeAiProvider, schema-only prompt), Ask AI panel with Insert (never auto-runs). Done: both CLIs detected on this machine. NOT done: real answers verified (costs quota, owner runs the ignored live test), API backends (deferred).
- [x] T12 Packaging (AppImage/deb first), startup benchmark. Done: AC8 measured and logged. AC8: window visible 163-215 ms after launch (5 runs, release binary, warm cache, xdotool by PID; window-mapped, not first paint).
- [x] T13 Splash + icon + About dialog. Logo app/assets/logo.svg (mammoth on Brazil flag colors), icons via `npx tauri icon assets/logo-1024.png`.
