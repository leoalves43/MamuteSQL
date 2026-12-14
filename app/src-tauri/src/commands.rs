//! Thin Tauri adapters; errors cross the IPC boundary as plain strings the UI can show.
use crate::service::{
    export_first_result, parameter_names, prepare_sql, ConnectionService, ExportSummary,
    ProbeRequest, ProbeResult, QueryOutcome, MAX_ROWS,
};
use crate::sessions::SessionRegistry;
use mamute_core::connection::ServerEntry;
use mamute_core::driver::TableColumns;
use mamute_core::params::ParamValue;
use mamute_core::safety::{find_risks, Finding};
use mamute_export::Format;
use mamute_pg::PgSession;
use std::collections::HashMap;
use std::time::Instant;
use tauri::State;

type Sessions<'a> = State<'a, SessionRegistry<PgSession>>;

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

/// Opens a dedicated connection for a query tab on one of the server's databases.
#[tauri::command]
pub async fn open_session(
    service: State<'_, ConnectionService>,
    sessions: Sessions<'_>,
    server_id: String,
    database: String,
) -> Result<String, String> {
    let params = service.params_for_server(&server_id, &database)?;
    let session = PgSession::connect(&params)
        .await
        .map_err(|error| error.to_string())?;
    if service.is_read_only(&server_id) {
        session
            .set_read_only()
            .await
            .map_err(|error| error.to_string())?;
    }
    Ok(sessions.insert(session))
}

#[tauri::command]
pub fn close_session(sessions: Sessions<'_>, session_id: String) {
    sessions.remove(&session_id);
}

#[tauri::command]
pub fn query_params(sql: String, prefix: String) -> Result<Vec<String>, String> {
    parameter_names(&sql, &prefix)
}

#[tauri::command]
pub async fn run_query(
    sessions: Sessions<'_>,
    session_id: String,
    sql: String,
    prefix: String,
    values: HashMap<String, ParamValue>,
) -> Result<QueryOutcome, String> {
    let session = sessions.get(&session_id)?;
    let ready_sql = prepare_sql(&sql, &prefix, &values)?;
    let started = Instant::now();
    let sets = session
        .run(&ready_sql)
        .await
        .map_err(|error| error.to_string())?;
    let sets = sets.into_iter().map(|set| set.capped(MAX_ROWS)).collect();
    Ok(QueryOutcome {
        sets,
        elapsed_ms: started.elapsed().as_millis() as u64,
    })
}

#[tauri::command]
pub async fn cancel_query(sessions: Sessions<'_>, session_id: String) -> Result<(), String> {
    sessions
        .get(&session_id)?
        .cancel()
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn list_schemas(
    sessions: Sessions<'_>,
    session_id: String,
) -> Result<Vec<String>, String> {
    sessions
        .get(&session_id)?
        .list_schemas()
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn get_search_path(
    sessions: Sessions<'_>,
    session_id: String,
) -> Result<Vec<String>, String> {
    sessions
        .get(&session_id)?
        .search_path()
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn set_search_path(
    sessions: Sessions<'_>,
    session_id: String,
    schemas: Vec<String>,
) -> Result<(), String> {
    sessions
        .get(&session_id)?
        .set_search_path(&schemas)
        .await
        .map_err(|error| error.to_string())
}

/// Tables and columns of the given schemas, for the editor's autocomplete.
#[tauri::command]
pub async fn list_columns(
    sessions: Sessions<'_>,
    session_id: String,
    schemas: Vec<String>,
) -> Result<Vec<TableColumns>, String> {
    sessions
        .get(&session_id)?
        .list_columns(&schemas)
        .await
        .map_err(|error| error.to_string())
}

/// Statements in `sql` that deserve a confirmation (DELETE/UPDATE without WHERE, DROP, TRUNCATE).
#[tauri::command]
pub fn check_sql(sql: String) -> Vec<Finding> {
    find_risks(&sql)
}

/// Re-runs `sql` and writes *all* its rows (no grid cap) to `path`. The UI offers it only for
/// the statement that produced the visible result.
#[tauri::command]
pub async fn export_query(
    sessions: Sessions<'_>,
    session_id: String,
    sql: String,
    prefix: String,
    values: HashMap<String, ParamValue>,
    format: Format,
    path: String,
) -> Result<ExportSummary, String> {
    let session = sessions.get(&session_id)?;
    let ready_sql = prepare_sql(&sql, &prefix, &values)?;
    let sets = session
        .run(&ready_sql)
        .await
        .map_err(|error| error.to_string())?;
    tauri::async_runtime::spawn_blocking(move || export_first_result(&sets, &format, &path))
        .await
        .map_err(|error| error.to_string())?
}
