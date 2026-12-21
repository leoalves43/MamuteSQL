# 007 — Plan: insert and delete rows. Status: approved by owner 2026-12-21

## Architecture delta
The pending state of a result gains new rows and rows marked for deletion. `TableEdits` carries `inserts` and `deletes`; `mamutesql-core` builds the statements; `apply_edits` runs them in the existing single transaction, in the order DELETE, UPDATE, INSERT (a freed unique value can be reused), each touching exactly one row. A small registry of tabs with unsaved changes lets `App` ask before closing.

## Decisions to approve with this plan
- A new row that does not match the query or filter is saved but not shown after reload; a notice says how many rows were inserted (narrows AC62).
- `GENERATED ALWAYS AS IDENTITY` columns cannot be typed in a new row (extends AC57).
- New rows stay at the top of the grid until saved; sorting does not move them.
- Rows are selected by clicking the row number (Ctrl and Shift extend). No new keyboard shortcuts.

## Risks
- IRREVERSIBLE: a committed DELETE (and what the database cascades from it) cannot be undone. Mitigation: statements and row count shown, confirm, old-value guard, one row per statement. Cascaded rows are not counted; the confirmation says they may exist.
- Asking before closing the app needs the `core:window:allow-destroy` permission; only checkable in the native window, not in `/?demo`.
- `QueryTab.svelte` is at 500 lines: R5 extracts before adding.

## Tasks
- [x] R1 INSERT and DELETE builders (AC56, AC61). Files: crates/mamutesql-core/src/row_edit.rs. Done: unit tests for omitted columns, NULL vs empty, `default values`, delete guard.
- [x] R2 Insertable columns; apply names the failing row (AC57, AC60, AC61). Files: crates/mamutesql-pg/{src/edit.rs,tests/integration.rs}, app/src-tauri/src/edit_commands.rs. Done: integration green on PG 9.6 and 17 (conflict, FK failure, rollback); read-only refused.
- [x] R3 Pending inserts and deletions (AC55, AC56, AC58, AC59, AC63). Files: app/src/lib/{cellEdits.svelte.ts,cellEdits.test.ts,types.ts,mock.ts}. Done: unit tests.
- [x] R4 Grid and bar: selection, New, Duplicate, Delete, highlights, confirm with count, inserted notice (AC55, AC58-AC62). Files: DESIGN.md first, app/src/lib/{VirtualGrid,GridCell,EditBar,QueryTab,TableData,OutcomeView}.svelte, new rowSelection.ts + test, new RowActions.svelte, i18n/{en,pt-BR}.ts. Done: seen working in `/?demo`; every file under 500 lines.
- [x] R5 Ask before discarding (AC64): rerun, filter, refresh, close tab, close app. Files: new app/src/lib/unsavedChanges.svelte.ts + test, app/src/App.svelte, {QueryTab,TableTab,TableData}.svelte, new TabBadges.svelte (extracted from QueryTab), resultFiltering.svelte.ts + test, app/src-tauri/capabilities/default.json, i18n. Done: unit tests; dialogs seen in `/?demo`; window close tried in the native app, or reported as not tried.
- [ ] R6 Verify: tests, lint, integration, `/?demo`, CHANGELOG, Windows installer build and reinstall; every AC55-AC64 checked.
