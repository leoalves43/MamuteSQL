//! Specs 013 and 014: columns from the table window. The UI sends the change, never SQL to run.
use crate::commands::Sessions;
use crate::live;
use crate::service::ConnectionService;
use mamutesql_core::column_change::{column_script, ColumnChange};
use mamutesql_core::ddl::Script;
use mamutesql_pg::ColumnDependent;
use tauri::State;

/// The statements confirming would run.
#[tauri::command]
pub async fn column_change_script(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    table: String,
    change: ColumnChange,
) -> Result<Script, String> {
    let definition = sessions
        .get(&session_id)?
        .table_definition(&schema, &table)
        .await
        .map_err(|error| error.to_string())?;
    column_script(&definition, change)
}

/// The constraints and indexes that go with a dropped column.
#[tauri::command]
pub async fn column_dependents(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    table: String,
    column: String,
) -> Result<Vec<ColumnDependent>, String> {
    sessions
        .get(&session_id)?
        .column_dependents(&schema, &table, &column)
        .await
        .map_err(|error| error.to_string())
}

fn refuse_read_only(service: &ConnectionService, server_id: &str) -> Result<(), String> {
    if service.is_read_only(server_id) {
        return Err(format!(
            "cannot change columns on server {server_id:?}: the connection is read-only"
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn apply_column_change(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
    schema: String,
    table: String,
    change: ColumnChange,
) -> Result<(), String> {
    refuse_read_only(&service, &server_id)?;
    let params = service.params_for_server(&server_id, &database)?;
    let session = live::connect(params, service.ssh_for_server(&server_id)).await?;
    let definition = session
        .table_definition(&schema, &table)
        .await
        .map_err(|error| error.to_string())?;
    let script = column_script(&definition, change)?;
    session
        .apply_script(&script.sql)
        .await
        .map_err(|error| format!("{error} Nothing was changed."))
}
