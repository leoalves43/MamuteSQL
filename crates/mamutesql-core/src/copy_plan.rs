//! Spec 017: the statements that copy chosen tables into another schema, worked out from what
//! the catalog said about the source. Pure text: the driver runs them and moves the rows.
//!
//! Every statement is written to run with the target schema as the `search_path`, so names that
//! stay unqualified land in the target.
use crate::ddl::{
    qualified, rename_table, restart_identity_sql, table_parts, ColumnDef, ConstraintDef, TableDef,
};
use crate::identifiers::{quote_identifier, quote_literal};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

const MAX_IDENTIFIER_BYTES: usize = 63;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct CopyOptions {
    pub include_data: bool,
    /// Primary and unique keys, exclusion constraints and indexes (checks are always kept).
    pub include_keys: bool,
    /// Only between copied tables, and only together with the keys they point at.
    pub include_foreign_keys: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyChoice {
    pub source: String,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlannedTable {
    pub source: String,
    pub target: String,
    /// The target already has a table of that name: it is skipped, never changed.
    pub conflict: bool,
    /// What the rows copy carries: every column except the generated ones.
    pub columns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CopyPlan {
    pub tables: Vec<PlannedTable>,
    /// Sequences and tables.
    pub before_data: Vec<String>,
    /// Indexes, foreign keys and the sequence positions, once the rows are in.
    pub after_data: Vec<String>,
    pub notes: Vec<String>,
}

impl CopyPlan {
    /// The statements in the order they run, for the owner to read. The rows are only a comment:
    /// they travel by `COPY`, not by a statement.
    pub fn script(&self, target_schema: &str, include_data: bool) -> String {
        let mut sql = format!("SET search_path TO {};\n", quote_identifier(target_schema));
        for statement in &self.before_data {
            sql.push_str(&format!("{statement};\n"));
        }
        if include_data {
            sql.push_str("-- The rows of each table are copied here.\n");
        }
        for statement in &self.after_data {
            sql.push_str(&format!("{statement};\n"));
        }
        sql
    }
}

/// `sources` are the chosen tables as read from the source schema, with the source schema as the
/// session's `search_path`; `existing` are the table names already in the target.
///
/// ```
/// use mamutesql_core::copy_plan::{plan_copy, CopyOptions};
/// use std::collections::HashSet;
/// let options = CopyOptions { include_data: true, include_keys: true, include_foreign_keys: true };
/// assert!(plan_copy(&[], &[], "stage", &HashSet::new(), options).unwrap().tables.is_empty());
/// ```
pub fn plan_copy(
    sources: &[TableDef],
    choices: &[CopyChoice],
    target_schema: &str,
    existing: &HashSet<String>,
    options: CopyOptions,
) -> Result<CopyPlan, String> {
    validate(sources, choices)?;
    let copied: HashMap<&str, &str> = choices
        .iter()
        .filter(|choice| !existing.contains(&choice.target))
        .map(|choice| (choice.source.as_str(), choice.target.as_str()))
        .collect();
    let mut plan = CopyPlan {
        tables: vec![],
        before_data: vec![],
        after_data: vec![],
        notes: vec![],
    };
    for choice in choices {
        let source = sources.iter().find(|table| table.name == choice.source);
        let source = source.expect("validated above");
        let conflict = existing.contains(&choice.target);
        plan.tables.push(planned(source, &choice.target, conflict));
        if conflict {
            plan.notes.push(format!(
                "{} already exists in {target_schema}: skipped, not changed.",
                choice.target
            ));
            continue;
        }
        let context = Context {
            target_schema,
            copied: &copied,
            options,
        };
        add_table(&mut plan, source, &choice.target, &context);
    }
    Ok(plan)
}

struct Context<'a> {
    target_schema: &'a str,
    /// Source table name -> target table name, for the tables this run creates.
    copied: &'a HashMap<&'a str, &'a str>,
    options: CopyOptions,
}

fn validate(sources: &[TableDef], choices: &[CopyChoice]) -> Result<(), String> {
    let mut seen = HashSet::new();
    for choice in choices {
        if !sources.iter().any(|table| table.name == choice.source) {
            return Err(format!(
                "table {:?} was not read from the source; expected one of {:?}",
                choice.source,
                sources.iter().map(|t| &t.name).collect::<Vec<_>>()
            ));
        }
        if choice.target.trim().is_empty() || !seen.insert(choice.target.as_str()) {
            return Err(format!(
                "target name {:?} is blank or used twice; expected a distinct name for each table",
                choice.target
            ));
        }
    }
    Ok(())
}

fn planned(source: &TableDef, target: &str, conflict: bool) -> PlannedTable {
    PlannedTable {
        source: source.name.clone(),
        target: target.to_string(),
        conflict,
        columns: source
            .columns
            .iter()
            .filter(|column| column.generated.is_none())
            .map(|column| column.name.clone())
            .collect(),
    }
}

fn add_table(plan: &mut CopyPlan, source: &TableDef, target: &str, context: &Context) {
    let mut copy = rename_table(source, context.target_schema, target);
    apply_keys(&mut copy, source, context, &mut plan.notes);
    let sequences = own_sequences(&mut copy);
    for (sequence, _) in &sequences {
        plan.before_data
            .push(format!("CREATE SEQUENCE {}", quote_identifier(sequence)));
    }
    let parts = table_parts(&copy);
    plan.before_data.push(parts.create);
    let table = qualified(context.target_schema, target);
    for (sequence, column) in &sequences {
        let owner = format!("{table}.{}", quote_identifier(column));
        plan.before_data.push(format!(
            "ALTER SEQUENCE {} OWNED BY {owner}",
            quote_identifier(sequence)
        ));
    }
    plan.after_data.extend(parts.indexes);
    plan.after_data.extend(parts.foreign_keys);
    if context.options.include_data {
        plan.after_data.extend(positions(&copy, &sequences, &table));
    }
}

/// Which constraints and indexes the copy keeps, and where its foreign keys point.
fn apply_keys(copy: &mut TableDef, source: &TableDef, context: &Context, notes: &mut Vec<String>) {
    let options = context.options;
    if !options.include_keys {
        copy.indexes.clear();
        copy.constraints
            .retain(|c| !c.is_foreign_key && c.definition.starts_with("CHECK"));
        if source.constraints.iter().any(|c| c.is_foreign_key) {
            notes.push(format!(
                "Foreign keys of {} left out: they need the keys they point at.",
                source.name
            ));
        }
        return;
    }
    let kept = std::mem::take(&mut copy.constraints);
    for constraint in kept {
        match keep_constraint(constraint, source, context) {
            Ok(constraint) => copy.constraints.push(constraint),
            Err(note) => notes.push(note),
        }
    }
}

fn keep_constraint(
    mut constraint: ConstraintDef,
    source: &TableDef,
    context: &Context,
) -> Result<ConstraintDef, String> {
    if !constraint.is_foreign_key {
        return Ok(constraint);
    }
    let left_out = |why: &str| {
        format!(
            "Foreign key {} of {} left out: {why}.",
            constraint.name, source.name
        )
    };
    if !context.options.include_foreign_keys {
        return Err(left_out("foreign keys were not asked for"));
    }
    let Some(reference) = parse_reference(&constraint.definition) else {
        return Err(left_out("its target could not be read"));
    };
    let already_target = reference.schema.as_deref() == Some(context.target_schema)
        && context.copied.values().any(|name| *name == reference.name);
    if already_target {
        return Ok(constraint);
    }
    let local = reference
        .schema
        .as_deref()
        .is_none_or(|s| s == source.schema);
    let target_name = context.copied.get(reference.name.as_str());
    let Some(new_name) = target_name.filter(|_| local) else {
        let pointed = reference.name.clone();
        return Err(left_out(&format!(
            "it points at {pointed}, which is not copied"
        )));
    };
    constraint
        .definition
        .replace_range(reference.start..reference.end, &quote_identifier(new_name));
    Ok(constraint)
}

/// Serial columns get a sequence of their own: `(sequence name, column name)`.
fn own_sequences(copy: &mut TableDef) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for column in &mut copy.columns {
        if !is_sequence_default(column) {
            continue;
        }
        let name = sequence_name(&copy.name, &column.name);
        column.default = Some(format!(
            "nextval({}::regclass)",
            quote_literal(&quote_identifier(&name))
        ));
        found.push((name, column.name.clone()));
    }
    found
}

fn is_sequence_default(column: &ColumnDef) -> bool {
    let serial = column
        .default
        .as_deref()
        .is_some_and(|d| d.starts_with("nextval("));
    serial && column.identity.is_none() && column.generated.is_none()
}

fn sequence_name(table: &str, column: &str) -> String {
    let mut name = format!("{table}_{column}_seq");
    while name.len() > MAX_IDENTIFIER_BYTES {
        name.pop();
    }
    name
}

/// After the rows are in, every sequence of the copy continues after the highest value.
fn positions(copy: &TableDef, sequences: &[(String, String)], table: &str) -> Vec<String> {
    let serial = sequences.iter().map(|(sequence, column)| {
        format!(
            "SELECT setval({}, coalesce(max({}), 0) + 1, false) FROM {table}",
            quote_literal(&quote_identifier(sequence)),
            quote_identifier(column)
        )
    });
    let identity = copy
        .columns
        .iter()
        .filter(|column| column.identity.is_some())
        .map(|column| {
            let statement = restart_identity_sql(table, &column.name);
            statement.trim_end().trim_end_matches(';').to_string()
        });
    serial.chain(identity).collect()
}

struct Reference {
    schema: Option<String>,
    name: String,
    start: usize,
    end: usize,
}

/// The table a `FOREIGN KEY ... REFERENCES schema.table(col)` definition points at, with the
/// byte range of its spelling.
fn parse_reference(definition: &str) -> Option<Reference> {
    let start = definition.find("REFERENCES ")? + "REFERENCES ".len();
    let (first, after_first) = read_identifier(definition, start)?;
    if definition[after_first..].starts_with('.') {
        let (second, end) = read_identifier(definition, after_first + 1)?;
        return Some(Reference {
            schema: Some(first),
            name: second,
            start,
            end,
        });
    }
    Some(Reference {
        schema: None,
        name: first,
        start,
        end: after_first,
    })
}

/// One identifier, quoted (`"a ""b"""`) or bare, and the position after it.
fn read_identifier(text: &str, from: usize) -> Option<(String, usize)> {
    let rest = &text[from..];
    if let Some(quoted) = rest.strip_prefix('"') {
        return read_quoted(quoted, from + 1);
    }
    let length = rest
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(rest.len());
    (length > 0).then(|| (rest[..length].to_string(), from + length))
}

fn read_quoted(text: &str, offset: usize) -> Option<(String, usize)> {
    let mut name = String::new();
    let mut chars = text.char_indices().peekable();
    while let Some((at, character)) = chars.next() {
        if character != '"' {
            name.push(character);
        } else if chars.peek().is_some_and(|(_, next)| *next == '"') {
            name.push('"');
            chars.next();
        } else {
            return Some((name, offset + at + 1));
        }
    }
    None
}

#[cfg(test)]
#[path = "copy_plan_tests.rs"]
mod tests;
