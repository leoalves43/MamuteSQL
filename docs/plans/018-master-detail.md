# Plan 018 — Master-detail panel. Status: DRAFT, waiting for owner approval. Spec: docs/specs/018-master-detail.md

## Architecture delta
- `core/master_detail.rs` (pure): from one foreign key and the selected row's values builds the child query (`WHERE child_col = value`, composite keys with AND, values quoted as literals) and its count query; builds the filter that opens a table on one row. A null in any key column means "no rows" without a query.
- `pg/table_links.rs`: one catalog read of the foreign keys of one table, both directions: incoming (children) and outgoing (parents), with column pairs. Command `table_links(server_id, database, schema, table)` on a short-lived read-only session.
- UI: `detail.svelte.ts` holds the selected row, the links, per-tab counts and the active tab; every selection bumps a request number so older loads are dropped. Child rows reuse the table window's grid and `tableDataSql` paging; the panel runs on the table tab's own session (read-only queries).
- No new dependency.

## Tasks (one commit each)
- [ ] T1 Query builder (AC142, AC143, AC144, AC145). Files: crates/mamutesql-core/{src/master_detail.rs,src/lib.rs}. Done: unit tests (single and composite keys, null key gives no query, quotes and odd characters in values, filter for opening a row, names quoted).
- [ ] T2 Links reader and command (AC140, AC141, AC144, AC147). Files: crates/mamutesql-pg/{src/table_links.rs,src/lib.rs,tests/table_links.rs}, app/src-tauri/src/{table_commands.rs,lib.rs}, scripts/test-integration.sh. Done: on PG 9.6 and 17 a seeded pair of tables, a composite key and two keys from the same child give the right incoming and outgoing links; nothing is written.
- [ ] T3 Panel state (AC141-AC143, AC146). Files: app/src/lib/{detail.svelte.ts,detail.test.ts}, api.ts, mock.ts, types.ts. Done: unit tests with a named fake backend (counts per tab, null key message, newer selection wins over older, failure stays in the panel).
- [ ] T4 Panel (AC140-AC147): toolbar toggle shown only with incoming keys, tabs with counts, child grid, parents list, click a parent and double click a child open that table filtered on the row, draggable height remembered. Files: app/src/lib/{DetailPanel.svelte,TableData.svelte,TableTab.svelte,ObjectBrowser.svelte or the open-table path},i18n/*; DESIGN.md. Done: vitest, svelte-check, seen in ?demo.
- [ ] T5 CHANGELOG (2.5.0 section, with the Tab fix), LOG, HANDOFF. Done: CI green. No release until the owner asks.

## Risks
- Opening a table "filtered on one row" needs the table tab to accept an initial filter; if that path is missing it is added in T4 and listed here.
- A selected row must be readable from the grid: if VirtualGrid does not expose selection, T4 adds an event, touching its file.
- A child with millions of rows and no index on the key makes a slow count; counts run per tab in the background and the grid shows loading, a newer selection cancels the wait.
- Seen only in ?demo and backend tests until clicked in the native app.
