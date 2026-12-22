# Plan 016 — ER diagram of a schema. Status: DRAFT, waiting for owner approval. Spec: docs/specs/016-er-diagram.md

## Architecture delta
- `pg/er_diagram.rs`: one read of a schema's tables, columns (type, key marks) and foreign keys (including those that point to another schema). Types `ErDiagram`, `ErTable`, `ErColumn`, `ErLink` live next to it and are serialized to the UI.
- One Tauri command `er_diagram(server_id, database, schema)` on a short-lived read-only session.
- UI only otherwise: `erLayout.ts` (pure, tested) places the boxes; `ErDiagramDialog.svelte` draws SVG with pan, zoom and dragging; export reuses the SVG text. Filtering and the 200-table gate are UI logic over the loaded data.
- No new dependency: layout and SVG are written here.

## Tasks (one commit each)
- [ ] T1 Catalog reader (AC120, AC121, AC126). Files: crates/mamutesql-pg/{src/er_diagram.rs,src/lib.rs,tests/er_diagram.rs}, scripts/test-integration.sh. Done: on PG 9.6 and 17, a seeded schema gives its tables, columns, PK and FK marks, composite keys and a link to another schema; nothing is written.
- [ ] T2 Command (AC126). Files: app/src-tauri/src/{er_commands.rs,lib.rs}. Done: clippy and tests.
- [ ] T3 Layout (AC122): groups tables by connection, orders them to shorten links, grid per group, links routed box edge to box edge. Files: app/src/lib/{erLayout.ts,erLayout.test.ts}. Done: unit tests (connected tables are neighbours, no overlap, deterministic, isolated tables placed, 300 tables lay out fast).
- [ ] T4 Filter rule (AC123, AC124): pure functions for "matching tables plus their neighbours" and the over-200 gate. Files: app/src/lib/erFilter.ts + test. Done: unit tests.
- [ ] T5 Window (AC120-AC124): schema menu entry, SVG boxes and links, pan/zoom/drag, double click opens the table, filter box, big-schema prompt, empty message. Files: app/src/lib/{ErDiagramDialog,ErTableBox}.svelte, er.svelte.ts + test, api.ts, mock.ts, types.ts, ObjectBrowser.svelte, i18n/*; DESIGN.md. Done: vitest, svelte-check, seen in ?demo.
- [ ] T6 Export (AC125): Save as SVG and Copy as image (PNG). Files: app/src/lib/{erExport.ts,erExport.test.ts}, ErDiagramDialog.svelte, i18n/*. Done: unit test of the SVG text; PNG copy tried in the browser, native clipboard noted as untested.
- [ ] T7 CHANGELOG, LOG, HANDOFF. Done: CI green. No release until the owner asks.

## Risks
- Layout quality on big, tangled schemas is "reasonable", not perfect; the owner can drag boxes.
- Copying a PNG to the clipboard depends on the webview (WebView2 on Windows, WebKitGTK on Linux); if refused, the message says so and Save as SVG remains.
- Many tables make many SVG nodes; the 200-table prompt and drawing text only for boxes in view keep it usable.
- Seen only in ?demo and backend tests until clicked in the native app.
