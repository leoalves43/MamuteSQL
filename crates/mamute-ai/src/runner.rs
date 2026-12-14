//! Running an external program: a trait (so tests use a named fake) and the tokio implementation.
use crate::BoxFuture;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
    /// Sent on stdin, so long prompts never hit the argument-length limit or show up in `ps`.
    pub stdin: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
}

pub trait CommandRunner: Send + Sync {
    fn run<'a>(&'a self, spec: &'a CommandSpec) -> BoxFuture<'a, Result<CommandOutput, String>>;
}

/// Runs in the system temp dir so an agent CLI never sees the user's project files.
pub struct TokioRunner {
    pub timeout: Duration,
}

impl Default for TokioRunner {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(180),
        }
    }
}

impl CommandRunner for TokioRunner {
    fn run<'a>(&'a self, spec: &'a CommandSpec) -> BoxFuture<'a, Result<CommandOutput, String>> {
        Box::pin(async move {
            let work = run_process(spec);
            match tokio::time::timeout(self.timeout, work).await {
                Ok(result) => result,
                Err(_) => Err(format!(
                    "{} did not answer within {} s",
                    spec.program,
                    self.timeout.as_secs()
                )),
            }
        })
    }
}

async fn run_process(spec: &CommandSpec) -> Result<CommandOutput, String> {
    let mut child = Command::new(&spec.program)
        .args(&spec.args)
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| {
            format!(
                "cannot start {:?}: {error}; is it installed and on PATH?",
                spec.program
            )
        })?;
    let mut stdin = child.stdin.take().ok_or("child has no stdin")?;
    let input = spec.stdin.clone();
    // Written from a task: a child that answers before reading everything must not deadlock us.
    tokio::spawn(async move {
        let _ = stdin.write_all(input.as_bytes()).await;
    });
    let output = child
        .wait_with_output()
        .await
        .map_err(|error| format!("{} failed: {error}", spec.program))?;
    Ok(CommandOutput {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        success: output.status.success(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(script: &str, stdin: &str) -> CommandSpec {
        CommandSpec {
            program: "sh".into(),
            args: vec!["-c".into(), script.into()],
            stdin: stdin.into(),
        }
    }

    #[tokio::test]
    async fn stdin_reaches_the_program_and_stdout_comes_back() {
        let output = TokioRunner::default()
            .run(&shell("cat", "hello"))
            .await
            .unwrap();
        assert_eq!((output.stdout.as_str(), output.success), ("hello", true));
    }

    #[tokio::test]
    async fn failures_carry_stderr_and_a_missing_program_is_explained() {
        let failed = TokioRunner::default()
            .run(&shell("echo boom >&2; exit 3", ""))
            .await
            .unwrap();
        assert!(!failed.success && failed.stderr.contains("boom"));
        let spec = CommandSpec {
            program: "definitely-not-installed-xyz".into(),
            args: vec![],
            stdin: String::new(),
        };
        let error = TokioRunner::default().run(&spec).await.unwrap_err();
        assert!(error.contains("definitely-not-installed-xyz") && error.contains("PATH"));
    }

    #[tokio::test]
    async fn a_hung_program_is_stopped_at_the_timeout() {
        let runner = TokioRunner {
            timeout: Duration::from_millis(100),
        };
        let error = runner.run(&shell("sleep 5", "")).await.unwrap_err();
        assert!(error.contains("did not answer"));
    }

    #[tokio::test]
    async fn runs_outside_the_project_directory() {
        let output = TokioRunner::default().run(&shell("pwd", "")).await.unwrap();
        assert_eq!(
            output.stdout.trim(),
            std::env::temp_dir().to_string_lossy().trim_end_matches('/')
        );
    }
}
