//! Thin Tauri adapters; errors cross the IPC boundary as plain strings the UI can show.
use crate::service::{ConnectionService, ProbeRequest, ProbeResult};
use mamute_core::connection::ServerEntry;
use mamute_pg::PgSession;
use tauri::State;

#[tauri::command]
pub fn list_servers(service: State<'_, ConnectionService>) -> Vec<ServerEntry> {
    service.list()
}

#[tauri::command]
pub fn save_server(
    service: State<'_, ConnectionService>,
    server: ServerEntry,
    password: Option<String>,
) -> Result<(), String> {
    service.save(server, password)
}

#[tauri::command]
pub fn delete_server(service: State<'_, ConnectionService>, id: String) -> Result<(), String> {
    service.delete(&id)
}

/// Connects with the form's values and lists the server's databases (also serves as "test connection").
#[tauri::command]
pub async fn probe_server(
    service: State<'_, ConnectionService>,
    request: ProbeRequest,
) -> Result<ProbeResult, String> {
    let params = service.params_for(&request)?;
    let session = PgSession::connect(&params)
        .await
        .map_err(|error| error.to_string())?;
    let databases = session
        .list_databases()
        .await
        .map_err(|error| error.to_string())?;
    Ok(ProbeResult {
        version: session.version().to_string(),
        databases,
    })
}
