# HANDOFF (overwrite each session)
DONE: specs 004 (import), 005 (cell editing), 006 (table window), schema folders, sidebar fix, all merged to main via one PR. AppImage installed.
NEXT: owner tries them on a real server; release/tag only when the owner asks.
RISKS: unsaved cell edits are dropped without asking on rerun or tab close. Import and edit commits cannot be undone. UI checked only in Chrome demo mode, not in the WebKitGTK app; XLSX import and native file picker not exercised by hand.
CONTEXT: docs/specs/00{4,5,6}; Rust in ~/.cargo; build with RUST_MIN_STACK=67108864; integration: postgres:17 image missing, use 17-alpine. "BD Embras" is git-ignored, never commit.
