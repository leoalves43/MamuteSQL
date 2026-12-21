# HANDOFF (overwrite each session)
DONE: specs 007-012. v1.5.0 (backup/restore, bundled PG 19 tools) is published.
NEXT: owner updates in-app and tries backup/restore on a test database. Later: compare schemas.
RISKS: Backup/restore never clicked through in the native app (crate tested on 9.6/17; UI only in ?demo). Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
