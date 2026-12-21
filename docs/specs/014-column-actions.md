# Spec 014 — Change and drop a column from the table window. Status: draft, awaiting owner approval

## Intent
Complete "New column" (spec 013): the same place changes and drops one.

## Acceptance criteria
- AC100: right-click on a column in the Fields tab offers "Change column…" and "Drop column…", besides "New column…". The same entries are on the "Column" button for the selected row.
- AC101: "Change column…" opens with the current name, type, default and NULL choice. Only what was changed goes into the SQL; with no change there is nothing to run.
- AC102: "Drop column…" lists the constraints and indexes that use the column and go with it, and says the column's data is lost.
- AC103: both show the SQL before it runs, run in one transaction, and reload the window. Refused by the server (a view depends on it, values do not convert): its message is shown and nothing changes.
- AC104: read-only connections cannot use them. On production, and for every drop, the column name is typed to confirm.

## Out of scope
CASCADE, a custom conversion expression (USING), column comments, reordering. Compare schemas is spec 015.
