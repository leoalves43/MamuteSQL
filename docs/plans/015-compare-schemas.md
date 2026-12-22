# Plan 015 — Compare two schemas. Status: approved by owner 2026-12-22. Spec: docs/specs/015-compare-schemas.md

## Architecture delta
- New pure module `core/schema_diff.rs`: a `SchemaSnapshot` (tables, columns, constraints, indexes, views, functions, triggers, sequences, each with a comparable definition string) and `diff(source, target) -> Vec<Difference>`. No I/O.
- New `core/diff_script.rs`: turns ticked `Difference`s into ordered SQL (drops marked, creates after dependencies).
- New `pg/schema_snapshot.rs`: reads one schema's snapshot from the catalog (read-only queries, reusing `table.rs`, `definition.rs`, `triggers.rs` where they already give definitions).
- A schema in another database of the same server needs a second session with the same credentials; the snapshot is read per session, the diff is joined in the app.
- New Tauri commands `compare_schemas` and `compare_script`, then one dialog in the UI.

## Tasks (one commit each)
- [x] T1 Diff engine (AC111-AC113): snapshot types and `diff`; identical gives empty. Files: crates/mamutesql-core/src/{schema_snapshot.rs,diff_entries.rs,schema_diff.rs,schema_diff_tests.rs,lib.rs}. Done: unit tests per object kind (only in source, only in target, different, identical).
- [x] T2 Script generator (AC114-AC116): create, alter and drop SQL from chosen differences; drops marked and listed last; foreign keys after tables; drop before create for the same name. Files: crates/mamutesql-core/src/{diff_script.rs,lib.rs}. Done: unit tests incl. ordering.
- [x] T3 Catalog reader (AC111, AC117): snapshot of one schema, read-only. Files: crates/mamutesql-pg/{src/schema_snapshot.rs,src/lib.rs,tests/schema_compare.rs}, scripts/test-integration.sh. Done: on PG 9.6 and 17, two seeded schemas give the expected differences; comparing writes nothing.
- [ ] T4 Commands (AC110, AC117): list databases/schemas, compare, build script; allowed on read-only connections. Files: app/src-tauri/src/{compare_commands.rs,lib.rs}. Done: clippy and tests.
- [ ] T5 Window (AC110, AC112, AC114, AC115): menu entry, source/target pickers, differences grouped by kind with side-by-side definitions, ticks (target-only unticked), "Generate script" opens the editor. Files: app/src/lib/{CompareDialog,CompareDiffList}.svelte, compare.svelte.ts + test, api.ts, mock.ts, types.ts, menu.ts, i18n/* (pt-BR and English); DESIGN.md only if a new token is needed. Done: vitest, seen in ?demo.
- [ ] T6 CHANGELOG, HANDOFF, ARCHITECTURE note if structure changed. Done: CI green. No release without the owner asking.

## Risks
- A generated script can drop objects or data (dropped tables, columns). Mitigated: drops start unticked, are marked in the script, and nothing runs automatically. Still, the owner must read it.
- Definitions that differ only in formatting (view/function bodies, defaults) may show as "different". Compare the catalog's normalized text (`pg_get_viewdef`, `pg_get_functiondef`, `pg_get_expr`), not raw source.
- Column type changes in the script use a plain cast and may fail or rewrite the table, as in spec 014; the script says so in a comment.
- Cross-database compare needs a second session; its cost and failure (no permission on the other database) must show a clear message.
- Not seen in the native app until T5 is clicked through; only `?demo` and backend tests.
