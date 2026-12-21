//! Commands of the table window (spec 006).
use crate::commands::Sessions;
use mamutesql_core::result_filter::ResultFilter;
use mamutesql_core::table_data::{table_data, TableData};
use mamutesql_pg::TableField;

#[tauri::command]
pub async fn table_fields(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    table: String,
) -> Result<Vec<TableField>, String> {
    sessions
        .get(&session_id)?
        .table_fields(&schema, &table)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn table_comment(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    table: String,
) -> Result<Option<String>, String> {
    sessions
        .get(&session_id)?
        .table_comment(&schema, &table)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn table_data_sql(
    schema: String,
    table: String,
    key: Vec<String>,
    filter: ResultFilter,
) -> Result<TableData, String> {
    table_data(&schema, &table, &key, &filter).map_err(|error| error.to_string())
}
