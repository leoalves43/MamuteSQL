//! Turns table-editor edits into a reviewable ALTER script. Pure text: the driver supplies the
//! current `TableDef`, the UI supplies the edit; nothing here touches a server.
//!
//! Order matters: constraints/indexes that may depend on a column go first, the table rename
//! goes last so every other statement can use the name the table still has.
use crate::ddl::{column_sql, constraint_sql, qualified, ColumnDef, ConstraintDef, IndexDef};
use crate::ddl::{Script, TableDef, SCRIPT_NOTICE};
use crate::identifiers::quote_identifier;
use serde::Deserialize;
use std::collections::HashSet;

/// One column as edited. `original` is the column's current name (None for a new column), which
/// is how a rename is told apart from a drop plus an add.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ColumnEdit {
    pub original: Option<String>,
    pub column: ColumnDef,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TableEdit {
    pub name: String,
    pub columns: Vec<ColumnEdit>,
    pub constraints: Vec<ConstraintDef>,
    pub indexes: Vec<IndexDef>,
}

/// Statements plus warnings, grown by each phase.
#[derive(Default)]
struct Draft {
    statements: Vec<String>,
    notes: Vec<String>,
}

pub fn alter_script(before: &TableDef, edit: &TableEdit) -> Result<Script, String> {
    validate(before, edit)?;
    let target = qualified(&before.schema, &before.name);
    let mut draft = Draft::default();
    drop_dependents(&mut draft, before, edit, &target);
    drop_columns(&mut draft, before, edit, &target);
    change_columns(&mut draft, before, edit, &target);
    add_dependents(&mut draft, before, edit, &target);
    rename_table(&mut draft, before, edit, &target);
    Ok(render(draft))
}

fn validate(before: &TableDef, edit: &TableEdit) -> Result<(), String> {
    let known: HashSet<&str> = before.columns.iter().map(|c| c.name.as_str()).collect();
    for original in edit.columns.iter().filter_map(|c| c.original.as_deref()) {
        if !known.contains(original) {
            return Err(format!(
                "column {original:?} is not in {}.{}; expected one of {:?}",
                before.schema,
                before.name,
                before.columns.iter().map(|c| &c.name).collect::<Vec<_>>()
            ));
        }
    }
    let mut seen = HashSet::new();
    for column in &edit.columns {
        if column.column.name.trim().is_empty() || !seen.insert(column.column.name.as_str()) {
            return Err(format!(
                "column name {:?} is blank or repeated; expected unique non-blank names",
                column.column.name
            ));
        }
    }
    if edit.name.trim().is_empty() {
        return Err("table name is blank; expected a non-blank name".into());
    }
    Ok(())
}

fn render(draft: Draft) -> Script {
    let body = if draft.statements.is_empty() {
        "-- No changes.\n".to_string()
    } else {
        draft.statements.iter().map(|s| format!("{s};\n")).collect()
    };
    Script {
        sql: format!("{SCRIPT_NOTICE}\n{body}"),
        notes: draft.notes,
    }
}

fn changed<'a, T: PartialEq>(old: &'a [T], new: &[T], key: impl Fn(&T) -> &str) -> Vec<&'a T> {
    old.iter()
        .filter(|o| !new.iter().any(|n| key(n) == key(o) && n == *o))
        .collect()
}

/// Constraints and indexes that are gone or redefined must be dropped before columns move.
fn drop_dependents(draft: &mut Draft, before: &TableDef, edit: &TableEdit, target: &str) {
    for constraint in changed(&before.constraints, &edit.constraints, |c| &c.name) {
        draft.statements.push(format!(
            "ALTER TABLE {target} DROP CONSTRAINT {}",
            quote_identifier(&constraint.name)
        ));
    }
    for index in changed(&before.indexes, &edit.indexes, |i| &i.name) {
        draft.statements.push(format!(
            "DROP INDEX {}",
            qualified(&before.schema, &index.name)
        ));
    }
}

fn drop_columns(draft: &mut Draft, before: &TableDef, edit: &TableEdit, target: &str) {
    let kept: HashSet<&str> = edit
        .columns
        .iter()
        .filter_map(|c| c.original.as_deref())
        .collect();
    for column in before
        .columns
        .iter()
        .filter(|c| !kept.contains(c.name.as_str()))
    {
        draft
            .notes
            .push(format!("DROP COLUMN {} deletes its data.", column.name));
        draft.statements.push(format!(
            "ALTER TABLE {target} DROP COLUMN {}",
            quote_identifier(&column.name)
        ));
    }
}

fn change_columns(draft: &mut Draft, before: &TableDef, edit: &TableEdit, target: &str) {
    for edited in &edit.columns {
        match edited
            .original
            .as_deref()
            .and_then(|o| before.columns.iter().find(|c| c.name == o))
        {
            Some(old) => change_column(draft, old, &edited.column, target),
            None => draft.statements.push(format!(
                "ALTER TABLE {target} ADD COLUMN {}",
                column_sql(&edited.column)
            )),
        }
    }
}

fn change_column(draft: &mut Draft, old: &ColumnDef, new: &ColumnDef, target: &str) {
    let column = quote_identifier(&old.name);
    let alter = format!("ALTER TABLE {target} ALTER COLUMN {column}");
    if old.type_name != new.type_name {
        draft.notes.push(format!(
            "Changing {} from {} to {} rewrites the column; the USING cast may fail on existing rows, and Postgres refuses it while a view or rule depends on the column.",
            old.name, old.type_name, new.type_name
        ));
        draft.statements.push(format!(
            "{alter} TYPE {} USING {column}::{}",
            new.type_name, new.type_name
        ));
    }
    if old.default != new.default && old.identity.is_none() {
        draft.statements.push(match &new.default {
            Some(default) => format!("{alter} SET DEFAULT {default}"),
            None => format!("{alter} DROP DEFAULT"),
        });
    }
    if old.not_null != new.not_null && old.identity.is_none() {
        let action = if new.not_null { "SET" } else { "DROP" };
        draft.statements.push(format!("{alter} {action} NOT NULL"));
    }
    if old.identity != new.identity || old.generated != new.generated {
        draft.notes.push(format!(
            "Identity/generated settings of {} are not changed by this script; edit them by hand.",
            old.name
        ));
    }
    if old.name != new.name {
        draft.statements.push(format!(
            "ALTER TABLE {target} RENAME COLUMN {column} TO {}",
            quote_identifier(&new.name)
        ));
    }
}

fn add_dependents(draft: &mut Draft, before: &TableDef, edit: &TableEdit, target: &str) {
    for constraint in changed(&edit.constraints, &before.constraints, |c| &c.name) {
        draft.statements.push(format!(
            "ALTER TABLE {target} ADD {}",
            constraint_sql(constraint)
        ));
    }
    for index in changed(&edit.indexes, &before.indexes, |i| &i.name) {
        draft.statements.push(index.definition.clone());
    }
}

fn rename_table(draft: &mut Draft, before: &TableDef, edit: &TableEdit, target: &str) {
    if edit.name != before.name {
        draft.statements.push(format!(
            "ALTER TABLE {target} RENAME TO {}",
            quote_identifier(&edit.name)
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(name: &str, type_name: &str) -> ColumnDef {
        ColumnDef {
            name: name.into(),
            type_name: type_name.into(),
            not_null: false,
            default: None,
            identity: None,
            generated: None,
        }
    }

    fn before() -> TableDef {
        TableDef {
            schema: "app".into(),
            name: "people".into(),
            columns: vec![column("id", "integer"), column("name", "text")],
            constraints: vec![ConstraintDef {
                name: "people_pkey".into(),
                definition: "PRIMARY KEY (id)".into(),
                is_foreign_key: false,
            }],
            indexes: vec![IndexDef {
                name: "people_name_idx".into(),
                definition: "CREATE INDEX people_name_idx ON app.people USING btree (name)".into(),
            }],
        }
    }

    fn unchanged() -> TableEdit {
        let table = before();
        TableEdit {
            name: table.name.clone(),
            columns: table
                .columns
                .iter()
                .map(|c| ColumnEdit {
                    original: Some(c.name.clone()),
                    column: c.clone(),
                })
                .collect(),
            constraints: table.constraints,
            indexes: table.indexes,
        }
    }

    fn sql(edit: &TableEdit) -> String {
        alter_script(&before(), edit).unwrap().sql
    }

    #[test]
    fn no_edit_means_no_statements() {
        assert!(sql(&unchanged()).ends_with("-- No changes.\n"));
    }

    #[test]
    fn adds_renames_and_alters_columns() {
        let mut edit = unchanged();
        edit.columns[1].column.name = "full_name".into();
        edit.columns[1].column.not_null = true;
        edit.columns[1].column.default = Some("'x'::text".into());
        edit.columns.push(ColumnEdit {
            original: None,
            column: column("age", "integer"),
        });
        let script = sql(&edit);
        assert!(script
            .contains(r#"ALTER TABLE "app"."people" ALTER COLUMN "name" SET DEFAULT 'x'::text;"#));
        assert!(script.contains(r#"ALTER COLUMN "name" SET NOT NULL;"#));
        assert!(script.contains(r#"RENAME COLUMN "name" TO "full_name";"#));
        assert!(script.contains(r#"ADD COLUMN "age" integer;"#));
    }

    #[test]
    fn type_change_uses_a_cast_and_warns() {
        let mut edit = unchanged();
        edit.columns[0].column.type_name = "bigint".into();
        let script = alter_script(&before(), &edit).unwrap();
        assert!(script
            .sql
            .contains(r#"ALTER COLUMN "id" TYPE bigint USING "id"::bigint;"#));
        assert!(script.notes[0].contains("integer to bigint"));
    }

    #[test]
    fn dropping_a_column_warns_and_comes_after_constraint_drops() {
        let mut edit = unchanged();
        edit.columns.remove(1);
        edit.indexes.clear();
        let script = alter_script(&before(), &edit).unwrap();
        let index = script.sql.find("DROP INDEX").unwrap();
        let column = script.sql.find("DROP COLUMN").unwrap();
        assert!(index < column);
        assert!(script.notes[0].contains("name"));
    }

    #[test]
    fn redefined_constraint_is_dropped_then_added() {
        let mut edit = unchanged();
        edit.constraints[0].definition = "PRIMARY KEY (id, name)".into();
        let script = sql(&edit);
        let drop = script.find("DROP CONSTRAINT \"people_pkey\"").unwrap();
        let add = script
            .find("ADD CONSTRAINT \"people_pkey\" PRIMARY KEY (id, name)")
            .unwrap();
        assert!(drop < add);
    }

    #[test]
    fn rename_table_comes_last_and_new_index_is_emitted() {
        let mut edit = unchanged();
        edit.name = "humans".into();
        edit.indexes.push(IndexDef {
            name: "i2".into(),
            definition: "CREATE INDEX i2 ON app.people (id)".into(),
        });
        let script = sql(&edit);
        assert!(
            script.find("CREATE INDEX i2").unwrap() < script.find("RENAME TO \"humans\"").unwrap()
        );
    }

    #[test]
    fn unknown_or_duplicate_columns_are_rejected_with_the_value() {
        let mut edit = unchanged();
        edit.columns[0].original = Some("ghost".into());
        assert!(alter_script(&before(), &edit)
            .unwrap_err()
            .contains("\"ghost\""));
        let mut edit = unchanged();
        edit.columns[1].column.name = "id".into();
        assert!(alter_script(&before(), &edit)
            .unwrap_err()
            .contains("\"id\""));
    }
}
