//! Spec 015: reads everything the comparison looks at in one schema. Read-only; the session is
//! pointed at the schema first so the catalog prints its own names without a qualifier.
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::DriverError;
use mamutesql_core::identifiers::quote_identifier;
use mamutesql_core::schema_snapshot::{
    RoutineDef, SchemaSnapshot, SequenceDef, SequenceOptions, TriggerDef, ViewDef,
};
use tokio_postgres::Row;

const TABLES: &str = "select c.relname::text from pg_class c \
    join pg_namespace n on n.oid = c.relnamespace \
    where n.nspname = $1 and c.relkind in ('r', 'p') order by 1";
const TRIGGERS: &str = "select c.relname::text, t.tgname::text, pg_get_triggerdef(t.oid, true) \
    from pg_trigger t join pg_class c on c.oid = t.tgrelid \
    join pg_namespace n on n.oid = c.relnamespace \
    where n.nspname = $1 and c.relkind in ('r', 'p') and not t.tgisinternal order by 1, 2";
const VIEWS: &str = "select c.relname::text, c.relkind = 'm', pg_get_viewdef(c.oid, true) \
    from pg_class c join pg_namespace n on n.oid = c.relnamespace \
    where n.nspname = $1 and c.relkind in ('v', 'm') order by 1";
// Routines that belong to an extension come with `CREATE EXTENSION`, not with this schema.
const NOT_FROM_EXTENSION: &str = "not exists (select 1 from pg_depend d \
      where d.classid = 'pg_proc'::regclass and d.objid = p.oid and d.deptype = 'e')";
// Sequences behind identity columns are created with their table.
const SEQUENCES: &str = "select s.sequencename::text, s.data_type::text, s.start_value, \
    s.min_value, s.max_value, s.increment_by, s.cycle from pg_sequences s \
    where s.schemaname = $1 and not exists (select 1 from pg_depend d \
      where d.classid = 'pg_class'::regclass and d.deptype = 'i' \
        and d.objid = (quote_ident(s.schemaname) || '.' || quote_ident(s.sequencename))::regclass) \
    order by 1";
const SEQUENCE_NAMES: &str = "select c.relname::text from pg_class c \
    join pg_namespace n on n.oid = c.relnamespace \
    where n.nspname = $1 and c.relkind = 'S' order by 1";

fn routines_sql(procedures: bool) -> String {
    let (kind, filter) = match procedures {
        true => ("p.prokind = 'p'", "p.prokind in ('f', 'p')"),
        false => ("false", "not p.proisagg"),
    };
    format!(
        "select p.proname::text, {kind}, pg_get_function_identity_arguments(p.oid), \
         pg_get_functiondef(p.oid) from pg_proc p join pg_namespace n on n.oid = p.pronamespace \
         where n.nspname = $1 and {filter} and {NOT_FROM_EXTENSION} order by 1, 3"
    )
}

impl PgSession {
    /// The schema as it is now. Leaves the session's search path on that schema.
    pub async fn schema_snapshot(&self, schema: &str) -> Result<SchemaSnapshot, DriverError> {
        let path = format!("set search_path to {}", quote_identifier(schema));
        self.run(&path).await?;
        let mut tables = Vec::new();
        for name in self.schema_names(TABLES, schema).await? {
            tables.push(self.table_definition(schema, &name).await?);
        }
        Ok(SchemaSnapshot {
            schema: schema.to_string(),
            tables,
            triggers: self.snapshot_triggers(schema).await?,
            views: self.snapshot_views(schema).await?,
            routines: self.snapshot_routines(schema).await?,
            sequences: self.snapshot_sequences(schema).await?,
        })
    }

    async fn schema_rows(&self, sql: &str, schema: &str) -> Result<Vec<Row>, DriverError> {
        self.client
            .query(sql, &[&schema])
            .await
            .map_err(|error| driver_error("schema_snapshot", &error))
    }

    async fn schema_names(&self, sql: &str, schema: &str) -> Result<Vec<String>, DriverError> {
        Ok(self
            .schema_rows(sql, schema)
            .await?
            .iter()
            .map(|r| r.get(0))
            .collect())
    }

    async fn snapshot_triggers(&self, schema: &str) -> Result<Vec<TriggerDef>, DriverError> {
        let rows = self.schema_rows(TRIGGERS, schema).await?;
        Ok(rows
            .iter()
            .map(|row| TriggerDef {
                table: row.get(0),
                name: row.get(1),
                definition: row.get(2),
            })
            .collect())
    }

    async fn snapshot_views(&self, schema: &str) -> Result<Vec<ViewDef>, DriverError> {
        let rows = self.schema_rows(VIEWS, schema).await?;
        Ok(rows
            .iter()
            .map(|row| ViewDef {
                name: row.get(0),
                materialized: row.get(1),
                body: row.get(2),
            })
            .collect())
    }

    async fn snapshot_routines(&self, schema: &str) -> Result<Vec<RoutineDef>, DriverError> {
        let sql = routines_sql(self.version().has_procedures());
        let rows = self.schema_rows(&sql, schema).await?;
        Ok(rows
            .iter()
            .map(|row| RoutineDef {
                name: row.get(0),
                is_procedure: row.get(1),
                arguments: row.get(2),
                definition: row.get(3),
            })
            .collect())
    }

    async fn snapshot_sequences(&self, schema: &str) -> Result<Vec<SequenceDef>, DriverError> {
        if !self.version().has_sequence_catalog() {
            let names = self.schema_names(SEQUENCE_NAMES, schema).await?;
            return Ok(names
                .into_iter()
                .map(|name| SequenceDef {
                    name,
                    options: None,
                })
                .collect());
        }
        let rows = self.schema_rows(SEQUENCES, schema).await?;
        Ok(rows.iter().map(sequence_from).collect())
    }
}

fn sequence_from(row: &Row) -> SequenceDef {
    SequenceDef {
        name: row.get(0),
        options: Some(SequenceOptions {
            data_type: row.get(1),
            start: row.get(2),
            minimum: row.get(3),
            maximum: row.get(4),
            increment: row.get(5),
            cycle: row.get(6),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_routine_query_matches_what_the_server_knows() {
        let old = routines_sql(false);
        assert!(old.contains("not p.proisagg") && !old.contains("prokind"));
        let new = routines_sql(true);
        assert!(new.contains("p.prokind in ('f', 'p')") && !new.contains("proisagg"));
    }
}
