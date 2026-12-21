//! Running an external program: a trait (so tests use a named fake) and the tokio implementation.
use crate::search_path::extended_path;
use crate::BoxFuture;
use std::ffi::OsString;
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
    /// PATH given to the child (also used to find the program); see `extended_path`.
    pub search_path: OsString,
}

impl Default for TokioRunner {
    fn default() -> Self {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from);
        Self {
            timeout: Duration::from_secs(180),
            search_path: extended_path(home.as_deref(), std::env::var_os("PATH").as_deref()),
        }
    }
}

impl CommandRunner for TokioRunner {
    fn run<'a>(&'a self, spec: &'a CommandSpec) -> BoxFuture<'a, Result<CommandOutput, String>> {
        Box::pin(async move {
            let work = run_process(spec, &self.search_path);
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

async fn run_process(spec: &CommandSpec, path: &OsString) -> Result<CommandOutput, String> {
    let mut child = Command::new(&spec.program)
        .env("PATH", path)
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

    /// The same checks run through `sh` or `cmd`, whichever the system has.
    fn shell(unix: &str, windows: &str, stdin: &str) -> CommandSpec {
        let (program, flag, script) = if cfg!(windows) {
            ("cmd", "/C", windows)
        } else {
            ("sh", "-c", unix)
        };
        CommandSpec {
            program: program.into(),
            args: vec![flag.into(), script.into()],
            stdin: stdin.into(),
        }
    }

    #[tokio::test]
    async fn stdin_reaches_the_program_and_stdout_comes_back() {
        let output = TokioRunner::default()
            .run(&shell("cat", "findstr .*", "hello"))
            .await
            .unwrap();
        assert_eq!((output.stdout.trim_end(), output.success), ("hello", true));
    }

    #[tokio::test]
    async fn failures_carry_stderr_and_a_missing_program_is_explained() {
        let failed = TokioRunner::default()
            .run(&shell(
                "echo boom >&2; exit 3",
                "echo boom 1>&2& exit 3",
                "",
            ))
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
            ..TokioRunner::default()
        };
        let error = runner
            .run(&shell("sleep 5", "ping -n 6 127.0.0.1", ""))
            .await
            .unwrap_err();
        assert!(error.contains("did not answer"));
    }

    #[tokio::test]
    async fn runs_outside_the_project_directory() {
        let output = TokioRunner::default()
            .run(&shell("pwd", "cd", ""))
            .await
            .unwrap();
        assert_eq!(
            output.stdout.trim(),
            std::env::temp_dir()
                .to_string_lossy()
                .trim_end_matches(['/', '\\'])
        );
    }

    /// Regression: a CLI that lives only in a user dir (like ~/.local/bin/claude) must be found even
    /// when the inherited PATH lacks it, which is the case for apps started from the desktop menu.
    // Unix only: it relies on the executable bit and a shebang line.
    #[cfg(unix)]
    #[tokio::test]
    async fn finds_a_program_that_is_only_in_the_extended_path() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("mamutesql-bin-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tool = dir.join("only-here-cli");
        std::fs::write(&tool, "#!/bin/sh\necho found\n").unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        let spec = CommandSpec {
            program: "only-here-cli".into(),
            args: vec![],
            stdin: String::new(),
        };
        assert!(
            TokioRunner::default().run(&spec).await.is_err(),
            "must be absent from the default PATH"
        );
        let search_path =
            std::env::join_paths([dir.clone(), "/usr/bin".into(), "/bin".into()]).unwrap();
        let runner = TokioRunner {
            search_path,
            ..TokioRunner::default()
        };
        assert_eq!(runner.run(&spec).await.unwrap().stdout.trim(), "found");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
