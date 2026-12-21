# HANDOFF (overwrite each session)
DONE: spec 007 (installed on the owner's Windows) and spec 008 U1-U5. Release run 50821213269 signed every installer and built latest.json.
NEXT: owner approves releasing 1.2.0 (CONTRIBUTING.md), installed by hand once. 007 R6: owner tries editing on a real server and closing with unsaved changes.
RISKS: the installed build predates the updater. Deletes cannot be undone. Linux update paths never run. CI green on d8b9223.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
