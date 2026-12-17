# 003 — Plan: result filtering. Status: approved by owner 2026-12-16

## Architecture delta
The server filters: `SELECT * FROM (<statement>) AS mamute_filter WHERE (<condition>)`, newlines around both parts (trailing `--` comments). Built in core after parameter substitution. The UI keeps the unfiltered outcome (funnel value lists) and shows the filtered one. Client-side sort stays.

## Risks
- Re-running repeats side effects of functions (nextval etc.). Only a single SELECT/WITH/VALUES/TABLE is filterable; `INTO` and data-modifying words refuse (lexical, conservative).
- ORDER BY inside a subquery is preserved in practice, not guaranteed by SQL: verify on 9.6 in T6.
- The condition is user SQL: refuse top-level `;`, unbalanced parentheses, unterminated quotes/comments. Slip guard, not a security boundary.
- Nothing irreversible.

## Tasks
- [x] T1 Wrapper + validation. Files: crates/mamutesql-core/src/{result_filter.rs,lib.rs}. Done: unit tests for AC19, AC22, AC27.
- [x] T2 Funnel to condition (values, NULL, custom; identifier/literal quoting; AND with box). Files: result_filter.rs, identifiers.rs. Done: unit tests AC23, AC24.
- [ ] T3 (written; SQL verified on PG, app/src-tauri NOT compiled: missing apt libs) `run_query` and `export_query` take an optional filter. Files: app/src-tauri/src/{commands,service}.rs, app/src/lib/{api,mock,types}.ts. Done: AC20, AC26 integration test.
- [x] T4 Condition box replaces the text search. Files: app/src/lib/{FilterBar.svelte,resultFilter.ts,VirtualGrid,OutcomeView,QueryTab}.svelte, gridView.ts (+tests), i18n/{en,pt-BR}.ts. QueryTab is 501 lines: move result state out, do not grow it. Done: AC19, AC21, AC28.
- [x] T5 Column funnel + Custom dialog + highlight + clear all. Files: DESIGN.md first, app/src/lib/{ColumnFunnel,CustomFilterDialog}.svelte, VirtualGrid.svelte, i18n. Done: AC23-AC25, duplicate column names disabled.
- [ ] T6 Verify: npm test/check, cargo test/clippy, scripts/test-integration.sh (PG 9.6 + 17), browser `/?demo` in both themes, CHANGELOG.md, local AppImage rebuild.
