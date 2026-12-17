# HANDOFF (overwrite each session)
DONE: sidebar fix (overloaded functions) committed on fix/sidebar-overloads, AppImage installed. Specs 004/005 approved; plans written (branch feat/004-005-specs, stacked on the fix).
NEXT: owner approves plans 004/005; then I1.. then E1... Owner tests the sidebar, then push/PR of the fix.
RISKS: nothing pushed. EMS analysis: Ghidra is slow on PgManager.exe (timeout raised to 1800 s); clean-room, keep evidence out of the repo.
CONTEXT: docs/specs/00{4,5}, docs/plans/00{4,5}; Rust in ~/.cargo; build with RUST_MIN_STACK=67108864; integration: postgres:17 image missing, use 17-alpine. "BD Embras" is git-ignored, never commit.
