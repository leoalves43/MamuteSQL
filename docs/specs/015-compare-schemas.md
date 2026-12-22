# Spec 015 — Compare two schemas. Status: approved by owner 2026-12-22

## Intent
Show what differs between two schemas of the same server, and produce a script that makes the target match the source. The owner reviews and runs it; the app never applies it.

## Acceptance criteria
- AC110: a "Compare schemas…" command asks for a source and a target schema (any database of the connected server) and shows the differences.
- AC111: objects covered: tables and columns (type, NULL, default), indexes and constraints (primary, foreign, unique, check), views and functions (definition), triggers, sequences.
- AC112: each difference is listed as only in source, only in target, or different, grouped by object kind, with both definitions side by side for "different".
- AC113: two identical schemas show "no differences" and offer no script.
- AC114: "Generate script" builds SQL that turns the target into the source, from the differences the owner left ticked. The script opens in the editor; nothing runs automatically.
- AC115: objects only in the target are dropped by the script only if the owner ticks them; they start unticked. Every drop line is marked in the script.
- AC116: the script respects dependency order (tables before foreign keys, drops before creates of the same name).
- AC117: read-only to the databases: comparing only reads the catalog, so it works on read-only connections.

## Out of scope
Comparing two different servers, applying the script from the window, data comparison, grants, comments, extensions, partitions.
