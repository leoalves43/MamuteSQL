# HANDOFF (overwrite each session)
DONE: specs 007-009. 1.3.0 published; owner updated from inside the app and confirmed it works (first real in-app update).
NEXT: owner picks the next feature. Backup/restore (010) postponed; compare schemas not specified yet.
RISKS: Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
