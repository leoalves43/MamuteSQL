//! Restore (AC79, AC82): `.dump` goes `pg_restore -> filter -> psql`, `.sql` goes
//! `file -> filter -> psql`. psql commits when its input ends, so on any problem it is
//! killed *before* its input is closed.

use crate::process::{command, io_error, start, Progress, RunError, Running};
use crate::{psql_args, script_args, ClientTools, Connection, HeaderFilter, RestoreOptions, Tool};
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::ChildStdin;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RestoreRequest {
    pub file: PathBuf,
    pub options: RestoreOptions,
    /// Create `connection.database` first.
    pub create_database: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RestoreReport {
    /// Errors passed over; always 0 for an all-or-nothing restore.
    pub errors: usize,
}

type Source = Box<dyn AsyncBufRead + Unpin + Send>;

/// A `.dump` starts with these bytes; anything else is read as SQL.
async fn is_custom_dump(file: &Path) -> Result<bool, RunError> {
    let mut start = Vec::new();
    let open = tokio::fs::File::open(file).await.map_err(io_error(file))?;
    let read = open.take(5).read_to_end(&mut start).await;
    read.map_err(io_error(file))?;
    Ok(start == b"PGDMP")
}

/// Copies the script into psql. `Ok(false)` means psql stopped reading: its status says why.
async fn feed(
    source: &mut Source,
    stdin: &mut ChildStdin,
    mut filter: HeaderFilter,
    file: &Path,
) -> Result<bool, RunError> {
    let mut line = Vec::new();
    while source
        .read_until(b'\n', &mut line)
        .await
        .map_err(io_error(file))?
        > 0
    {
        if filter.keep(&line) && stdin.write_all(&line).await.is_err() {
            return Ok(false);
        }
        line.clear();
    }
    Ok(stdin.flush().await.is_ok())
}

/// The whole script, and pg_restore's success when it is the one producing it.
async fn feed_all(
    source: &mut Source,
    producer: &mut Option<Running>,
    stdin: &mut ChildStdin,
    filter: HeaderFilter,
    file: &Path,
) -> Result<(), RunError> {
    let complete = feed(source, stdin, filter, file).await?;
    match producer {
        Some(running) if complete => running.finish().await.map(|_| ()),
        _ => Ok(()),
    }
}

impl ClientTools {
    /// Runs `request.file` against `connection.database`.
    pub async fn restore(
        &self,
        connection: &Connection,
        request: &RestoreRequest,
        progress: &Progress,
        cancel: impl Future<Output = ()>,
    ) -> Result<RestoreReport, RunError> {
        let custom = is_custom_dump(&request.file).await?;
        self.dir.check()?;
        if request.create_database {
            self.create_database(connection).await?;
        }
        let result = self
            .run_restore(connection, request, custom, progress, cancel)
            .await;
        // A database created for an all-or-nothing restore goes away with it.
        if result.is_err() && request.create_database && request.options.all_or_nothing {
            let dropped = self.drop_database(connection).await;
            if let Err(error) = dropped {
                progress(&error.to_string());
            }
        }
        result
    }

    async fn run_restore(
        &self,
        connection: &Connection,
        request: &RestoreRequest,
        custom: bool,
        progress: &Progress,
        cancel: impl Future<Output = ()>,
    ) -> Result<RestoreReport, RunError> {
        let filter = HeaderFilter::new(self.server_version(connection).await?);
        let (mut source, mut producer) = self.open_source(request, custom, progress).await?;
        let mut run = command(
            &self.dir,
            Tool::Psql,
            &psql_args(request.options),
            Some(connection),
        );
        run.stdin(Stdio::piped());
        let mut psql = start(&self.dir, Tool::Psql, run, progress)?;
        let mut stdin = psql.child.stdin.take().expect("stdin was just piped");
        tokio::pin!(cancel);
        let fed = tokio::select! {
            fed = feed_all(&mut source, &mut producer, &mut stdin, filter, &request.file) => fed,
            () = &mut cancel => Err(RunError::Cancelled),
        };
        if let Err(error) = fed {
            psql.kill().await;
            return Err(error);
        }
        drop(stdin);
        let finished = tokio::select! {
            finished = psql.finish() => Some(finished),
            () = &mut cancel => None,
        };
        match finished {
            Some(messages) => messages.map(|m| RestoreReport { errors: m.errors }),
            None => {
                psql.kill().await;
                Err(RunError::Cancelled)
            }
        }
    }

    async fn open_source(
        &self,
        request: &RestoreRequest,
        custom: bool,
        progress: &Progress,
    ) -> Result<(Source, Option<Running>), RunError> {
        if !custom {
            let file = tokio::fs::File::open(&request.file).await;
            let file = file.map_err(io_error(&request.file))?;
            return Ok((Box::new(BufReader::new(file)), None));
        }
        let args = script_args(&request.file, request.options);
        let mut run = command(&self.dir, Tool::Restore, &args, None);
        run.stdout(Stdio::piped());
        let mut running = start(&self.dir, Tool::Restore, run, progress)?;
        let stdout = running.child.stdout.take().expect("stdout was just piped");
        Ok((Box::new(BufReader::new(stdout)), Some(running)))
    }

    // CREATE/DROP DATABASE need a connection to some other database.
    async fn maintenance(&self, connection: &Connection, sql: String) -> Result<(), RunError> {
        let other = Connection {
            database: "postgres".into(),
            ..connection.clone()
        };
        self.query(&other, &sql).await.map(|_| ())
    }

    async fn create_database(&self, connection: &Connection) -> Result<(), RunError> {
        let name = quoted(&connection.database);
        self.maintenance(
            connection,
            format!("CREATE DATABASE {name} TEMPLATE template0"),
        )
        .await
    }

    async fn drop_database(&self, connection: &Connection) -> Result<(), RunError> {
        let name = quoted(&connection.database);
        self.maintenance(connection, format!("DROP DATABASE {name}"))
            .await
    }
}

fn quoted(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}
