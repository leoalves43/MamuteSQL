//! Spec 017: copy tables between schemas of one server. The UI sends choices, never SQL: the
//! backend reads the source, plans the copy, and runs it in one transaction on the target.
use crate::compare_commands::{refuse_same_schema, SchemaRef};
use crate::live::{self, LiveSession};
use crate::service::ConnectionService;
use mamutesql_core::copy_plan::{plan_copy, CopyChoice, CopyOptions, CopyPlan};
use mamutesql_pg::{run_copy, CopiedTable, CopyJob, CopyProgress};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::ipc::Channel;
use tauri::State;

#[derive(Debug, Deserialize)]
pub struct CopyRequest {
    server_id: String,
    source: SchemaRef,
    target: SchemaRef,
    choices: Vec<CopyChoice>,
    options: CopyOptions,
}

#[derive(Debug, Serialize)]
pub struct PreviewTable {
    source: String,
    target: String,
    conflict: bool,
    rows: u64,
}

#[derive(Debug, Serialize)]
pub struct CopyPreview {
    tables: Vec<PreviewTable>,
    sql: String,
    notes: Vec<String>,
}

/// Copies in progress, by the id the UI chose, so they can be cancelled.
#[derive(Default)]
pub struct CopyRegistry(Mutex<HashMap<String, Arc<AtomicBool>>>);

impl CopyRegistry {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, Arc<AtomicBool>>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

async fn open(
    service: &ConnectionService,
    server_id: &str,
    database: &str,
    read_only: bool,
) -> Result<LiveSession, String> {
    let params = service.params_for_server(server_id, database)?;
    let session = live::connect(params, service.ssh_for_server(server_id)).await?;
    if read_only {
        session
            .set_read_only()
            .await
            .map_err(|error| error.to_string())?;
    }
    Ok(session)
}

/// The tables of one schema, for the list the owner ticks.
#[tauri::command]
pub async fn copy_table_names(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
    schema: String,
) -> Result<Vec<String>, String> {
    let session = open(&service, &server_id, &database, true).await?;
    let names = session
        .table_names(&schema)
        .await
        .map_err(|error| error.to_string())?;
    let mut names: Vec<String> = names.into_iter().collect();
    names.sort();
    Ok(names)
}

async fn plan_for(
    request: &CopyRequest,
    source: &LiveSession,
    target: &LiveSession,
) -> Result<CopyPlan, String> {
    refuse_same_schema(&request.source, &request.target)?;
    let names: Vec<String> = request.choices.iter().map(|c| c.source.clone()).collect();
    let tables = source
        .copy_sources(&request.source.schema, &names)
        .await
        .map_err(|error| error.to_string())?;
    let existing = target
        .table_names(&request.target.schema)
        .await
        .map_err(|error| error.to_string())?;
    plan_copy(
        &tables,
        &request.choices,
        &request.target.schema,
        &existing,
        request.options,
    )
}

/// What a copy would do: the SQL, the conflicts and how many rows each table would move.
#[tauri::command]
pub async fn copy_preview(
    service: State<'_, ConnectionService>,
    request: CopyRequest,
) -> Result<CopyPreview, String> {
    let source = open(&service, &request.server_id, &request.source.database, true).await?;
    let target = open(&service, &request.server_id, &request.target.database, true).await?;
    let plan = plan_for(&request, &source, &target).await?;
    let mut tables = Vec::new();
    for table in &plan.tables {
        let rows = match table.conflict {
            true => 0,
            false => source
                .count_rows(&request.source.schema, &table.source)
                .await
                .map_err(|error| error.to_string())?,
        };
        tables.push(PreviewTable {
            source: table.source.clone(),
            target: table.target.clone(),
            conflict: table.conflict,
            rows,
        });
    }
    let sql = plan.script(&request.target.schema, request.options.include_data);
    Ok(CopyPreview {
        tables,
        sql,
        notes: plan.notes,
    })
}

fn refuse_unsafe_target(
    service: &ConnectionService,
    request: &CopyRequest,
    confirm: Option<&str>,
) -> Result<(), String> {
    if service.is_read_only(&request.server_id) {
        return Err(format!(
            "cannot copy tables on server {:?}: the connection is read-only",
            request.server_id
        ));
    }
    let typed = confirm.unwrap_or_default();
    if service.is_production(&request.server_id) && typed != request.target.schema {
        return Err(format!(
            "server {:?} is production: type the target schema {:?} to confirm; got {typed:?}",
            request.server_id, request.target.schema
        ));
    }
    Ok(())
}

/// Runs the copy; progress arrives on `progress`, and `copy_cancel` stops it.
#[tauri::command]
pub async fn copy_run(
    service: State<'_, ConnectionService>,
    copies: State<'_, CopyRegistry>,
    copy_id: String,
    request: CopyRequest,
    confirm: Option<String>,
    progress: Channel<CopyProgress>,
) -> Result<Vec<CopiedTable>, String> {
    refuse_unsafe_target(&service, &request, confirm.as_deref())?;
    let cancel = Arc::new(AtomicBool::new(false));
    copies.lock().insert(copy_id.clone(), cancel.clone());
    let outcome = run(&service, &request, &cancel, &progress).await;
    copies.lock().remove(&copy_id);
    outcome
}

async fn run(
    service: &ConnectionService,
    request: &CopyRequest,
    cancel: &AtomicBool,
    progress: &Channel<CopyProgress>,
) -> Result<Vec<CopiedTable>, String> {
    let source = open(service, &request.server_id, &request.source.database, true).await?;
    let target = open(service, &request.server_id, &request.target.database, false).await?;
    let plan = plan_for(request, &source, &target).await?;
    let job = CopyJob {
        source_schema: &request.source.schema,
        target_schema: &request.target.schema,
        plan: &plan,
        include_data: request.options.include_data,
    };
    let report = |step: CopyProgress| {
        // The window may be gone; the copy itself goes on to its end.
        let _ = progress.send(step);
    };
    run_copy(&source, &target, &job, cancel, &report)
        .await
        .map_err(|error| error.reason)
}

#[tauri::command]
pub fn copy_cancel(copies: State<'_, CopyRegistry>, copy_id: String) {
    if let Some(cancel) = copies.lock().get(&copy_id) {
        cancel.store(true, Ordering::Relaxed);
    }
}
