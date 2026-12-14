# Contributing

- Read [docs/INDEX.md](docs/INDEX.md) first; the spec and plan define scope.
- One task = one commit. Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` before pushing.
- Every new function needs a test; bug fixes need a regression test.
- UI styles must use the tokens in [DESIGN.md](DESIGN.md).
- Clean-room rule: do not contribute code, assets or text derived from proprietary software or from decompiling it. Reading GPL projects for ideas is fine; copying their code is not.
- By contributing you agree your work is licensed under Apache-2.0.
