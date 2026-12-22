//! Spec 015: the differences between two schemas and the statements that remove them.
//! Pure: it compares two `SchemaSnapshot`s and never touches a server.
use crate::column_change::{column_script, ColumnChange};
use crate::ddl::TableDef;
use crate::diff_entries::{entries, Entry};
use crate::schema_snapshot::SchemaSnapshot;
use crate::script::split_statements;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffKind {
    Sequence,
    Table,
    Column,
    Constraint,
    Index,
    View,
    Routine,
    Trigger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    OnlyInSource,
    OnlyInTarget,
    Different,
}

/// Where a statement runs in a script. Declaration order is execution order: what depends on
/// something is dropped before it and created after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    DropTrigger,
    DropView,
    DropForeignKey,
    DropConstraint,
    DropIndex,
    DropColumn,
    DropTable,
    DropRoutine,
    DropSequence,
    CreateSequence,
    CreateRoutine,
    CreateTable,
    AlterColumn,
    AddConstraint,
    AddIndex,
    AddForeignKey,
    CreateView,
    CreateTrigger,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Statement {
    pub phase: Phase,
    /// One statement, without the closing semicolon.
    pub sql: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Difference {
    /// Stable inside one comparison: `kind:table:name`.
    pub id: String,
    pub kind: DiffKind,
    pub table: Option<String>,
    pub name: String,
    pub change: Change,
    pub source: Option<String>,
    pub target: Option<String>,
    pub statements: Vec<Statement>,
    pub notes: Vec<String>,
    /// Removes something from the target; the owner has to tick it on purpose.
    pub destructive: bool,
}

/// What `source` has that `target` lacks, what only `target` has, and what differs.
///
/// ```
/// use mamutesql_core::schema_diff::diff_schemas;
/// use mamutesql_core::schema_snapshot::SchemaSnapshot;
/// let empty = |schema: &str| SchemaSnapshot {
///     schema: schema.into(), tables: vec![], triggers: vec![],
///     views: vec![], routines: vec![], sequences: vec![],
/// };
/// assert!(diff_schemas(&empty("a"), &empty("b")).unwrap().is_empty());
/// ```
pub fn diff_schemas(
    source: &SchemaSnapshot,
    target: &SchemaSnapshot,
) -> Result<Vec<Difference>, String> {
    let wanted = entries(source, &target.schema);
    let present = entries(target, &target.schema);
    let context = Context::new(source, target, &wanted, &present);
    let mut found = Vec::new();
    for entry in &wanted {
        found.extend(context.judge_source_entry(entry, &present)?);
    }
    for entry in &present {
        found.extend(context.judge_target_entry(entry, &wanted)?);
    }
    Ok(found)
}

struct Context<'a> {
    target_tables: &'a [TableDef],
    new_tables: HashSet<&'a str>,
    old_tables: HashSet<&'a str>,
}

impl<'a> Context<'a> {
    fn new(
        source: &'a SchemaSnapshot,
        target: &'a SchemaSnapshot,
        wanted: &'a [Entry],
        present: &'a [Entry],
    ) -> Self {
        let in_target = |name: &str| present.iter().any(|e| is_table(e, name));
        let in_source = |name: &str| wanted.iter().any(|e| is_table(e, name));
        Context {
            target_tables: &target.tables,
            new_tables: source
                .tables
                .iter()
                .map(|t| t.name.as_str())
                .filter(|n| !in_target(n))
                .collect(),
            old_tables: target
                .tables
                .iter()
                .map(|t| t.name.as_str())
                .filter(|n| !in_source(n))
                .collect(),
        }
    }

    fn judge_source_entry(
        &self,
        entry: &Entry,
        present: &[Entry],
    ) -> Result<Option<Difference>, String> {
        let twin = present.iter().find(|other| same_object(entry, other));
        match twin {
            None if self.is_covered_by_new_table(entry) => Ok(None),
            None => self
                .build(Change::OnlyInSource, Some(entry), None)
                .map(Some),
            // A table is compared through its columns, keys and indexes, not as a whole.
            Some(_) if entry.kind == DiffKind::Table => Ok(None),
            Some(other) if other.definition == entry.definition => Ok(None),
            Some(other) => self
                .build(Change::Different, Some(entry), Some(other))
                .map(Some),
        }
    }

    fn judge_target_entry(
        &self,
        entry: &Entry,
        wanted: &[Entry],
    ) -> Result<Option<Difference>, String> {
        let known = wanted.iter().any(|other| same_object(entry, other));
        if known || self.is_covered_by_old_table(entry) {
            return Ok(None);
        }
        self.build(Change::OnlyInTarget, None, Some(entry))
            .map(Some)
    }

    /// Columns, constraints and indexes of a table the target lacks come with the table.
    fn is_covered_by_new_table(&self, entry: &Entry) -> bool {
        let child = !matches!(entry.kind, DiffKind::Trigger);
        child && self.parent_in(&self.new_tables, entry)
    }

    /// Dropping a table takes its columns, constraints, indexes and triggers along.
    fn is_covered_by_old_table(&self, entry: &Entry) -> bool {
        self.parent_in(&self.old_tables, entry)
    }

    fn parent_in(&self, tables: &HashSet<&str>, entry: &Entry) -> bool {
        entry
            .table
            .as_deref()
            .is_some_and(|table| tables.contains(table))
    }

    fn build(
        &self,
        change: Change,
        source: Option<&Entry>,
        target: Option<&Entry>,
    ) -> Result<Difference, String> {
        let shown = source.or(target).expect("a difference has an entry");
        let (statements, notes) = self.statements(change, source, target)?;
        Ok(Difference {
            id: format!(
                "{:?}:{}:{}",
                shown.kind,
                shown.table.as_deref().unwrap_or(""),
                shown.name
            ),
            kind: shown.kind,
            table: shown.table.clone(),
            name: shown.name.clone(),
            change,
            source: source.map(|e| e.definition.clone()),
            target: target.map(|e| e.definition.clone()),
            statements,
            notes,
            destructive: change == Change::OnlyInTarget,
        })
    }

    fn statements(
        &self,
        change: Change,
        source: Option<&Entry>,
        target: Option<&Entry>,
    ) -> Result<(Vec<Statement>, Vec<String>), String> {
        let shown = source.or(target).expect("a difference has an entry");
        if shown.kind == DiffKind::Column {
            return self.column_statements(change, source, target);
        }
        let statements = match (change, source, target) {
            (Change::OnlyInSource, Some(wanted), _) => wanted.create.clone(),
            (Change::OnlyInTarget, _, Some(old)) => old.drop.clone(),
            (_, Some(wanted), Some(old)) => replacement(wanted, old),
            _ => vec![],
        };
        Ok((statements, vec![]))
    }

    fn column_statements(
        &self,
        change: Change,
        source: Option<&Entry>,
        target: Option<&Entry>,
    ) -> Result<(Vec<Statement>, Vec<String>), String> {
        let shown = source.or(target).expect("a difference has an entry");
        let table_name = shown.table.as_deref().unwrap_or_default();
        let table = self
            .target_tables
            .iter()
            .find(|table| table.name == table_name)
            .ok_or_else(|| format!("table {table_name:?} is not in the target schema"))?;
        let action = match (change, source.and_then(|e| e.column.clone())) {
            (Change::OnlyInTarget, _) => ColumnChange::Drop {
                original: shown.name.clone(),
            },
            (Change::OnlyInSource, Some(column)) => ColumnChange::Add { column },
            (_, Some(column)) => ColumnChange::Change {
                original: shown.name.clone(),
                column,
            },
            (_, None) => return Ok((vec![], vec![])),
        };
        let phase = match change {
            Change::OnlyInTarget => Phase::DropColumn,
            _ => Phase::AlterColumn,
        };
        let script = column_script(table, action)?;
        Ok((statements_of(&script.sql, phase), script.notes))
    }
}

fn is_table(entry: &Entry, name: &str) -> bool {
    entry.kind == DiffKind::Table && entry.name == name
}

fn same_object(left: &Entry, right: &Entry) -> bool {
    (left.kind, &left.table, &left.name) == (right.kind, &right.table, &right.name)
}

/// One step when the object can be altered in place, else drop and create again.
fn replacement(wanted: &Entry, old: &Entry) -> Vec<Statement> {
    match &wanted.replace {
        Some(statements) => statements.clone(),
        None => old.drop.iter().chain(&wanted.create).cloned().collect(),
    }
}

fn statements_of(sql: &str, phase: Phase) -> Vec<Statement> {
    split_statements(sql)
        .iter()
        .map(|span| without_comments(&span.text))
        .filter(|text| !text.is_empty())
        .map(|sql| Statement { phase, sql })
        .collect()
}

fn without_comments(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .collect();
    lines.join("\n").trim().to_string()
}

#[cfg(test)]
#[path = "schema_diff_tests.rs"]
mod tests;
