# Spec 007 — Insert and delete rows. Status: approved by owner 2026-12-21

## Intent
Finish grid editing: add and remove rows where they are seen, and never lose pending changes silently.

## User outcomes
- "New row" adds an empty row to the grid; the user fills it and saves.
- Mark rows for deletion, see them struck through, save.
- Rerunning or closing a tab with pending changes asks first.

## Constraints
- Same results that are editable today (specs 005, 006): one table, identified rows, not read-only.
- Nothing is sent to the server until Save. PostgreSQL 9.6 compatible.
- Behavior only: nothing copied from EMS.

## Acceptance criteria
- AC55: an editable result offers "New row"; new rows are highlighted and can be removed before saving.
- AC56: in a new row, an untouched column is left out of the INSERT (the server applies its default); "Set NULL" sends NULL; empty text sends empty text. Key columns can be typed in a new row.
- AC57: generated columns cannot be typed. Columns of the table that are not in the result get their default.
- AC58: "Duplicate row" creates a new row with the values of the chosen one, leaving key columns untouched.
- AC59: one or several selected rows can be marked for deletion and unmarked before saving.
- AC60: Save shows every INSERT, UPDATE and DELETE and runs them after confirmation in one transaction; any failure rolls everything back, names the row and keeps the pending changes.
- AC61: each DELETE must remove exactly one row, and only if the values shown have not changed; otherwise AC60 applies. The confirmation says how many rows will be deleted.
- AC62: after a successful Save the grid shows what the server stored (defaults, generated values) for new rows, and deleted rows are gone.
- AC63: "Discard" removes new rows, unmarks deletions and restores edited cells.
- AC64: with pending changes, rerunning, filtering, sorting on the server, refreshing, closing the tab or closing the app asks "discard changes?"; cancelling keeps them.

## Out of scope
Views and joins, script results, pasting many rows at once (use Import), undo after Save, cascading deletes beyond what the database itself does.
