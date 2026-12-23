//! Spec 021: server settings and pg_hba.conf. Each action opens its own short session, so nothing
//! else travels through a connection that is changing the server's configuration.
use crate::live::{self, LiveSession};
use crate::service::ConnectionService;
use mamutesql_core::server_config::setting_statement;
use mamutesql_pg::{HbaFile, ServerSetting};
use tauri::State;

type Service<'a> = State<'a, ConnectionService>;

async fn open(
    service: &ConnectionService,
    server_id: &str,
    database: &str,
) -> Result<LiveSession, String> {
    let params = service.params_for_server(server_id, database)?;
    live::connect(params, service.ssh_for_server(server_id)).await
}

fn writable(service: &ConnectionService, server_id: &str) -> Result<(), String> {
    if !service.is_read_only(server_id) {
        return Ok(());
    }
    Err(format!(
        "server {server_id:?} is registered read-only; expected a writable connection"
    ))
}

#[tauri::command]
pub async fn server_settings(
    service: Service<'_>,
    server_id: String,
    database: String,
) -> Result<Vec<ServerSetting>, String> {
    let session = open(&service, &server_id, &database).await?;
    session
        .list_settings()
        .await
        .map_err(|error| error.to_string())
}

/// The statement a change would run; nothing is executed.
#[tauri::command]
pub fn setting_script(name: String, value: Option<String>) -> Result<String, String> {
    let statement = setting_statement(&name, value.as_deref())?;
    Ok(format!("{statement};\nSELECT pg_reload_conf();\n"))
}

#[tauri::command]
pub async fn apply_setting(
    service: Service<'_>,
    server_id: String,
    database: String,
    name: String,
    value: Option<String>,
) -> Result<(), String> {
    writable(&service, &server_id)?;
    let session = open(&service, &server_id, &database).await?;
    session
        .apply_setting(&name, value.as_deref())
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn hba_file(
    service: Service<'_>,
    server_id: String,
    database: String,
) -> Result<HbaFile, String> {
    let session = open(&service, &server_id, &database).await?;
    session.hba_file().await.map_err(|error| error.to_string())
}

/// Saves pg_hba.conf and proves a new connection still works; returns the backup's path.
#[tauri::command]
pub async fn save_hba(
    service: Service<'_>,
    server_id: String,
    database: String,
    original: String,
    updated: String,
) -> Result<String, String> {
    writable(&service, &server_id)?;
    let session = open(&service, &server_id, &database).await?;
    let probe = || async { open(&service, &server_id, &database).await.map(|_| ()) };
    session
        .save_hba(&original, &updated, probe)
        .await
        .map_err(|error| error.to_string())
}
