//! Reads what hangs off a table for its complete script. The server writes and quotes each
//! statement; `full_ddl` orders them.
use crate::extras_sql as sql;
use crate::session::{driver_error, PgSession};
use mamutesql_core::ddl::qualified;
use mamutesql_core::driver::{DriverError, ObjectKind};
use mamutesql_core::full_ddl::{TableExtras, TableHeader};
use mamutesql_core::trigger_sql::trigger_statements;
use tokio_postgres::Row;

const OPERATION: &str = "table_ddl";

impl PgSession {
    /// Everything `full_table_ddl` adds to the definition of `schema.name`.
    pub(crate) async fn table_extras(
        &self,
        schema: &str,
        name: &str,
    ) -> Result<TableExtras, DriverError> {
        let oid = self.table_oid(schema, name).await?;
        let target = qualified(schema, name);
        let triggers = self.table_triggers(schema, name).await?;
        let (before, owned_by) = self.owned_sequences(oid, &target).await?;
        let mut attached = owned_by;
        attached.extend(
            self.statements(sql::after_table(self.version()), oid, &target)
                .await?,
        );
        Ok(TableExtras {
            header: self.table_header(oid).await?,
            before,
            attached,
            triggers: trigger_statements(schema, name, &triggers),
            after: self
                .statements(sql::settings(self.version()), oid, &target)
                .await?,
        })
    }

    /// Runs each query with the table's oid and quoted name, and keeps the statements in order.
    async fn statements(
        &self,
        queries: Vec<&'static str>,
        oid: u32,
        target: &str,
    ) -> Result<Vec<String>, DriverError> {
        let mut all = Vec::new();
        for query in queries {
            let rows = self
                .client
                .query(query, &[&oid, &target])
                .await
                .map_err(|error| driver_error(OPERATION, &error))?;
            all.extend(rows.iter().map(|row| row.get::<_, String>(0)));
        }
        Ok(all)
    }

    /// The CREATE of each `serial` sequence, and the ALTER that ties it back to its column.
    async fn owned_sequences(
        &self,
        oid: u32,
        target: &str,
    ) -> Result<(Vec<String>, Vec<String>), DriverError> {
        let rows = self
            .client
            .query(sql::OWNED_SEQUENCES, &[&oid, &target])
            .await
            .map_err(|error| driver_error(OPERATION, &error))?;
        let mut creates = Vec::new();
        for row in &rows {
            let (schema, name): (String, String) = (row.get(0), row.get(1));
            let script = self
                .type_or_sequence_ddl(&schema, &name, ObjectKind::Sequence)
                .await?;
            let body = script.sql.lines().skip(1).collect::<Vec<_>>().join("\n");
            creates.push(body.trim_end_matches(';').to_string());
        }
        Ok((creates, rows.iter().map(|row| row.get(2)).collect()))
    }

    async fn table_header(&self, oid: u32) -> Result<TableHeader, DriverError> {
        let failed = |error| driver_error(OPERATION, &error);
        let query = sql::header(self.version());
        let rows = self.client.query(query, &[&oid]).await.map_err(failed)?;
        let row = rows.first().ok_or_else(|| DriverError {
            operation: OPERATION,
            reason: format!("table with oid {oid} disappeared; expected it to still exist"),
        })?;
        let collations = self.client.query(sql::COLLATIONS, &[&oid]).await;
        let pair = |found: &Row| (found.get(0), found.get(1));
        Ok(TableHeader {
            unlogged: row.get(0),
            options: row.get(1),
            tablespace: row.get(2),
            partition_key: row.get(3),
            partition_bound: row.get(4),
            parents: row.get(5),
            collations: collations.map_err(failed)?.iter().map(pair).collect(),
            inherited_columns: row.get(6),
            inherited_constraints: row.get(7),
            inherited_indexes: row.get(8),
        })
    }
}
