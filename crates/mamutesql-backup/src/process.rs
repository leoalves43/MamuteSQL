//! Starting one client program and reading what it says.

use crate::{connection_env, Connection, Tool, ToolDir, ToolError};
use std::fmt;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::{Child, Command};
use tokio::task::JoinHandle;

/// Receives every line the programs write to standard error, as it happens.
pub type Progress = Arc<dyn Fn(&str) + Send + Sync>;

#[derive(Debug)]
pub enum RunError {
    Cancelled,
    /// The program ran and reported a problem; `detail` holds its last messages.
    Failed {
        tool: Tool,
        detail: String,
    },
    Io {
        path: PathBuf,
        error: std::io::Error,
    },
    Tool(ToolError),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::Cancelled => write!(f, "cancelled"),
            RunError::Failed { tool, detail } => write!(f, "{} failed:\n{detail}", tool.name()),
            RunError::Io { path, error } => write!(f, "{}: {error}", path.display()),
            RunError::Tool(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for RunError {}

impl From<ToolError> for RunError {
    fn from(error: ToolError) -> Self {
        RunError::Tool(error)
    }
}

pub(crate) fn io_error(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> RunError {
    let path = path.into();
    move |error| RunError::Io { path, error }
}

/// A command that sees only the connection given: inherited `PG*` variables are dropped, so
/// the user's `PGSERVICE` or `PGHOSTADDR` cannot redirect a restore.
pub(crate) fn command(
    tools: &ToolDir,
    tool: Tool,
    args: &[String],
    connection: Option<&Connection>,
) -> Command {
    let mut command = Command::new(tools.path(tool));
    let inherited = std::env::vars_os().map(|(name, _)| name);
    for name in inherited.filter(|name| name.to_string_lossy().starts_with("PG")) {
        command.env_remove(name);
    }
    command.envs(connection.map(connection_env).unwrap_or_default());
    command.args(args).kill_on_drop(true);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    // CREATE_NO_WINDOW: no console flashing over the app.
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    command
}

/// What a program wrote: how many error lines, and the last lines for the failure message.
#[derive(Debug, Default)]
pub(crate) struct Messages {
    pub errors: usize,
    pub tail: Vec<String>,
}

const TAIL_LINES: usize = 12;

async fn collect(stderr: impl AsyncRead + Unpin, progress: Progress) -> Messages {
    let mut reader = BufReader::new(stderr);
    let mut messages = Messages::default();
    let mut line = Vec::new();
    // Bytes, not lines(): messages may not be UTF-8 on Windows.
    while matches!(reader.read_until(b'\n', &mut line).await, Ok(read) if read > 0) {
        let text = String::from_utf8_lossy(&line).trim_end().to_string();
        line.clear();
        progress(&text);
        // The server answers in its own language.
        messages.errors += usize::from(text.contains("ERROR:") || text.contains("ERRO:"));
        messages.tail.push(text);
        if messages.tail.len() > TAIL_LINES {
            messages.tail.remove(0);
        }
    }
    messages
}

pub(crate) struct Running {
    pub tool: Tool,
    pub child: Child,
    messages: JoinHandle<Messages>,
}

pub(crate) fn start(
    tools: &ToolDir,
    tool: Tool,
    mut command: Command,
    progress: &Progress,
) -> Result<Running, RunError> {
    let mut child = command.spawn().map_err(io_error(tools.path(tool)))?;
    let stderr = child.stderr.take().expect("stderr is piped by command()");
    let messages = tokio::spawn(collect(stderr, progress.clone()));
    Ok(Running {
        tool,
        child,
        messages,
    })
}

impl Running {
    /// Waits for the exit; a non-zero status becomes the program's last messages.
    pub async fn finish(&mut self) -> Result<Messages, RunError> {
        let status = self
            .child
            .wait()
            .await
            .map_err(io_error(self.tool.name()))?;
        let messages = (&mut self.messages).await.unwrap_or_default();
        if !status.success() {
            let detail = messages.tail.join("\n");
            return Err(RunError::Failed {
                tool: self.tool,
                detail,
            });
        }
        Ok(messages)
    }

    pub async fn kill(&mut self) {
        // Already gone is fine: the goal is that it is not running.
        let _ = self.child.kill().await;
    }
}
