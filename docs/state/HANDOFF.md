# HANDOFF (overwrite each session)
DONE: T1-T12, T14-T21, T29 (i18n pt-BR/en with menu); plan 002 in progress (T22-T28 then T13 splash).
NEXT: plan 002 T22 (recent objects + metadata search); EVERY new UI string must use t() with keys in i18n/en.ts + pt-BR.ts; T13 splash last. Owner: run the ignored live AI test once.
RISKS: AC8 = window-mapped only (not first paint / cold cache); bundles never installed or launched from the AppImage/deb; AI answers never verified live; API providers missing; sequence DDL missing; XLSX never opened in Excel; "BD Embras" git-ignored.
CONTEXT: build = `cd app && npx tauri build`; brainstorm = owner wishes; ems-features.toon = inventory from official manual TOC.
