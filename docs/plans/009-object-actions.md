# 009 — Plan: object actions. Status: done 2026-12-21, not released

## Architecture delta
`mamutesql-core` builds duplicate, rename and drop statements per kind (pure). The backend returns them as a script and, on confirm, runs them in one transaction on a session of its own. The sidebar menu also opens on right-click.

## Risks
- IRREVERSIBLE: DROP, above all with CASCADE, destroys data. Mitigation: AC74-AC77; tests only on throwaway Docker servers.
- A rename breaks function bodies that refer to the old name (views follow it). The dialog says so.

## Tasks
- [x] O1 Rename and drop statements for every kind (AC73, AC75, AC78). Files: new crates/mamutesql-core/src/object_sql.rs, lib.rs. Done: unit tests for quoting and signatures.
- [x] O2 Duplicate definitions for every kind, foreign tables included (AC72, AC78, AC79). Files: crates/mamutesql-core/src/{object_sql,typedef}.rs, crates/mamutesql-pg/src/{definition,typedef}.rs. Done: unit tests.
- [x] O3 Signatures, dependents, apply in one transaction (AC74, AC75, AC77, AC80). Files: new crates/mamutesql-pg/src/object_actions.rs, tests/integration.rs, new app/src-tauri/src/object_commands.rs, lib.rs. Done: each kind duplicated, renamed, dropped on PG 9.6 and 17; read-only refused.
- [x] O4 Right-click menu, dialogs, tree refresh (AC71-AC78). Files: DESIGN.md first, app/src/lib/{ObjectRow,ObjectBrowser,DuplicateDialog,objectActions,api,mock,types}, new ObjectActionDialog.svelte, i18n. Done: unit tests; seen in `/?demo`.
- [x] O5 Verify, changelog, handoff. No release without the owner asking.
