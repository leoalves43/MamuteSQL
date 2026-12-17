# Plan 006 — Table window (spec 006)

Architecture: a tab may now be a table window (`QueryTab.table`), rendered by `TableTab.svelte`.
The Data sub-tab is an ordinary query built in `mamutesql-core::table_data`, with the filter inside
and `ORDER BY key DESC LIMIT` outside, so grid, filter, export and cell editing are reused as they
are. Nothing irreversible; no new dependency.

- [x] W1 Fields and data statement. Files: crates/mamutesql-core/src/{table_data.rs,lib.rs},
  crates/mamutesql-pg/{src/{table.rs,lib.rs},tests/integration.rs},
  app/src-tauri/src/{table_commands.rs,lib.rs}. Done: AC48, AC50, AC51 (unit + integration 9.6/17).
- [x] W2 Open from the tree; Fields and DDL sub-tabs. Files: app/src/lib/{tabs.ts,TabBar.svelte,
  ObjectRow.svelte,ObjectBrowser.svelte,TableTab.svelte,TableFields.svelte,types.ts,api.ts,mock.ts,
  i18n}, App.svelte, DESIGN.md. Done: AC47, AC49, AC54 in `/?demo`.
- [x] W3 Data sub-tab. Files: app/src/lib/{TableData.svelte,tableRows.svelte.ts}, mock.ts.
  Done: AC50-AC54 (unit tests + `/?demo`).
- [x] W4 Verify, CHANGELOG, AppImage, push, PR, merge when CI passes.
