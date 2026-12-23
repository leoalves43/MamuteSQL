# 022 — Complete query builder. Approved by the owner 2026-12-23.

## Intent
Cover the queries spec 020 cannot build.

## Acceptance criteria
- Views and materialized views are listed, marked as such, and pickable like tables; the owner chooses their join columns.
- A schema picker adds tables of other schemas to the same query; a foreign key between schemas joins by itself.
- The same table can be added again; each copy has its own editable name (`employee`, `employee_2`).
- Joins: matching rows only, keep left, keep right, keep both.
- A shown column can go through a function: lower, upper, trim, length, round, year, month, day, date, value when empty.
- Conditions on totals (HAVING).
- UNION / UNION ALL of further queries; the main query's order and limit apply to the whole result.
- Subqueries as a source in FROM, and in conditions: in, not in, comparison, exists, not exists. A condition
  inside one can compare with a column of the query around it.
- Each query (main, part, subquery) is edited in the same window, one at a time; the SQL shown is the whole one.
- Everything of spec 020 keeps working. Never runs the SQL. pt-BR and English.

## Out of scope
Functions on conditions, free expressions, UNION inside a subquery, INTERSECT/EXCEPT, CTEs, reading SQL back.
