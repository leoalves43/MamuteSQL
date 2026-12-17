# 003 — Result filtering (condition box + column funnel). Status: approved by owner 2026-12-16

## Intent
Filter a SELECT result the way DBeaver's condition box and EMS's column funnel do. Replaces the "search text in all columns" box (AC9, filter part). Header-click sorting stays.

## User outcomes
- Type a condition over the result's column names, e.g. `(coluna1 = 10 and coluna2 = 'x') or data = '12/16/2026'`.
- Pick values of a column from a funnel on its header.

## Constraints
- Filters apply to the WHOLE query result, not only the rows on screen (the grid caps at 50k).
- The original statement in the editor is never changed.
- PostgreSQL 9.6 compatible. Behavior only: nothing copied from EMS (LOG.md).

## Acceptance criteria
- AC19: the box accepts a PostgreSQL boolean expression over the result's column names (AND, OR, parentheses, LIKE, ILIKE, IN, BETWEEN, IS NULL). Enter applies; clearing it and pressing Enter restores the unfiltered result.
- AC20: a row beyond the 50k cap that matches the filter appears in the filtered result.
- AC21: an invalid expression shows the server error and keeps the previous rows and the typed text.
- AC22: text that would end the statement and start another is refused; nothing runs.
- AC23: each column header has a funnel listing that column's distinct values with checkboxes, including `(NULL)`, plus "(All)". Ticked values filter; several columns and the box combine with AND.
- AC24: the funnel has "Custom…": up to two conditions on that column (=, <>, <, >, <=, >=, like, ilike) joined by AND or OR.
- AC25: a filtered column's funnel is highlighted, and one action clears every filter.
- AC26: exporting a filtered result writes only the filtered rows (all of them).
- AC27: results that cannot be safely re-queried (data-modifying statements, EXPLAIN, SHOW) offer no filtering and say why.
- AC28: a new run of the editor text starts with no filter.

## Known limits
- Filtering runs the query again on the server: slow queries are slow again, and data may have changed since the first run.
- The funnel's value list comes from the loaded rows; when the unfiltered result was truncated, the list says it is partial.
- Two result columns with the same name cannot be filtered by that name (alias them).
- Date literals follow the server's DateStyle.
- Types without `=` (json, xml, point) cannot be filtered by ticking values; the server error is shown.
- Inside an explicit transaction, a refused condition aborts it, as any failing statement does.
- A funnel lists at most 1000 values; script runs ("Run script") have no filtering.

## Out of scope
Nested filter builder dialog, saved filters and filter history, right-click quick filter, autocomplete inside the box.
