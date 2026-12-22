//! Loads rows with `COPY ... FROM STDIN` (spec 004). One statement, so it is all-or-nothing.
use crate::session::{driver_error, PgSession};
use bytes::Bytes;
use futures_util::SinkExt;
use mamutesql_core::driver::DriverError;
use mamutesql_core::identifiers::quote_identifier;
use mamutesql_core::import_plan::{ImportColumn, ImportPlan};
use mamutesql_core::sql_log::Origin;
use std::sync::atomic::{AtomicBool, Ordering};

const ROWS_PER_CHUNK: usize = 1000;

// to_jsonb: attidentity (10+) and attgenerated (12+) do not exist on 9.6.
const COLUMNS: &str = "select a.attname::text, format_type(a.atttypid, a.atttypmod), \
     a.attnotnull and not a.atthasdef and coalesce(to_jsonb(a) ->> 'attidentity', '') = '' \
     from pg_attribute a join pg_class c on c.oid = a.attrelid \
     join pg_namespace n on n.oid = c.relnamespace \
     where n.nspname = $1 and c.relname = $2 and c.relkind in ('r', 'p', 'f') and a.attnum > 0 \
     and not a.attisdropped and coalesce(to_jsonb(a) ->> 'attgenerated', '') = '' order by a.attnum";

impl PgSession {
    /// Columns an import may fill; generated columns are left out.
    pub async fn import_columns(
        &self,
        schema: &str,
        table: &str,
    ) -> Result<Vec<ImportColumn>, DriverError> {
        let rows = self
            .client
            .tagged(Origin::Import)
            .query(COLUMNS, &[&schema, &table])
            .await
            .map_err(|error| driver_error("import_columns", &error))?;
        if rows.is_empty() {
            return Err(import_error(format!(
                "{schema}.{table} is not a table with columns that can be filled"
            )));
        }
        Ok(rows
            .iter()
            .map(|row| ImportColumn {
                name: row.get(0),
                type_name: row.get(1),
                required: row.get(2),
            })
            .collect())
    }

    /// Sends the plan's rows; setting `cancel` before the end writes nothing.
    pub async fn import_rows(
        &self,
        schema: &str,
        table: &str,
        plan: &ImportPlan,
        cancel: &AtomicBool,
    ) -> Result<u64, DriverError> {
        let targets: Vec<String> = plan
            .targets
            .iter()
            .map(|name| quote_identifier(name))
            .collect();
        let statement = format!(
            "copy {}.{} ({}) from stdin",
            quote_identifier(schema),
            quote_identifier(table),
            targets.join(", ")
        );
        let sink = self
            .client
            .tagged(Origin::Import)
            .copy_in::<Bytes>(&statement)
            .await
            .map_err(|error| copy_error(&error, plan))?;
        let mut sink = std::pin::pin!(sink);
        for chunk in plan.rows.chunks(ROWS_PER_CHUNK) {
            // Returning drops the unfinished sink, which makes the server abort the COPY.
            if cancel.load(Ordering::Relaxed) {
                return Err(import_error(
                    "import cancelled; nothing was written".to_string(),
                ));
            }
            sink.send(Bytes::from(copy_text(chunk)))
                .await
                .map_err(|error| copy_error(&error, plan))?;
        }
        sink.finish()
            .await
            .map_err(|error| copy_error(&error, plan))
    }
}

/// COPY's text format: tab between values, `\N` for NULL, backslash escapes.
fn copy_text(rows: &[(u64, Vec<Option<String>>)]) -> String {
    let mut text = String::new();
    for (_, values) in rows {
        for (index, value) in values.iter().enumerate() {
            if index > 0 {
                text.push('\t');
            }
            match value {
                None => text.push_str("\\N"),
                Some(value) => escape_into(&mut text, value),
            }
        }
        text.push('\n');
    }
    text
}

fn escape_into(text: &mut String, value: &str) {
    for character in value.chars() {
        match character {
            '\\' => text.push_str("\\\\"),
            '\t' => text.push_str("\\t"),
            '\n' => text.push_str("\\n"),
            '\r' => text.push_str("\\r"),
            other => text.push(other),
        }
    }
}

fn import_error(reason: String) -> DriverError {
    DriverError {
        operation: "import",
        reason,
    }
}

fn copy_error(error: &tokio_postgres::Error, plan: &ImportPlan) -> DriverError {
    let Some(db) = error.as_db_error() else {
        return driver_error("import", error);
    };
    let line = db.where_().and_then(copy_line).and_then(|number| {
        let (line, _) = plan.rows.get(number.checked_sub(1)?)?;
        Some(*line)
    });
    // Once mapped, the COPY's own "line N" would only contradict the file line.
    let context = db.where_().map(|context| match line {
        Some(_) => without_copy_line(context),
        None => context.to_string(),
    });
    let mut reason = db.message().to_string();
    for extra in [db.detail().map(str::to_string), context]
        .into_iter()
        .flatten()
    {
        if !extra.is_empty() {
            reason = format!("{reason}. {extra}");
        }
    }
    match line {
        Some(line) => import_error(format!("file line {line}: {reason}")),
        None => import_error(reason),
    }
}

/// `COPY t, line 3, column c: "x"` -> `column c: "x"`.
fn without_copy_line(context: &str) -> String {
    let copy = context.lines().find(|line| line.starts_with("COPY "));
    let parts = copy.map(|line| line.splitn(3, ", "));
    parts
        .and_then(|mut parts| parts.nth(2))
        .unwrap_or("")
        .to_string()
}

/// The row number in `COPY t, line 3, column c: "x"` (the word "line" is translated by the server).
fn copy_line(context: &str) -> Option<usize> {
    let part = context.lines().find(|line| line.starts_with("COPY "))?;
    let word = part.split(", ").nth(1)?.split_whitespace().nth(1)?;
    word.trim_end_matches(':').parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_text_escapes_what_would_break_the_format() {
        let rows = vec![(1, vec![Some("a\tb\\N\nc".to_string()), None])];
        assert_eq!(copy_text(&rows), "a\\tb\\\\N\\nc\t\\N\n");
    }

    #[test]
    fn the_copy_row_number_is_read_in_any_server_language() {
        assert_eq!(copy_line("COPY t, line 3, column a: \"x\""), Some(3));
        assert_eq!(copy_line("COPY t, linha 12: \"x\""), Some(12));
        assert_eq!(copy_line("SQL function \"f\""), None);
        assert_eq!(
            without_copy_line("COPY t, line 3, column a: \"x\""),
            "column a: \"x\""
        );
        assert_eq!(without_copy_line("COPY t, line 3"), "");
    }
}
