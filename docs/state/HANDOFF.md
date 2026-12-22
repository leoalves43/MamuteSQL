# HANDOFF (overwrite each session)
DONE: specs 007-015. Compare schemas (spec 015) built T1-T6 and released as 2.2.0 (see git log/tag). Script verified end to end on PG 9.6 and 17 (run on the target, then re-compare gives no differences).
NEXT: owner picks the next feature; first publish the draft release 2.2.0 on GitHub after checking assets.
RISKS: 015 window seen only in ?demo and backend tests, not clicked natively. Views that depend on each other are created in name order (may fail; the script is one transaction). A column type change with a dependent view fails on the server. 013/014 and backup/restore UI also not clicked natively. Deletes cannot be undone. Linux update paths never run.
CONTEXT: Commit with `git -c user.name/-c user.email` of the last commit. scripts/*.sh and build-linux.sh show a mode-only diff: do not commit it (use update-index --chmod=+x when staging a script).
