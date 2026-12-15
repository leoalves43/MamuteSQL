# 001 — MamuteSQL core (DRAFT — license and stack approved 2026-12-14; scope awaits explicit OK)

## Intent
Linux-first, open-source SQL client for PostgreSQL that combines: Beekeeper's minimalism, DBeaver's breadth, DataGrip's intelligence, EMS SQL Manager's connection and object tooling.

## Principles (from brainstorm)
- Minimalist UI; SQL editor takes almost the whole window.
- Pure-black dark theme (not dark grey). Editor color scheme close to DataGrip's.
- Light and fast; intuitive without a manual.

## Outcomes (v1 = PostgreSQL only)
1. **Connections**: registration screen like EMS; several databases of one server registered in a single screen; selectable databases and schemas per connection; alias for server and for database (display name shown everywhere instead of IP/host).
2. **Editor**: tabs like a browser; autocomplete (schema-aware); DataGrip-like colors; query parameters with configurable prefix (default `:`; `::` casts never treated as parameters); one-action search_path change.
3. **Results/Export**: XLSX (priority), CSV, JSON, SQL, HTML, XML.
4. **Objects**: tree organized by schema and type; view DDL; **duplicate** tables, views, procedures, functions etc.
5. **AI**: v1 connects to Claude Code and OpenAI Codex only (others in later versions); only schema metadata is sent by default, never row data.

## Safety (suggested, needs approval)
Per-connection color (prod red); confirm `UPDATE/DELETE` without `WHERE` and `DROP`; read-only mode; passwords in the OS keyring; cancel running query.

## Acceptance criteria (testable)
- AC1: Register 2 databases of one host in one dialog; tree shows them under the server alias, not the IP.
- AC2: Open 5 query tabs; closing/reordering behaves like a browser; unsaved tabs survive restart.
- AC3: `select :id, '{}'::jsonb` prompts for `id` only; `::` is always the Postgres cast and stays intact in the text (as in EMS); changing prefix to `@` moves the prompt accordingly.
- AC4: 100k-row result exports to a valid `.xlsx` that Excel/LibreOffice open without repair.
- AC5: Duplicate a table (structure only, and structure+data) into the same or another schema; DDL matches the source.
- AC6: Switching search_path is reachable in ≤2 interactions and reflected in autocomplete.
- AC7: Mutating statement without `WHERE` shows confirmation before running.
- AC8 (soft target, not a gate): cold start to usable window ≤ 2 s on the owner's Arch laptop.

## Out of scope (v1)
Other database engines, schema version control (CVS/SVN/TFS), report designer, print metadata, backup/restore, ER diagram, schema compare, bulk data import, table-level data export wizard and dump generation (all v2), other AI providers. Splash art: last task of the project.

## v2 backlog (owner-decided)
Schema compare; ER diagram; data import (CSV/XLSX); bulk export wizard; data dump generation (SQL).

## Decided since draft
- Query-result export stays in v1. Minimum PostgreSQL = 9.6. AI = provider choice per user: CLI (default) or API (opt-in), v1 targets Claude Code + OpenAI Codex. Repo name: MamuteSQL.

## Open questions for owner
1. Approve this spec and plan 001.
