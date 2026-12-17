# Spec 006 — Table window

Status: approved 2026-12-17.

## Intent
Opening a table shows the table itself (structure, DDL, data) instead of only its DDL, as EMS
SQL Manager does.

## Outcomes
The user double-clicks a table and sees, in one tab of the app, three sub-tabs: Fields, DDL, Data.

## Acceptance criteria
- AC47 Double-clicking a table in the tree opens its table window in a new tab. Opening the same
  table again focuses that tab. A single click on a table no longer opens its DDL.
- AC48 "Fields" lists every column in table order: name, type as PostgreSQL writes it, whether it
  accepts NULL, default, whether it is part of the primary key, and comment.
- AC49 "DDL" shows the same script "Open DDL" shows today, read-only, with copy.
- AC50 "Data" shows at most 1000 rows ordered by the primary key, descending (all key columns, in
  key order). It says that only the first 1000 are shown when there are more.
- AC51 A table without a primary key still shows 1000 rows, with a notice that "most recent"
  cannot be determined without one (the order is whatever the server returns).
- AC52 "Data" has the grid of query results: sort, filter, export and cell editing, with the same Export writes every matching row, not only the 1000 on screen.
  rules. Filtering searches the whole table and keeps the primary key order.
- AC53 "Data" reads from the server only when that sub-tab is first opened, and has "Refresh".
- AC54 A failure (no permission, table dropped) shows the server message in that sub-tab only.

## Constraints
- "Most recent" means highest primary key: PostgreSQL does not record insertion time. With random
  keys (uuid v4) the order says nothing about age.
- Read-only connections open the window; editing stays blocked.

## Out of scope
- Changing the structure from "Fields". Indexes, constraints, triggers and privileges as separate
  sub-tabs (they are already in the DDL). Views and materialized views: they keep opening the DDL.
- Restoring table windows after the app restarts.
