//! Spec 013, AC96: one new column, written with the same ALTER diff as the table editor.

use crate::alter::{alter_script, ColumnEdit, TableEdit};
use crate::ddl::{ColumnDef, Script, TableDef};

/// The statements that append `column` to `table`; nothing else of the table changes.
pub fn add_column_script(table: &TableDef, column: ColumnDef) -> Result<Script, String> {
    if column.type_name.trim().is_empty() {
        return Err(format!(
            "column {:?} has no type; expected one like \"integer\" or \"varchar(40)\"",
            column.name
        ));
    }
    let mut columns: Vec<ColumnEdit> = table
        .columns
        .iter()
        .map(|current| ColumnEdit {
            original: Some(current.name.clone()),
            column: current.clone(),
        })
        .collect();
    columns.push(ColumnEdit {
        original: None,
        column,
    });
    let edit = TableEdit {
        name: table.name.clone(),
        columns,
        constraints: table.constraints.clone(),
        indexes: table.indexes.clone(),
    };
    alter_script(table, &edit)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(name: &str, type_name: &str) -> ColumnDef {
        ColumnDef {
            name: name.into(),
            type_name: type_name.into(),
            not_null: true,
            default: Some("0".into()),
            identity: None,
            generated: None,
        }
    }

    fn people() -> TableDef {
        TableDef {
            schema: "public".into(),
            name: "people".into(),
            columns: vec![column("id", "integer")],
            constraints: vec![],
            indexes: vec![],
        }
    }

    #[test]
    fn only_adds_the_column() {
        let script = add_column_script(&people(), column("age", "int")).unwrap();
        let sql = script.sql.to_uppercase();
        assert!(
            sql.contains("ADD COLUMN") && sql.contains("NOT NULL"),
            "{sql}"
        );
        assert!(sql.contains("DEFAULT 0"), "{sql}");
        assert_eq!(sql.matches("ALTER TABLE").count(), 1, "{sql}");
    }

    #[test]
    fn refuses_a_repeated_name_and_a_missing_type() {
        assert!(add_column_script(&people(), column("id", "int")).is_err());
        let error = add_column_script(&people(), column("age", " ")).unwrap_err();
        assert!(error.contains("age"), "{error}");
    }
}
