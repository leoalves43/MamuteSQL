# HANDOFF (overwrite each session)
DONE: specs 007, 008; 1.2.0 published. Spec 009 (duplicate, rename, drop from the tree) on main, unreleased; tested on PG 9.6 and 17.
NEXT: owner tries 009 and asks for a release (1.3.0, first real in-app update: watch it). Backup/restore (spec 010) postponed. 007 R6 still open.
RISKS: Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
