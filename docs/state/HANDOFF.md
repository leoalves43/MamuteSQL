# HANDOFF (overwrite each session)
DONE: spec 003 (result filtering) merged to main via PR #1; owner tested on a real server. Funnel popup no longer clipped (app/src/lib/floating.ts); Export moved to the result bar (button.compact). Installed AppImage has both.
NEXT: owner picks the next item (release = new version + tag v*).
RISKS: build still says version 1.0.0. ORDER BY under the filter wrapper not guaranteed by SQL. Release rustc segfaulted once; rebuilt with RUST_MIN_STACK=67108864. v1.0.0 leftovers: Windows installer never run on real Windows; binaries unsigned.
CONTEXT: docs/specs/003, docs/plans/003; Rust in ~/.cargo; release = push tag v*; scripts/test-integration.sh needs image postgres:17 (only 17-alpine here). "BD Embras" is git-ignored, never commit.
