# HANDOFF (overwrite each session)
DONE: spec 003 (condition box + column funnel, server-side) T1-T5 on branch feat/003-result-filtering (not pushed, not merged). Dark caret fixed. Tests: cargo (core/pg/export), integration PG 9.6 + 17, 125 UI tests, svelte-check, browser /?demo both themes. Rust reinstalled in ~/.cargo (use PATH=$HOME/.cargo/bin:$PATH).
NEXT: T6 rest: apt libs (.github/workflows/ci.yml:15, needs owner sudo), then cargo test/clippy for app/src-tauri (commands.rs, service.rs NOT compiled yet), tauri build, install AppImage (.new + mv), owner checks filter on a real server.
RISKS: installed AppImage is still 1.0.0. ORDER BY under the filter wrapper not guaranteed by SQL. v1.0.0 leftovers: Windows installer never run on real Windows; binaries unsigned.
CONTEXT: docs/specs/003, docs/plans/003; release = push tag v*; scripts/test-integration.sh needs image postgres:17 (only 17-alpine here). "BD Embras" is git-ignored, never commit.
