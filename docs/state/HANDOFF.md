# HANDOFF (overwrite each session)
DONE: specs 007-013. v2.0.0 (sidebar, type to filter, table constraints, new column) released.
NEXT: spec 014 (change/drop column) awaits approval, then spec 015 (compare schemas). Owner still to try 2.0.0 and backup/restore natively.
RISKS: 013 seen only in ?demo and backend tests, not clicked in the native app. Backup/restore never clicked through in the native app (crate tested on 9.6/17; UI only in ?demo). Deletes cannot be undone. Linux update paths never run. All tests pass on Windows.
CONTEXT: Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh and build-linux.sh.
