# 008 — Plan: update from inside the app. Status: approved by owner 2026-12-21

## Architecture delta
Tauri's updater plugin, called from the webview through `Api` (`checkUpdate`, `installUpdate`, `restart`). It reads `releases/latest/download/latest.json` on GitHub; no server of ours. The release workflow signs the installers and builds `latest.json`. A Rust command says whether this install can replace itself (Windows, AppImage) or only link to the release.

## Risks
- IRREVERSIBLE: the public key ships inside the app. Losing the private key or its password means installed copies never accept another update.
- The owner creates the key and pastes it into the GitHub secrets (`TAURI_SIGNING_PRIVATE_KEY`, `_PASSWORD`); it never enters the repo, chat or logs.
- MamuteSQL installed for all users (Program Files) shows the Windows administrator prompt on every update.
- `.exe` and `.msi` installs must each get their own kind; verify in U1 before relying on it.
- Updater artifacts are enabled only in the release build (`--config`), so local builds need no key.

## Tasks
- [x] U1 Plugin, public key, capability, `Api` wrapper, self-update detection (AC69, AC70). Files: app/{package.json,package-lock.json}, app/src-tauri/{Cargo.toml,tauri.conf.json,capabilities/default.json,src/{lib.rs,update_commands.rs}}, Cargo.lock, app/src/lib/{api,mock}.ts, new tauriUpdate.ts + test. Done: compiles; detection unit-tested.
- [x] U2 Update state: check, once a day, off switch, progress, errors (AC65-AC67, AC69). Files: new app/src/lib/appUpdate.svelte.ts + test. Done: unit tests with a fake backend.
- [x] U3 Help menu, notice, dialog with changes and progress, unsaved check (AC65-AC68, AC70). Files: DESIGN.md first, app/src/lib/{MenuBar,UpdateDialog}.svelte, app/src/App.svelte, i18n/{en,pt-BR}.ts. Done: seen in `/?demo`.
- [ ] U4 (script and workflow done; needs one manual run on GitHub) Release builds sign and publish `latest.json`. Files: .github/workflows/release.yml, new packaging/{latest-json.mjs,latest-json.test.mjs}, CONTRIBUTING.md (how to release), packaging/updater.conf.json, .github/workflows/ci.yml, tauri.conf.json (pubkey). Done: script tested; a manual workflow run produces the signed files and `latest.json`.
- [x] U5 End to end on this Windows: install a build, update it to a higher one from a local `latest.json`; tampered file refused. Files: CHANGELOG.md, docs. Done: AC65-AC69 checked; AC70 reported as not tried on Linux. Ran 2026-12-21 (per-user test app, local latest.json): tampered installer refused, 1.1.0 updated to 9.0.0 and reopened. Not tried: AC67 with saved connections present, AC68 in the native window, AC70 on Linux.
