# HANDOFF (overwrite each session)
DONE: spec 007 R1-R5 (installed on the owner's Windows). Spec 008 U1-U3, U5 and U4 code pushed; real public key in tauri.conf.json; local end-to-end update worked and refused a tampered file.
NEXT: owner runs the Release workflow by hand on GitHub (closes U4; needs the two signing secrets). Then release 1.2.0 (CONTRIBUTING.md), installed by hand once. 007 R6: owner tries editing on a real server and closing with unsaved changes.
RISKS: the installed build predates the updater. Deletes cannot be undone. Linux update paths never run. CI not yet run with these changes checked.
CONTEXT: docs/plans/00{7,8}. `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): use `--exclude mamutesql-ai` or Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
