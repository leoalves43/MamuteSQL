# HANDOFF (overwrite each session)
DONE: specs 004-006 released in 1.1.0. Spec 007 (insert/delete rows) drafted; owner chose the feature on 2026-12-21.
NEXT: spec 007 approved; owner approves docs/plans/007, then implement R1-R6.
RISKS: unsaved cell edits are dropped without asking on rerun or tab close (AC64 fixes it). Import and edit commits cannot be undone. UI checked only in Chrome demo mode, not in the native webview; XLSX import and native file picker not exercised by hand.
CONTEXT: docs/specs/00{5,6,7}; build with RUST_MIN_STACK=67108864; integration: use postgres:17-alpine. "BD Embras" is git-ignored, never commit. On Windows the two scripts/*.sh show a mode-only diff (100755 -> 100644): do not commit it.
