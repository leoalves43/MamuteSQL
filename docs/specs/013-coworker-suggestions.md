# Spec 013 — Sidebar, table details, new column, type to filter. Status: draft, awaiting owner approval

## Intent
Suggestions from a coworker who uses the app daily.

## Acceptance criteria
- AC93 (to confirm): the left sidebar's width can be dragged and is remembered; a cut name shows in full on hover.
- AC94: the table window shows the table's constraints (primary key, unique, foreign key, check, exclusion) and indexes, each with its definition.
- AC95: the table window shows the table's comment; a long column comment can be read in full. View only.
- AC96: right-click in the Fields tab offers "New column…": name, type (with suggestions), default, allows NULL or not.
- AC97: the SQL is shown before it runs; read-only connections cannot add; the list reloads after. A NOT NULL column without default on a table with rows fails with the server's message and changes nothing.
- AC98: with the focus on any object in the sidebar, typing filters the list to what was typed; Backspace edits, Esc clears; the typed text is visible in the search box.
- AC99: the webview's own menu (Back, Forward, Reload) no longer opens; text fields keep copy and paste. Reload would discard unsaved work.

## Out of scope
Creating or dropping constraints and indexes from the new view (the table editor already does it), editing comments, changing or dropping columns from the right-click menu.
