# Plan 014 — Change and drop a column. Status: approved by owner 2026-12-21. Spec: docs/specs/014-column-actions.md

## Architecture delta
None new. Same path as "New column": the UI sends a column name and a `ColumnDef`, the backend rebuilds the SQL with the ALTER diff (`core/alter.rs`) and applies it in one transaction. What a drop takes along is read from `pg_depend`, without locking the table.

## Tasks (one commit each)
- [x] T1 Scripts (AC101, AC103): change and drop one column; no change gives nothing to run. Files: crates/mamutesql-core/src/{add_column.rs → column_change.rs,lib.rs}. Done: unit tests.
- [x] T2 What goes with a column (AC102). Files: crates/mamutesql-pg/{src/table.rs,tests/integration.rs}. Done: on PG 9.6 and 17 the list matches what really disappears (single and multi-column, expression index); a dependent view makes the drop fail and change nothing.
- [x] T3 Commands (AC103, AC104): preview and apply, read-only refused. Files: app/src-tauri/src/{column_commands.rs,lib.rs}. Done: clippy and tests.
- [x] T4 Window (AC100-AC104): row selection, right-click and "Column" button, one dialog for new and change, one for drop. Files: app/src/lib/{TableFields,TableTab,NewColumnDialog → ColumnDialog,DropColumnDialog}.svelte, newColumn → columnForm.svelte.ts + test, api.ts, mock.ts, types.ts, i18n/*; DESIGN.md if the selected row needs a token note. Done: vitest, seen in ?demo.
- [x] T5 CHANGELOG, HANDOFF. Done: CI green. No release without the owner asking.

## Risks
- Dropping a column destroys its data for good; there is no undo here. Back up first when it matters.
- Changing a type rewrites the table and locks it; values are converted with a plain cast and the change fails whole if one does not convert. Both are said in the dialog.
- A cast can succeed and still lose precision (numeric to integer rounds; timestamp to date drops the time). The dialog says so.
