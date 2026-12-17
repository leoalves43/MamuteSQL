# HANDOFF (overwrite each session)
DONE: spec 003 (result filtering) T1-T6 on branch feat/003-result-filtering (not pushed, not merged). app/src-tauri compiles; clippy, cargo/UI tests, integration PG 9.6 + 17 green. AppImage rebuilt and installed (previous one: ~/.local/bin/MamuteSQL.AppImage.bak). Rust in ~/.cargo (use PATH=$HOME/.cargo/bin:$PATH).
NEXT: owner checks filter and filtered export on a real server; then push + PR/merge.
RISKS: build still says version 1.0.0. ORDER BY under the filter wrapper not guaranteed by SQL. v1.0.0 leftovers: Windows installer never run on real Windows; binaries unsigned.
CONTEXT: docs/specs/003, docs/plans/003; release = push tag v*; scripts/test-integration.sh needs image postgres:17 (only 17-alpine here). "BD Embras" is git-ignored, never commit.
