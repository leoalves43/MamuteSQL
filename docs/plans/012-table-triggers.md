# 012 — Plan: table triggers. Status: done 2026-12-21, not released

## Architecture delta
`mamutesql-pg` reads triggers (`pg_trigger`, not internal); `mamutesql-core` builds the statements; the existing preview-then-apply flow runs them. The table window gets a fourth sub-tab.

## Risks
- Dropping or disabling a trigger silently changes what the database does on every write. Mitigation: AC88, AC89; tests only on throwaway Docker servers.
- The statement typed in "Edit" runs as written: it is shown before running.

## Tasks
- [x] T1 Read triggers and add them to table DDL and duplicate (AC85, AC86, AC90). Files: crates/mamutesql-core/src/ddl.rs, new trigger_sql.rs; crates/mamutesql-pg/src/{definition,new triggers}.rs, tests. Done: tests on 9.6 and 17.
- [x] T2 Enable, disable, drop, create, replace (AC87-AC89). Files: trigger_sql.rs, triggers.rs, app/src-tauri/src/object_commands.rs, lib.rs. Done: integration tests, read-only refused.
- [x] T3 Sub-tab and dialogs (AC85-AC89). Files: DESIGN.md first, app/src/lib/{TableTab,new TableTriggers,new TriggerDialog}.svelte, state module and test, api.ts, mock.ts, types.ts, i18n. Done: seen in `/?demo`.
- [x] T4 Verify, changelog, handoff.
