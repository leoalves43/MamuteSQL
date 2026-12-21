//! The programs of one folder, asked for their version and the server's.

use crate::process::{command, io_error, RunError};
use crate::{check_dump_version, parse_version, Connection, Tool, ToolDir};
use std::process::Stdio;

#[derive(Debug, Clone)]
pub struct ClientTools {
    pub(crate) dir: ToolDir,
}

impl ClientTools {
    pub fn new(dir: ToolDir) -> Self {
        Self { dir }
    }

    /// Standard output of a short command; its error messages become the failure.
    pub(crate) async fn output(
        &self,
        tool: Tool,
        args: &[String],
        connection: Option<&Connection>,
    ) -> Result<String, RunError> {
        let mut run = command(&self.dir, tool, args, connection);
        run.stdout(Stdio::piped());
        let output = run.output().await.map_err(io_error(self.dir.path(tool)))?;
        if !output.status.success() {
            let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(RunError::Failed { tool, detail });
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Version of one program, in `server_version_num` form.
    pub async fn version(&self, tool: Tool) -> Result<u32, RunError> {
        self.dir.check()?;
        let text = self.output(tool, &["--version".into()], None).await?;
        parse_version(&text).ok_or_else(|| RunError::Failed {
            tool,
            detail: format!("expected \"(PostgreSQL) <version>\", got \"{text}\""),
        })
    }

    pub(crate) async fn query(
        &self,
        connection: &Connection,
        sql: &str,
    ) -> Result<String, RunError> {
        let flags = [
            "--no-psqlrc",
            "--no-password",
            "--tuples-only",
            "--no-align",
        ];
        let mut args: Vec<String> = flags.map(String::from).to_vec();
        args.extend([
            "--set=ON_ERROR_STOP=1".into(),
            "--command".into(),
            sql.into(),
        ]);
        self.output(Tool::Psql, &args, Some(connection)).await
    }

    pub async fn server_version(&self, connection: &Connection) -> Result<u32, RunError> {
        let text = self.query(connection, "show server_version_num").await?;
        text.parse().map_err(|_| RunError::Failed {
            tool: Tool::Psql,
            detail: format!("expected a server_version_num like 90622, got \"{text}\""),
        })
    }

    /// AC84, asked before anything is written.
    pub(crate) async fn check_dump(&self, connection: &Connection) -> Result<(), RunError> {
        let tool = self.version(Tool::Dump).await?;
        let server = self.server_version(connection).await?;
        Ok(check_dump_version(tool, server)?)
    }
}
