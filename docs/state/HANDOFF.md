# HANDOFF (overwrite each session)
DONE: 2.8.0 released (complete table DDL, resizable grid columns, Enter keeps indentation).
NEXT: owner tries 2.8.0 and picks what follows.
RISKS: 015-021 windows seen only in ?demo and backend tests, not clicked natively. pg_hba save: the probe tries only the current user from this computer; a Windows PostgreSQL server was not tested. Builder 022 seen in ?demo; its SQL run on PG 9.6 and 17. 023 seen in ?demo only, cancel not watched on a server. Linux update paths never run.
CONTEXT: Commit with git -c user.name/-c user.email of the last commit. scripts/*.sh and build-linux.sh show a mode-only diff: do not commit it (use update-index --chmod=+x when staging a script). gh is at C:\Program Files\GitHub CLI\gh.exe (not on PATH). codebase-memory: cache in ~/.cbm (Codex sandbox ACLs make AppData/.cache unusable).
