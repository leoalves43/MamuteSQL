# Contributing

- Read [docs/INDEX.md](docs/INDEX.md) first; the spec and plan define scope.
- One task = one commit. Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` before pushing.
- Every new function needs a test; bug fixes need a regression test.
- UI styles must use the tokens in [DESIGN.md](DESIGN.md).
- Clean-room rule: do not contribute code, assets or text derived from proprietary software or from decompiling it. Reading GPL projects for ideas is fine; copying their code is not.
- By contributing you agree your work is licensed under Apache-2.0.

## Releasing

1. Set the same version in `app/package.json`, `app/src-tauri/tauri.conf.json`, `Cargo.toml` and `packaging/arch/PKGBUILD`; make the newest `# ` section of `CHANGELOG.md` the notes of that version (installed copies show them).
2. Push tag `v<version>`. The workflow signs the installers, builds `latest.json` and opens a draft release.
3. Check the assets and publish. Installed copies only see a published release.

Secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` sign the updates. Losing the key means installed copies never accept another one. `latest.json` offers the pt-BR `.msi` to every `.msi` install; prefer the `.exe`.
