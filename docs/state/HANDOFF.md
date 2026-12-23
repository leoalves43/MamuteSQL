# HANDOFF (overwrite each session)
DONE: specs 020 (query builder) and 021 (server settings, pg_hba), monitor masks $$ passwords, Esc+Tab fix. 2.6.0 released.
NEXT: owner picks the next feature; click the 015-021 windows natively when possible.
RISKS: 015-021 windows seen only in ?demo and backend tests, not clicked natively. pg_hba save: the probe tries only the current user from this computer; a Windows PostgreSQL server was not tested. Builder: tables only, one schema, no self join. Detail panel: older answers are ignored, not cancelled. Linux update paths never run.
CONTEXT: Commit with git -c user.name/-c user.email of the last commit. scripts/*.sh and build-linux.sh show a mode-only diff: do not commit it (use update-index --chmod=+x when staging a script). gh is at C:\Program Files\GitHub CLI\gh.exe (not on PATH). codebase-memory: cache in ~/.cbm (Codex sandbox ACLs make AppData/.cache unusable).
