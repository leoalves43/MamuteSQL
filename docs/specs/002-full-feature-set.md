# 002 — MamuteSQL full feature set (owner: "prossiga com todas as funcionalidades", 2026-12-14)

## Intent
Close the gap between v1 core (spec 001) and the EMS inventory (docs/data/ems-features.toon): every feature rated essential or desirable that is not already done, not skipped, and not in the v2 backlog.

## In scope
Grid sort/filter; SQL formatter and key mapping; favorites + query log; query plan viewer; SSH tunnel; table editor; editors for views/functions/procedures/sequences/types/domains (+ sequence DDL); script execution with script explorer; recent objects + metadata search; dependency tree; maintenance (analyze, vacuum, reindex, truncate); instance manager (sessions, locks, prepared tx); users/roles/grants; BLOB viewer; PDF export; settings save/transfer.

## Out of scope
Skipped in inventory (schema VCS, report designer, print metadata); v2 backlog of spec 001; visual query builder, master-detail grids, SQL monitor, pg_hba/config editor (optional rating); HTTP tunnel; API AI backends; splash (T13, last).

## Acceptance criteria
- AC9: click a column header sorts; a filter box narrows rows, both without re-running the query. (The filter box part is superseded by spec 003.)
- AC10: Format SQL action reformats the editor text, keeping `:param` and `::` intact.
- AC11: a run query is logged; a favorite reopens in a new tab.
- AC12: EXPLAIN (and ANALYZE with confirm) shows a readable plan tree.
- AC13: a server registered with an SSH tunnel connects through it.
- AC14: table editor changes columns/constraints/indexes via a reviewable ALTER script (never auto-run).
- AC15: every listed object kind opens its DDL in an editable tab; saving shows the script first.
- AC16: a multi-statement script runs statement by statement, listing each result/error.
- AC17: maintenance and role/grant actions are shown as SQL and need confirmation; read-only sessions block them.
- AC18: instance manager lists sessions and locks and can cancel/terminate a backend after confirmation.
Every task also keeps PG 9.6 compatibility (R5) and the dangerous-statement guard.
