# Plan 017 — Copy tables between schemas. Status: DRAFT, waiting for owner approval. Spec: docs/specs/017-copy-tables.md

## Architecture delta
- `core/copy_plan.rs` (pure): from the source `TableDef`s, the owner's choices (names, structure/data, keys, foreign keys) and the table names already in the target, builds the structure statements in execution order, the notes ("foreign key X left out"), the conflicts, and per table the column list to copy. Reuses `ddl::table_ddl` and the renaming of `duplicate_table`.
- Serial columns: the copy gets its own sequence (`<table>_<column>_seq`, owned by the column) instead of sharing the source's, so it also works across databases; sequences continue after the highest copied value.
- `pg/copy_tables.rs`: rows move with `COPY (select cols) TO STDOUT` on a read-only repeatable-read session of the source into `COPY ... FROM STDIN` on the target's transaction. One path for same database and another database. Row counts, progress by counting row ends, cancel flag, rollback on any failure.
- Tauri: `copy_preview` (plan, SQL, row counts, conflicts), `copy_run` (progress events) and `copy_cancel`, patterned after `import_commands.rs`. UI: one dialog.
- No new dependency.

## Tasks (one commit each)
- [ ] T1 Plan builder (AC131-AC133): structure statements, renames, conflicts skipped, foreign keys only between copied tables, own sequences for serial columns. Files: crates/mamutesql-core/src/{copy_plan.rs,lib.rs}. Done: unit tests (rename, conflict, fk kept/left out with note, keys off, serial default rewritten, generated columns not copied, order).
- [ ] T2 Row copy and run (AC134, AC135, AC137): count rows, stream COPY between sessions, one transaction on the target, setval, progress callback, cancel. Files: crates/mamutesql-pg/{src/copy_tables.rs,src/lib.rs,tests/copy_tables.rs}, scripts/test-integration.sh. Done: on PG 9.6 and 17, same database and a second database: rows and nulls identical, identity ALWAYS and serial continue after the maximum, an existing table is skipped, a failing table leaves the target unchanged, cancel leaves nothing, the source is not changed.
- [ ] T3 Commands (AC133, AC136): preview, run with progress events, cancel; read-only refused; production confirmation checked server side too. Files: app/src-tauri/src/{copy_commands.rs,lib.rs}. Done: clippy and tests.
- [ ] T4 Window (AC130-AC136): schema menu entry, target pickers, table list with find box, options, conflict rows with rename, SQL and row counts, typed confirmation on production, progress and cancel, summary. Files: app/src/lib/{CopyTablesDialog,CopyTableList}.svelte, copy.svelte.ts + test, api.ts, mock.ts, types.ts, ObjectBrowser.svelte, i18n/*; DESIGN.md. Done: vitest, svelte-check, seen in ?demo.
- [ ] T5 CHANGELOG (2.4.0 section), LOG, HANDOFF. Done: CI green. No release until the owner asks.

## Risks
- Writes data to the target. Mitigated: one transaction, never overwrites, shows the SQL and counts first, typed confirmation on production, read-only connections refused.
- A very large table makes a long transaction and holds a read snapshot on the source for the whole copy; the dialog shows progress and cancel, and the summary says how long it took.
- Types that do not round-trip through COPY text between two servers of different versions are not expected (same server), but enums, domains and custom types of the source must already exist in the target database; if not, the server's message is shown and nothing changes.
- Triggers on the target schema's tables are not involved (new tables), but column defaults using functions that exist only in the source schema fail with the server's message.
- Seen only in ?demo and backend tests until clicked in the native app.
