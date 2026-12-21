//! Reads a foreign table from the catalog, so it can be copied (spec 009).
use crate::session::{driver_error, PgSession};
use mamutesql_core::ddl::ColumnDef;
use mamutesql_core::driver::DriverError;
use mamutesql_core::duplicate_code::ForeignTableDef;
use tokio_postgres::Row;

const TABLE: &str = "select c.oid, s.srvname::text, f.ftoptions from pg_foreign_table f \
     join pg_class c on c.oid = f.ftrelid join pg_namespace n on n.oid = c.relnamespace \
     join pg_foreign_server s on s.oid = f.ftserver where n.nspname = $1 and c.relname = $2";
const COLUMNS: &str = "select a.attname::text, format_type(a.atttypid, a.atttypmod), \
     a.attnotnull, pg_get_expr(d.adbin, d.adrelid), a.attfdwoptions \
     from pg_attribute a left join pg_attrdef d on d.adrelid = a.attrelid and d.adnum = a.attnum \
     where a.attrelid = $1 and a.attnum > 0 and not a.attisdropped order by a.attnum";

fn column_from(row: &Row) -> (ColumnDef, Vec<String>) {
    let column = ColumnDef {
        name: row.get(0),
        type_name: row.get(1),
        not_null: row.get(2),
        default: row.get(3),
        identity: None,
        generated: None,
    };
    let options: Option<Vec<String>> = row.get(4);
    (column, options.unwrap_or_default())
}

impl PgSession {
    pub(crate) async fn foreign_table_definition(
        &self,
        schema: &str,
        name: &str,
    ) -> Result<ForeignTableDef, DriverError> {
        let failed = |error| driver_error("foreign_table_definition", &error);
        let tables = self.client.query(TABLE, &[&schema, &name]).await;
        let tables = tables.map_err(failed)?;
        let table = tables.first().ok_or_else(|| DriverError {
            operation: "foreign_table_definition",
            reason: format!("foreign table {schema}.{name} not found"),
        })?;
        let oid: u32 = table.get(0);
        let columns = self.client.query(COLUMNS, &[&oid]).await.map_err(failed)?;
        let options: Option<Vec<String>> = table.get(2);
        Ok(ForeignTableDef {
            server: table.get(1),
            options: options.unwrap_or_default(),
            columns: columns.iter().map(column_from).collect(),
        })
    }
}
