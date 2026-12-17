//! Thin Tauri adapters; errors cross the IPC boundary as plain strings the UI can show.
use crate::ai::{schemas_in_path, AiService, AskRequest, ProviderInfo};
use crate::live::{self, LiveSession};
use crate::service::{
    export_first_result, filter_refusal, parameter_names, prepare_filtered_sql, ConnectionService,
    ExportSummary, ProbeRequest, ProbeResult, QueryOutcome, MAX_ROWS,
};
use crate::sessions::SessionRegistry;
use mamutesql_ai::AiReply;
use mamutesql_core::alter::{alter_script, TableEdit};
use mamutesql_core::connection::ServerEntry;
use mamutesql_core::ddl::{DuplicateOptions, Script, TableDef};
use mamutesql_core::driver::{
    BackendActivity, CatalogObject, DependencyDirection, DependencyNode, MetadataHit, ObjectKind,
    PreparedTransaction, PrivilegeGrant, TableColumns,
};
use mamutesql_core::maintenance::{
    maintenance_script as maintenance_script_for, prepared_script as prepared_script_for,
    MaintenanceAction,
};
use mamutesql_core::params::ParamValue;
use mamutesql_core::result_filter::ResultFilter;
use mamutesql_core::roles::{self, GrantRequest, RoleDef, RoleOperation};
use mamutesql_core::safety::{find_risks, Finding};
use mamutesql_core::script::{split_statements, StatementSpan};
use mamutesql_export::Format;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Instant;
use tauri::State;

pub(crate) type Sessions<'a> = State<'a, SessionRegistry<LiveSession>>;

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
    let session = live::connect(params, request.ssh.clone()).await?;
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
    let session = live::connect(params, service.ssh_for_server(&server_id)).await?;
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
    filter: Option<ResultFilter>,
) -> Result<QueryOutcome, String> {
    let session = sessions.get(&session_id)?;
    let ready_sql = prepare_filtered_sql(&sql, &prefix, &values, filter.as_ref())?;
    let started = Instant::now();
    let sets = session
        .run(&ready_sql)
        .await
        .map_err(|error| error.to_string())?;
    let sets = sets.into_iter().map(|set| set.capped(MAX_ROWS)).collect();
    Ok(QueryOutcome {
        sets,
        elapsed_ms: started.elapsed().as_millis() as u64,
        filter_refusal: filter_refusal(&ready_sql),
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

/// Statement boundaries (UTF-16 offsets) so the UI can run a script one statement at a time.
#[tauri::command]
pub fn split_script(sql: String) -> Vec<StatementSpan> {
    split_statements(&sql)
}

/// Statements in `sql` that deserve a confirmation (DELETE/UPDATE without WHERE, DROP, TRUNCATE).
#[tauri::command]
pub fn check_sql(sql: String) -> Vec<Finding> {
    find_risks(&sql)
}

/// Re-runs `sql` and writes *all* its rows (no grid cap) to `path`. The UI offers it only for
/// the statement that produced the visible result.
#[tauri::command]
// Each argument is a field of the IPC payload; grouping them would only change the wire shape.
#[allow(clippy::too_many_arguments)]
pub async fn export_query(
    sessions: Sessions<'_>,
    session_id: String,
    sql: String,
    prefix: String,
    values: HashMap<String, ParamValue>,
    format: Format,
    path: String,
    filter: Option<ResultFilter>,
) -> Result<ExportSummary, String> {
    let session = sessions.get(&session_id)?;
    let ready_sql = prepare_filtered_sql(&sql, &prefix, &values, filter.as_ref())?;
    let sets = session
        .run(&ready_sql)
        .await
        .map_err(|error| error.to_string())?;
    tauri::async_runtime::spawn_blocking(move || export_first_result(&sets, &format, &path))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn list_objects(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
) -> Result<Vec<CatalogObject>, String> {
    sessions
        .get(&session_id)?
        .list_objects(&schema)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn object_ddl(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    name: String,
    kind: ObjectKind,
) -> Result<Script, String> {
    sessions
        .get(&session_id)?
        .object_ddl(&schema, &name, kind)
        .await
        .map_err(|error| error.to_string())
}

/// What the "Duplicate…" dialog collects.
#[derive(Debug, Deserialize)]
pub struct DuplicateRequest {
    schema: String,
    name: String,
    target_schema: String,
    new_name: String,
    include_data: bool,
    include_foreign_keys: bool,
}

/// Builds the copy script only; the UI opens it in a tab so the user reviews it before running.
#[tauri::command]
pub async fn duplicate_script(
    sessions: Sessions<'_>,
    session_id: String,
    request: DuplicateRequest,
) -> Result<Script, String> {
    let options = DuplicateOptions {
        include_data: request.include_data,
        include_foreign_keys: request.include_foreign_keys,
    };
    sessions
        .get(&session_id)?
        .duplicate_script(
            &request.schema,
            &request.name,
            &request.target_schema,
            &request.new_name,
            options,
        )
        .await
        .map_err(|error| error.to_string())
}

/// The table's current columns, constraints and indexes, to seed the table editor.
#[tauri::command]
pub async fn table_definition(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    name: String,
) -> Result<TableDef, String> {
    sessions
        .get(&session_id)?
        .table_definition(&schema, &name)
        .await
        .map_err(|error| error.to_string())
}

/// Diffs the edit against the live definition and returns an ALTER script; never executes it.
#[tauri::command]
pub async fn alter_table_script(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    name: String,
    edit: TableEdit,
) -> Result<Script, String> {
    let before = sessions
        .get(&session_id)?
        .table_definition(&schema, &name)
        .await
        .map_err(|error| error.to_string())?;
    alter_script(&before, &edit)
}

/// Views and foreign-key tables around a relation, `depth` levels deep.
#[tauri::command]
pub async fn dependency_tree(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    name: String,
    direction: DependencyDirection,
) -> Result<Vec<DependencyNode>, String> {
    sessions
        .get(&session_id)?
        .dependency_tree(
            &schema,
            &name,
            direction,
            mamutesql_pg::MAX_DEPENDENCY_DEPTH,
        )
        .await
        .map_err(|error| error.to_string())
}

/// The maintenance statement as a script; nothing is executed.
#[tauri::command]
pub fn maintenance_script(
    action: MaintenanceAction,
    schema: String,
    name: String,
    kind: ObjectKind,
) -> Result<Script, String> {
    maintenance_script_for(&action, &schema, &name, kind)
}

#[tauri::command]
pub async fn list_roles(
    sessions: Sessions<'_>,
    session_id: String,
) -> Result<Vec<RoleDef>, String> {
    sessions
        .get(&session_id)?
        .list_roles()
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn object_privileges(
    sessions: Sessions<'_>,
    session_id: String,
    schema: String,
    name: String,
) -> Result<Vec<PrivilegeGrant>, String> {
    sessions
        .get(&session_id)?
        .object_privileges(&schema, &name)
        .await
        .map_err(|error| error.to_string())
}

/// Role changes as a script (no password inside); nothing is executed.
#[tauri::command]
pub fn role_script(operation: RoleOperation) -> Result<Script, String> {
    roles::role_script(&operation)
}

/// GRANT/REVOKE on one object as a script; nothing is executed.
#[tauri::command]
pub fn grant_script(request: GrantRequest) -> Result<Script, String> {
    roles::grant_script(&request)
}

#[tauri::command]
pub async fn list_activity(
    sessions: Sessions<'_>,
    session_id: String,
) -> Result<Vec<BackendActivity>, String> {
    sessions
        .get(&session_id)?
        .list_activity()
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn list_prepared_transactions(
    sessions: Sessions<'_>,
    session_id: String,
) -> Result<Vec<PreparedTransaction>, String> {
    sessions
        .get(&session_id)?
        .list_prepared_transactions()
        .await
        .map_err(|error| error.to_string())
}

/// Cancels the running query of `pid`, or ends its connection when `terminate`.
#[tauri::command]
pub async fn signal_backend(
    sessions: Sessions<'_>,
    session_id: String,
    pid: i32,
    terminate: bool,
) -> Result<bool, String> {
    sessions
        .get(&session_id)?
        .signal_backend(pid, terminate)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn prepared_script(gid: String, commit: bool) -> Result<Script, String> {
    prepared_script_for(&gid, commit)
}

/// Max rows returned to the UI; the search is a pointer to objects, not a report.
const SEARCH_LIMIT: i64 = 200;

/// Objects and columns of every schema whose name contains `text`.
#[tauri::command]
pub async fn search_metadata(
    sessions: Sessions<'_>,
    session_id: String,
    text: String,
) -> Result<Vec<MetadataHit>, String> {
    sessions
        .get(&session_id)?
        .search_metadata(text.trim(), SEARCH_LIMIT)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn ai_providers(ai: State<'_, AiService>) -> Result<Vec<ProviderInfo>, String> {
    Ok(ai.list().await)
}

/// Sends the request plus the schema (names only, never rows) of the tab's search_path.
#[tauri::command]
pub async fn ai_ask(
    ai: State<'_, AiService>,
    sessions: Sessions<'_>,
    session_id: String,
    request: AskRequest,
) -> Result<AiReply, String> {
    let session = sessions.get(&session_id)?;
    let (path, existing) = (
        session.search_path().await.map_err(|e| e.to_string())?,
        session.list_schemas().await.map_err(|e| e.to_string())?,
    );
    let schema = session
        .list_columns(&schemas_in_path(&path, &existing))
        .await
        .map_err(|e| e.to_string())?;
    ai.ask(request, schema).await
}
