# 004 — Plan: data import. Status: approved by owner 2026-12-17

## Architecture delta
New crate `mamutesql-import` reads CSV/XLSX into text rows (thin wrapper over `csv`, `encoding_rs`, `calamine`). `mamutesql-core` converts date/decimal/NULL text. `mamutesql-pg` loads with `COPY ... FROM STDIN` inside one transaction on a session opened only for the import.

## Risks
- IRREVERSIBLE: a committed import cannot be undone by the app. Mitigation: preview, prod confirm, all-or-nothing.
- Three new dependencies (to be fetched from crates.io).
- Table triggers run during COPY.

## Tasks
- [x] I1 Read files. Files: crates/mamutesql-import/*, Cargo.toml. Done: unit tests AC29, AC30 (both encodings, XLSX sheets).
- [x] I2 Convert values and map columns. Files: crates/mamutesql-core/src/{import_values.rs,lib.rs}. Done: unit tests AC31, AC32.
- [x] I3 COPY in one transaction, cancel, error with file line/column. Files: crates/mamutesql-pg/src/{import.rs,lib.rs}, tests/integration.rs. Done: AC34, AC36 on PG 9.6 and 17.
- [x] I4 Commands. Files: app/src-tauri/src/{import_commands.rs,lib.rs}. Done: read-only refused (test).
- [x] I5 UI: menu entry, dialog, mapping, preview, progress. Files: app/src/lib/{ImportDialog,ImportOptions}.svelte, {importSession.svelte.ts,objectActions.ts,ObjectBrowser.svelte,api.ts,mock.ts,types.ts}, i18n. ObjectBrowser is 304 lines: keep import state in the dialog. Done: AC33, AC35, checked in `/?demo`.
- [x] I6 Verify: tests, integration, `/?demo`, CHANGELOG. AppImage rebuilt together with 005.
