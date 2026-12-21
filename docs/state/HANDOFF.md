# HANDOFF (overwrite each session)
DONE: 1.3.0 published and updated in-app. Spec 011 (status bar, spinner, affected rows, search menu) on main, unreleased.
NEXT: release 1.3.1/1.4.0 when the owner asks. Backup/restore (010) postponed.
RISKS: Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
