//! Talks to the real CLIs installed on this machine. Run by hand:
//!   cargo test -p mamutesql-ai --test live -- --ignored
use mamutesql_ai::{AiProvider, AiRequest, CliKind, CliProvider, TokioRunner};

fn request() -> AiRequest {
    AiRequest {
        task: "Reply with a SQL block that selects the number 1.".into(),
        current_sql: None,
        last_error: None,
        schema: vec![],
    }
}

/// Free: only runs `--version`.
#[tokio::test]
#[ignore = "needs the CLIs installed"]
async fn both_clis_are_found() {
    for kind in [CliKind::Claude, CliKind::Codex] {
        let provider = CliProvider::new(kind, TokioRunner::default());
        assert!(
            provider.is_available().await,
            "{} not found on PATH",
            kind.label()
        );
    }
}

/// Spends a little of the user's subscription quota per CLI.
#[tokio::test]
#[ignore = "uses real subscription quota"]
async fn both_clis_answer_with_sql() {
    for kind in [CliKind::Claude, CliKind::Codex] {
        let provider = CliProvider::new(kind, TokioRunner::default());
        let reply = provider
            .ask(&request())
            .await
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(
            reply.sql.is_some(),
            "{}: no SQL in {:?}",
            kind.label(),
            reply.text
        );
    }
}
