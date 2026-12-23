# Plan 023 — detail panel cancel. UI only; no driver or command change.

The panel gets its own connection, so cancelling never touches the tab's (grid, edits). A busy one
is cancelled and dropped, not reused: a late cancel signal cannot hit the next query.

- [x] `detailSession.ts` (+test): own connection, lazy, `abandon()`, `dispose()`.
- [x] `detail.svelte.ts` (+test): queries only while shown; abandon on row/tab change and close.
- [x] `TableData.svelte`: wire both.
