# Decisions (append-only): date | decision | why | supersedes
2026-12-14 | Project is a Linux-first, multi-platform, open-source SQL client; PostgreSQL first, other DBs later via a driver interface | Owner wants DBeaver's multi-DB breadth without its UI | -
2026-12-14 | Working name: Tusk (owner proposed Tusk43). SUPERSEDED | Elephant mascot of Postgres; NOTE Shape-Machine/tusk-gnome and tusk-macos already exist in same niche | -
2026-12-14 | EMS license.txt:34 forbids reverse engineering. Owner (licensee) chose to allow analysis for personal use, no redistribution | Owner's decision and risk. Rule: behavior is reimplemented, never copied code/assets/icons/strings | -
2026-12-14 | Open-source release must stay clean-room: nothing derived from EMS binary goes into the repo | Avoid license contamination if published | -
2026-12-14 | Beekeeper Studio is GPL: read for ideas, do not paste code unless Tusk license is compatible | License hygiene | -
2026-12-14 | Name: Mamute (owner choice over Tusk/Tusk43) | Tusk collides with tusk-gnome/tusk-macos; Mamute has no PostgreSQL-client collision (caelum/mamute is a Java Q&A engine) | Working name Tusk
2026-12-14 | Owner authorizes REA analysis of PgManager.exe for personal use | Better function analysis; clean-room rule above still applies | -
2026-12-14 | v1 AI = Claude Code + OpenAI Codex only | Owner priority | -
2026-12-14 | ER diagram and schema compare deferred to v2 | Owner OK with it | -
2026-12-14 | PROPOSED (needs PLAN approval): Rust core + Tauri 2 UI + CodeMirror 6; license MIT OR Apache-2.0 | Light, single binary, cross-OS, no Electron; Rust-ecosystem license norm | -
2026-12-14 | EMS analysis via 'strings' (Ghidra timed out at 330 s on 127 MB PE). 265 catalog queries kept in ../referencias/ems-catalog-queries.txt, OUTSIDE APP/ and never committed | Reference only: write Mamute's own queries, do not paste | -
2026-12-14 | License: Apache-2.0 | Owner choice | proposal MIT OR Apache-2.0
2026-12-14 | Stack approved: Rust core + Tauri 2 UI + CodeMirror 6 | Owner "ok" | PROPOSED entry
2026-12-14 | v2: data import, dump generation, table-level export wizard (plus compare/ER). v1 keeps exporting query results to XLSX/CSV/JSON | Smallest reversible reading of owner's note; flagged as open question | -
2026-12-14 | Splash art deferred to the very end of the project | Owner request | -
2026-12-14 | Minimum PostgreSQL 9.6 (Embras server is 9.6.22, connection validated read-only; server accepts SSL and non-SSL) | Real target server | PG12+ proposal
2026-12-14 | AI via provider trait: CLI default, API optional; no paid calls in dev/tests (fake provider) | Owner wants zero usage cost | -
2026-12-14 | Repo = APP/ (git init, name MamuteSQL). Credentials file "BD Embras" is git-ignored; no remote created | Avoid leaking creds / publishing before owner says | -
2026-12-14 | Rust installed with rustup (minimal + clippy + rustfmt) in ~/.cargo; --no-modify-path | Owner OK; no system changes | -
2026-12-14 | Param parser: doubled prefix run (:: @@) is an operator, never a parameter; $1 positional, strings, comments, dollar-quotes ignored. Known gap: array slice a[lo:hi] with identifiers reads :hi as a parameter | Owner: :: is cast like EMS | -
2026-12-14 | Secrets via keyring crate 4.x (Secret Service default collection = GNOME Keyring), behind core SecretStore trait; verified against the owner's real keyring. Book stored as TOML at XDG config, atomic write, no passwords | Owner: use default keyring | -
2026-12-14 | T4: no `Driver` trait yet; concrete PgSession + DB-agnostic types in core/driver.rs. Add the trait when a 2nd engine exists | "Do not abstract before needing" | plan T4 wording
2026-12-14 | Query results use the text protocol (simple_query): grid shows server text, multi-statement scripts work, no per-type decoding | Simplest for a SQL client grid; typed values can come later | -
2026-12-14 | TLS via rustls+ring, certificate NOT verified for prefer/require (same as libpq require); ring provider deprecation allowed | Internal servers use self-signed certs; ring avoids aws-lc C build | -
2026-12-14 | UI = Svelte 5 + Vite + TypeScript 6 (svelte-check does not accept TS 7 yet); browser dev uses src/lib/mock.ts when not inside Tauri | Small runtime, easy to test without a window | -
2026-12-14 | Native confirm()/alert() are avoided in the UI (two-click delete) | Browser dialogs block automation and feel foreign | -
2026-12-14 | Params are substituted client-side into the SQL text as quoted literals (Text), raw expressions (Raw) or NULL; backslash text uses E'..' | simple_query has no binding; quoted literals coerce to column types; matches EMS-style prompting | -
2026-12-14 | One PgSession per query tab (lazy open, closed with the tab); result sets capped at 50k rows with a `truncated` flag; whole result is still read into memory first | Cancel and transactions are per tab; streaming/cursors deferred (risk R1) | -
2026-12-14 | Browser test caught: virtual grid needs every flex/grid ancestor bounded (min-height 0, fixed grid row); otherwise all 100k rows render | Regression guard: re-run the 100k-row check when touching layout | -
2026-12-14 | search_path is per query-tab session (SET on that connection), not persisted; clicking a schema moves it to the front of the path | Mirrors DataGrip "current schema"; avoids touching server/role defaults | -
2026-12-14 | Autocomplete loads columns only for schemas on the search path (qualified + unqualified names); a tab connects when first shown | Keeps big databases cheap; restoring N tabs does not open N connections | -
2026-12-14 | Statement guard is text-based and conservative (no server call); it is a slip-catcher, not a security control. Read-only = session SET default_transaction_read_only, which the user can undo; real protection needs a read-only DB role | Honest limits, documented in safety.rs and set_read_only | -
2026-12-14 | Lexical scanner moved to core/lex.rs, shared by params.rs and safety.rs | No duplicated quote/comment/dollar-quote handling | -
2026-12-14 | Export re-runs the statement server-side and writes ALL rows (grid cap does not apply); refused when the statement modifies data (same guard as T8). Whole result is held in memory while rendering | Honest AC4 for 100k rows; streaming writer deferred | -
2026-12-14 | XLSX/SQL write plain decimals (<=15 digits, no leading zero) as numbers, everything else as text, because the driver returns text without column types; JSON keeps strings | Lets Excel sum columns without corrupting codes like 007; real types come with a typed driver result | -
2026-12-14 | CSV defaults to ';' + UTF-8 BOM | pt-BR Excel | -
2026-12-14 | Plan T10-T13 had been ticked [x] by mistake since the T7 commit; unticked | Plan is the progress tracker and must not claim unbuilt work | -
2026-12-14 | Duplicate produces a script opened in a new tab (not executed directly); copies keep using the ORIGINAL serial sequence (note emitted), identity columns get their own sequence reset after the copied rows | User reviews and runs with the normal safety flow; sharing a serial sequence is the only faithful copy of a nextval() default | -
2026-12-14 | DDL builder lives in core/ddl.rs (pure, unit-tested); mamute-pg/definition.rs only reads the catalog | Testable without a server | -
2026-12-14 | AI v1 = CLI providers only (plain subprocess, prompt via stdin, tools/sandbox off); API backends deferred | CLI is zero marginal cost and the owner'"'"'s stated default; ACP/protocol servers add complexity for no v1 gain | -
2026-12-14 | No real AI call made during development; live test is #[ignore] | Owner rule: no paid calls in dev/tests | -
2026-12-14 | Rename Mamute -> MamuteSQL everywhere (crates mamutesql-*, env MAMUTESQL_*, config dir, keyring service, localStorage keys, UI strings) | Owner request; matches repo/identifier name | Name: Mamute entry above (history kept)
2026-12-14 | Project folder APP/ renamed to MamuteSQL/ (sibling ../referencias unchanged) | Folder name matches product/repo | Repo = APP/ entry above
2026-12-14 | T12: bundles via 'cd app && npx tauri build' -> target/release/bundle/{appimage,deb}; AC8 measured as window-mapped time only | No in-page ready signal yet; cold-cache and first-paint untested | -
2026-12-14 | Spec/plan 002 added for all remaining essential+desirable EMS features; T13 splash stays last | Owner asked for all features; optional/skip/v2 items excluded | -
2026-12-14 | sql-formatter (npm) wrapped by lib/sqlFormat.ts; keybindings in localStorage mamutesql.keybindings | Chosen while owner was away (not explicitly approved): third-party lib behind own function (CLAUDE.md); revert if unwanted | -
2026-12-14 | SSH tunnel = system ssh child process (BatchMode, accept-new host keys, key/agent auth only), crate mamutesql-tunnel; SshTunnelConfig stored in ServerEntry | No pure-Rust SSH dependency; reuses the user's agent and ~/.ssh/config; accept-new trusts a host on first sight (TOFU) | -
2026-12-14 | i18n via own module (lib/i18n): en.ts defines keys, pt-BR.ts is typed Record<MessageKey,string> so a missing translation fails the build; tests pin locale to en (src/test-setup.ts) | Owner wants 100% pt-BR + English with a menu; no library needed for 210 flat keys | -
2026-12-14 | PDF export hand-written (no PDF crate); settings transfer = allowlisted prefs + connections without passwords, import via webview file input (no dialog:allow-open); BLOB images as data: URLs (CSP lacks blob:) | no PDF crate available offline and fewer permissions to widen | -
2026-12-15 | Redesign: new palette (light+dark+system, tag visual-v1-backup keeps the old look); DropdownMenu replaces native/ad-hoc menus; run shortcut default F9; UI shows Ctrl (not CodeMirror's "Mod") | native select lists opened light-on-white in dark; per-object hover buttons overflowed the sidebar; "Mod" confused the owner | docs/DESIGN.md palette of 2026-12-09
2026-12-15 | AI CLIs are looked up with PATH extended by per-user dirs (~/.local/bin, nvm, cargo…) | apps started from the desktop menu inherit /usr/bin only, so `claude` (in ~/.local/bin) was not found while `codex` (also in /usr/bin) was | -
2026-12-15 | Menu bar (File/Edit/View) is the single home of theme, language, history, shortcuts, settings transfer; sidebar ☰ removed | owner could not find the theme switch | -
2026-12-15 | Default format shortcut Ctrl+Shift+F (was Ctrl+Alt+L, which locks the screen on Linux desktops) | owner report | -
2026-12-15 | Splash is an in-app overlay (min 1.3 s), About links are copied not opened | Avoids a native splash window and an opener plugin; webview must not navigate away | -
2026-12-15 | README.md is Portuguese (default), README.en.md English | Owner is Brazilian, primary audience | previous: English default
2026-12-15 | 1.0.0: release via tag-triggered draft; Arch pkg built from CI binary (packaging/arch); mainBinaryName=mamutesql | Owner wants deb, rpm, Arch, Windows installer; draft lets owner check assets before publishing | -
2026-12-16 | Tagged v1.0.0; draft published by owner request 2026-12-16 | Windows installer untested on real hardware, unsigned | -
2026-12-16 | Result filter runs on the server: statement wrapped in SELECT * FROM (...) WHERE; run_query/export_query take an optional filter, QueryOutcome carries filter_refusal | covers rows beyond the 50k cap (owner asked DBeaver-like box) | grid text search (AC9 filter part)
2026-12-17 | Popups opened from the grid header render on body (floating.ts); Export lives in the result bar, not the query toolbar | WebKitGTK clips fixed elements inside the sticky header; owner request | -
2026-12-17 | Data import (CSV/XLSX) and result cell editing enter the next release | owner request | v2 backlog: data import
2026-12-17 | A result that reads a table twice is not editable (checked with EXPLAIN); old values are compared with format('%s', col); saves use a session of their own | self-joins mix rows; ::text differs from the grid text; never commit the tab's transaction | -
2026-12-17 | Schema categories are folders, closed by default; a search opens them all | owner asked for easier browsing | -
2026-12-17 | Table window data is one statement with the filter inside and ORDER BY key DESC LIMIT 1001; export drops the limit; table tabs are not restored | filter must search the whole table; spec 006 | single click on a table opening its DDL
2026-12-17 | Released 1.1.0 (specs 003-006) | owner asked | -
2026-12-21 | Grid saves run DELETE, UPDATE, INSERT in one transaction; unsaved changes are asked about instead of locking filter and Refresh | spec 007 | filter locked while edits are pending
2026-12-21 | object duplicate/rename/drop runs from a dialog: the backend rebuilds the SQL and applies it in one transaction; drop dependents are found by a rolled-back DROP | user sees the statement first and Postgres itself names dependents | spec 001 "script only" for duplicate
2026-12-21 | Ship pg_dump/pg_restore/psql inside every package; restore goes pg_restore -f - | header filter | psql | owner wants nothing else to install; newer tools emit SET transaction_timeout, which 9.6 rejects (tested) | spec 010 draft (use installed tools)
2026-12-21 | New column from the table window: UI sends a ColumnDef, backend builds it with the ALTER diff and applies it; the webview context menu is off outside text fields | one SQL builder; Reload lost unsaved work | -
2026-12-21 | Sidebar: "Recent" and "Matches on the server" removed; the tree filter is the only search (backend search_metadata kept, unused) | owner request | spec 002 "recent objects + metadata search"
2026-12-21 | Sidebar search loads every schema from 2 characters and lists those with a match | owner request; one search box, no separate result list | -
2026-12-22 | Compare schemas (spec 015): snapshots are compared as text with the schema's own name stripped, the script targets the target schema through SET LOCAL search_path and is only opened in the editor; sequences on servers before 10 are compared by existence only | one pure diff in core, drivers only read; owner chose view + generate script, never apply | -
2026-12-22 | ER diagram (spec 016): drawn in SVG from one catalog read, automatic layout is a connected-groups grid (no layout library), export is built from the data not the screen; tables of other schemas appear as dashed header-only boxes | no new dependency; export works without the stylesheet | -
