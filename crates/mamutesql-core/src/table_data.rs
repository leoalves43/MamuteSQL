//! The statements behind a table window's "Data" view (spec 006).
use crate::ddl::qualified;
use crate::identifiers::quote_identifier;
use crate::result_filter::{filtered_sql, FilterError, ResultFilter};
use serde::Serialize;

/// Rows on screen; one more is read to know whether there are others.
pub const DATA_ROWS: usize = 1000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TableData {
    /// What the grid runs: at most `DATA_ROWS + 1` rows.
    pub shown: String,
    /// Every matching row, for export.
    pub all: String,
}

/// Newest first by `key` (the primary key columns, in key order); unordered without one.
///
/// ```
/// use mamutesql_core::table_data::table_data;
/// let data = table_data("s", "t", &["id".into()], &Default::default()).unwrap();
/// assert!(data.shown.ends_with("ORDER BY \"id\" DESC\nLIMIT 1001"));
/// ```
pub fn table_data(
    schema: &str,
    table: &str,
    key: &[String],
    filter: &ResultFilter,
) -> Result<TableData, FilterError> {
    let base = format!("SELECT * FROM {}", qualified(schema, table));
    // The filter goes inside, so it searches the whole table and not only the rows on screen.
    let mut all = filtered_sql(&base, filter)?;
    if !key.is_empty() {
        let columns: Vec<String> = key
            .iter()
            .map(|c| format!("{} DESC", quote_identifier(c)))
            .collect();
        all = format!("{all}\nORDER BY {}", columns.join(", "));
    }
    let shown = format!("{all}\nLIMIT {}", DATA_ROWS + 1);
    Ok(TableData { shown, all })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_by_every_key_column_and_filters_before_the_limit() {
        let filter = ResultFilter {
            condition: "n > 1".into(),
            columns: vec![],
        };
        let data = table_data("s", "t", &["a".into(), "B".into()], &filter).unwrap();
        let inside = data.shown.find("n > 1").unwrap();
        assert!(inside < data.shown.find("ORDER BY \"a\" DESC, \"B\" DESC").unwrap());
        assert!(data.all.ends_with("DESC") && data.shown.ends_with("LIMIT 1001"));
    }

    #[test]
    fn without_a_key_there_is_no_order_and_a_second_statement_is_refused() {
        let data = table_data("s", "t", &[], &ResultFilter::default()).unwrap();
        assert_eq!(data.all, "SELECT * FROM \"s\".\"t\"");
        let filter = ResultFilter {
            condition: "true; drop table t".into(),
            columns: vec![],
        };
        assert!(table_data("s", "t", &[], &filter).is_err());
    }
}
