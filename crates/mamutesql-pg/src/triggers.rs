//! Reads a table's own triggers (spec 012); the ones behind foreign keys are internal.
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::DriverError;
use mamutesql_core::trigger_sql::{describe_type, TriggerInfo};
use tokio_postgres::Row;

const TRIGGERS: &str = "select t.tgname::text, pg_get_triggerdef(t.oid), t.tgtype::int4, \
     t.tgenabled::text, pn.nspname || '.' || p.proname from pg_trigger t \
     join pg_class c on c.oid = t.tgrelid join pg_namespace n on n.oid = c.relnamespace \
     join pg_proc p on p.oid = t.tgfoid join pg_namespace pn on pn.oid = p.pronamespace \
     where n.nspname = $1 and c.relname = $2 and c.relkind in ('r', 'p') \
     and not t.tgisinternal order by 1";

fn trigger_from(row: &Row) -> TriggerInfo {
    let (timing, events) = describe_type(row.get(2));
    TriggerInfo {
        name: row.get(0),
        definition: row.get(1),
        timing,
        events,
        function: row.get(4),
        enabled: row.get::<_, String>(3) != "D",
    }
}

impl PgSession {
    pub async fn table_triggers(
        &self,
        schema: &str,
        name: &str,
    ) -> Result<Vec<TriggerInfo>, DriverError> {
        let rows = self
            .client
            .query(TRIGGERS, &[&schema, &name])
            .await
            .map_err(|error| driver_error("table_triggers", &error))?;
        Ok(rows.iter().map(trigger_from).collect())
    }
}
