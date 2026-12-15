//! Session search_path and the column snapshot that feeds autocomplete.
use crate::results::collect_result_sets;
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::{DriverError, TableColumns};
use mamutesql_core::identifiers::{parse_search_path, set_search_path_sql};

const COLUMNS: &str = "select n.nspname::text, c.relname::text, a.attname::text \
     from pg_attribute a join pg_class c on c.oid = a.attrelid join pg_namespace n on n.oid = c.relnamespace \
     where a.attnum > 0 and not a.attisdropped and c.relkind in ('r', 'p', 'v', 'm', 'f') \
     and n.nspname::text = any($1) order by 1, 2, a.attnum";

impl PgSession {
    /// The configured path, e.g. `["$user", "public"]`.
    pub async fn search_path(&self) -> Result<Vec<String>, DriverError> {
        let messages = self
            .client
            .simple_query("show search_path")
            .await
            .map_err(|error| driver_error("search_path", &error))?;
        let cell = collect_result_sets(messages)
            .into_iter()
            .next()
            .and_then(|set| set.rows.into_iter().next())
            .and_then(|row| row.into_iter().next())
            .flatten();
        Ok(parse_search_path(&cell.unwrap_or_default()))
    }

    /// Applies to this session only (a query tab), like DataGrip's "current schema".
    pub async fn set_search_path(&self, schemas: &[String]) -> Result<(), DriverError> {
        let statement = set_search_path_sql(schemas);
        self.client
            .simple_query(&statement)
            .await
            .map_err(|error| driver_error("set_search_path", &error))?;
        Ok(())
    }

    /// Tables, views and foreign tables of `schemas` with their columns.
    pub async fn list_columns(&self, schemas: &[String]) -> Result<Vec<TableColumns>, DriverError> {
        let rows = self
            .client
            .query(COLUMNS, &[&schemas])
            .await
            .map_err(|error| driver_error("list_columns", &error))?;
        let mut tables: Vec<TableColumns> = Vec::new();
        for row in &rows {
            let (schema, table, column): (String, String, String) =
                (row.get(0), row.get(1), row.get(2));
            match tables.last_mut() {
                Some(last) if last.schema == schema && last.name == table => {
                    last.columns.push(column)
                }
                _ => tables.push(TableColumns {
                    schema,
                    name: table,
                    columns: vec![column],
                }),
            }
        }
        Ok(tables)
    }
}
