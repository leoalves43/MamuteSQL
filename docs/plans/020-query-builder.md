# 020 — Plan. Approval gate waived by the owner 2026-12-23.
Delta: no backend change; reuses `er_diagram` (tables, columns, foreign keys). SQL is built in the UI, pure.
Files: app/src/lib/{queryBuild.ts,queryBuilder.svelte.ts,QueryBuilder*.svelte,ObjectBrowser.svelte}, i18n.
- [x] B1 Pure SQL builder + tests
- [x] B2 State + dialog + schema menu entry
