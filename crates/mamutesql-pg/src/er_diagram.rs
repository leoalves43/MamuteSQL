//! Spec 016: the tables of one schema and the foreign keys between them, for the ER diagram.
//! Reads the catalog only.
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::DriverError;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErColumn {
    pub name: String,
    pub type_name: String,
    pub primary_key: bool,
    pub foreign_key: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErTable {
    pub name: String,
    /// `table`, `view` or `matview`.
    pub kind: String,
    pub columns: Vec<ErColumn>,
}

/// A foreign key: `from_table(from_columns)` points at `to_schema.to_table(to_columns)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErLink {
    pub name: String,
    pub from_table: String,
    pub from_columns: Vec<String>,
    pub to_schema: String,
    pub to_table: String,
    pub to_columns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErDiagram {
    pub schema: String,
    pub tables: Vec<ErTable>,
    pub links: Vec<ErLink>,
}

const COLUMNS: &str = "select c.relname::text, a.attname::text, \
    format_type(a.atttypid, a.atttypmod), \
    exists (select 1 from pg_constraint k where k.conrelid = c.oid and k.contype = 'p' \
            and a.attnum = any (k.conkey)), \
    exists (select 1 from pg_constraint k where k.conrelid = c.oid and k.contype = 'f' \
            and a.attnum = any (k.conkey)), \
    case c.relkind when 'v' then 'view' when 'm' then 'matview' else 'table' end \
    from pg_class c join pg_namespace n on n.oid = c.relnamespace \
    join pg_attribute a on a.attrelid = c.oid and a.attnum > 0 and not a.attisdropped \
    where n.nspname = $1 and c.relkind::text = any ($2) order by c.relname, a.attnum";

// Column names in key order: the position inside conkey/confkey is what pairs them up.
const LINKS: &str = "select k.conname::text, c.relname::text, tn.nspname::text, tc.relname::text, \
    array(select a.attname::text from unnest(k.conkey) with ordinality as u(attnum, ord) \
          join pg_attribute a on a.attrelid = k.conrelid and a.attnum = u.attnum order by u.ord), \
    array(select a.attname::text from unnest(k.confkey) with ordinality as u(attnum, ord) \
          join pg_attribute a on a.attrelid = k.confrelid and a.attnum = u.attnum order by u.ord) \
    from pg_constraint k join pg_class c on c.oid = k.conrelid \
    join pg_namespace n on n.oid = c.relnamespace \
    join pg_class tc on tc.oid = k.confrelid join pg_namespace tn on tn.oid = tc.relnamespace \
    where k.contype = 'f' and n.nspname = $1 order by c.relname, k.conname";

impl PgSession {
    /// Every table of `schema` with its columns, and every foreign key leaving those tables.
    pub async fn er_diagram(&self, schema: &str) -> Result<ErDiagram, DriverError> {
        self.relations(schema, &["r", "p"]).await
    }

    /// As [`Self::er_diagram`], plus views and materialized views (spec 022: the query builder).
    /// `session.query_catalog("public").await`
    pub async fn query_catalog(&self, schema: &str) -> Result<ErDiagram, DriverError> {
        self.relations(schema, &["r", "p", "v", "m"]).await
    }

    async fn relations(&self, schema: &str, relkinds: &[&str]) -> Result<ErDiagram, DriverError> {
        let columns = self
            .client
            .query(COLUMNS, &[&schema, &relkinds])
            .await
            .map_err(|error| driver_error("er_diagram", &error))?;
        let links = self
            .client
            .query(LINKS, &[&schema])
            .await
            .map_err(|error| driver_error("er_diagram", &error))?;
        let mut tables: Vec<ErTable> = Vec::new();
        for row in &columns {
            let table: String = row.get(0);
            if tables.last().is_none_or(|last| last.name != table) {
                tables.push(ErTable {
                    name: table,
                    kind: row.get(5),
                    columns: vec![],
                });
            }
            tables
                .last_mut()
                .expect("just pushed")
                .columns
                .push(ErColumn {
                    name: row.get(1),
                    type_name: row.get(2),
                    primary_key: row.get(3),
                    foreign_key: row.get(4),
                });
        }
        Ok(ErDiagram {
            schema: schema.to_string(),
            tables,
            links: links
                .iter()
                .map(|row| ErLink {
                    name: row.get(0),
                    from_table: row.get(1),
                    to_schema: row.get(2),
                    to_table: row.get(3),
                    from_columns: row.get(4),
                    to_columns: row.get(5),
                })
                .collect(),
        })
    }
}
