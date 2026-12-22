# Plan 019 — SQL monitor. Status: DRAFT, waiting for owner approval. Spec: docs/specs/019-sql-monitor.md

## Architecture delta
- `core/sql_log.rs` (pure): `SqlEntry` (id, time, connection, origin, duration, rows, sql, error), the `SqlSink` trait (`record(entry)`), a 1000-entry ring buffer, the password redaction of statements, and the filter function (text, connection, origin, only errors). Tested without a server.
- `pg`: `PgSession` receives an optional `Arc<dyn SqlSink>` and an origin; every statement the crate sends goes through four thin helpers that time it and report it (query, query_one, simple/batch, copy). The ~60 direct uses of `client` in the modules move to them, so nothing is missed and nothing changes in what is sent.
- Tauri: a `SqlMonitor` state implements the sink. It records only while the window is open (AC155): `monitor_start(channel)` sends each new entry to the window, `monitor_stop` drops the list. `live::connect` attaches the sink to every session.
- UI: `sqlMonitor.svelte.ts` (follow-newest, pause, clear, filters) and one window. Open in editor reuses the existing "new editor tab with text" path.
- No new dependency.

## Tasks (one commit each)
- [ ] T1 Log types, ring, redaction and filter (AC150, AC152, AC153, AC155, AC156). Files: crates/mamutesql-core/{src/sql_log.rs,src/lib.rs}. Done: unit tests (ring drops the oldest at 1000, slow mark over 1 s, `PASSWORD '...'` text never kept, filters combine, filter hides without losing).
- [ ] T2 Report from the driver (AC150, AC152, AC157). Files: crates/mamutesql-pg/src/*.rs (helpers in session.rs, call sites in the other modules), tests/sql_log.rs, scripts/test-integration.sh. Done: with a named fake sink on PG 9.6 and 17, the editor path, a catalog read, a failing statement and a COPY each produce one entry with duration, rows and the server's error; results are identical to before; whole existing integration suites still pass.
- [ ] T3 Commands (AC151, AC155, AC157). Files: app/src-tauri/src/{monitor_commands.rs,live.rs,lib.rs}. Done: clippy and tests; nothing is recorded before the first start.
- [ ] T4 Window (AC150-AC154): Tools menu entry, live list that follows the newest, Pause and Clear, filters, error and slow marks, full text on click, copy one or all shown, open in editor on the same connection. Files: app/src/lib/{SqlMonitorDialog.svelte,sqlMonitor.svelte.ts,sqlMonitor.test.ts,ObjectBrowser.svelte,api.ts,mock.ts,types.ts},i18n/*; DESIGN.md. Done: vitest, svelte-check, seen in ?demo.
- [ ] T5 CHANGELOG, LOG, HANDOFF. Done: CI green. No release until the owner asks.

## Risks
- Moving every `client` call to helpers is a wide, mechanical change: guarded by the existing integration suites on both servers and by the new test.
- Password redaction is text-based (`PASSWORD '...'`, `ENCRYPTED PASSWORD`); an unusual spelling could slip through, so the role dialog's own SQL is covered by a test and the limit is written in the spec's reconcile.
- A very chatty app (catalog polling) fills the 1000 entries quickly; filters and Pause are the answer, and the oldest are dropped, never the newest.
- Seen only in ?demo and backend tests until clicked in the native app.
