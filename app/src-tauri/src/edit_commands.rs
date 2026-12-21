//! Tauri adapters for changing rows from the result grid (specs 005, 007).
use crate::live::{self, LiveSession};
use crate::service::{prepare_sql, ConnectionService};
use crate::sessions::SessionRegistry;
use mamutesql_core::params::ParamValue;
use mamutesql_core::row_edit::{
    delete_statement, insert_statement, update_statement, ColumnValue, RowDelete, RowEdit,
};
use mamutesql_pg::{EditInfo, RowStatement};
use serde::Deserialize;
use std::collections::HashMap;
use tauri::State;

/// Rows changed in one result, all from the same table.
#[derive(Debug, Deserialize)]
pub struct TableEdits {
    schema: String,
    table: String,
    indexed_key: bool,
    rows: Vec<RowEdit>,
    #[serde(default)]
    inserts: Vec<Vec<ColumnValue>>,
    #[serde(default)]
    deletes: Vec<RowDelete>,
}

impl TableEdits {
    /// Deletes first, so a unique value they free can be reused; inserts last.
    fn statements(&self) -> Result<Vec<RowStatement>, String> {
        let (schema, table) = (&self.schema, &self.table);
        let deletes = self.deletes.iter().map(|row| {
            Ok(RowStatement {
                row: format!("deleted row {}", describe(&row.key)),
                sql: delete_statement(schema, table, row, self.indexed_key)?,
            })
        });
        let updates = self.rows.iter().map(|row| {
            Ok(RowStatement {
                row: format!("edited row {}", describe(&row.key)),
                sql: update_statement(schema, table, row, self.indexed_key)?,
            })
        });
        let inserts = self.inserts.iter().enumerate().map(|(index, values)| {
            Ok(RowStatement {
                row: format!("new row {}", index + 1),
                sql: insert_statement(schema, table, values),
            })
        });
        deletes.chain(updates).chain(inserts).collect()
    }
}

/// `(id = 7, code = NULL)`
fn describe(key: &[ColumnValue]) -> String {
    let parts: Vec<String> = key
        .iter()
        .map(|k| format!("{} = {}", k.column, k.value.as_deref().unwrap_or("NULL")))
        .collect();
    format!("({})", parts.join(", "))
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

/// The statements that saving would run, for the user to read first.
#[tauri::command]
pub fn preview_edits(edits: TableEdits) -> Result<Vec<String>, String> {
    Ok(edits.statements()?.into_iter().map(|s| s.sql).collect())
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
    fn a_read_only_server_is_refused_and_changes_become_ordered_statements() {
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
                      "changes": [{"column": "a", "old": null, "new": "x"}]}],
            "inserts": [[{"column": "a", "value": "y"}]],
            "deletes": [{"key": [{"column": "id", "value": "2"}], "olds": []}]
        }))
        .unwrap();
        let statements = edits.statements().unwrap();
        let verbs: Vec<&str> = statements.iter().map(|s| &s.sql[..6]).collect();
        assert_eq!(verbs, ["delete", "update", "insert"]);
        assert_eq!(statements[0].row, "deleted row (id = 2)");
        assert_eq!(statements[2].row, "new row 1");
    }
}
