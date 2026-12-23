<p align="center"><img src="app/assets/logo.svg" width="128" alt="MamuteSQL logo"></p>

# MamuteSQL

🇧🇷 *Proud to be Brazilian.*

A fast, minimalist, open-source SQL client for PostgreSQL, built in Rust. Linux first, cross-platform by design.

Português: [README.md](README.md)

> **Version 2.7.0.** Tested against PostgreSQL 9.6 and 17. Packages for Debian/Ubuntu, Fedora, Arch Linux and a Windows installer.

## Features
- Several databases of one server in a single screen, with **aliases** for servers and databases; optional SSH tunnel.
- Browser-like query tabs, schema-aware autocomplete, `:name` query parameters with a configurable prefix, F9 to run, Ctrl+Shift+F to format.
- Client-side sort and filter on results, a cell viewer (JSON, images, bytea) and export to XLSX, CSV, JSON, PDF and more.
- Query plan (EXPLAIN / ANALYZE) as a readable tree.
- Editors for tables, views, functions, procedures, sequences, types and domains: the script is always shown before it is applied.
- Duplicate objects, maintenance, roles and grants, instance manager (sessions and locks).
- Backup and restore (`.dump` and `.sql`) with nothing to install: `pg_dump`, `pg_restore` and `psql` are included.
- Query history and favorites; light/dark theme; Portuguese and English UI.
- Optional AI assistant through your own Claude Code or OpenAI Codex CLI (no API costs by default); only schema metadata is shared, never row data.

## Install (Linux)
Download the AppImage or the `.deb` from the [Releases](https://github.com/leoalves43/MamuteSQL/releases) page.
```sh
chmod +x MamuteSQL_2.7.0_amd64.AppImage && ./MamuteSQL_2.7.0_amd64.AppImage
```

## Build
Stack: Rust core (`crates/`), [Tauri 2](https://tauri.app) UI, CodeMirror 6 editor.
```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
cd app && npm ci && npm test && npx tauri build
```

## Documentation
Start at [docs/INDEX.md](docs/INDEX.md). Design tokens live in [DESIGN.md](DESIGN.md). Contributing: [CONTRIBUTING.md](CONTRIBUTING.md).

## License
[Apache-2.0](LICENSE). Packages include the PostgreSQL client tools (PostgreSQL License) and, on Windows, the libraries they need; their licences are in `pgtools/`. Not affiliated with DBeaver, Beekeeper Studio, JetBrains DataGrip or EMS; product names belong to their owners.

Developed by **LeoAlves43**.
