# Spec 009 — Duplicate, rename and drop any schema object. Status: approved by owner 2026-12-21

## Intent
Everyday object chores from the sidebar, without writing the SQL.

## Acceptance criteria
- AC71: right-click on any object in the sidebar (table, view, materialized view, function, procedure, sequence, foreign table, domain, enum, composite type) opens its menu; the "⋯" button stays.
- AC72: "Duplicate…" asks target schema and new name. Tables keep today's options (rows, foreign keys). The copy never replaces an existing object.
- AC73: "Rename…" asks the new name; "Drop…" asks for confirmation.
- AC74: each of the three shows the SQL before anything runs, runs only after the user confirms, in one transaction, and refreshes the tree. The script can be opened in a tab instead.
- AC75: drop refuses when other objects depend on it and names them; "also drop dependents" is off by default and lists them before running.
- AC76: on a production connection, dropping asks the user to type the object name.
- AC77: read-only connections offer the three disabled.
- AC78: a function or procedure with several signatures: duplicate copies all; rename and drop ask which one (or all).
- AC79: duplicating does not rewrite the body; if the old name appears in it, the script says so.
- AC80: a server error rolls back and is shown. PostgreSQL 9.6 compatible.

## Out of scope
Schemas, triggers, indexes and constraints as targets; several objects at once; copying permissions, owner or comments; undo.
