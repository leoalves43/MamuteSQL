# HANDOFF (overwrite each session)
DONE: spec 007 R1-R5, installed on the owner's Windows (opens and closes normally). Spec 008 U1-U3 pushed.
NEXT: owner creates the signing key (`npx tauri signer generate`) and sends the PUBLIC key for tauri.conf.json `plugins.updater.pubkey` (now ""), adds the two GitHub secrets; then U4, U5. 007 R6: owner tries closing the window with unsaved changes, and editing on a real server.
RISKS: the installed build predates the updater. Deletes cannot be undone. Version still 1.1.0, not released. An empty pubkey must never be released.
CONTEXT: docs/plans/00{7,8}. Windows now has Rust + VS Build Tools; `mamutesql-ai` tests do not compile on Windows (unix-only, predates this work): clippy/test with `--exclude mamutesql-ai`, run them in Docker. Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh.
