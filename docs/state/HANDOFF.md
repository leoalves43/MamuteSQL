# HANDOFF (overwrite each session)
DONE: spec 007 (insert/delete rows, ask before discarding), tasks R1-R5 pushed to main. Lint, 157 frontend tests, Rust tests and integration on PG 9.6/17 green.
NEXT: R6 rest: build the Windows installer, reinstall, and check in the native window: closing with unsaved changes asks AND closing with none still closes (core:window:allow-destroy).
RISKS: native window never run with this change. Deletes cannot be undone. Version still 1.1.0, not released.
CONTEXT: docs/plans/007. This PC has no Rust/MSVC: tests ran in Docker (rust:1-bookworm + webkit dev libs); integration needs md5 for 127.0.0.1 in pg_hba when run that way. No git identity configured: commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
