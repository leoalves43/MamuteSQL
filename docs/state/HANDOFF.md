# HANDOFF (overwrite each session)
DONE: specs 007-009. 1.2.0 published; v1.3.0 tagged, DRAFT release built with all packages and latest.json.
NEXT: owner publishes the 1.3.0 draft and updates from inside 1.2.0 (first real in-app update). Backup/restore (010) postponed. 007 R6 open.
RISKS: Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
