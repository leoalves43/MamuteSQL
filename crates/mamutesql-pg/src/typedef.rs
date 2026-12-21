//! Reads sequences and user-defined types from the catalog and renders their scripts.
use crate::session::{driver_error, PgSession};
use mamutesql_core::ddl::{qualified, Script};
use mamutesql_core::driver::{DriverError, ObjectKind};
use mamutesql_core::typedef::{
    composite_ddl, domain_ddl, enum_ddl, sequence_ddl, DomainDef, SequenceDef,
};
use tokio_postgres::Row;

const SEQUENCE_FROM_10: &str =
    "select data_type::text, start_value, increment_by, min_value, max_value, cache_size, cycle \
     from pg_sequences where schemaname = $1 and sequencename = $2";
const DOMAIN: &str =
    "select format_type(t.typbasetype, t.typtypmod), t.typdefault, t.typnotnull, t.oid \
     from pg_type t join pg_namespace n on n.oid = t.typnamespace \
     where n.nspname = $1 and t.typname = $2 and t.typtype = 'd'";
const DOMAIN_CHECKS: &str =
    "select conname::text, pg_get_constraintdef(oid, true) from pg_constraint \
     where contypid = $1 and contype = 'c' order by conname";
const ENUM_LABELS: &str =
    "select e.enumlabel::text from pg_enum e join pg_type t on t.oid = e.enumtypid \
     join pg_namespace n on n.oid = t.typnamespace where n.nspname = $1 and t.typname = $2 \
     order by e.enumsortorder";
const COMPOSITE_ATTRIBUTES: &str = "select a.attname::text, format_type(a.atttypid, a.atttypmod) \
     from pg_attribute a join pg_type t on t.typrelid = a.attrelid \
     join pg_namespace n on n.oid = t.typnamespace \
     where n.nspname = $1 and t.typname = $2 and a.attnum > 0 and not a.attisdropped order by a.attnum";

fn missing(kind: ObjectKind, schema: &str, name: &str) -> DriverError {
    DriverError {
        operation: "object_ddl",
        reason: format!("{kind:?} {schema}.{name} not found; expected an existing object"),
    }
}

impl PgSession {
    pub(crate) async fn type_or_sequence_ddl(
        &self,
        schema: &str,
        name: &str,
        kind: ObjectKind,
    ) -> Result<Script, DriverError> {
        self.type_or_sequence_ddl_as(schema, name, kind, (schema, name))
            .await
    }

    /// The CREATE script of `schema.name`, written for `target` (spec 009 copies).
    pub(crate) async fn type_or_sequence_ddl_as(
        &self,
        schema: &str,
        name: &str,
        kind: ObjectKind,
        target: (&str, &str),
    ) -> Result<Script, DriverError> {
        match kind {
            ObjectKind::Sequence => self.sequence_script(schema, name, target).await,
            ObjectKind::Domain => self.domain_script(schema, name, target).await,
            ObjectKind::EnumType => self.enum_script(schema, name, target).await,
            _ => self.composite_script(schema, name, target).await,
        }
    }

    async fn rows(&self, sql: &str, schema: &str, name: &str) -> Result<Vec<Row>, DriverError> {
        self.client
            .query(sql, &[&schema, &name])
            .await
            .map_err(|error| driver_error("object_ddl", &error))
    }

    async fn sequence_script(
        &self,
        schema: &str,
        name: &str,
        target: (&str, &str),
    ) -> Result<Script, DriverError> {
        let mut def = if self.version().has_sequence_catalog() {
            self.sequence_from_view(schema, name).await?
        } else {
            self.sequence_from_relation(schema, name).await?
        };
        (def.schema, def.name) = (target.0.into(), target.1.into());
        Ok(sequence_ddl(&def))
    }

    async fn sequence_from_view(
        &self,
        schema: &str,
        name: &str,
    ) -> Result<SequenceDef, DriverError> {
        let rows = self.rows(SEQUENCE_FROM_10, schema, name).await?;
        let row = rows
            .first()
            .ok_or_else(|| missing(ObjectKind::Sequence, schema, name))?;
        Ok(SequenceDef {
            schema: schema.into(),
            name: name.into(),
            data_type: row.get(0),
            start: row.get(1),
            increment: row.get(2),
            min: row.get(3),
            max: row.get(4),
            cache: row.get(5),
            cycle: row.get(6),
        })
    }

    /// Before 10 the sequence's own relation holds its settings.
    async fn sequence_from_relation(
        &self,
        schema: &str,
        name: &str,
    ) -> Result<SequenceDef, DriverError> {
        let sql = format!(
            "select start_value, increment_by, min_value, max_value, cache_value, is_cycled from {}",
            qualified(schema, name)
        );
        let rows = self
            .client
            .query(&sql, &[])
            .await
            .map_err(|error| driver_error("object_ddl", &error))?;
        let row = rows
            .first()
            .ok_or_else(|| missing(ObjectKind::Sequence, schema, name))?;
        Ok(SequenceDef {
            schema: schema.into(),
            name: name.into(),
            data_type: "bigint".into(),
            start: row.get(0),
            increment: row.get(1),
            min: row.get(2),
            max: row.get(3),
            cache: row.get(4),
            cycle: row.get(5),
        })
    }

    async fn domain_script(
        &self,
        schema: &str,
        name: &str,
        target: (&str, &str),
    ) -> Result<Script, DriverError> {
        let rows = self.rows(DOMAIN, schema, name).await?;
        let row = rows
            .first()
            .ok_or_else(|| missing(ObjectKind::Domain, schema, name))?;
        let oid: u32 = row.get(3);
        let checks = self
            .client
            .query(DOMAIN_CHECKS, &[&oid])
            .await
            .map_err(|error| driver_error("object_ddl", &error))?;
        Ok(domain_ddl(&DomainDef {
            schema: target.0.into(),
            name: target.1.into(),
            base_type: row.get(0),
            default: row.get(1),
            not_null: row.get(2),
            checks: checks.iter().map(|c| (c.get(0), c.get(1))).collect(),
        }))
    }

    async fn enum_script(
        &self,
        schema: &str,
        name: &str,
        target: (&str, &str),
    ) -> Result<Script, DriverError> {
        let rows = self.rows(ENUM_LABELS, schema, name).await?;
        let labels: Vec<String> = rows.iter().map(|row| row.get(0)).collect();
        Ok(enum_ddl(target.0, target.1, &labels))
    }

    async fn composite_script(
        &self,
        schema: &str,
        name: &str,
        target: (&str, &str),
    ) -> Result<Script, DriverError> {
        let rows = self.rows(COMPOSITE_ATTRIBUTES, schema, name).await?;
        let attributes: Vec<(String, String)> =
            rows.iter().map(|row| (row.get(0), row.get(1))).collect();
        Ok(composite_ddl(target.0, target.1, &attributes))
    }
}
