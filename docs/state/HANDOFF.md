# HANDOFF (overwrite each session)
DONE: 2.6.1 (Esc+Tab). Spec 023 (detail panel cancel) on main, not yet released.
NEXT: owner answers on spec 022 scope (query builder complete), then plan and implement it; release with 023.
RISKS: 015-021 windows seen only in ?demo and backend tests, not clicked natively. pg_hba save: the probe tries only the current user from this computer; a Windows PostgreSQL server was not tested. Builder: tables only, one schema, no self join. 023 not seen in browser or native app. Linux update paths never run.
CONTEXT: Commit with git -c user.name/-c user.email of the last commit. scripts/*.sh and build-linux.sh show a mode-only diff: do not commit it (use update-index --chmod=+x when staging a script). gh is at C:\Program Files\GitHub CLI\gh.exe (not on PATH). codebase-memory: cache in ~/.cbm (Codex sandbox ACLs make AppData/.cache unusable).
