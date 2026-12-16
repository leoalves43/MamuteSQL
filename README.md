<p align="center"><img src="app/assets/logo.svg" width="128" alt="MamuteSQL logo"></p>

# MamuteSQL

🇧🇷 *Proud to be Brazilian.*

A fast, minimalist, open-source SQL client for PostgreSQL, built in Rust. Linux first, cross-platform by design.

> **Status: early development (pre-alpha).** Nothing is usable yet. See [the plan](docs/plans/001-core.md) for progress.

## Goals
- Pure-black, minimalist UI; the SQL editor takes almost the whole window.
- Several databases of one server registered in a single screen, with **aliases** for servers and databases.
- Browser-like query tabs, schema-aware autocomplete, `:name` query parameters with a configurable prefix.
- Export query results to XLSX, CSV, JSON and more.
- Duplicate tables, views, procedures and other objects.
- Optional AI assistant through your own Claude Code or OpenAI Codex CLI (no API costs by default); only schema metadata is shared, never row data.
- PostgreSQL 9.6 and newer first; other engines later through a driver interface.

## Stack
Rust core (`crates/`), [Tauri 2](https://tauri.app) UI, CodeMirror 6 editor.

## Build
```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

## Documentation
Start at [docs/INDEX.md](docs/INDEX.md). Design tokens live in [DESIGN.md](DESIGN.md).

## License
[Apache-2.0](LICENSE). Not affiliated with DBeaver, Beekeeper Studio, JetBrains DataGrip or EMS; product names belong to their owners.

Português: [README.pt-BR.md](README.pt-BR.md)
