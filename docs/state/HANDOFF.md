# HANDOFF (overwrite each session)
DONE: specs 007-016. 2.2.0 (compare schemas) released and published. ER diagram (spec 016) built T1-T7 on main, CHANGELOG has a "2.3.0" section; versions in Cargo/package files are still 2.2.0 (no release yet).
NEXT: owner decides: release 2.3.0 (bump versions as in CONTRIBUTING, tag, publish draft), or the next feature.
RISKS: 015 and 016 windows seen only in ?demo and backend tests, not clicked natively. ER "Copy as image" tried in Chrome only (WebView2/WebKitGTK clipboard untested); Save as SVG writes through the settings-file command, never run natively. Layout of big tangled schemas is only reasonable. 013/014 and backup/restore UI also not clicked natively. Deletes cannot be undone.
CONTEXT: Commit with `git -c user.name/-c user.email` of the last commit. scripts/*.sh and build-linux.sh show a mode-only diff: do not commit it (use update-index --chmod=+x when staging a script). gh is at C:\Program Files\GitHub CLI\gh.exe (not on PATH).
