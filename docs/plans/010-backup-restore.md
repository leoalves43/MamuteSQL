# Plan 010 — Backup and restore. Status: approved by owner 2026-12-21. Spec: docs/specs/010-backup-restore.md

## Architecture delta
- New crate `mamutesql-backup`: locate tools, build arguments, run and cancel processes, filter the restore stream. No UI, no Tauri.
- Tools live in `pgtools/` beside the app (Tauri resource; `/usr/lib/mamutesql/pgtools` on Arch). Path resolved in src-tauri and injected into the crate.
- Restore never connects pg_restore to the server: `pg_restore -f -` | header filter | `psql` (one path for .dump and .sql).
- Password goes in the child's environment (PGPASSWORD), host/port are the tunnel's local end when there is one.

## Where the tools come from
- Version pinned in `packaging/pgtools/version.env` with SHA-256 of each archive. 19.0 (T1: dumps 9.6 and restores into it once the header line is filtered).
- Windows: EDB binaries zip (get.enterprisedb.com); copy only the three .exe, their DLLs and licences.
- Linux: built in CI from the official source (ftp.postgresql.org), OpenSSL and zlib only, on ubuntu-22.04, so one build serves deb, rpm and AppImage. Arch builds its own: it (and Fedora 45) moved to OpenSSL 4; the rpm asks for `libssl.so.3()(64bit)`, which `openssl3-libs` gives there.

## Tasks
- [x] T1 Fetch/build the tools and bundle them. Files: packaging/pgtools/{version.env,fetch-windows.ps1,build-linux.sh}, packaging/pgtools.conf.json, .github/workflows/release.yml, packaging/arch/PKGBUILD, .gitignore. Done: manual Release run builds every package with `pgtools/`; each tool prints its version on a clean Debian, Fedora and Arch container; size increase recorded here. Unpacked: Windows 11.8 MB, Linux 1.7 MB; artifacts grew 12.4 MB (Windows, 3 installers), 3.8 MB (deb+rpm+AppImage), 0.6 MB (Arch). Manual run 50864612093 green.
- [ ] T2 Core: tool location, version check (AC84), argument building, restore header filter (AC92; only the SET block at the top, never data). Files: crates/mamutesql-backup/*, Cargo.toml. Done: unit tests.
- [ ] T3 Run, progress, cancel, remove partial file (AC78, AC83), restore into new or existing database, all-or-nothing and continue (AC79, AC81, AC82). Files: same crate, tests/. Done: integration on PG 9.6 and 17, including a failed and a cancelled run.
- [ ] T4 Commands: tool status, backup, restore, cancel; read-only refuses restore (AC80). Files: app/src-tauri/{Cargo.toml,src/backup_commands.rs,src/lib.rs}. Done: tests, clippy clean.
- [ ] T5 UI: "Backup…" and "Restore…" on the right-click menu of a database and of a schema, live output, typed confirmation, tool folder setting; pt-BR and en; DESIGN.md first if a new component appears. Files: app/src/lib/{backup.svelte.ts,BackupDialog.svelte,RestoreDialog.svelte,api.ts,types.ts,mock.ts,i18n/*}. Done: vitest, svelte-check, seen in ?demo.
- [ ] T6 CHANGELOG, README (bundled tools, licences), HANDOFF. Done: CI green. No release without the owner asking.

## Risks
- Restore into an existing database is destructive and cannot be undone: typed confirmation.
- We now carry PostgreSQL and OpenSSL code: security fixes need a new MamuteSQL release.
- A .sql backup made by the new tools may not load with an older psql outside MamuteSQL.
- Linux packages cannot be installed and clicked through from this machine; only containers check them.
- A server newer than the bundled major is refused until the pin moves.
