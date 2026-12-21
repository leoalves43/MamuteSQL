# HANDOFF (overwrite each session)
DONE: specs 007-009, 011. v1.4.0 tagged, DRAFT release built with all packages and latest.json.
NEXT: owner publishes 1.4.0; approves spec/plan 012 (triggers). Then backup (010), compare schemas.
RISKS: Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
