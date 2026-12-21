//! Backup (AC78, AC83): written beside the target and renamed only when complete.

use crate::process::{command, io_error, start, Progress, RunError};
use crate::{dump_args, ClientTools, Connection, DumpRequest, Tool};
use std::future::Future;
use std::path::{Path, PathBuf};

fn partial_path(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(".partial");
    name.into()
}

impl ClientTools {
    /// Backs up `connection.database` into `request.file`. A failed or cancelled run leaves
    /// no file behind, and an older file of the same name stays as it was.
    pub async fn dump(
        &self,
        connection: &Connection,
        request: &DumpRequest,
        progress: &Progress,
        cancel: impl Future<Output = ()>,
    ) -> Result<(), RunError> {
        self.check_dump(connection).await?;
        let partial = DumpRequest {
            file: partial_path(&request.file),
            ..request.clone()
        };
        let result = tokio::select! {
            result = self.run_dump(connection, &partial, progress) => result,
            () = cancel => Err(RunError::Cancelled),
        };
        if result.is_err() {
            // Nothing to remove when pg_dump never created it.
            let _ = tokio::fs::remove_file(&partial.file).await;
            return result;
        }
        let renamed = tokio::fs::rename(&partial.file, &request.file).await;
        renamed.map_err(io_error(&request.file))
    }

    // Dropping this future (cancel) kills pg_dump: the command is kill_on_drop.
    async fn run_dump(
        &self,
        connection: &Connection,
        request: &DumpRequest,
        progress: &Progress,
    ) -> Result<(), RunError> {
        let run = command(&self.dir, Tool::Dump, &dump_args(request), Some(connection));
        start(&self.dir, Tool::Dump, run, progress)?
            .finish()
            .await?;
        Ok(())
    }
}
