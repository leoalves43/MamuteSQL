# Plan 002 — full feature set (spec: ../specs/002-full-feature-set.md)

One task = one commit. T13 splash (plan 001) stays last. Ordered by owner value: essential first.

- [x] T14 Grid sort + filter (client-side on loaded rows). Done: AC9; lint + tests green. Logic unit-tested (gridView.ts); grid UI NOT yet seen in a browser.
- [x] T15 SQL formatter + key mapping prefs. Done: AC10; lint + tests green. Logic unit-tested (sqlFormat, keymap; wraps sql-formatter); Format button, key dialog and editor rebinding NOT yet seen in a browser.
- [x] T16 Query log + favorites. Done: AC11; lint + tests green. Logic unit-tested (queryLog.ts); history/favorites dialog NOT yet seen in a browser; log is global, not per connection.
- [x] T17 Query plan viewer (EXPLAIN / ANALYZE). Done: AC12; lint + tests green. planTree.ts unit-tested; EXPLAIN JSON cell shape verified on PG 9.6 and 17 (integration test); Explain/Analyze buttons and PlanView NOT yet seen in a browser.
- [x] T18 SSH tunnel in connection model + driver. Done: AC13; lint + tests green. System `ssh -N -L` child (crates/mamutesql-tunnel); bytes verified through a real throwaway sshd (scripts/test-tunnel.sh); form fields unit-tested. NOT verified: Postgres end to end through the tunnel, the dialog in a browser; key/agent auth only (no SSH password).
- [x] T19 Table editor (columns, constraints, indexes, triggers) producing ALTER scripts. Done: AC14; lint + tests green. core/alter.rs (pure, unit-tested); generated script applied and re-read on PG 9.6 and 17; editor dialog NOT yet seen in a browser. Gaps: triggers/rules/policies not editable; identity/generated changes only noted; type change fails if a view depends on the column (Postgres refuses; noted in script).
- [x] T20 Editors + DDL for views, functions, procedures, sequences, types, domains. Done: AC15; lint + tests green. Sequence, domain, enum and composite DDL (core/typedef.rs pure + pg/typedef.rs); each recreated from its script and re-read identical on PG 9.6 and 17. Views/functions/procedures already open as editable CREATE OR REPLACE tabs. Tree grouping seen only in unit tests, not in a browser. Foreign table DDL still missing.
- [x] T21 Script execution + script explorer. Done: AC16; lint + tests green. core/script.rs splitter (UTF-16 offsets, unit-tested) + scriptRun.ts (fake-runner tests); Run script button, explorer list, stop-on-error. UI not yet seen in a browser. Script is not wrapped in a transaction.
- [x] T29 i18n: pt-BR and English, language menu (footer of the sidebar), choice persisted, browser language detected. Done: app/src/lib/i18n (210 keys, parity test), every component and TS message goes through t(); seen in a browser (dialog switched live). NOT translated: errors coming from the Rust backend and Postgres, comments and notes inside generated SQL scripts, the native save dialog. RULE: new UI text must add a key to i18n/en.ts and i18n/pt-BR.ts.
- [x] T22 Recent objects + metadata search. Done: unit tests + mock-checked UI; lint + tests green. Server search (pg/search.rs: objects + columns, escaped LIKE, limit 200) verified on PG 9.6 and 17; recents unit-tested (recentObjects.ts, per server+database, cap 15). MetadataSearch and recent list NOT yet seen in a browser.
- [ ] T23 Dependency tree. Done: unit tests + mock-checked UI; lint + tests green.
- [ ] T24 Maintenance: analyze, vacuum, reindex, truncate. Done: AC17; lint + tests green.
- [ ] T25 Users, roles and grant manager. Done: AC17; lint + tests green.
- [ ] T26 Instance manager: sessions, locks, prepared tx. Done: AC18; lint + tests green.
- [ ] T27 BLOB viewer (text, json, xml, image, hex). Done: unit tests + mock-checked UI; lint + tests green.
- [ ] T28 PDF export + settings save/transfer. Done: unit tests + mock-checked UI; lint + tests green.
