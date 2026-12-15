# HANDOFF (overwrite each session)
DONE: T1-T12, T14-T29 (plan 002 complete except T13 splash art). PDF export and settings transfer added.
NEXT: T13 splash art (needs owner input); owner: run the ignored live AI test once; owner: eyeball T22-T28 dialogs in the real app (only seen via mock/browser, mostly not at all); EVERY new UI string must use t().
RISKS: AC8 = window-mapped only (not first paint / cold cache); bundles never installed or launched from the AppImage/deb; AI answers never verified live; API providers missing; sequence DDL missing; XLSX never opened in Excel; "BD Embras" git-ignored.
CONTEXT: build = `cd app && npx tauri build`; brainstorm = owner wishes; ems-features.toon = inventory from official manual TOC.
