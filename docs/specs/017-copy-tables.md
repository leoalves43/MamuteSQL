# Spec 017 — Copy tables between schemas. Status: DRAFT, waiting for owner approval

## Intent
Copy chosen tables (their structure and, if wanted, their rows) from one schema to another on the same server, including a schema of another database, without writing SQL and without touching what is already there.

## Acceptance criteria
- AC130: "Copy tables…" on a schema (its menu) asks for the target (database and schema; it may not be the source itself) and lists the source's tables with a checkbox each, all unticked, plus a box to find them by name.
- AC131: a choice between "structure only" and "structure and data". A choice to also copy indexes and keys (starts ticked) and, separately, foreign keys between the copied tables (starts ticked); foreign keys to tables that are not copied are left out and said so.
- AC132: a table that already exists in the target is never changed or overwritten: it is listed as a conflict, skipped, and the copy still does the others. The owner can untick it or rename the copy ("orders" → "orders_copy").
- AC133: before running, the exact SQL of the structure part is shown (read-only, copyable) and the number of rows to copy per table.
- AC134: runs in one transaction on the target: either every chosen table is copied or nothing changes. Rows keep their values, including nulls, and sequences of copied serial/identity columns continue after the highest copied value.
- AC135: progress per table (rows copied of total), cancel at any time (nothing is kept), and at the end a summary of tables, rows and time. A failure shows the server's message and says nothing was changed.
- AC136: read-only connections cannot use it. On a production server the target schema name is typed to confirm.
- AC137: the source is only read: the copy never changes, locks for writing or drops anything there.

## Out of scope
Copying views, functions, triggers or sequences on their own, copying to another server, merging rows into an existing table, filtering rows, partitioned tables' partitions, grants, comments, ownership, row-level security.
