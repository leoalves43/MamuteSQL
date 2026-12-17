# 005 — Plan: cell editing. Status: approved by owner 2026-12-17

## Architecture delta
Preparing the statement (not running it) gives each column's table and attribute. `mamutesql-core` builds `UPDATE ... SET col = 'new' WHERE key = 'k' AND col::text IS NOT DISTINCT FROM 'old'`. Save runs them in one transaction on a separate session with `lock_timeout`, so the tab's own transaction is never committed.

## Risks
- IRREVERSIBLE: a committed edit cannot be undone by the app. Mitigation: statements shown, confirm, exactly one row per UPDATE.
- A row locked by the tab's open transaction makes Save fail by timeout (nothing written).
- PG 9.6 float text may not round-trip: Save would report a false conflict (safe direction); verify in E2.
- QueryTab (479), commands.rs (471), service.rs (465) are near the 500-line limit: new code goes in new modules.

## Tasks
- [x] E1 UPDATE builder. Files: crates/mamutesql-core/src/{row_edit.rs,lib.rs}. Done: unit tests for quoting, NULL, key choice (AC40, AC46).
- [x] E2 Column origin, key detection, apply with one-row check. Files: crates/mamutesql-pg/{Cargo.toml,src/{edit.rs,lib.rs},tests/integration.rs}. Done: AC37, AC38, AC42, AC44 on PG 9.6 and 17.
- [x] E3 Commands. Files: app/src-tauri/src/{edit_commands.rs,lib.rs}. Done: read-only refused (test).
- [x] E4 Pending edits, inline editor, View action. Files: DESIGN.md first, app/src/lib/{cellEdits.svelte.ts,GridCell.svelte,VirtualGrid.svelte,FilterBar.svelte,ColumnFunnel.svelte,resultFiltering.svelte.ts}, i18n. Done: AC37, AC39, AC40, AC43, AC45 (unit tests).
- [x] E5 Key columns dialog, Save/Discard, statements confirm. Files: app/src/lib/{KeyColumnsDialog,EditBar}.svelte, {tabEditBackend,exportRun}.ts (keep QueryTab under 500 lines), OutcomeView.svelte, QueryTab.svelte, api.ts, mock.ts, types.ts. Done: AC41, AC46 in `/?demo`.
- [x] E6 Verify: tests, integration, `/?demo`, CHANGELOG, AppImage.
