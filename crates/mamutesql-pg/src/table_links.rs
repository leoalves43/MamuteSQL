//! Spec 018: the foreign keys of one table, in both directions, for the master-detail panel.
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::DriverError;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkDirection {
    /// Another table points at this one: its rows are this row's children.
    Incoming,
    /// This table points at another one: that row is this row's parent.
    Outgoing,
}

/// A foreign key as the panel needs it: both ends and the paired columns in key order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TableLink {
    pub name: String,
    pub direction: LinkDirection,
    pub child_schema: String,
    pub child_table: String,
    pub child_columns: Vec<String>,
    pub parent_schema: String,
    pub parent_table: String,
    pub parent_columns: Vec<String>,
}

// Column names in key order: the position inside conkey/confkey is what pairs them up.
const LINKS: &str = "select k.conname::text, n.nspname::text, c.relname::text, \
    array(select a.attname::text from unnest(k.conkey) with ordinality as u(attnum, ord) \
          join pg_attribute a on a.attrelid = k.conrelid and a.attnum = u.attnum order by u.ord), \
    tn.nspname::text, tc.relname::text, \
    array(select a.attname::text from unnest(k.confkey) with ordinality as u(attnum, ord) \
          join pg_attribute a on a.attrelid = k.confrelid and a.attnum = u.attnum order by u.ord) \
    from pg_constraint k join pg_class c on c.oid = k.conrelid \
    join pg_namespace n on n.oid = c.relnamespace \
    join pg_class tc on tc.oid = k.confrelid join pg_namespace tn on tn.oid = tc.relnamespace \
    where k.contype = 'f' and ((n.nspname = $1 and c.relname = $2) \
        or (tn.nspname = $1 and tc.relname = $2)) \
    order by n.nspname, c.relname, k.conname";

impl PgSession {
    /// Every foreign key that leaves or reaches `schema.table`. A key from the table to itself
    /// is listed once in each direction, since its rows are both parents and children.
    pub async fn table_links(
        &self,
        schema: &str,
        table: &str,
    ) -> Result<Vec<TableLink>, DriverError> {
        let rows = self
            .client
            .query(LINKS, &[&schema, &table])
            .await
            .map_err(|error| driver_error("table_links", &error))?;
        let mut links = Vec::new();
        for row in &rows {
            let link = |direction| TableLink {
                name: row.get(0),
                direction,
                child_schema: row.get(1),
                child_table: row.get(2),
                child_columns: row.get(3),
                parent_schema: row.get(4),
                parent_table: row.get(5),
                parent_columns: row.get(6),
            };
            let (from_here, to_here) = (
                row.get::<_, String>(1) == schema && row.get::<_, String>(2) == table,
                row.get::<_, String>(4) == schema && row.get::<_, String>(5) == table,
            );
            if from_here {
                links.push(link(LinkDirection::Outgoing));
            }
            if to_here {
                links.push(link(LinkDirection::Incoming));
            }
        }
        Ok(links)
    }
}
