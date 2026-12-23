# 021 — Server settings and pg_hba.conf. Owner request 2026-12-23 (approval gates waived).

## Intent
See and change the server's settings and who may connect, without opening files on the server.

## Acceptance criteria
- Tools menu lists every setting with value, unit, description, and whether it needs a restart.
- Changing or resetting one shows the exact SQL first; applying runs it and reloads the configuration.
- pg_hba.conf opens as text. Saving keeps a backup beside it, refuses the change if the file moved
  underneath, rolls back if the server reports an error in it or a new connection fails after reload.
- Read-only connections only look. Without the needed privilege the server's message is shown.
- Below PostgreSQL 10 pg_hba.conf is view only (the server cannot validate it). pt-BR and English.

## Out of scope
Restarting the server, pg_ident.conf, editing postgresql.conf as text (ALTER SYSTEM covers it).
