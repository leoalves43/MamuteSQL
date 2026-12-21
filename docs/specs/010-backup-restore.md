# Spec 010 — Backup and restore. Status: approved by owner 2026-12-21, with the tools bundled

## Intent
Save a database to a file and bring it back, without typing pg_dump commands.

## Constraints
- The app ships the PostgreSQL client tools (pg_dump, pg_restore, psql) in its own folder and installers (owner, 2026-12-21). Nothing else to install.
- Works through the connection's SSH tunnel. The password never appears on a command line or in the output.
- Backup only reads, so read-only connections may back up; they cannot restore.

## Acceptance criteria
- AC77: every package (Windows setup and MSI, deb, rpm, AppImage, Arch) includes the tools; the app uses them by default, shows their version, and lets the user point to another folder. Their licences are included.
- AC78: backup of a database, or of chosen schemas, to a compressed file (.dump) or plain SQL (.sql); structure and data, structure only, or data only.
- AC79: restore a .dump (pg_restore) or .sql (psql) into a new database or an existing one.
- AC80: before restoring, the app names server, database and file and asks; into an existing database, or on a production connection, the user types the database name.
- AC81: "drop existing objects first" is off by default and only for .dump.
- AC82: restore is all or nothing by default; the user may choose to continue past errors.
- AC83: progress output is shown live; the operation can be cancelled; a failed or cancelled backup leaves no file behind.
- AC84: a pg_dump older than the server is refused with the versions named.
- AC92: a backup made by the app restores into the server it came from, from 9.6 up, although the tools are newer.

## Risks to state on screen
A restore into an existing database can destroy data and cannot be undone. A file made by a newer pg_dump may not load into an old server (9.6).

## Out of scope
Scheduled backups, roles and tablespaces (pg_dumpall), choosing single tables, restoring directory/tar formats.
