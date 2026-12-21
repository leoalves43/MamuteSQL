//! Spec 013: a new column from the table window. The UI sends the column, never SQL to run.
use crate::commands::Sessions;
use crate::live;
use crate::service::ConnectionService;
use mamutesql_core::add_column::add_column_script;
use mamutesql_core::ddl::{ColumnDef, Script};
use tauri::State;

/// The statements confirming would run.
#[tauri::command]
pub async fn new_column_script(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    table: String,
    column: ColumnDef,
) -> Result<Script, String> {
    let definition = sessions
        .get(&session_id)?
        .table_definition(&schema, &table)
        .await
        .map_err(|error| error.to_string())?;
    add_column_script(&definition, column)
}

fn refuse_read_only(service: &ConnectionService, server_id: &str) -> Result<(), String> {
    if service.is_read_only(server_id) {
        return Err(format!(
            "cannot add a column on server {server_id:?}: the connection is read-only"
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn add_column(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
    schema: String,
    table: String,
    column: ColumnDef,
) -> Result<(), String> {
    refuse_read_only(&service, &server_id)?;
    let params = service.params_for_server(&server_id, &database)?;
    let session = live::connect(params, service.ssh_for_server(&server_id)).await?;
    let definition = session
        .table_definition(&schema, &table)
        .await
        .map_err(|error| error.to_string())?;
    let script = add_column_script(&definition, column)?;
    session
        .apply_script(&script.sql)
        .await
        .map_err(|error| format!("{error} Nothing was changed."))
}
