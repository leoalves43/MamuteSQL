# AI integration spike (R2)

Answer: plain subprocess per question, prompt on stdin, answer on stdout. No protocol server needed for v1.

- Claude Code: `claude -p --no-session-persistence --disable-slash-commands --output-format text --tools ""` (no tools = it can only answer). Uses the user's login.
- Codex: `codex exec --sandbox read-only --skip-git-repo-check --ephemeral --color never -` (`-` = prompt from stdin; final message on stdout). Uses the user's login.
- Both run with cwd = system temp dir, 180 s timeout, killed on drop (crates/mamutesql-ai/src/runner.rs).
- Only schema names reach the prompt (`AiRequest` has no row field); capped at 24k chars (prompt.rs).
- Replies are never executed: the UI offers "Insert into editor", and normal run + safety guard still apply.
- API backends (opt-in, off by default) NOT built yet: planned after v1 polish; the `AiProvider` trait is object-safe for them.

## Verified vs not
- Verified: flags exist in claude 2.1.346 / codex 0.177.4 `--help`; both found by `cargo test -p mamutesql-ai --test live both_clis_are_found -- --ignored`; every code path with fakes.
- NOT verified: a real answer from either CLI (costs subscription quota). Run `cargo test -p mamutesql-ai --test live both_clis_answer_with_sql -- --ignored` once to confirm; in particular that codex prints the final message alone on stdout.
