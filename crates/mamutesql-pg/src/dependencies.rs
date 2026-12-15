//! Dependency walk over relations: views reference what they select from (pg_rewrite), and a
//! foreign key makes one table depend on another. Cycles are cut by tracking the path.
use crate::catalog::kind_from_code;
use crate::session::{driver_error, PgSession};
use mamutesql_core::ddl::qualified;
use mamutesql_core::driver::{DependencyDirection, DependencyNode, DriverError};

pub const MAX_DEPTH: i32 = 6;

/// `{child}` is the relation reached by one step; `{parent}` the one we step from.
const WALK: &str = "with recursive edges(dependent, referenced) as ( \
       select v.oid, d.refobjid from pg_depend d \
         join pg_rewrite r on r.oid = d.objid and d.classid = 'pg_rewrite'::regclass \
         join pg_class v on v.oid = r.ev_class \
         where d.refclassid = 'pg_class'::regclass and d.refobjid <> v.oid \
       union \
       select conrelid, confrelid from pg_constraint where contype = 'f' and conrelid <> confrelid \
     ), walk(oid, depth, path, labels) as ( \
       select $1::oid, 0, array[$1::oid], array[''::text collate \"C\"] \
       union all \
       select e.{child}, w.depth + 1, w.path || e.{child}, w.labels || (n.nspname::text || '.' || c.relname::text) \
         from walk w join edges e on e.{parent} = w.oid \
         join pg_class c on c.oid = e.{child} join pg_namespace n on n.oid = c.relnamespace \
         where w.depth < $2 and not e.{child} = any(w.path) \
     ) \
     select n.nspname::text, c.relname::text, c.relkind::text, w.depth \
       from walk w join pg_class c on c.oid = w.oid join pg_namespace n on n.oid = c.relnamespace \
       where w.depth > 0 order by w.labels";

impl PgSession {
    /// Relations `schema.name` is used by or depends on, down to `depth` levels (capped at 6).
    pub async fn dependency_tree(
        &self,
        schema: &str,
        name: &str,
        direction: DependencyDirection,
        depth: i32,
    ) -> Result<Vec<DependencyNode>, DriverError> {
        let target = qualified(schema, name);
        let oid = self.relation_oid(&target).await?;
        let (child, parent) = match direction {
            DependencyDirection::UsedBy => ("dependent", "referenced"),
            DependencyDirection::DependsOn => ("referenced", "dependent"),
        };
        let sql = WALK.replace("{child}", child).replace("{parent}", parent);
        let rows = self
            .client
            .query(&sql, &[&oid, &depth.clamp(1, MAX_DEPTH)])
            .await
            .map_err(|error| driver_error("dependency_tree", &error))?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                Some(DependencyNode {
                    schema: row.get(0),
                    name: row.get(1),
                    kind: kind_from_code(&row.get::<_, String>(2))?,
                    depth: row.get(3),
                })
            })
            .collect())
    }

    async fn relation_oid(&self, qualified_name: &str) -> Result<u32, DriverError> {
        let rows = self
            .client
            .query("select to_regclass($1)::oid", &[&qualified_name])
            .await
            .map_err(|error| driver_error("dependency_tree", &error))?;
        rows.first()
            .and_then(|row| row.get::<_, Option<u32>>(0))
            .ok_or_else(|| DriverError {
                operation: "dependency_tree",
                reason: format!(
                    "relation {qualified_name} not found; expected an existing table or view"
                ),
            })
    }
}
