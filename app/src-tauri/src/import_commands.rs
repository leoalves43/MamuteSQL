//! Tauri adapters for data import (spec 004): read the file, preview, load on a session of its own.
use crate::live::{self, LiveSession};
use crate::service::ConnectionService;
use mamutesql_core::import_cell::FileRow;
use mamutesql_core::import_plan::{plan_import, ImportColumn, ImportPlan};
use mamutesql_core::import_value::ValueFormat;
use mamutesql_import::{CsvOptions, Encoding};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use tauri::State;

const PREVIEW_ROWS: usize = 50;

#[derive(Debug, Deserialize)]
pub struct ImportRequest {
    server_id: String,
    database: String,
    schema: String,
    table: String,
    path: String,
    /// XLSX only; the first sheet when absent.
    sheet: Option<String>,
    /// CSV only; guessed from the file when absent.
    delimiter: Option<char>,
    encoding: Option<Encoding>,
    quote: Option<char>,
    has_header: bool,
    skip_lines: u64,
    format: ValueFormat,
    mapping: Option<Vec<Option<String>>>,
}

#[derive(Debug, Serialize)]
pub struct ImportPreview {
    sheets: Vec<String>,
    delimiter: Option<char>,
    encoding: Option<Encoding>,
    columns: Vec<ImportColumn>,
    headers: Vec<String>,
    mapping: Vec<Option<String>>,
    targets: Vec<String>,
    rows: Vec<Vec<Option<String>>>,
    total_rows: usize,
    problems: Vec<String>,
}

struct FileContent {
    rows: Vec<FileRow>,
    sheets: Vec<String>,
    csv: Option<CsvOptions>,
}

fn read_file(request: &ImportRequest) -> Result<FileContent, String> {
    let mut content = if mamutesql_import::is_workbook(&request.path) {
        read_workbook(request)?
    } else {
        read_text(request)?
    };
    content.rows.retain(|row| row.line > request.skip_lines);
    Ok(content)
}

fn read_workbook(request: &ImportRequest) -> Result<FileContent, String> {
    let sheets = mamutesql_import::sheet_names(&request.path).map_err(|error| error.to_string())?;
    let sheet = request.sheet.as_ref().or(sheets.first());
    let sheet = sheet.ok_or_else(|| format!("{} has no sheets", request.path))?;
    let rows = mamutesql_import::read_sheet(&request.path, sheet).map_err(|e| e.to_string())?;
    Ok(FileContent {
        rows,
        sheets,
        csv: None,
    })
}

fn read_text(request: &ImportRequest) -> Result<FileContent, String> {
    let bytes = std::fs::read(&request.path)
        .map_err(|error| format!("cannot read {}: {error}", request.path))?;
    let guess = mamutesql_import::guess_delimited(&bytes);
    let options = CsvOptions {
        delimiter: request.delimiter.unwrap_or(guess.delimiter),
        quote: request.quote.unwrap_or(guess.quote),
        encoding: request.encoding.unwrap_or(guess.encoding),
    };
    let rows = mamutesql_import::read_delimited(&bytes, &options).map_err(|e| e.to_string())?;
    Ok(FileContent {
        rows,
        sheets: Vec::new(),
        csv: Some(options),
    })
}

fn ensure_writable(service: &ConnectionService, server_id: &str) -> Result<(), String> {
    if service.is_read_only(server_id) {
        return Err(format!(
            "server {server_id:?} is read-only; importing needs a connection that can write"
        ));
    }
    Ok(())
}

async fn connect(
    service: &ConnectionService,
    request: &ImportRequest,
) -> Result<LiveSession, String> {
    let params = service.params_for_server(&request.server_id, &request.database)?;
    live::connect(params, service.ssh_for_server(&request.server_id)).await
}

/// Reading and converting a big file is CPU work: it must not stall the async runtime.
async fn build_plan(
    session: &LiveSession,
    request: ImportRequest,
) -> Result<(ImportRequest, Vec<ImportColumn>, ImportPlan, FileContent), String> {
    let columns = session
        .import_columns(&request.schema, &request.table)
        .await
        .map_err(|error| error.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut content = read_file(&request)?;
        let rows = std::mem::take(&mut content.rows);
        let mapping = request.mapping.clone();
        let plan = plan_import(rows, request.has_header, mapping, &columns, &request.format);
        Ok((request, columns, plan, content))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn import_preview(
    service: State<'_, ConnectionService>,
    request: ImportRequest,
) -> Result<ImportPreview, String> {
    let session = connect(&service, &request).await?;
    let (_, columns, mut plan, content) = build_plan(&session, request).await?;
    let total_rows = plan.rows.len();
    plan.rows.truncate(PREVIEW_ROWS);
    Ok(ImportPreview {
        sheets: content.sheets,
        delimiter: content.csv.map(|options| options.delimiter),
        encoding: content.csv.map(|options| options.encoding),
        columns,
        headers: plan.headers,
        mapping: plan.mapping,
        targets: plan.targets,
        rows: plan.rows.into_iter().map(|(_, values)| values).collect(),
        total_rows,
        problems: plan.problems,
    })
}

/// One import in progress, so it can be cancelled.
#[derive(Default)]
struct Running {
    cancel: AtomicBool,
    session: OnceLock<Arc<LiveSession>>,
}

#[derive(Default)]
pub struct ImportRegistry(Mutex<HashMap<String, Arc<Running>>>);

impl ImportRegistry {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, Arc<Running>>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[tauri::command]
pub async fn import_run(
    service: State<'_, ConnectionService>,
    imports: State<'_, ImportRegistry>,
    import_id: String,
    request: ImportRequest,
) -> Result<u64, String> {
    ensure_writable(&service, &request.server_id)?;
    let running = Arc::new(Running::default());
    imports.lock().insert(import_id.clone(), running.clone());
    let outcome = load(&service, &running, request).await;
    imports.lock().remove(&import_id);
    outcome
}

async fn load(
    service: &ConnectionService,
    running: &Running,
    request: ImportRequest,
) -> Result<u64, String> {
    let session = Arc::new(connect(service, &request).await?);
    let _ = running.session.set(session.clone());
    let (request, _, plan, _) = build_plan(&session, request).await?;
    if !plan.problems.is_empty() {
        return Err(plan.problems.join("\n"));
    }
    session
        .import_rows(&request.schema, &request.table, &plan, &running.cancel)
        .await
        .map_err(|error| error.to_string())
}

/// Stops between chunks, and cancels the statement if the server is already working on it.
#[tauri::command]
pub async fn import_cancel(
    imports: State<'_, ImportRegistry>,
    import_id: String,
) -> Result<(), String> {
    let Some(running) = imports.lock().get(&import_id).cloned() else {
        return Ok(());
    };
    running.cancel.store(true, Ordering::Relaxed);
    match running.session.get() {
        Some(session) => session.cancel().await.map_err(|error| error.to_string()),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamutesql_core::connection::ServerEntry;
    use mamutesql_core::secrets::InMemorySecretStore;

    #[test]
    fn a_read_only_server_cannot_import() {
        let folder = tempfile::tempdir().unwrap();
        let secrets = Arc::new(InMemorySecretStore::default());
        let service = ConnectionService::open(folder.path().join("c.toml"), secrets).unwrap();
        let mut entry = ServerEntry::new("ro", "10.0.0.1", 5432, "leo").unwrap();
        entry.read_only = true;
        service.save(entry, None).unwrap();
        assert!(ensure_writable(&service, "ro")
            .unwrap_err()
            .contains("read-only"));
        assert!(ensure_writable(&service, "other").is_ok());
    }

    #[test]
    fn skipped_lines_are_left_out_and_the_delimiter_is_reported() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.csv");
        std::fs::write(&path, "title\nid;name\n1;ana\n").unwrap();
        let request: ImportRequest = serde_json::from_value(serde_json::json!({
            "server_id": "s", "database": "d", "schema": "p", "table": "t",
            "path": path, "has_header": true, "skip_lines": 1,
            "format": {"date_order": "day_month_year", "decimal": ",", "null_text": ""}
        }))
        .unwrap();
        let content = read_file(&request).unwrap();
        assert_eq!(content.rows.len(), 2);
        assert_eq!(content.csv.map(|options| options.delimiter), Some(';'));
    }
}
