# HANDOFF (overwrite each session)
DONE: specs 004 (CSV/XLSX import) and 005 (cell editing) implemented on feat/import-and-edit, which also carries the sidebar fix (overloaded functions) and collapsible category folders. AppImage installed.
NEXT: owner approves spec 006 (table window), then plan. Owner still has to test sidebar, import and editing on a real server before push + PR.
RISKS: nothing pushed. Running a new query discards unsaved cell edits without asking. Import and edit commits cannot be undone. XLSX import and the native file picker not exercised by hand in the app.
CONTEXT: docs/specs/00{4,5}, docs/plans/00{4,5}; Rust in ~/.cargo; build with RUST_MIN_STACK=67108864; integration: postgres:17 image missing, use 17-alpine. "BD Embras" is git-ignored, never commit.
