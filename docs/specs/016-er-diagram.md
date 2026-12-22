# Spec 016 — ER diagram of a schema. Status: DRAFT, waiting for owner approval

## Intent
See the tables of a schema and how they point at each other through foreign keys, as a picture, to understand a database that is new to you. View only: it never changes the database.

## Acceptance criteria
- AC120: "ER diagram…" on a schema (its menu) opens a window with every table of that schema as a box, listing its columns with type; primary-key columns are marked, foreign-key columns are marked.
- AC121: each foreign key is a line from the referencing table to the referenced one, ending at the referenced table; a foreign key to a table in another schema shows that table as a box marked with its schema.
- AC122: tables start laid out so that tables with a relationship sit close and lines cross as little as is reasonable; boxes can be dragged and the window panned and zoomed. Positions are not saved.
- AC123: a box can be opened as the table window (double click); a filter box limits the diagram to the tables whose name matches, plus the tables they point at or that point at them.
- AC124: a schema with no tables says so; one with many tables (over 200) asks before drawing all of them and offers to draw only the filtered ones.
- AC125: "Copy as image" puts the diagram on the clipboard as PNG; "Save as SVG" writes the file. Both in the window's toolbar.
- AC126: reads the catalog only, so it works on read-only connections.

## Out of scope
Editing the diagram or the database from it, saving layouts, reverse-engineering views or other objects, drawing several schemas at once, printing.
