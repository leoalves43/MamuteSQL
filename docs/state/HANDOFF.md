# HANDOFF (overwrite each session)
DONE: specs 007-013. v2.0.0 (sidebar, type to filter, table constraints, new column) released.
NEXT: owner and coworker try 2.0.0; owner still to try backup/restore on a test database. Later: compare schemas.
RISKS: 013 seen only in ?demo and backend tests, not clicked in the native app. Backup/restore never clicked through in the native app (crate tested on 9.6/17; UI only in ?demo). Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
