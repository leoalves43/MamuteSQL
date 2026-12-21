# HANDOFF (overwrite each session)
DONE: specs 007-012. v1.4.0 (with triggers) is published. GitHub contributors fixed (only the owner).
NEXT: owner approves docs/plans/010-backup-restore.md, then T1. Later: compare schemas.
RISKS: Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
