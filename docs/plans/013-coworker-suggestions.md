# Plan 013 — Sidebar, table details, new column, type to filter. Status: approved by owner 2026-12-21. Spec: docs/specs/013-coworker-suggestions.md

## Architecture delta
None new. Table details reuse `tableDefinition` (constraints, indexes) plus one new comment query. A new column goes through the existing ALTER diff; the backend rebuilds the SQL and runs it in one transaction (the UI never sends SQL to run).

## Tasks (one commit each; DESIGN.md first where a component is new)
- [x] T1 Resizable sidebar (AC93): drag the border, arrow keys on it, double-click restores 280 px; 200 px to half the window, remembered; full name on hover. Files: DESIGN.md, app/src/lib/{sidebarWidth.ts+test,SidebarResizer.svelte,ObjectRow.svelte,i18n/*}, app/src/App.svelte. Done: vitest, seen in ?demo.
- [x] T2 Webview menu off (AC99), kept on text fields and the editor. Files: app/src/lib/nativeMenu.ts+test, app/src/main.ts. Done: vitest, ?demo.
- [x] T3 Type to filter (AC98): letters, digits and `_` on a focused object go to the search box, Backspace and Esc edit it. Space and Enter keep opening the item. Files: app/src/lib/{typeToFilter.ts+test,ObjectBrowser.svelte}. Done: vitest, ?demo.
- [x] T4 Table details (AC94, AC95): new "Restrições e índices" view and the table comment in the header; comment column wraps. Files: crates/mamutesql-pg/src/table.rs, tests/integration.rs, app/src-tauri/src/{table_commands.rs,lib.rs}, app/src/lib/{TableTab,TableFields,TableConstraints}.svelte, api.ts, types.ts, mock.ts, i18n/*. Done: integration on PG 9.6 and 17, ?demo.
- [x] T5 New column (AC96, AC97). Files: crates/mamutesql-core (column script), app/src-tauri/src/{column_commands.rs,lib.rs}, app/src/lib/{newColumn.svelte.ts+test,NewColumnDialog,TableFields,TableTab}.svelte, api.ts, mock.ts, i18n/*. Done: unit and integration tests (NOT NULL without default changes nothing; read-only refused), ?demo.
- [ ] T6 CHANGELOG, HANDOFF. Done: CI green. No release without the owner asking.

## Risks
- AC99 also removes the webview's right-click "Copy" on result text; Ctrl+C still works.
- Adding a column changes the real table; dropping it afterwards is not offered here.
- On PostgreSQL 9.6 a column with a default rewrites the whole table and locks it: the dialog says so.
