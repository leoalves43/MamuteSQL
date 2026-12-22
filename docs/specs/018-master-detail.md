# Spec 018 — Master-detail grid. Status: DRAFT, waiting for owner approval

## Intent
In a table's window, selecting a row shows, right below, the rows of other tables that point to it through foreign keys, so the owner can follow the data without writing joins. Read-only in this version.

## Acceptance criteria
- AC140: the table window gets a detail panel below the grid, hidden by default and toggled from the toolbar. It is only offered when at least one foreign key points at the table.
- AC141: selecting a row fills the panel with one tab per foreign key that points at the table, named after the child table (and the child column when two keys come from the same table), each tab showing how many rows match.
- AC142: a tab shows the matching child rows in a grid with the same look, sorting and paging as the table window; the match is the selected row's key value(s), also for composite keys.
- AC143: if the selected row's key is null, or no row is selected, the panel says so instead of showing rows.
- AC144: the panel also lists the parents the selected row points at (one line per foreign key of the table with the parent's key value), and a click opens that parent table's window filtered to that row.
- AC145: double clicking a child row opens the child table's window filtered to that row.
- AC146: changing the selection never blocks the window: loading is shown, a newer selection cancels the older load, and a failure shows the server's message in the panel only.
- AC147: it only reads, so it works on read-only connections; the panel's height can be dragged and is remembered.

## Out of scope
Editing, inserting or deleting in the detail panel; joining two arbitrary queries or tables by hand-picked columns; tables without a declared foreign key; showing grandchildren (a second level).
