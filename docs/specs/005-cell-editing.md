# 005 — Edit cells in the result grid. Status: approved by owner 2026-12-17

## Intent
Fix a value right where it is seen, without writing the UPDATE by hand.

## User outcomes
- Double-click a cell, type, Enter. Changed cells are highlighted. "Save" shows the UPDATE statements and runs them after confirmation.

## Constraints
- Editable only when all table columns in the result come from ONE table. Its primary key (or unique NOT NULL index) identifies the row when present; otherwise the user chooses the key columns (as EMS does).
- Read-only connections cannot edit. PostgreSQL 9.6 compatible.
- Behavior only: nothing copied from EMS (LOG.md).

## Acceptance criteria
- AC37: an editable result allows editing its non-key, non-generated columns; expressions and computed columns are never editable.
- AC38: a result that cannot be edited says why (more than one table, primary key not selected, read-only connection).
- AC46: a table without a primary key or unique index asks which result columns identify the row; the choice lasts for that result. If it matches more than one row, Save changes nothing (AC42).
- AC39: nothing is sent to the server until Save; "Discard" restores the original values.
- AC40: NULL and empty text are different: an explicit "Set NULL" action exists.
- AC41: Save shows the statements and runs them in one transaction after confirmation.
- AC42: each UPDATE must change exactly one row and only if the edited column still holds the old value; otherwise everything is rolled back and the conflicting row is named.
- AC43: editing works on sorted and filtered results and changes the right row.
- AC44: a server error (type, constraint, permission) rolls back, is shown, and keeps the pending edits.
- AC45: viewing large contents (today's double-click) stays available from a "View" action on the cell.

## Out of scope
Insert and delete rows, editing the columns used as key, views and joins, editing script ("Run script") results.
