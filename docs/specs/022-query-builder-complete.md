# 022 — Query builder: views, several schemas, self join. Awaiting owner approval (2026-12-23).

## Intent
Cover the queries spec 020 cannot build.

## Acceptance criteria
- Views and materialized views are listed, marked as such, and pickable like tables. They have no foreign keys: the owner chooses the join columns.
- A schema picker in the window adds tables of other schemas to the same query; a foreign key between schemas joins by itself.
- The same table can be added again; each copy gets its own name in the query (`employee`, `employee_2`), editable.
- A filter "having" applies conditions to totals (count, sum, average, smallest, largest).
- Everything spec 020 does keeps working. Never runs the SQL. pt-BR and English.

## Out of scope
Subqueries, UNION, right and full joins, functions other than the totals, reading typed SQL back into the builder.
