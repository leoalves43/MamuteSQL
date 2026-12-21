//! Reads table, view and routine definitions from the catalog and renders their scripts.
//! Queries are version-aware (identity columns: 10, generated columns: 12, procedures: 11).
use crate::session::{driver_error, PgSession};
use crate::version::ServerVersion;
use mamutesql_core::ddl::{
    duplicate_table, qualified, table_ddl, ColumnDef, ConstraintDef, DuplicateOptions, Identity,
    IndexDef, Script, TableDef,
};
use mamutesql_core::driver::{DriverError, ObjectKind};
use mamutesql_core::trigger_sql::trigger_statements;
use tokio_postgres::Row;

const TABLE_OID: &str =
    "select c.oid from pg_class c join pg_namespace n on n.oid = c.relnamespace \
     where n.nspname = $1 and c.relname = $2 and c.relkind in ('r', 'p')";
const VIEW_BODY: &str = "select c.relkind::text, pg_get_viewdef(c.oid, true) from pg_class c \
     join pg_namespace n on n.oid = c.relnamespace \
     where n.nspname = $1 and c.relname = $2 and c.relkind in ('v', 'm')";
const CONSTRAINTS: &str =
    "select conname::text, pg_get_constraintdef(oid, true), contype = 'f' from pg_constraint \
     where conrelid = $1 and contype in ('p', 'u', 'c', 'f', 'x') \
     order by case contype when 'p' then 0 when 'u' then 1 else 2 end, conname";
// Indexes that back a constraint are rendered by the constraint, not twice.
const INDEXES: &str = "select i.relname::text, pg_get_indexdef(x.indexrelid) from pg_index x \
     join pg_class i on i.oid = x.indexrelid where x.indrelid = $1 \
     and not exists (select 1 from pg_constraint k where k.conindid = x.indexrelid \
                     and k.conrelid = x.indrelid and k.contype in ('p', 'u', 'x')) order by 1";

fn columns_sql(version: ServerVersion) -> String {
    let identity = if version.has_identity_columns() {
        "a.attidentity::text"
    } else {
        "''::text"
    };
    let generated = if version.has_generated_columns() {
        "a.attgenerated::text"
    } else {
        "''::text"
    };
    format!(
        "select a.attname::text, format_type(a.atttypid, a.atttypmod), a.attnotnull, \
         pg_get_expr(d.adbin, d.adrelid), {identity}, {generated} \
         from pg_attribute a left join pg_attrdef d on d.adrelid = a.attrelid and d.adnum = a.attnum \
         where a.attrelid = $1 and a.attnum > 0 and not a.attisdropped order by a.attnum"
    )
}

fn identity_from(code: &str) -> Option<Identity> {
    match code {
        "a" => Some(Identity::Always),
        "d" => Some(Identity::ByDefault),
        _ => None,
    }
}

/// For stored generated columns the catalog keeps the expression where a default would be.
fn column_from(row: &Row) -> ColumnDef {
    let expression: Option<String> = row.get(3);
    let is_generated = row.get::<_, String>(5) == "s";
    ColumnDef {
        name: row.get(0),
        type_name: row.get(1),
        not_null: row.get(2),
        default: if is_generated {
            None
        } else {
            expression.clone()
        },
        identity: identity_from(&row.get::<_, String>(4)),
        generated: if is_generated { expression } else { None },
    }
}

impl PgSession {
    /// Everything `table_ddl` needs, read in four catalog queries.
    pub async fn table_definition(
        &self,
        schema: &str,
        name: &str,
    ) -> Result<TableDef, DriverError> {
        let oid = self.table_oid(schema, name).await?;
        let columns = self
            .query_rows("table_definition", &columns_sql(self.version()), oid)
            .await?;
        let constraints = self
            .query_rows("table_definition", CONSTRAINTS, oid)
            .await?;
        let indexes = self.query_rows("table_definition", INDEXES, oid).await?;
        Ok(TableDef {
            schema: schema.to_string(),
            name: name.to_string(),
            columns: columns.iter().map(column_from).collect(),
            constraints: constraints
                .iter()
                .map(|row| ConstraintDef {
                    name: row.get(0),
                    definition: row.get(1),
                    is_foreign_key: row.get(2),
                })
                .collect(),
            indexes: indexes
                .iter()
                .map(|row| IndexDef {
                    name: row.get(0),
                    definition: row.get(1),
                })
                .collect(),
        })
    }

    /// The CREATE script of one object. Foreign tables are not supported yet.
    pub async fn object_ddl(
        &self,
        schema: &str,
        name: &str,
        kind: ObjectKind,
    ) -> Result<Script, DriverError> {
        match kind {
            ObjectKind::Table => self.table_script(schema, name).await,
            ObjectKind::View | ObjectKind::MaterializedView => self.view_ddl(schema, name).await,
            ObjectKind::Function | ObjectKind::Procedure => self.routine_ddl(schema, name).await,
            ObjectKind::ForeignTable => Err(DriverError {
                operation: "object_ddl",
                reason: format!("DDL of foreign table {schema}.{name} is not supported yet"),
            }),
            other => self.type_or_sequence_ddl(schema, name, other).await,
        }
    }

    /// The CREATE TABLE script followed by the table's triggers.
    async fn table_script(&self, schema: &str, name: &str) -> Result<Script, DriverError> {
        let mut script = table_ddl(&self.table_definition(schema, name).await?);
        let triggers = self.table_triggers(schema, name).await?;
        script
            .sql
            .push_str(&trigger_statements(schema, name, &triggers));
        Ok(script)
    }

    /// The script that copies `schema.name` to `target_schema.new_name`. Nothing is executed.
    pub async fn duplicate_script(
        &self,
        schema: &str,
        name: &str,
        target_schema: &str,
        new_name: &str,
        options: DuplicateOptions,
    ) -> Result<Script, DriverError> {
        let problem = |reason: String| DriverError {
            operation: "duplicate_table",
            reason,
        };
        if new_name.trim().is_empty() {
            return Err(problem(
                "new table name is empty; expected e.g. \"orders_copy\"".into(),
            ));
        }
        if (schema, name) == (target_schema, new_name) {
            return Err(problem(format!(
                "target {schema}.{name} is the source itself; choose another name or schema"
            )));
        }
        let source = self.table_definition(schema, name).await?;
        Ok(duplicate_table(&source, target_schema, new_name, options))
    }

    async fn table_oid(&self, schema: &str, name: &str) -> Result<u32, DriverError> {
        let rows = self
            .client
            .query(TABLE_OID, &[&schema, &name])
            .await
            .map_err(|error| driver_error("table_definition", &error))?;
        let row = rows.first().ok_or_else(|| DriverError {
            operation: "table_definition",
            reason: format!(
                "table {schema}.{name} not found; expected an existing table or partitioned table"
            ),
        })?;
        Ok(row.get(0))
    }

    async fn query_rows(
        &self,
        operation: &'static str,
        sql: &str,
        oid: u32,
    ) -> Result<Vec<Row>, DriverError> {
        self.client
            .query(sql, &[&oid])
            .await
            .map_err(|error| driver_error(operation, &error))
    }

    /// `(is materialized, body)` of a view.
    pub(crate) async fn view_body(
        &self,
        schema: &str,
        name: &str,
    ) -> Result<(bool, String), DriverError> {
        let rows = self
            .client
            .query(VIEW_BODY, &[&schema, &name])
            .await
            .map_err(|error| driver_error("object_ddl", &error))?;
        let row = rows.first().ok_or_else(|| DriverError {
            operation: "object_ddl",
            reason: format!("view {schema}.{name} not found"),
        })?;
        Ok((row.get::<_, String>(0) == "m", row.get(1)))
    }

    async fn view_ddl(&self, schema: &str, name: &str) -> Result<Script, DriverError> {
        let (materialized, body) = self.view_body(schema, name).await?;
        let head = if materialized {
            "CREATE MATERIALIZED VIEW"
        } else {
            "CREATE OR REPLACE VIEW"
        };
        Ok(Script {
            sql: format!("{head} {} AS\n{body}\n", qualified(schema, name)),
            notes: Vec::new(),
        })
    }

    /// One `CREATE OR REPLACE` per overload; aggregates are skipped (they have no function body).
    async fn routine_ddl(&self, schema: &str, name: &str) -> Result<Script, DriverError> {
        let filter = if self.version().has_procedures() {
            "p.prokind in ('f', 'p')"
        } else {
            "not p.proisagg"
        };
        let sql = format!(
            "select pg_get_functiondef(p.oid) from pg_proc p join pg_namespace n on n.oid = p.pronamespace \
             where n.nspname = $1 and p.proname = $2 and {filter} order by p.oid"
        );
        let rows = self
            .client
            .query(&sql, &[&schema, &name])
            .await
            .map_err(|error| driver_error("object_ddl", &error))?;
        if rows.is_empty() {
            return Err(DriverError {
                operation: "object_ddl",
                reason: format!("routine {schema}.{name} not found"),
            });
        }
        let bodies: Vec<String> = rows.iter().map(|row| row.get::<_, String>(0)).collect();
        Ok(Script {
            sql: bodies.join(";\n\n") + ";\n",
            notes: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_codes_map_and_empty_means_none() {
        assert_eq!(identity_from("a"), Some(Identity::Always));
        assert_eq!(identity_from("d"), Some(Identity::ByDefault));
        assert_eq!(identity_from(""), None);
    }

    #[test]
    fn column_query_only_touches_new_catalog_columns_on_servers_that_have_them() {
        let old = columns_sql(ServerVersion(90_622));
        assert!(!old.contains("attidentity") && !old.contains("attgenerated"));
        let new = columns_sql(ServerVersion(170_002));
        assert!(new.contains("a.attidentity") && new.contains("a.attgenerated"));
    }
}
