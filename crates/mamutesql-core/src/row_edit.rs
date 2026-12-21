//! The UPDATE, INSERT and DELETE behind changes made in the result grid (specs 005, 007).
use crate::identifiers::{quote_identifier, quote_literal};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnValue {
    pub column: String,
    /// As the grid shows it; `None` is NULL.
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellChange {
    pub column: String,
    pub old: Option<String>,
    pub new: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowEdit {
    pub key: Vec<ColumnValue>,
    pub changes: Vec<CellChange>,
}

/// A row marked for deletion: how to find it and what it showed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowDelete {
    pub key: Vec<ColumnValue>,
    pub olds: Vec<ColumnValue>,
}

/// `indexed_key` is true for a primary or unique key: `=` then uses its index. Columns the user
/// picked may be of types without `=`, so they are compared as text instead.
///
/// The WHERE clause also demands the old values, so a row changed by someone else is not overwritten.
pub fn update_statement(
    schema: &str,
    table: &str,
    edit: &RowEdit,
    indexed_key: bool,
) -> Result<String, String> {
    if edit.key.is_empty() || edit.changes.is_empty() {
        return Err(format!(
            "an edit of {schema}.{table} needs at least one key column and one change, got {} and {}",
            edit.key.len(),
            edit.changes.len()
        ));
    }
    let set: Vec<String> = edit.changes.iter().map(assignment).collect();
    let olds = edit
        .changes
        .iter()
        .map(|change| same_text(&change.column, change.old.as_deref()));
    let conditions: Vec<String> = key_conditions(&edit.key, indexed_key).chain(olds).collect();
    Ok(format!(
        "update {} set {} where {}",
        qualified(schema, table),
        set.join(", "),
        conditions.join(" and ")
    ))
}

/// Columns absent from `values` are left to their defaults; `None` inserts NULL.
///
/// `insert_statement("s", "t", &[])` is `insert into "s"."t" default values`.
pub fn insert_statement(schema: &str, table: &str, values: &[ColumnValue]) -> String {
    let target = qualified(schema, table);
    if values.is_empty() {
        return format!("insert into {target} default values");
    }
    let columns: Vec<String> = values
        .iter()
        .map(|value| quote_identifier(&value.column))
        .collect();
    let literals: Vec<String> = values
        .iter()
        .map(|value| literal(value.value.as_deref()))
        .collect();
    format!(
        "insert into {target} ({}) values ({})",
        columns.join(", "),
        literals.join(", ")
    )
}

/// The old values guard the DELETE: a row changed by someone else is not removed.
///
/// `delete_statement("s", "t", &row, true)`
pub fn delete_statement(
    schema: &str,
    table: &str,
    row: &RowDelete,
    indexed_key: bool,
) -> Result<String, String> {
    if row.key.is_empty() {
        return Err(format!(
            "a delete from {schema}.{table} needs at least one key column, got 0"
        ));
    }
    let olds = row
        .olds
        .iter()
        .map(|old| same_text(&old.column, old.value.as_deref()));
    let conditions: Vec<String> = key_conditions(&row.key, indexed_key).chain(olds).collect();
    Ok(format!(
        "delete from {} where {}",
        qualified(schema, table),
        conditions.join(" and ")
    ))
}

fn qualified(schema: &str, table: &str) -> String {
    format!("{}.{}", quote_identifier(schema), quote_identifier(table))
}

fn key_conditions(key: &[ColumnValue], indexed_key: bool) -> impl Iterator<Item = String> + '_ {
    key.iter().map(move |key| match &key.value {
        Some(value) if indexed_key => {
            format!(
                "{} = {}",
                quote_identifier(&key.column),
                quote_literal(value)
            )
        }
        value => same_text(&key.column, value.as_deref()),
    })
}

fn assignment(change: &CellChange) -> String {
    format!(
        "{} = {}",
        quote_identifier(&change.column),
        literal(change.new.as_deref())
    )
}

fn literal(value: Option<&str>) -> String {
    value.map_or("null".to_string(), quote_literal)
}

/// `format('%s', x)` prints a value exactly as the grid received it, which `x::text` does not
/// (booleans, `char(n)`); it prints NULL as '', hence the explicit test.
fn same_text(column: &str, value: Option<&str>) -> String {
    let column = quote_identifier(column);
    match value {
        None => format!("{column} is null"),
        Some(value) => format!(
            "{column} is not null and format('%s', {column}) = {}",
            quote_literal(value)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(column: &str, value: Option<&str>) -> ColumnValue {
        ColumnValue {
            column: column.into(),
            value: value.map(str::to_string),
        }
    }

    fn edit(key: Option<&str>, old: Option<&str>, new: Option<&str>) -> RowEdit {
        RowEdit {
            key: vec![pair("id", key)],
            changes: vec![CellChange {
                column: "na\"me".into(),
                old: old.map(str::to_string),
                new: new.map(str::to_string),
            }],
        }
    }

    #[test]
    fn quotes_names_and_values_and_guards_the_old_value() {
        let sql = update_statement("s", "t", &edit(Some("1"), Some("o'x"), Some("")), true);
        assert_eq!(
            sql.unwrap(),
            "update \"s\".\"t\" set \"na\"\"me\" = '' where \"id\" = '1' and \"na\"\"me\" is not null \
             and format('%s', \"na\"\"me\") = 'o''x'"
        );
    }

    #[test]
    fn null_is_not_the_empty_text_and_chosen_keys_compare_as_text() {
        let sql = update_statement("s", "t", &edit(None, None, None), false).unwrap();
        assert!(sql.contains("set \"na\"\"me\" = null"), "{sql}");
        assert!(
            sql.ends_with("\"id\" is null and \"na\"\"me\" is null"),
            "{sql}"
        );
        let sql = update_statement("s", "t", &edit(Some("1"), None, None), false).unwrap();
        assert!(sql.contains("format('%s', \"id\") = '1'"), "{sql}");
    }

    #[test]
    fn an_edit_without_a_key_is_refused() {
        let mut bad = edit(Some("1"), None, None);
        bad.key.clear();
        let error = update_statement("s", "t", &bad, true).unwrap_err();
        assert!(error.contains("got 0 and 1"), "{error}");
    }

    #[test]
    fn an_insert_names_only_typed_columns_and_keeps_null_apart_from_empty() {
        let sql = insert_statement("s", "t", &[pair("a", Some("")), pair("b\"", None)]);
        assert_eq!(
            sql,
            "insert into \"s\".\"t\" (\"a\", \"b\"\"\") values ('', null)"
        );
        assert_eq!(
            insert_statement("s", "t", &[]),
            "insert into \"s\".\"t\" default values"
        );
    }

    #[test]
    fn a_delete_is_guarded_by_every_shown_value_and_needs_a_key() {
        let mut row = RowDelete {
            key: vec![pair("id", Some("1"))],
            olds: vec![pair("name", Some("o'x")), pair("note", None)],
        };
        assert_eq!(
            delete_statement("s", "t", &row, true).unwrap(),
            "delete from \"s\".\"t\" where \"id\" = '1' and \"name\" is not null \
             and format('%s', \"name\") = 'o''x' and \"note\" is null"
        );
        row.key.clear();
        let error = delete_statement("s", "t", &row, true).unwrap_err();
        assert!(error.contains("got 0"), "{error}");
    }
}
