# HANDOFF (overwrite each session)
DONE: specs 007-014. v2.0.0 released; 014 and the sidebar cleanup are on main, unreleased (CHANGELOG 2.1.0).
NEXT: owner decides whether the sidebar filter should search all schemas; then spec 015 (compare schemas). Release only when asked.
RISKS: 013/014 seen only in ?demo and backend tests, not clicked natively. Sidebar filter only covers open schemas. Backup/restore never clicked through in the native app (crate tested on 9.6/17; UI only in ?demo). Deletes cannot be undone. Linux update paths never run. All tests pass on Windows.
CONTEXT: Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh and build-linux.sh.
