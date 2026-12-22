//! Spec 015: a snapshot flattened into comparable entries. Each entry knows the statements that
//! create it, drop it and (when the object can be altered in place) replace its definition.
use crate::ddl::{column_sql, constraint_sql, table_ddl, ColumnDef, TableDef, SCRIPT_NOTICE};
use crate::identifiers::quote_identifier as quote;
use crate::schema_diff::{DiffKind, Phase, Statement};
use crate::schema_snapshot::{
    RoutineDef, SchemaSnapshot, SequenceDef, SequenceOptions, TriggerDef, ViewDef,
};
use crate::script::split_statements;

pub(crate) struct Entry {
    pub kind: DiffKind,
    pub table: Option<String>,
    pub name: String,
    pub definition: String,
    pub create: Vec<Statement>,
    pub drop: Vec<Statement>,
    /// Statements that turn another definition of the same object into this one, if one step can.
    pub replace: Option<Vec<Statement>>,
    pub column: Option<ColumnDef>,
}

fn one(phase: Phase, sql: String) -> Vec<Statement> {
    vec![Statement { phase, sql }]
}

/// Every object of `snapshot`, written for creation in `target_schema`.
pub(crate) fn entries(snapshot: &SchemaSnapshot, target_schema: &str) -> Vec<Entry> {
    let mut all = Vec::new();
    for table in &snapshot.tables {
        all.extend(table_entries(table, target_schema));
    }
    all.extend(snapshot.sequences.iter().map(sequence_entry));
    all.extend(snapshot.routines.iter().map(routine_entry));
    all.extend(snapshot.views.iter().map(view_entry));
    all.extend(snapshot.triggers.iter().map(trigger_entry));
    all
}

fn table_entries(table: &TableDef, target_schema: &str) -> Vec<Entry> {
    let mut all = vec![table_entry(table, target_schema)];
    for column in &table.columns {
        all.push(column_entry(&table.name, column));
    }
    for constraint in &table.constraints {
        all.push(constraint_entry(&table.name, constraint));
    }
    for index in &table.indexes {
        all.push(index_entry(&table.name, &index.name, &index.definition));
    }
    all
}

fn table_entry(table: &TableDef, target_schema: &str) -> Entry {
    let rendered = TableDef {
        schema: target_schema.to_string(),
        ..table.clone()
    };
    let columns: Vec<String> = table.columns.iter().map(column_sql).collect();
    Entry {
        kind: DiffKind::Table,
        table: None,
        name: table.name.clone(),
        definition: columns.join("\n"),
        create: table_create_statements(&rendered),
        drop: one(
            Phase::DropTable,
            format!("DROP TABLE {}", quote(&table.name)),
        ),
        replace: None,
        column: None,
    }
}

/// The table, its indexes, then its foreign keys, each in the phase where it can run.
fn table_create_statements(table: &TableDef) -> Vec<Statement> {
    let script = table_ddl(table).sql.replace(SCRIPT_NOTICE, "");
    split_statements(&script)
        .iter()
        .map(|span| {
            let sql = span.text.trim().to_string();
            let phase = match () {
                _ if sql.starts_with("CREATE TABLE") => Phase::CreateTable,
                _ if sql.starts_with("ALTER TABLE") => Phase::AddForeignKey,
                _ => Phase::AddIndex,
            };
            Statement { phase, sql }
        })
        .collect()
}

fn column_entry(table: &str, column: &ColumnDef) -> Entry {
    Entry {
        kind: DiffKind::Column,
        table: Some(table.to_string()),
        name: column.name.clone(),
        definition: column_sql(column),
        create: vec![],
        drop: vec![],
        replace: None,
        column: Some(column.clone()),
    }
}

fn constraint_entry(table: &str, constraint: &crate::ddl::ConstraintDef) -> Entry {
    let (add, drop) = if constraint.is_foreign_key {
        (Phase::AddForeignKey, Phase::DropForeignKey)
    } else {
        (Phase::AddConstraint, Phase::DropConstraint)
    };
    let alter = format!("ALTER TABLE {}", quote(table));
    Entry {
        kind: DiffKind::Constraint,
        table: Some(table.to_string()),
        name: constraint.name.clone(),
        definition: constraint.definition.clone(),
        create: one(add, format!("{alter} ADD {}", constraint_sql(constraint))),
        drop: one(
            drop,
            format!("{alter} DROP CONSTRAINT {}", quote(&constraint.name)),
        ),
        replace: None,
        column: None,
    }
}

fn index_entry(table: &str, name: &str, definition: &str) -> Entry {
    Entry {
        kind: DiffKind::Index,
        table: Some(table.to_string()),
        name: name.to_string(),
        definition: definition.to_string(),
        create: one(Phase::AddIndex, definition.to_string()),
        drop: one(Phase::DropIndex, format!("DROP INDEX {}", quote(name))),
        replace: None,
        column: None,
    }
}

fn trigger_entry(trigger: &TriggerDef) -> Entry {
    let drop = format!(
        "DROP TRIGGER {} ON {}",
        quote(&trigger.name),
        quote(&trigger.table)
    );
    Entry {
        kind: DiffKind::Trigger,
        table: Some(trigger.table.clone()),
        name: trigger.name.clone(),
        definition: trigger.definition.clone(),
        create: one(Phase::CreateTrigger, trigger.definition.clone()),
        drop: one(Phase::DropTrigger, drop),
        replace: None,
        column: None,
    }
}

fn view_entry(view: &ViewDef) -> Entry {
    let body = view.body.trim().trim_end_matches(';');
    let (head, noun) = match view.materialized {
        true => ("CREATE MATERIALIZED VIEW", "MATERIALIZED VIEW"),
        false => ("CREATE OR REPLACE VIEW", "VIEW"),
    };
    let create = one(
        Phase::CreateView,
        format!("{head} {} AS\n{body}", quote(&view.name)),
    );
    Entry {
        kind: DiffKind::View,
        table: None,
        name: view.name.clone(),
        definition: body.to_string(),
        replace: (!view.materialized).then(|| create.clone()),
        create,
        drop: one(
            Phase::DropView,
            format!("DROP {noun} {}", quote(&view.name)),
        ),
        column: None,
    }
}

fn routine_entry(routine: &RoutineDef) -> Entry {
    let noun = if routine.is_procedure {
        "PROCEDURE"
    } else {
        "FUNCTION"
    };
    let label = format!("{}({})", routine.name, routine.arguments);
    let create = one(
        Phase::CreateRoutine,
        routine.definition.trim().trim_end_matches(';').to_string(),
    );
    Entry {
        kind: DiffKind::Routine,
        table: None,
        name: label,
        definition: routine.definition.trim().to_string(),
        replace: Some(create.clone()),
        create,
        drop: one(
            Phase::DropRoutine,
            format!(
                "DROP {noun} {}({})",
                quote(&routine.name),
                routine.arguments
            ),
        ),
        column: None,
    }
}

fn sequence_clauses(options: &SequenceOptions) -> String {
    let cycle = if options.cycle { "CYCLE" } else { "NO CYCLE" };
    format!(
        "AS {} INCREMENT BY {} MINVALUE {} MAXVALUE {} START WITH {} {cycle}",
        options.data_type, options.increment, options.minimum, options.maximum, options.start
    )
}

fn sequence_entry(sequence: &SequenceDef) -> Entry {
    let name = quote(&sequence.name);
    let clauses = sequence.options.as_ref().map(sequence_clauses);
    let create = format!(
        "CREATE SEQUENCE {name} {}",
        clauses.clone().unwrap_or_default()
    );
    Entry {
        kind: DiffKind::Sequence,
        table: None,
        name: sequence.name.clone(),
        definition: clauses.clone().unwrap_or_default(),
        create: one(Phase::CreateSequence, create.trim_end().to_string()),
        drop: one(Phase::DropSequence, format!("DROP SEQUENCE {name}")),
        replace: clauses.map(|clauses| {
            one(
                Phase::CreateSequence,
                format!("ALTER SEQUENCE {name} {clauses}"),
            )
        }),
        column: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sequence_without_parameters_is_created_bare() {
        let entry = sequence_entry(&SequenceDef {
            name: "s".into(),
            options: None,
        });
        assert_eq!(entry.create[0].sql, "CREATE SEQUENCE \"s\"");
        assert!(entry.replace.is_none());
    }

    #[test]
    fn a_materialized_view_cannot_be_replaced_in_place() {
        let view = ViewDef {
            name: "v".into(),
            materialized: true,
            body: " SELECT 1;".into(),
        };
        let entry = view_entry(&view);
        assert!(entry.replace.is_none());
        assert_eq!(entry.definition, "SELECT 1");
    }
}
