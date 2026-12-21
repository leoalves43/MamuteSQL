//! Tauri adapters for duplicating, renaming and dropping schema objects (spec 009).
use crate::live::{self, LiveSession};
use crate::service::ConnectionService;
use crate::sessions::SessionRegistry;
use mamutesql_core::ddl::Script;
use mamutesql_core::driver::ObjectKind;
use mamutesql_core::trigger_sql::{trigger_change_sql, TriggerChange, TriggerInfo};
use mamutesql_pg::{ObjectChange, ObjectRequest};
use tauri::State;

type Sessions<'a> = State<'a, SessionRegistry<LiveSession>>;

#[tauri::command]
pub async fn object_signatures(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    name: String,
    kind: ObjectKind,
) -> Result<Vec<String>, String> {
    sessions
        .get(&session_id)?
        .routine_signatures(&schema, &name, kind)
        .await
        .map_err(|error| error.to_string())
}

/// The statements confirming would run.
#[tauri::command]
pub async fn object_change_script(
    sessions: Sessions<'_>,
    session_id: String,
    request: ObjectRequest,
) -> Result<Script, String> {
    sessions
        .get(&session_id)?
        .change_script(&request)
        .await
        .map_err(|error| error.to_string())
}

/// Objects a drop would take with it, or `None`. Uses a session of its own: it opens a transaction.
#[tauri::command]
pub async fn drop_dependents(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
    request: ObjectRequest,
) -> Result<Option<String>, String> {
    refuse_read_only(&service, &server_id)?;
    let params = service.params_for_server(&server_id, &database)?;
    let session = live::connect(params, service.ssh_for_server(&server_id)).await?;
    session
        .drop_dependents(&request)
        .await
        .map_err(|error| error.to_string())
}

fn refuse_read_only(service: &ConnectionService, server_id: &str) -> Result<(), String> {
    if service.is_read_only(server_id) {
        return Err(format!(
            "cannot change objects on server {server_id:?}: the connection is read-only"
        ));
    }
    Ok(())
}

/// Builds the script again and runs it in one transaction: the UI never sends SQL to run here.
#[tauri::command]
pub async fn apply_object_change(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
    request: ObjectRequest,
) -> Result<(), String> {
    refuse_read_only(&service, &server_id)?;
    let params = service.params_for_server(&server_id, &database)?;
    let session = live::connect(params, service.ssh_for_server(&server_id)).await?;
    let script = session
        .change_script(&request)
        .await
        .map_err(|error| error.to_string())?;
    let drops = matches!(request.change, ObjectChange::Drop { .. });
    session.apply_script(&script.sql).await.map_err(|error| {
        let hint = if drops {
            " Nothing was dropped."
        } else {
            " Nothing was changed."
        };
        format!("{error}{hint}")
    })
}

#[tauri::command]
pub async fn table_triggers(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    name: String,
) -> Result<Vec<TriggerInfo>, String> {
    sessions
        .get(&session_id)?
        .table_triggers(&schema, &name)
        .await
        .map_err(|error| error.to_string())
}

/// The statements confirming would run.
#[tauri::command]
pub fn trigger_change_script(
    schema: String,
    table: String,
    change: TriggerChange,
) -> Result<String, String> {
    trigger_change_sql(&schema, &table, &change)
}

#[tauri::command]
pub async fn apply_trigger_change(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
    schema: String,
    table: String,
    change: TriggerChange,
) -> Result<(), String> {
    refuse_read_only(&service, &server_id)?;
    let sql = trigger_change_sql(&schema, &table, &change)?;
    let params = service.params_for_server(&server_id, &database)?;
    let session = live::connect(params, service.ssh_for_server(&server_id)).await?;
    session
        .apply_script(&sql)
        .await
        .map_err(|error| format!("{error} Nothing was changed."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamutesql_core::connection::ServerEntry;
    use mamutesql_core::secrets::InMemorySecretStore;
    use std::sync::Arc;

    #[test]
    fn a_read_only_server_cannot_change_objects() {
        let folder = tempfile::tempdir().unwrap();
        let secrets = Arc::new(InMemorySecretStore::default());
        let service = ConnectionService::open(folder.path().join("c.toml"), secrets).unwrap();
        let mut entry = ServerEntry::new("ro", "10.0.0.1", 5432, "leo").unwrap();
        entry.read_only = true;
        service.save(entry, None).unwrap();
        assert!(refuse_read_only(&service, "ro").unwrap_err().contains("ro"));
        assert!(refuse_read_only(&service, "rw").is_ok());
    }
}
