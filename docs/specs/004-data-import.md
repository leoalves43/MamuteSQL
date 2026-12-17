# 004 — Data import (CSV, XLSX) into a table. Status: DRAFT, awaiting owner approval

## Intent
Load a spreadsheet or delimited file into an existing table without writing SQL.

## User outcomes
- Right-click (⋯) a table in the sidebar, "Import data…", pick a file, map columns, see a preview, import.

## Constraints
- PostgreSQL 9.6 compatible. Read-only connections cannot import.
- Behavior only: nothing copied from EMS (LOG.md).

## Acceptance criteria
- AC29: accepts `.csv`/`.txt` and `.xlsx`; XLSX lets the user pick the sheet.
- AC30: CSV options: delimiter (`;` `,` tab `|`), quote, encoding (UTF-8, Windows-1252), first row is header, lines to skip. Delimiter and encoding are guessed and editable.
- AC31: value options: date format (dd/mm/yyyy default in pt-BR, ISO), decimal separator, and which text means NULL (default: empty).
- AC32: columns are mapped automatically by name (case-insensitive) and editable; unmapped table columns take their default; a required column left unmapped is reported before importing.
- AC33: a preview shows the first 50 rows as they will be sent.
- AC34: the import is all-or-nothing in one transaction; on error nothing is written and the message names the file line, column and value.
- AC35: on success the number of inserted rows is shown. A `prod` connection asks for confirmation first.
- AC36: a 100k-row file imports without freezing the window and can be cancelled (nothing written).

## Out of scope
Creating the table from the file, update/upsert of existing rows, deleting before import, saved import templates, XLS/ODS/JSON/XML.
