# HANDOFF (overwrite each session)
DONE: T1-T12, T14-T23, T29 (adds dependency tree); plan 002 in progress (T24-T28 then T13 splash).
NEXT: plan 002 T24 (maintenance: analyze, vacuum, reindex, truncate); EVERY new UI string must use t() with keys in i18n/en.ts + pt-BR.ts; T13 splash last. Owner: run the ignored live AI test once.
RISKS: AC8 = window-mapped only (not first paint / cold cache); bundles never installed or launched from the AppImage/deb; AI answers never verified live; API providers missing; sequence DDL missing; XLSX never opened in Excel; "BD Embras" git-ignored.
CONTEXT: build = `cd app && npx tauri build`; brainstorm = owner wishes; ems-features.toon = inventory from official manual TOC.
