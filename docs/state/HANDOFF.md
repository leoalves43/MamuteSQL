# HANDOFF (overwrite each session)
DONE: specs 007 and 008. 1.2.0 published (2026-12-21); latest.json live; owner confirmed it works. Duplicate 1.0.0 draft deleted.
NEXT: next feature is the owner's choice. The first real in-app update is the release after 1.2.0: watch it.
RISKS: Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
