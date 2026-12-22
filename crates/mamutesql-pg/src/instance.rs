//! Instance-wide views: running backends, who blocks whom, and prepared transactions.
//! pg_blocking_pids and wait_event_type exist since 9.6, our minimum.
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::{BackendActivity, DriverError, PreparedTransaction};
use mamutesql_core::sql_log::Origin;

const ACTIVITY: &str = "select a.pid, a.usename::text, a.datname::text, a.application_name::text, \
     a.client_addr::text, a.state::text, \
     case when a.wait_event_type is null then null else a.wait_event_type || ':' || coalesce(a.wait_event, '') end, \
     coalesce(a.query, ''), extract(epoch from now() - a.query_start)::float8, pg_blocking_pids(a.pid) \
     from pg_stat_activity a where a.pid <> pg_backend_pid() order by a.query_start nulls last";

const PREPARED: &str = "select p.gid::text, p.owner::text, p.database::text, p.prepared::text \
     from pg_prepared_xacts p order by p.prepared";

impl PgSession {
    /// Backends other than this connection itself, oldest query first.
    pub async fn list_activity(&self) -> Result<Vec<BackendActivity>, DriverError> {
        let rows = self
            .client
            .tagged(Origin::Instance)
            .query(ACTIVITY, &[])
            .await
            .map_err(|error| driver_error("list_activity", &error))?;
        Ok(rows
            .iter()
            .map(|row| BackendActivity {
                pid: row.get(0),
                user: row.get(1),
                database: row.get(2),
                application: row.get(3),
                client: row.get(4),
                state: row.get(5),
                wait: row.get(6),
                query: row.get(7),
                query_seconds: row.get(8),
                blocked_by: row.get(9),
            })
            .collect())
    }

    pub async fn list_prepared_transactions(
        &self,
    ) -> Result<Vec<PreparedTransaction>, DriverError> {
        let rows = self
            .client
            .tagged(Origin::Instance)
            .query(PREPARED, &[])
            .await
            .map_err(|error| driver_error("list_prepared_transactions", &error))?;
        Ok(rows
            .iter()
            .map(|row| PreparedTransaction {
                gid: row.get(0),
                owner: row.get(1),
                database: row.get(2),
                prepared_at: row.get(3),
            })
            .collect())
    }

    /// `terminate` ends the connection; otherwise only the running query is cancelled.
    /// Returns false when the server did not signal anything (the pid is gone or not ours to touch).
    pub async fn signal_backend(&self, pid: i32, terminate: bool) -> Result<bool, DriverError> {
        let function = if terminate {
            "pg_terminate_backend"
        } else {
            "pg_cancel_backend"
        };
        let rows = self
            .client
            .tagged(Origin::Instance)
            .query(&format!("select {function}($1)"), &[&pid])
            .await
            .map_err(|error| driver_error("signal_backend", &error))?;
        Ok(rows.first().is_some_and(|row| row.get::<_, bool>(0)))
    }
}
