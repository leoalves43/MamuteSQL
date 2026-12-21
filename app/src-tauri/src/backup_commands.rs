//! Tauri adapters for backup and restore (spec 010): resolve the tools folder and the
//! connection, forward the programs' output to the UI, and allow cancelling.
use crate::service::ConnectionService;
use mamutesql_backup::{
    ClientTools, Connection, DumpRequest, Progress, RestoreReport, RestoreRequest, Tool, ToolDir,
};
use mamutesql_tunnel::Tunnel;
use serde::Serialize;
use std::collections::HashMap;
use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use tokio::sync::oneshot;

/// Running backups and restores, by the id the UI chose.
#[derive(Default)]
pub struct Jobs(Mutex<HashMap<String, oneshot::Sender<()>>>);

impl Jobs {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, oneshot::Sender<()>>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Registers `id` and returns the future that completes when it is cancelled.
    fn register(&self, id: &str) -> impl Future<Output = ()> {
        let (sender, receiver) = oneshot::channel();
        self.lock().insert(id.to_string(), sender);
        async move {
            // A dropped sender counts as cancel; it is only dropped by cancel or finish.
            let _ = receiver.await;
        }
    }

    fn cancel(&self, id: &str) {
        if let Some(sender) = self.lock().remove(id) {
            let _ = sender.send(());
        }
    }

    fn finish(&self, id: &str) {
        self.lock().remove(id);
    }
}

#[derive(Debug, Serialize)]
pub struct ToolsStatus {
    /// The folder in use: the bundled one unless the user picked another.
    folder: String,
    /// `server_version_num` of pg_dump; `None` with `problem` set.
    version: Option<u32>,
    problem: Option<String>,
}

fn tools_folder(app: &AppHandle, chosen: Option<String>) -> Result<PathBuf, String> {
    match chosen.filter(|folder| !folder.trim().is_empty()) {
        Some(folder) => Ok(folder.into()),
        None => app
            .path()
            .resource_dir()
            .map(|dir| dir.join("pgtools"))
            .map_err(|error| format!("cannot locate the application folder: {error}")),
    }
}

fn tools(app: &AppHandle, chosen: Option<String>) -> Result<ClientTools, String> {
    Ok(ClientTools::new(ToolDir::new(tools_folder(app, chosen)?)))
}

#[tauri::command]
pub async fn backup_tools(app: AppHandle, folder: Option<String>) -> Result<ToolsStatus, String> {
    let folder = tools_folder(&app, folder)?;
    let version = ClientTools::new(ToolDir::new(folder.clone()))
        .version(Tool::Dump)
        .await;
    Ok(ToolsStatus {
        folder: folder.display().to_string(),
        problem: version.as_ref().err().map(ToString::to_string),
        version: version.ok(),
    })
}

/// The connection the programs use, through a tunnel of its own when the server needs one.
async fn connection(
    service: &ConnectionService,
    server_id: &str,
    database: &str,
) -> Result<(Connection, Option<Tunnel>), String> {
    let params = service.params_for_server(server_id, database)?;
    let mut connection = Connection {
        host: params.host,
        port: params.port,
        user: params.user,
        database: params.database,
        password: Some(params.password),
        ssl_mode: params.ssl_mode,
    };
    let Some(ssh) = service.ssh_for_server(server_id) else {
        return Ok((connection, None));
    };
    let tunnel = Tunnel::open(&ssh, &connection.host, connection.port).await?;
    connection.host = "127.0.0.1".to_string();
    connection.port = tunnel.local_port();
    Ok((connection, Some(tunnel)))
}

fn progress(output: Channel<String>) -> Progress {
    Arc::new(move |line: &str| {
        // The window may be gone; the job itself goes on.
        let _ = output.send(line.to_string());
    })
}

#[derive(Debug, serde::Deserialize)]
pub struct Target {
    job_id: String,
    server_id: String,
    database: String,
    tools_folder: Option<String>,
}

#[tauri::command]
pub async fn run_backup(
    app: AppHandle,
    service: State<'_, ConnectionService>,
    jobs: State<'_, Jobs>,
    target: Target,
    request: DumpRequest,
    output: Channel<String>,
) -> Result<(), String> {
    let tools = tools(&app, target.tools_folder)?;
    let cancel = jobs.register(&target.job_id);
    let outcome = async {
        let (connection, _tunnel) =
            connection(&service, &target.server_id, &target.database).await?;
        let done = tools
            .dump(&connection, &request, &progress(output), cancel)
            .await;
        done.map_err(|error| error.to_string())
    }
    .await;
    jobs.finish(&target.job_id);
    outcome
}

fn refuse_read_only(service: &ConnectionService, server_id: &str) -> Result<(), String> {
    if service.is_read_only(server_id) {
        return Err(format!(
            "cannot restore on server {server_id:?}: the connection is read-only"
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn run_restore(
    app: AppHandle,
    service: State<'_, ConnectionService>,
    jobs: State<'_, Jobs>,
    target: Target,
    request: RestoreRequest,
    output: Channel<String>,
) -> Result<RestoreReport, String> {
    refuse_read_only(&service, &target.server_id)?;
    let tools = tools(&app, target.tools_folder)?;
    let cancel = jobs.register(&target.job_id);
    let outcome = async {
        let (connection, _tunnel) =
            connection(&service, &target.server_id, &target.database).await?;
        let done = tools
            .restore(&connection, &request, &progress(output), cancel)
            .await;
        done.map_err(|error| error.to_string())
    }
    .await;
    jobs.finish(&target.job_id);
    outcome
}

#[tauri::command]
pub fn cancel_job(jobs: State<'_, Jobs>, job_id: String) {
    jobs.cancel(&job_id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cancel_completes_only_the_named_job() {
        let jobs = Jobs::default();
        let first = jobs.register("a");
        let second = jobs.register("b");
        jobs.cancel("a");
        jobs.cancel("unknown");
        first.await;
        assert_eq!(jobs.lock().keys().collect::<Vec<_>>(), ["b"]);
        jobs.finish("b");
        second.await;
        assert!(jobs.lock().is_empty());
    }
}
