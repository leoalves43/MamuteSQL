//! Spec 017: moves chosen tables from a source session into a target session. The structure
//! comes from `copy_plan`; the rows travel as `COPY ... TO STDOUT` into `COPY ... FROM STDIN`, so
//! the same path serves a schema of the same database and one of another database.
use crate::session::{driver_error, PgSession};
use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use mamutesql_core::copy_plan::{CopyPlan, PlannedTable};
use mamutesql_core::ddl::{qualified, TableDef};
use mamutesql_core::driver::DriverError;
use mamutesql_core::identifiers::quote_identifier;
use mamutesql_core::sql_log::Origin;
use serde::Serialize;
use std::collections::HashSet;
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};

const TABLE_NAMES: &str = "select c.relname::text from pg_class c \
    join pg_namespace n on n.oid = c.relnamespace \
    where n.nspname = $1 and c.relkind in ('r', 'p')";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CopyProgress {
    pub table: String,
    pub done: u64,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CopiedTable {
    pub table: String,
    pub rows: u64,
}

/// What `run_copy` does: the plan, and where it reads and writes.
pub struct CopyJob<'a> {
    pub source_schema: &'a str,
    pub target_schema: &'a str,
    pub plan: &'a CopyPlan,
    pub include_data: bool,
}

pub type ProgressFn<'a> = &'a (dyn Fn(CopyProgress) + Send + Sync);

fn copy_error(reason: String) -> DriverError {
    DriverError {
        operation: "copy_tables",
        reason,
    }
}

impl PgSession {
    /// The tables of `schema`, to find the names a copy would collide with.
    pub async fn table_names(&self, schema: &str) -> Result<HashSet<String>, DriverError> {
        let rows = self
            .client
            .tagged(Origin::Copy)
            .query(TABLE_NAMES, &[&schema])
            .await
            .map_err(|error| driver_error("table_names", &error))?;
        Ok(rows.iter().map(|row| row.get(0)).collect())
    }

    /// The chosen tables as the source schema describes them. Points the session's search path
    /// at `schema` first, so the catalog prints names of that schema without a qualifier.
    pub async fn copy_sources(
        &self,
        schema: &str,
        names: &[String],
    ) -> Result<Vec<TableDef>, DriverError> {
        let path = format!("set search_path to {}", quote_identifier(schema));
        self.run(&path).await?;
        let mut tables = Vec::new();
        for name in names {
            tables.push(self.table_definition(schema, name).await?);
        }
        Ok(tables)
    }

    /// Exact number of rows, for the preview and the progress bar.
    pub async fn count_rows(&self, schema: &str, table: &str) -> Result<u64, DriverError> {
        let sql = format!("select count(*) from {}", qualified(schema, table));
        let row = self
            .client
            .tagged(Origin::Copy)
            .query_one(&sql, &[])
            .await
            .map_err(|error| driver_error("count_rows", &error))?;
        Ok(row.get::<_, i64>(0).unsigned_abs())
    }
}

/// Creates and fills the planned tables in `target` inside one transaction. `source` is read in
/// a read-only repeatable-read transaction, so every table is copied as of the same moment.
/// Any failure, or `cancel`, rolls the target back: nothing is kept.
pub async fn run_copy(
    source: &PgSession,
    target: &PgSession,
    job: &CopyJob<'_>,
    cancel: &AtomicBool,
    progress: ProgressFn<'_>,
) -> Result<Vec<CopiedTable>, DriverError> {
    let outcome = copy_in_transactions(source, target, job, cancel, progress).await;
    if outcome.is_err() {
        let _ = target
            .client
            .tagged(Origin::Copy)
            .batch_execute("rollback")
            .await;
    }
    let _ = source
        .client
        .tagged(Origin::Copy)
        .batch_execute("rollback")
        .await;
    outcome.map_err(|error| copy_error(format!("{} Nothing was changed.", error.reason)))
}

async fn copy_in_transactions(
    source: &PgSession,
    target: &PgSession,
    job: &CopyJob<'_>,
    cancel: &AtomicBool,
    progress: ProgressFn<'_>,
) -> Result<Vec<CopiedTable>, DriverError> {
    let wanted: Vec<&PlannedTable> = job.plan.tables.iter().filter(|t| !t.conflict).collect();
    source
        .run("begin isolation level repeatable read read only")
        .await?;
    let totals = row_totals(source, job, &wanted).await?;
    let path = format!(
        "set local search_path to {}",
        quote_identifier(job.target_schema)
    );
    target.run(&format!("begin; {path}")).await?;
    execute_all(target, &job.plan.before_data).await?;
    let mut copied = Vec::new();
    for (table, total) in wanted.iter().zip(totals) {
        let rows = copy_rows(source, target, job, table, total, cancel, progress).await?;
        copied.push(CopiedTable {
            table: table.target.clone(),
            rows,
        });
    }
    execute_all(target, &job.plan.after_data).await?;
    target.run("commit").await?;
    Ok(copied)
}

async fn row_totals(
    source: &PgSession,
    job: &CopyJob<'_>,
    wanted: &[&PlannedTable],
) -> Result<Vec<u64>, DriverError> {
    let mut totals = Vec::new();
    for table in wanted {
        let total = match job.include_data {
            true => source.count_rows(job.source_schema, &table.source).await?,
            false => 0,
        };
        totals.push(total);
    }
    Ok(totals)
}

async fn execute_all(session: &PgSession, statements: &[String]) -> Result<(), DriverError> {
    if statements.is_empty() {
        return Ok(());
    }
    let script = statements.join(";\n");
    session
        .client
        .tagged(Origin::Copy)
        .batch_execute(&script)
        .await
        .map_err(|error| driver_error("copy_tables", &error))
}

async fn copy_rows(
    source: &PgSession,
    target: &PgSession,
    job: &CopyJob<'_>,
    table: &PlannedTable,
    total: u64,
    cancel: &AtomicBool,
    progress: ProgressFn<'_>,
) -> Result<u64, DriverError> {
    if !job.include_data || table.columns.is_empty() {
        return Ok(0);
    }
    let columns: Vec<String> = table.columns.iter().map(|c| quote_identifier(c)).collect();
    let columns = columns.join(", ");
    let from = qualified(job.source_schema, &table.source);
    let to = qualified(job.target_schema, &table.target);
    let out = source
        .client
        .tagged(Origin::Copy)
        .copy_out(&format!("copy (select {columns} from {from}) to stdout"))
        .await
        .map_err(|error| driver_error("copy_tables", &error))?;
    let sink = target
        .client
        .tagged(Origin::Copy)
        .copy_in::<Bytes>(&format!("copy {to} ({columns}) from stdin"))
        .await
        .map_err(|error| driver_error("copy_tables", &error))?;
    let (mut out, mut sink) = (pin!(out), pin!(sink));
    let mut rows = 0u64;
    while let Some(chunk) = out.next().await {
        let chunk = chunk.map_err(|error| driver_error("copy_tables", &error))?;
        // Returning drops the unfinished sink, which makes the server abort the COPY.
        if cancel.load(Ordering::Relaxed) {
            return Err(copy_error("the copy was cancelled.".to_string()));
        }
        // Text format escapes newlines inside values, so a raw one always ends a row.
        rows += chunk.iter().filter(|byte| **byte == b'\n').count() as u64;
        sink.send(chunk)
            .await
            .map_err(|error| driver_error("copy_tables", &error))?;
        progress(CopyProgress {
            table: table.target.clone(),
            done: rows,
            total,
        });
    }
    sink.finish()
        .await
        .map_err(|error| driver_error("copy_tables", &error))?;
    Ok(rows)
}
