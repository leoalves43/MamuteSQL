# HANDOFF (overwrite each session)
DONE: specs 007 and 008. Tag v1.2.0 pushed; the Release run built a DRAFT release with all packages and latest.json.
NEXT: owner publishes the 1.2.0 draft and installs the .exe by hand; then Help > Check for updates must say it is current. 007 R6: try editing on a real server and closing with unsaved changes.
RISKS: installed copy is a 1.1.0 build without the updater. Deletes cannot be undone. Linux update paths never run. On Windows one mamutesql-tunnel test and mamutesql-ai tests fail (unix-only, predate this work); CI is green.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
