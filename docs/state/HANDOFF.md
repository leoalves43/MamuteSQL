# HANDOFF (overwrite each session)
DONE: specs 007-017. 2.4.0 (copy tables between schemas) released and published.
NEXT: owner picks the next feature (master-detail grid, SQL monitor, other).
RISKS: 015-017 windows seen only in ?demo and backend tests, not clicked natively; copy progress bar was seen only after the run ended in ?demo. Copy needs enums/domains of the source to exist in the target database (server message shown). Very large tables mean a long transaction. ER Save as SVG never run natively. 013/014 and backup/restore UI not clicked natively. Linux update paths never run.
CONTEXT: Commit with git -c user.name/-c user.email of the last commit. scripts/*.sh and build-linux.sh show a mode-only diff: do not commit it (use update-index --chmod=+x when staging a script). gh is at C:\Program Files\GitHub CLI\gh.exe (not on PATH). Integration: scripts/test-integration.sh (copy_tables included).
