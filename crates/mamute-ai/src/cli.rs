//! Claude Code and Codex through their non-interactive CLIs (plain subprocess, prompt on stdin).
//! Both run with tools/sandbox locked down: the model only answers, it never touches files.
use crate::extract::extract_sql;
use crate::prompt::build_prompt;
use crate::runner::{CommandRunner, CommandSpec};
use crate::{AiError, AiProvider, AiReply, AiRequest, BoxFuture};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliKind {
    Claude,
    Codex,
}

impl CliKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude-code",
            Self::Codex => "codex",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "OpenAI Codex",
        }
    }

    pub fn default_program(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }

    fn answer_args(self) -> Vec<&'static str> {
        match self {
            // `--tools ""` removes every built-in tool; last because the flag is variadic.
            Self::Claude => vec![
                "-p",
                "--no-session-persistence",
                "--disable-slash-commands",
                "--output-format",
                "text",
                "--tools",
                "",
            ],
            // `-` = read the prompt from stdin; the final message is what codex prints on stdout.
            Self::Codex => vec![
                "exec",
                "--sandbox",
                "read-only",
                "--skip-git-repo-check",
                "--ephemeral",
                "--color",
                "never",
                "-",
            ],
        }
    }
}

pub struct CliProvider<R: CommandRunner> {
    kind: CliKind,
    program: String,
    runner: R,
}

impl<R: CommandRunner> CliProvider<R> {
    pub fn new(kind: CliKind, runner: R) -> Self {
        Self {
            kind,
            program: kind.default_program().to_string(),
            runner,
        }
    }

    /// For a CLI installed outside PATH (the user's configured path).
    pub fn with_program(mut self, program: &str) -> Self {
        self.program = program.to_string();
        self
    }

    fn answer_spec(&self, prompt: String) -> CommandSpec {
        CommandSpec {
            program: self.program.clone(),
            args: self
                .kind
                .answer_args()
                .into_iter()
                .map(String::from)
                .collect(),
            stdin: prompt,
        }
    }

    fn failure(&self, reason: String) -> AiError {
        AiError {
            provider: self.kind.id(),
            reason,
        }
    }
}

impl<R: CommandRunner> AiProvider for CliProvider<R> {
    fn id(&self) -> &'static str {
        self.kind.id()
    }

    fn label(&self) -> &'static str {
        self.kind.label()
    }

    fn ask<'a>(&'a self, request: &'a AiRequest) -> BoxFuture<'a, Result<AiReply, AiError>> {
        Box::pin(async move {
            let spec = self.answer_spec(build_prompt(request));
            let output = self
                .runner
                .run(&spec)
                .await
                .map_err(|reason| self.failure(reason))?;
            if !output.success {
                return Err(self.failure(format!("exited with an error: {}; check that you are logged in (run `{}` once in a terminal)", output.stderr.trim(), self.program)));
            }
            let text = output.stdout.trim().to_string();
            if text.is_empty() {
                return Err(self.failure("returned an empty answer".to_string()));
            }
            Ok(AiReply {
                sql: extract_sql(&text),
                text,
            })
        })
    }

    fn is_available(&self) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            let spec = CommandSpec {
                program: self.program.clone(),
                args: vec!["--version".into()],
                stdin: String::new(),
            };
            matches!(self.runner.run(&spec).await, Ok(output) if output.success)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::CommandOutput;
    use std::sync::Mutex;

    /// Records what it was asked to run and replays a canned outcome.
    struct FakeRunner {
        outcome: Result<CommandOutput, String>,
        seen: Mutex<Vec<CommandSpec>>,
    }

    impl FakeRunner {
        fn replying(stdout: &str) -> Self {
            Self::with(Ok(CommandOutput {
                stdout: stdout.into(),
                stderr: String::new(),
                success: true,
            }))
        }
        fn with(outcome: Result<CommandOutput, String>) -> Self {
            Self {
                outcome,
                seen: Mutex::new(Vec::new()),
            }
        }
    }

    impl CommandRunner for FakeRunner {
        fn run<'a>(
            &'a self,
            spec: &'a CommandSpec,
        ) -> BoxFuture<'a, Result<CommandOutput, String>> {
            self.seen.lock().unwrap().push(spec.clone());
            Box::pin(async move { self.outcome.clone() })
        }
    }

    fn request() -> AiRequest {
        AiRequest {
            task: "count people".into(),
            current_sql: None,
            last_error: None,
            schema: vec![],
        }
    }

    #[tokio::test]
    async fn claude_runs_print_mode_with_no_tools_and_the_prompt_on_stdin() {
        let provider = CliProvider::new(
            CliKind::Claude,
            FakeRunner::replying("```sql\nselect count(*) from geo.people;\n```"),
        );
        let reply = provider.ask(&request()).await.unwrap();
        assert_eq!(
            reply.sql.as_deref(),
            Some("select count(*) from geo.people;")
        );
        let spec = provider.runner.seen.lock().unwrap()[0].clone();
        assert_eq!(spec.program, "claude");
        assert_eq!(&spec.args[spec.args.len() - 2..], ["--tools", ""]);
        assert!(spec.args.contains(&"-p".to_string()) && spec.stdin.contains("count people"));
    }

    #[tokio::test]
    async fn codex_runs_read_only_ephemeral_and_reads_stdin() {
        let provider = CliProvider::new(CliKind::Codex, FakeRunner::replying("select 1"));
        provider.ask(&request()).await.unwrap();
        let spec = provider.runner.seen.lock().unwrap()[0].clone();
        assert_eq!(&spec.args[..3], ["exec", "--sandbox", "read-only"]);
        assert!(
            spec.args.contains(&"--ephemeral".to_string())
                && spec.args.last().map(String::as_str) == Some("-")
        );
    }

    #[tokio::test]
    async fn a_failed_run_names_the_provider_and_the_login_hint() {
        let failed = CommandOutput {
            stdout: String::new(),
            stderr: "not logged in".into(),
            success: false,
        };
        let provider = CliProvider::new(CliKind::Codex, FakeRunner::with(Ok(failed)));
        let error = provider.ask(&request()).await.unwrap_err().to_string();
        assert!(
            error.contains("codex")
                && error.contains("not logged in")
                && error.contains("logged in")
        );
    }

    #[tokio::test]
    async fn empty_answers_and_launch_errors_are_reported() {
        let empty = CliProvider::new(CliKind::Claude, FakeRunner::replying("  \n"));
        assert!(empty
            .ask(&request())
            .await
            .unwrap_err()
            .to_string()
            .contains("empty"));
        let missing = CliProvider::new(
            CliKind::Claude,
            FakeRunner::with(Err("cannot start \"claude\"".into())),
        );
        assert!(missing
            .ask(&request())
            .await
            .unwrap_err()
            .to_string()
            .contains("cannot start"));
    }

    #[tokio::test]
    async fn availability_follows_the_version_probe_and_a_custom_program_is_used() {
        let provider = CliProvider::new(CliKind::Claude, FakeRunner::replying("2.1.0"))
            .with_program("/opt/claude");
        assert!(provider.is_available().await);
        assert_eq!(
            provider.runner.seen.lock().unwrap()[0].program,
            "/opt/claude"
        );
        let absent = CliProvider::new(CliKind::Codex, FakeRunner::with(Err("no".into())));
        assert!(!absent.is_available().await);
    }
}
