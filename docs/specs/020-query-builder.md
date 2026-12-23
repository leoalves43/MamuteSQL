# 020 — Visual query builder. Owner request 2026-12-23 ("implemente o 5"; approval gates waived).

## Intent
Build a SELECT by clicking, without writing SQL, and take the text to the editor.

## Acceptance criteria
- From a schema's menu: pick tables, tick columns, add conditions (all/any), totals, sort, row limit, distinct.
- A table linked by a foreign key joins by itself; join type (inner/left) and columns can be changed.
- A table with no join columns is shown as a cross join with a warning.
- The SQL is visible while building; "Open in editor" opens it in a new tab. The builder never runs it.
- Reads the catalog only, so it works on read-only connections. pt-BR and English.

## Out of scope
Views, tables of several schemas, the same table twice (self join), subqueries, HAVING, parsing SQL back.
