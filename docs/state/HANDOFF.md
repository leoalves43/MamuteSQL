# HANDOFF (overwrite each session)
DONE: specs 007-015; 2.2.0 (compare schemas) built, released and published. Spec 016 (ER diagram) drafted.
NEXT: owner approves docs/specs/016-er-diagram.md, then write docs/plans/016-er-diagram.md and wait for plan approval.
RISKS: 015 window seen only in ?demo and backend tests, not clicked natively. Views that depend on each other are created in name order (may fail). 013/014 and backup/restore UI also not clicked natively. Deletes cannot be undone. Linux update paths never run.
CONTEXT: Commit with `git -c user.name/-c user.email` of the last commit. scripts/*.sh and build-linux.sh show a mode-only diff: do not commit it. gh is at C:\Program Files\GitHub CLI\gh.exe (not on PATH).
