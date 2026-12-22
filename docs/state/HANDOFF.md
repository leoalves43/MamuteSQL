# HANDOFF (overwrite each session)
DONE: specs 007-016. 2.3.0 (ER diagram) released and published (2.2.0 compare schemas before it).
NEXT: owner approves docs/specs/017-copy-tables.md, then write docs/plans/017-copy-tables.md and wait for plan approval.
RISKS: 015 and 016 windows seen only in ?demo and backend tests, not clicked natively. ER "Copy as image" tried in Chrome only (WebView2/WebKitGTK clipboard untested); Save as SVG never run natively. Layout of big tangled schemas is only reasonable. 013/014 and backup/restore UI also not clicked natively. Deletes cannot be undone. Linux update paths never run.
CONTEXT: Commit with `git -c user.name/-c user.email` of the last commit. scripts/*.sh and build-linux.sh show a mode-only diff: do not commit it (use update-index --chmod=+x when staging a script). gh is at C:\Program Files\GitHub CLI\gh.exe (not on PATH).
