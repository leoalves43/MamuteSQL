//! Catalog browsing. Queries are our own and branch on server version
//! (9.6 has no `prokind`; procedures start at 11; partitioned tables at 10).
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::{CatalogObject, DriverError, ObjectKind};
use tokio_postgres::Row;

const DATABASES: &str =
    "select datname from pg_database where datallowconn and not datistemplate order by 1";
const SCHEMAS: &str = "select nspname from pg_namespace where nspname !~ '^pg_' and nspname <> 'information_schema' order by 1";
const RELATIONS: &str = "select c.relname, c.relkind::text from pg_class c join pg_namespace n on n.oid = c.relnamespace \
     where n.nspname = $1 and c.relkind in ('r', 'p', 'v', 'm', 'S', 'f') order by 1";
// Array types (_name) are typtype 'b' and standalone composites are the ones whose pg_class is 'c'.
const TYPES: &str = "select t.typname::text, case t.typtype when 'd' then 'domain' when 'e' then 'enum_type' else 'composite_type' end \
     from pg_type t join pg_namespace n on n.oid = t.typnamespace \
     where n.nspname = $1 and (t.typtype in ('d', 'e') or (t.typtype = 'c' and exists \
       (select 1 from pg_class c where c.oid = t.typrelid and c.relkind = 'c'))) order by 1";
// DISTINCT: overloads share a name, the UI keys rows by it and object_ddl returns every overload.
const ROUTINES_FROM_11: &str =
    "select distinct p.proname, case p.prokind when 'p' then 'procedure' else 'function' end \
     from pg_proc p join pg_namespace n on n.oid = p.pronamespace \
     where n.nspname = $1 and p.prokind in ('f', 'p') order by 1";
const FUNCTIONS_BEFORE_11: &str =
    "select distinct p.proname, 'function' from pg_proc p join pg_namespace n on n.oid = p.pronamespace \
     where n.nspname = $1 and not p.proisagg order by 1";

pub(crate) fn kind_from_code(code: &str) -> Option<ObjectKind> {
    match code {
        "r" | "p" => Some(ObjectKind::Table),
        "v" => Some(ObjectKind::View),
        "m" => Some(ObjectKind::MaterializedView),
        "S" => Some(ObjectKind::Sequence),
        "f" => Some(ObjectKind::ForeignTable),
        "function" => Some(ObjectKind::Function),
        "procedure" => Some(ObjectKind::Procedure),
        "domain" => Some(ObjectKind::Domain),
        "enum_type" => Some(ObjectKind::EnumType),
        "composite_type" => Some(ObjectKind::CompositeType),
        _ => None,
    }
}

impl PgSession {
    pub async fn list_databases(&self) -> Result<Vec<String>, DriverError> {
        let rows = self
            .client
            .query(DATABASES, &[])
            .await
            .map_err(|error| driver_error("list_databases", &error))?;
        Ok(rows.iter().map(|row| row.get::<_, String>(0)).collect())
    }

    pub async fn list_schemas(&self) -> Result<Vec<String>, DriverError> {
        let rows = self
            .client
            .query(SCHEMAS, &[])
            .await
            .map_err(|error| driver_error("list_schemas", &error))?;
        Ok(rows.iter().map(|row| row.get::<_, String>(0)).collect())
    }

    /// Relations first, then routines, then types; each group sorted by name.
    pub async fn list_objects(&self, schema: &str) -> Result<Vec<CatalogObject>, DriverError> {
        let routines = if self.version().has_procedures() {
            ROUTINES_FROM_11
        } else {
            FUNCTIONS_BEFORE_11
        };
        let mut objects = self.objects_from(RELATIONS, schema).await?;
        objects.extend(self.objects_from(routines, schema).await?);
        objects.extend(self.objects_from(TYPES, schema).await?);
        Ok(objects)
    }

    async fn objects_from(
        &self,
        sql: &str,
        schema: &str,
    ) -> Result<Vec<CatalogObject>, DriverError> {
        let rows = self
            .client
            .query(sql, &[&schema])
            .await
            .map_err(|error| driver_error("list_objects", &error))?;
        Ok(rows
            .iter()
            .filter_map(|row| to_object(row, schema))
            .collect())
    }
}

fn to_object(row: &Row, schema: &str) -> Option<CatalogObject> {
    let kind = kind_from_code(&row.get::<_, String>(1))?;
    Some(CatalogObject {
        schema: schema.to_string(),
        name: row.get::<_, String>(0),
        kind,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relkind_codes_map_to_kinds_and_unknown_is_skipped() {
        assert_eq!(kind_from_code("r"), Some(ObjectKind::Table));
        assert_eq!(kind_from_code("p"), Some(ObjectKind::Table));
        assert_eq!(kind_from_code("m"), Some(ObjectKind::MaterializedView));
        assert_eq!(kind_from_code("procedure"), Some(ObjectKind::Procedure));
        assert_eq!(kind_from_code("i"), None);
    }
}
