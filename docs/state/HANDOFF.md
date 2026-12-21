# HANDOFF (overwrite each session)
DONE: specs 007-014. v2.1.0 (change/drop column, search every schema) released.
NEXT: spec 015 (compare schemas): waiting for the owner on scope (which databases, which objects, SQL or only view).
RISKS: 013/014 seen only in ?demo and backend tests, not clicked natively. Backup/restore never clicked through in the native app (crate tested on 9.6/17; UI only in ?demo). Deletes cannot be undone. Linux update paths never run. All tests pass on Windows.
CONTEXT: Commit with `git -c user.name/-c user.email` of the last commit. Do not commit the mode-only diff of scripts/*.sh and build-linux.sh.
