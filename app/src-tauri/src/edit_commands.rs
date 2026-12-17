//! Tauri adapters for editing result cells (spec 005).
use crate::live::{self, LiveSession};
use crate::service::{prepare_sql, ConnectionService};
use crate::sessions::SessionRegistry;
use mamutesql_core::params::ParamValue;
use mamutesql_core::row_edit::{update_statement, RowEdit};
use mamutesql_pg::EditInfo;
use serde::Deserialize;
use std::collections::HashMap;
use tauri::State;

/// Rows edited in one result, all from the same table.
#[derive(Debug, Deserialize)]
pub struct TableEdits {
    schema: String,
    table: String,
    indexed_key: bool,
    rows: Vec<RowEdit>,
}

impl TableEdits {
    fn statements(&self) -> Result<Vec<String>, String> {
        self.rows
            .iter()
            .map(|row| update_statement(&self.schema, &self.table, row, self.indexed_key))
            .collect()
    }
}

fn read_only_refusal(service: &ConnectionService, server_id: &str) -> Option<String> {
    service
        .is_read_only(server_id)
        .then(|| "the connection is read-only".to_string())
}

/// Whether the result of `sql` can be edited. Uses the tab's session: its search_path applies.
#[tauri::command]
pub async fn edit_info(
    service: State<'_, ConnectionService>,
    sessions: State<'_, SessionRegistry<LiveSession>>,
    server_id: String,
    session_id: String,
    sql: String,
    prefix: String,
    values: HashMap<String, ParamValue>,
) -> Result<EditInfo, String> {
    if let Some(refusal) = read_only_refusal(&service, &server_id) {
        return Ok(EditInfo {
            refusal: Some(refusal),
            ..EditInfo::default()
        });
    }
    let ready_sql = prepare_sql(&sql, &prefix, &values)?;
    sessions
        .get(&session_id)?
        .edit_info(&ready_sql)
        .await
        .map_err(|error| error.to_string())
}

/// The UPDATEs that saving would run, for the user to read first.
#[tauri::command]
pub fn preview_edits(edits: TableEdits) -> Result<Vec<String>, String> {
    edits.statements()
}

/// Saves on a session of its own, so a transaction open in the tab is never committed by this.
#[tauri::command]
pub async fn save_edits(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
    edits: TableEdits,
) -> Result<(), String> {
    if let Some(refusal) = read_only_refusal(&service, &server_id) {
        return Err(format!("cannot save to server {server_id:?}: {refusal}"));
    }
    let statements = edits.statements()?;
    let params = service.params_for_server(&server_id, &database)?;
    let session = live::connect(params, service.ssh_for_server(&server_id)).await?;
    session
        .apply_edits(&statements)
        .await
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamutesql_core::connection::ServerEntry;
    use mamutesql_core::secrets::InMemorySecretStore;
    use std::sync::Arc;

    #[test]
    fn a_read_only_server_is_refused_and_edits_become_updates() {
        let folder = tempfile::tempdir().unwrap();
        let secrets = Arc::new(InMemorySecretStore::default());
        let service = ConnectionService::open(folder.path().join("c.toml"), secrets).unwrap();
        let mut entry = ServerEntry::new("ro", "10.0.0.1", 5432, "leo").unwrap();
        entry.read_only = true;
        service.save(entry, None).unwrap();
        assert!(read_only_refusal(&service, "ro").is_some());
        assert!(read_only_refusal(&service, "rw").is_none());

        let edits: TableEdits = serde_json::from_value(serde_json::json!({
            "schema": "s", "table": "t", "indexed_key": true,
            "rows": [{"key": [{"column": "id", "value": "1"}],
                      "changes": [{"column": "a", "old": null, "new": "x"}]}]
        }))
        .unwrap();
        let statements = edits.statements().unwrap();
        assert!(statements[0].starts_with("update \"s\".\"t\" set \"a\" = 'x'"));
    }
}
