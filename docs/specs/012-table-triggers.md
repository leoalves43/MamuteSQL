# Spec 012 — Table triggers. Status: draft, awaiting owner approval

## Intent
See and manage a table's triggers without writing the whole statement from memory.

## Acceptance criteria
- AC85: the table window has a "Triggers" sub-tab listing name, timing, events, function and enabled/disabled.
- AC86: selecting a trigger shows its CREATE TRIGGER statement.
- AC87: enable, disable and drop; "New trigger" starts from a commented template; "Edit" changes the statement and replaces the trigger.
- AC88: every change shows the SQL first and runs only on confirm, in one transaction: a failed edit keeps the old trigger.
- AC89: dropping on a production connection asks to type the trigger name; read-only connections can only look.
- AC90: "Open DDL" and duplicating a table include the triggers (duplicate: a checkbox, on by default).
- AC91: PostgreSQL 9.6 and 17.

## Out of scope
Writing the trigger function (created elsewhere; "Open DDL" on it already works); rules, row security policies, event triggers; view and foreign table triggers.
