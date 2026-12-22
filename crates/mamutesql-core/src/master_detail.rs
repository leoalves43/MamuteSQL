//! Spec 018: the conditions behind the master-detail panel. A foreign key joins the selected
//! row to its children (or parents); these functions turn its column pairs and the row's values
//! into a `WHERE` condition the table window already knows how to run and filter with.
use crate::ddl::qualified;
use crate::identifiers::{quote_identifier, quote_literal};

/// `"a" = 'x' AND "b" = 'y'`, or `None` when any value is null: a null key matches nothing,
/// so no query is worth running.
///
/// ```
/// use mamutesql_core::master_detail::match_condition;
/// let condition = match_condition(&["order_id".into()], &[Some("7".into())]).unwrap();
/// assert_eq!(condition.as_deref(), Some("\"order_id\" = '7'"));
/// ```
pub fn match_condition(
    columns: &[String],
    values: &[Option<String>],
) -> Result<Option<String>, String> {
    if columns.is_empty() || columns.len() != values.len() {
        return Err(mismatch(columns, values.len()));
    }
    let mut parts = Vec::new();
    for (column, value) in columns.iter().zip(values) {
        let Some(value) = value else {
            return Ok(None);
        };
        parts.push(format!(
            "{} = {}",
            quote_identifier(column),
            quote_literal(value)
        ));
    }
    Ok(Some(parts.join(" AND ")))
}

/// Pins one row by every column it has: a null becomes `IS NULL`, so the row is still found.
///
/// ```
/// use mamutesql_core::master_detail::row_condition;
/// let condition = row_condition(&["a".into(), "b".into()], &[Some("1".into()), None]).unwrap();
/// assert_eq!(condition, "\"a\" = '1' AND \"b\" IS NULL");
/// ```
pub fn row_condition(columns: &[String], values: &[Option<String>]) -> Result<String, String> {
    if columns.is_empty() || columns.len() != values.len() {
        return Err(mismatch(columns, values.len()));
    }
    let parts: Vec<String> = columns
        .iter()
        .zip(values)
        .map(|(column, value)| match value {
            Some(value) => format!("{} = {}", quote_identifier(column), quote_literal(value)),
            None => format!("{} IS NULL", quote_identifier(column)),
        })
        .collect();
    Ok(parts.join(" AND "))
}

fn mismatch(columns: &[String], values: usize) -> String {
    format!(
        "expected one value per key column, got {} columns {columns:?} and {values} values",
        columns.len()
    )
}

/// How many rows of the table satisfy the condition.
pub fn count_sql(schema: &str, table: &str, condition: &str) -> String {
    format!(
        "SELECT count(*) FROM {} WHERE {condition}",
        qualified(schema, table)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn a_composite_key_is_matched_column_by_column() {
        let values = [Some("1".to_string()), Some("b".to_string())];
        let condition = match_condition(&names(&["a", "B"]), &values).unwrap();
        assert_eq!(condition.unwrap(), "\"a\" = '1' AND \"B\" = 'b'");
    }

    #[test]
    fn a_null_in_any_column_means_no_query() {
        let values = [Some("1".to_string()), None];
        assert_eq!(match_condition(&names(&["a", "b"]), &values), Ok(None));
    }

    #[test]
    fn quotes_and_backslashes_in_values_cannot_escape_the_literal() {
        let values = [Some("o'\\x".to_string())];
        let condition = match_condition(&names(&["a\"b"]), &values).unwrap();
        assert_eq!(condition.unwrap(), "\"a\"\"b\" = E'o''\\\\x'");
    }

    #[test]
    fn a_mismatched_count_is_refused_with_both_sides() {
        let error = match_condition(&names(&["a", "b"]), &[Some("1".into())]).unwrap_err();
        assert!(error.contains("2 columns") && error.contains("1 values"));
        assert!(match_condition(&[], &[]).is_err());
    }

    #[test]
    fn a_row_is_pinned_with_is_null_for_its_nulls() {
        let values = [Some("1".to_string()), None];
        let condition = row_condition(&names(&["a", "b"]), &values).unwrap();
        assert_eq!(condition, "\"a\" = '1' AND \"b\" IS NULL");
        assert!(row_condition(&names(&["a"]), &[]).is_err());
    }

    #[test]
    fn the_count_names_the_table_and_the_condition() {
        let sql = count_sql("s", "t", "\"a\" = '1'");
        assert_eq!(sql, "SELECT count(*) FROM \"s\".\"t\" WHERE \"a\" = '1'");
    }
}
