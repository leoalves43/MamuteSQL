# Plan 022 — a design is recursive; the window edits one query of the tree at a time.

Risk: nothing irreversible (the builder only writes text). Driver change: the catalog read lists views.
Under `app/src/lib` unless said otherwise.

- [x] Catalog: relation kind, views for the builder only (`er_diagram.rs`, `er_commands.rs`, `api.ts`, mocks, test).
- [x] Model and SQL: `queryDesign.ts`, `queryBuild.ts`, `queryJoins.ts` (+tests). Done: generated SQL runs on PG 9.6 and 17.
- [x] State: `queryBuilder.svelte.ts` (+test): schemas, aliases, navigation, subqueries, unions.
- [x] Window: `QueryBuilder*.svelte`, i18n en/pt-BR. Done: svelte-check clean.
- [x] Docs: DESIGN.md, LOG, HANDOFF.
