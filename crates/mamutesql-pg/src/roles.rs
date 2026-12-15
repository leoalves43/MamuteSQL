//! Reads roles and object privileges from the catalog (pg_roles exists since 8.1, aclexplode 9.0).
use crate::session::{driver_error, PgSession};
use mamutesql_core::ddl::qualified;
use mamutesql_core::driver::{DriverError, PrivilegeGrant};
use mamutesql_core::roles::RoleDef;

const ROLES: &str =
    "select r.rolname::text, r.rolcanlogin, r.rolsuper, r.rolcreatedb, r.rolcreaterole, \
     coalesce((select array_agg(g.rolname::text order by g.rolname) from pg_auth_members m \
               join pg_roles g on g.oid = m.roleid where m.member = r.oid), '{}') \
     from pg_roles r where r.rolname !~ '^pg_' order by 1";
// A NULL relacl means the owner's default privileges, which acldefault spells out.
const PRIVILEGES: &str = "select coalesce(r.rolname::text, 'PUBLIC'), a.privilege_type::text, a.is_grantable \
     from pg_class c join pg_namespace n on n.oid = c.relnamespace, \
     aclexplode(coalesce(c.relacl, acldefault(case c.relkind when 'S' then 's'::\"char\" else 'r'::\"char\" end, c.relowner))) a \
     left join pg_roles r on r.oid = a.grantee \
     where n.nspname = $1 and c.relname = $2 order by 1, 2";

impl PgSession {
    pub async fn list_roles(&self) -> Result<Vec<RoleDef>, DriverError> {
        let rows = self
            .client
            .query(ROLES, &[])
            .await
            .map_err(|error| driver_error("list_roles", &error))?;
        Ok(rows
            .iter()
            .map(|row| RoleDef {
                name: row.get(0),
                can_login: row.get(1),
                superuser: row.get(2),
                create_db: row.get(3),
                create_role: row.get(4),
                member_of: row.get(5),
            })
            .collect())
    }

    pub async fn object_privileges(
        &self,
        schema: &str,
        name: &str,
    ) -> Result<Vec<PrivilegeGrant>, DriverError> {
        let rows = self
            .client
            .query(PRIVILEGES, &[&schema, &name])
            .await
            .map_err(|error| driver_error("object_privileges", &error))?;
        if rows.is_empty() && !self.relation_exists(schema, name).await? {
            return Err(DriverError {
                operation: "object_privileges",
                reason: format!(
                    "relation {} not found; expected an existing table, view or sequence",
                    qualified(schema, name)
                ),
            });
        }
        Ok(rows
            .iter()
            .map(|row| PrivilegeGrant {
                grantee: row.get(0),
                privilege: row.get(1),
                grantable: row.get(2),
            })
            .collect())
    }

    async fn relation_exists(&self, schema: &str, name: &str) -> Result<bool, DriverError> {
        let rows = self
            .client
            .query(
                "select to_regclass($1) is not null",
                &[&qualified(schema, name)],
            )
            .await
            .map_err(|error| driver_error("object_privileges", &error))?;
        Ok(rows.first().is_some_and(|row| row.get::<_, bool>(0)))
    }
}
