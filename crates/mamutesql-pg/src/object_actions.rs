//! Duplicate, rename and drop of one schema object (spec 009): build the script, then apply it.
use crate::session::{driver_error, PgSession};
use mamutesql_core::ddl::{DuplicateOptions, Script};
use mamutesql_core::driver::{DriverError, ObjectKind};
use mamutesql_core::duplicate_code::{copy_foreign_table, copy_routines, copy_view};
use mamutesql_core::object_sql::{drop_script, is_routine, rename_script};
use mamutesql_core::trigger_sql::{repoint_trigger, trigger_statements};
use serde::Deserialize;
use tokio_postgres::error::SqlState;

const MAX_IDENTIFIER_BYTES: usize = 63;

/// What to do with the object. `signature` picks one overload of a routine; `None` means all.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ObjectChange {
    Duplicate {
        target_schema: String,
        new_name: String,
        include_data: bool,
        include_foreign_keys: bool,
        include_triggers: bool,
    },
    Rename {
        new_name: String,
        signature: Option<String>,
    },
    Drop {
        cascade: bool,
        signature: Option<String>,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub struct ObjectRequest {
    pub schema: String,
    pub name: String,
    pub kind: ObjectKind,
    pub change: ObjectChange,
}

fn problem(reason: String) -> DriverError {
    DriverError {
        operation: "change_object",
        reason,
    }
}

fn check_name(new_name: &str) -> Result<(), DriverError> {
    if new_name.trim().is_empty() || new_name.len() > MAX_IDENTIFIER_BYTES {
        return Err(problem(format!(
            "invalid new name {new_name:?}; expected 1 to {MAX_IDENTIFIER_BYTES} bytes"
        )));
    }
    Ok(())
}

/// The server's message plus its detail, which is where dependent objects are listed.
fn with_detail(error: &tokio_postgres::Error) -> DriverError {
    let mut failure = driver_error("change_object", error);
    if let Some(detail) = error.as_db_error().and_then(|db| db.detail()) {
        failure.reason = format!("{}\n{detail}", failure.reason);
    }
    failure
}

impl PgSession {
    /// Argument lists of a routine's overloads, e.g. `["a integer", "a text"]`.
    pub async fn routine_signatures(
        &self,
        schema: &str,
        name: &str,
        kind: ObjectKind,
    ) -> Result<Vec<String>, DriverError> {
        let select = "pg_get_function_identity_arguments(p.oid)";
        self.routine_column(select, schema, name, kind).await
    }

    async fn routine_column(
        &self,
        select: &str,
        schema: &str,
        name: &str,
        kind: ObjectKind,
    ) -> Result<Vec<String>, DriverError> {
        let filter = match (self.version().has_procedures(), kind) {
            (false, _) => "not p.proisagg",
            (true, ObjectKind::Procedure) => "p.prokind = 'p'",
            (true, _) => "p.prokind in ('f', 'w')",
        };
        let sql = format!(
            "select {select} from pg_proc p join pg_namespace n on n.oid = p.pronamespace \
             where n.nspname = $1 and p.proname = $2 and {filter} order by p.oid"
        );
        let rows = self
            .client
            .query(&sql, &[&schema, &name])
            .await
            .map_err(|error| driver_error("change_object", &error))?;
        if rows.is_empty() {
            return Err(problem(format!("routine {schema}.{name} not found")));
        }
        Ok(rows.iter().map(|row| row.get(0)).collect())
    }

    /// The script of `request`, for the user to read. Nothing is executed.
    pub async fn change_script(&self, request: &ObjectRequest) -> Result<Script, DriverError> {
        let (schema, name, kind) = (&request.schema, &request.name, request.kind);
        match &request.change {
            ObjectChange::Duplicate {
                target_schema,
                new_name,
                include_data,
                include_foreign_keys,
                include_triggers,
            } => {
                check_name(new_name)?;
                if (schema, name) == (target_schema, new_name) {
                    return Err(problem(format!(
                        "target {schema}.{name} is the source itself; choose another name"
                    )));
                }
                let options = DuplicateOptions {
                    include_data: *include_data,
                    include_foreign_keys: *include_foreign_keys,
                };
                let target = (target_schema.as_str(), new_name.as_str());
                let mut script = self
                    .copy_script(schema, name, kind, target, options)
                    .await?;
                if *include_triggers && kind == ObjectKind::Table {
                    self.copy_triggers(&mut script, (schema, name), target)
                        .await?;
                }
                Ok(script)
            }
            ObjectChange::Rename {
                new_name,
                signature,
            } => {
                check_name(new_name)?;
                let signatures = self.chosen(request, signature).await?;
                let sql = rename_script(kind, schema, name, new_name, &signatures);
                Ok(Script { sql, notes: vec![] })
            }
            ObjectChange::Drop { cascade, signature } => {
                let signatures = self.chosen(request, signature).await?;
                let sql = drop_script(kind, schema, name, &signatures, *cascade);
                Ok(Script { sql, notes: vec![] })
            }
        }
    }

    /// Appended after any copied rows, so they do not fire while copying.
    async fn copy_triggers(
        &self,
        script: &mut Script,
        source: (&str, &str),
        target: (&str, &str),
    ) -> Result<(), DriverError> {
        let mut copies = Vec::new();
        for trigger in self.table_triggers(source.0, source.1).await? {
            let copy = repoint_trigger(&trigger, source, target)
                .ok_or_else(|| problem(format!("cannot copy trigger: {:?}", trigger.definition)))?;
            copies.push(copy);
        }
        let statements = trigger_statements(target.0, target.1, &copies);
        script.sql.push_str(&statements);
        Ok(())
    }

    async fn chosen(
        &self,
        request: &ObjectRequest,
        signature: &Option<String>,
    ) -> Result<Vec<String>, DriverError> {
        match signature {
            _ if !is_routine(request.kind) => Ok(Vec::new()),
            Some(one) => Ok(vec![one.clone()]),
            None => {
                self.routine_signatures(&request.schema, &request.name, request.kind)
                    .await
            }
        }
    }

    async fn copy_script(
        &self,
        schema: &str,
        name: &str,
        kind: ObjectKind,
        target: (&str, &str),
        options: DuplicateOptions,
    ) -> Result<Script, DriverError> {
        match kind {
            ObjectKind::Table => {
                self.duplicate_script(schema, name, target.0, target.1, options)
                    .await
            }
            ObjectKind::View | ObjectKind::MaterializedView => {
                let (materialized, body) = self.view_body(schema, name).await?;
                Ok(copy_view(&body, materialized, name, target))
            }
            ObjectKind::Function | ObjectKind::Procedure => {
                let select = "pg_get_functiondef(p.oid)";
                let definitions = self.routine_column(select, schema, name, kind).await?;
                copy_routines(&definitions, (schema, name), target).map_err(problem)
            }
            ObjectKind::ForeignTable => {
                let def = self.foreign_table_definition(schema, name).await?;
                Ok(copy_foreign_table(&def, target))
            }
            other => {
                self.type_or_sequence_ddl_as(schema, name, other, target)
                    .await
            }
        }
    }

    /// What a plain DROP says depends on the object, found by trying it and rolling back.
    pub async fn drop_dependents(
        &self,
        request: &ObjectRequest,
    ) -> Result<Option<String>, DriverError> {
        let ObjectChange::Drop { signature, .. } = &request.change else {
            return Ok(None);
        };
        let signatures = self.chosen(request, signature).await?;
        let (schema, name) = (&request.schema, &request.name);
        let sql = drop_script(request.kind, schema, name, &signatures, false);
        self.run("begin; set local lock_timeout = '3s'").await?;
        let attempt = self.client.batch_execute(&sql).await;
        self.run("rollback").await?;
        match attempt {
            Ok(()) => Ok(None),
            Err(error) if error.code() == Some(&SqlState::DEPENDENT_OBJECTS_STILL_EXIST) => {
                let detail = error.as_db_error().and_then(|db| db.detail());
                Ok(Some(detail.unwrap_or("other objects depend on it").into()))
            }
            Err(error) => Err(with_detail(&error)),
        }
    }

    /// Runs a script all or nothing.
    pub async fn apply_script(&self, sql: &str) -> Result<(), DriverError> {
        self.run("begin; set local lock_timeout = '10s'").await?;
        if let Err(error) = self.client.batch_execute(sql).await {
            self.run("rollback").await?;
            return Err(with_detail(&error));
        }
        self.run("commit").await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_parse_and_bad_names_are_refused_with_their_value() {
        let request: ObjectRequest = serde_json::from_value(serde_json::json!({
            "schema": "s", "name": "f", "kind": "function",
            "change": {"action": "drop", "cascade": false, "signature": null}
        }))
        .unwrap();
        assert!(matches!(
            request.change,
            ObjectChange::Drop {
                cascade: false,
                signature: None
            }
        ));
        assert!(check_name("ok").is_ok());
        assert!(check_name(" ").is_err());
        assert!(check_name(&"x".repeat(64))
            .unwrap_err()
            .reason
            .contains("xxx"));
    }
}
