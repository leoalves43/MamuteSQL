# HANDOFF (overwrite each session)
DONE: 2.6.1 (Esc+Tab). Specs 022 (complete query builder) and 023 (detail panel cancel) on main, not released.
NEXT: owner asks for release 2.7.0 (022+023) after trying or as is.
RISKS: 015-021 windows seen only in ?demo and backend tests, not clicked natively. pg_hba save: the probe tries only the current user from this computer; a Windows PostgreSQL server was not tested. Builder 022 seen in ?demo; its SQL run on PG 9.6 and 17. 023 seen in ?demo only, cancel not watched on a server. Linux update paths never run.
CONTEXT: Commit with git -c user.name/-c user.email of the last commit. scripts/*.sh and build-linux.sh show a mode-only diff: do not commit it (use update-index --chmod=+x when staging a script). gh is at C:\Program Files\GitHub CLI\gh.exe (not on PATH). codebase-memory: cache in ~/.cbm (Codex sandbox ACLs make AppData/.cache unusable).
