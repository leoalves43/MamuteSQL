//! The UPDATE behind a cell edited in the result grid (spec 005).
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
    let keys = edit.key.iter().map(|key| match &key.value {
        Some(value) if indexed_key => {
            format!(
                "{} = {}",
                quote_identifier(&key.column),
                quote_literal(value)
            )
        }
        value => same_text(&key.column, value.as_deref()),
    });
    let olds = edit
        .changes
        .iter()
        .map(|change| same_text(&change.column, change.old.as_deref()));
    let conditions: Vec<String> = keys.chain(olds).collect();
    Ok(format!(
        "update {}.{} set {} where {}",
        quote_identifier(schema),
        quote_identifier(table),
        set.join(", "),
        conditions.join(" and ")
    ))
}

fn assignment(change: &CellChange) -> String {
    let value = change
        .new
        .as_deref()
        .map_or("null".to_string(), quote_literal);
    format!("{} = {value}", quote_identifier(&change.column))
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

    fn edit(key: Option<&str>, old: Option<&str>, new: Option<&str>) -> RowEdit {
        RowEdit {
            key: vec![ColumnValue {
                column: "id".into(),
                value: key.map(str::to_string),
            }],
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
}
