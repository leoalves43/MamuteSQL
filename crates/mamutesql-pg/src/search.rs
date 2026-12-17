//! Metadata search across every user schema: objects by name, and columns by name.
use crate::catalog::kind_from_code;
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::{contains_pattern, DriverError, MetadataHit};
use tokio_postgres::Row;

const USER_SCHEMAS: &str = "n.nspname !~ '^pg_' and n.nspname <> 'information_schema'";

fn relations_sql() -> String {
    format!(
        "select n.nspname::text, c.relname::text, c.relkind::text, null::text from pg_class c \
         join pg_namespace n on n.oid = c.relnamespace \
         where {USER_SCHEMAS} and c.relkind in ('r', 'p', 'v', 'm', 'S', 'f') and c.relname ilike $1"
    )
}

fn columns_sql() -> String {
    format!(
        "select n.nspname::text, c.relname::text, c.relkind::text, a.attname::text from pg_attribute a \
         join pg_class c on c.oid = a.attrelid join pg_namespace n on n.oid = c.relnamespace \
         where {USER_SCHEMAS} and c.relkind in ('r', 'p', 'v', 'm', 'f') \
         and a.attnum > 0 and not a.attisdropped and a.attname ilike $1"
    )
}

/// 9.6 has no `prokind`, and its aggregates must be skipped by `proisagg`.
fn routines_sql(has_procedures: bool) -> String {
    let (kind, filter) = if has_procedures {
        (
            "case p.prokind when 'p' then 'procedure' else 'function' end",
            "p.prokind in ('f', 'p')",
        )
    } else {
        ("'function'", "not p.proisagg")
    };
    format!(
        "select distinct n.nspname::text, p.proname::text, {kind}, null::text from pg_proc p \
         join pg_namespace n on n.oid = p.pronamespace \
         where {USER_SCHEMAS} and {filter} and p.proname ilike $1"
    )
}

fn types_sql() -> String {
    format!(
        "select n.nspname::text, t.typname::text, case t.typtype when 'd' then 'domain' \
         when 'e' then 'enum_type' else 'composite_type' end, null::text from pg_type t \
         join pg_namespace n on n.oid = t.typnamespace \
         where {USER_SCHEMAS} and t.typname ilike $1 and (t.typtype in ('d', 'e') or (t.typtype = 'c' \
         and exists (select 1 from pg_class c where c.oid = t.typrelid and c.relkind = 'c')))"
    )
}

fn to_hit(row: &Row) -> Option<MetadataHit> {
    Some(MetadataHit {
        schema: row.get(0),
        name: row.get(1),
        kind: kind_from_code(&row.get::<_, String>(2))?,
        column: row.get(3),
    })
}

impl PgSession {
    /// Objects and columns whose name contains `text`, ordered by schema then name, at most `limit`.
    pub async fn search_metadata(
        &self,
        text: &str,
        limit: i64,
    ) -> Result<Vec<MetadataHit>, DriverError> {
        let union = [
            relations_sql(),
            columns_sql(),
            routines_sql(self.version().has_procedures()),
            types_sql(),
        ]
        .join(" union all ");
        let sql = format!("{union} order by 1, 2, 4 nulls first limit $2");
        let rows = self
            .client
            .query(&sql, &[&contains_pattern(text), &limit])
            .await
            .map_err(|error| driver_error("search_metadata", &error))?;
        Ok(rows.iter().filter_map(to_hit).collect())
    }
}
