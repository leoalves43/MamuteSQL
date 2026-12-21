//! Specs 013 and 014: add, change or drop one column, written with the table editor's ALTER diff.

use crate::alter::{alter_script, ColumnEdit, TableEdit};
use crate::ddl::{ColumnDef, Script, TableDef};
use serde::Deserialize;

/// What the table window asks for; it never sends SQL to run.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum ColumnChange {
    Add { column: ColumnDef },
    Change { original: String, column: ColumnDef },
    Drop { original: String },
}

/// The statements for `change`; an empty script when there is nothing to do.
///
/// ```
/// use mamutesql_core::column_change::{column_script, ColumnChange};
/// use mamutesql_core::ddl::TableDef;
/// let table = TableDef {
///     schema: "s".into(), name: "t".into(),
///     columns: vec![], constraints: vec![], indexes: vec![],
/// };
/// assert!(column_script(&table, ColumnChange::Drop { original: "x".into() }).is_err());
/// ```
pub fn column_script(table: &TableDef, change: ColumnChange) -> Result<Script, String> {
    let mut edit = unchanged(table);
    match change {
        ColumnChange::Add { column } => {
            require_type(&column)?;
            edit.columns.push(ColumnEdit {
                original: None,
                column,
            });
        }
        ColumnChange::Change { original, column } => {
            require_type(&column)?;
            let position = position_of(table, &original)?;
            // Identity and generation are not edited here; the current ones are kept.
            let column = ColumnDef {
                identity: table.columns[position].identity,
                generated: table.columns[position].generated.clone(),
                ..column
            };
            if column == table.columns[position] {
                return Ok(Script {
                    sql: String::new(),
                    notes: vec![],
                });
            }
            edit.columns[position].column = column;
        }
        ColumnChange::Drop { original } => {
            edit.columns.remove(position_of(table, &original)?);
        }
    }
    alter_script(table, &edit)
}

fn unchanged(table: &TableDef) -> TableEdit {
    TableEdit {
        name: table.name.clone(),
        columns: table
            .columns
            .iter()
            .map(|column| ColumnEdit {
                original: Some(column.name.clone()),
                column: column.clone(),
            })
            .collect(),
        constraints: table.constraints.clone(),
        indexes: table.indexes.clone(),
    }
}

fn require_type(column: &ColumnDef) -> Result<(), String> {
    if column.type_name.trim().is_empty() {
        return Err(format!(
            "column {:?} has no type; expected one like \"integer\" or \"varchar(40)\"",
            column.name
        ));
    }
    Ok(())
}

fn position_of(table: &TableDef, name: &str) -> Result<usize, String> {
    table
        .columns
        .iter()
        .position(|column| column.name == name)
        .ok_or_else(|| {
            format!(
                "column {name:?} is not in {}.{}; expected an existing column",
                table.schema, table.name
            )
        })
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

    fn people() -> TableDef {
        TableDef {
            schema: "public".into(),
            name: "people".into(),
            columns: vec![column("id", "integer"), column("name", "text")],
            constraints: vec![],
            indexes: vec![],
        }
    }

    fn sql(change: ColumnChange) -> String {
        column_script(&people(), change).unwrap().sql.to_uppercase()
    }

    fn change(column: ColumnDef) -> ColumnChange {
        ColumnChange::Change {
            original: "name".into(),
            column,
        }
    }

    #[test]
    fn adds_one_column() {
        let added = sql(ColumnChange::Add {
            column: column("age", "int"),
        });
        assert!(added.contains("ADD COLUMN"), "{added}");
        assert_eq!(added.matches("ALTER TABLE").count(), 1, "{added}");
    }

    #[test]
    fn changes_only_what_differs() {
        assert_eq!(sql(change(column("name", "text"))), "");
        let renamed = sql(change(column("full_name", "text")));
        assert!(renamed.contains("RENAME COLUMN"), "{renamed}");
        assert!(!renamed.contains(" TYPE "), "{renamed}");
    }

    #[test]
    fn drops_only_that_column() {
        let dropped = sql(ColumnChange::Drop {
            original: "name".into(),
        });
        assert!(dropped.contains("DROP COLUMN"), "{dropped}");
        assert_eq!(dropped.matches("ALTER TABLE").count(), 1, "{dropped}");
    }

    #[test]
    fn refuses_unknown_repeated_and_untyped_columns() {
        let taken = ColumnChange::Add {
            column: column("id", "int"),
        };
        assert!(column_script(&people(), taken).is_err());
        let error = column_script(&people(), change(column("name", " "))).unwrap_err();
        assert!(error.contains("name"), "{error}");
        let missing = ColumnChange::Drop {
            original: "ghost".into(),
        };
        let error = column_script(&people(), missing).unwrap_err();
        assert!(error.contains("ghost"), "{error}");
    }
}
