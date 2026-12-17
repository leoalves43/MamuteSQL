//! SQL for one column's funnel: ticked values, or up to two "Custom" comparisons.
use crate::identifiers::{quote_identifier, quote_literal};
use crate::result_filter::FilterError;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ColumnFilter {
    pub column: String,
    #[serde(flatten)]
    pub criterion: Criterion,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Criterion {
    Values {
        values: Vec<String>,
        include_null: bool,
    },
    Custom {
        first: Comparison,
        second: Option<(Joiner, Comparison)>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Comparison {
    pub operator: Operator,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Joiner {
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Operator {
    #[serde(rename = "=")]
    Equals,
    #[serde(rename = "<>")]
    Differs,
    #[serde(rename = "<")]
    Less,
    #[serde(rename = "<=")]
    LessOrEqual,
    #[serde(rename = ">")]
    Greater,
    #[serde(rename = ">=")]
    GreaterOrEqual,
    #[serde(rename = "like")]
    Like,
    #[serde(rename = "ilike")]
    Ilike,
}

/// Literals stay untyped so PostgreSQL coerces them to the column's type (numbers compare
/// as numbers).
///
/// ```
/// use mamutesql_core::column_filter::{column_predicate, ColumnFilter, Criterion};
/// let filter = ColumnFilter {
///     column: "id".into(),
///     criterion: Criterion::Values { values: vec!["7".into()], include_null: false },
/// };
/// assert_eq!(column_predicate(&filter).unwrap(), "\"id\" IN ('7')");
/// ```
pub fn column_predicate(filter: &ColumnFilter) -> Result<String, FilterError> {
    let column = quote_identifier(&filter.column);
    match &filter.criterion {
        Criterion::Values {
            values,
            include_null,
        } => ticked(&column, values, *include_null)
            .ok_or_else(|| FilterError::NothingTicked(filter.column.clone())),
        Criterion::Custom { first, second } => Ok(custom(&column, first, second.as_ref())),
    }
}

fn ticked(column: &str, values: &[String], include_null: bool) -> Option<String> {
    let literals: Vec<String> = values.iter().map(|value| quote_literal(value)).collect();
    let listed = (!literals.is_empty()).then(|| format!("{column} IN ({})", literals.join(", ")));
    let null = include_null.then(|| format!("{column} IS NULL"));
    let parts: Vec<String> = listed.into_iter().chain(null).collect();
    (!parts.is_empty()).then(|| parts.join(" OR "))
}

fn custom(column: &str, first: &Comparison, second: Option<&(Joiner, Comparison)>) -> String {
    let first = comparison(column, first);
    match second {
        None => first,
        Some((joiner, other)) => {
            let word = match joiner {
                Joiner::And => "AND",
                Joiner::Or => "OR",
            };
            format!("{first} {word} {}", comparison(column, other))
        }
    }
}

fn comparison(column: &str, comparison: &Comparison) -> String {
    let value = quote_literal(&comparison.value);
    let symbol = match comparison.operator {
        Operator::Equals => "=",
        Operator::Differs => "<>",
        Operator::Less => "<",
        Operator::LessOrEqual => "<=",
        Operator::Greater => ">",
        Operator::GreaterOrEqual => ">=",
        // LIKE only exists for text, so other types are compared as they are shown.
        Operator::Like => return format!("{column}::text LIKE {value}"),
        Operator::Ilike => return format!("{column}::text ILIKE {value}"),
    };
    format!("{column} {symbol} {value}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(values: &[&str], include_null: bool) -> ColumnFilter {
        ColumnFilter {
            column: "a\"b".into(),
            criterion: Criterion::Values {
                values: values.iter().map(|value| value.to_string()).collect(),
                include_null,
            },
        }
    }

    fn compare(operator: Operator, value: &str) -> Comparison {
        Comparison {
            operator,
            value: value.into(),
        }
    }

    #[test]
    fn ticked_values_and_null_are_quoted() {
        let sql = column_predicate(&values(&["o'x", ""], true)).unwrap();
        assert_eq!(sql, "\"a\"\"b\" IN ('o''x', '') OR \"a\"\"b\" IS NULL");
        assert_eq!(
            column_predicate(&values(&[], true)).unwrap(),
            "\"a\"\"b\" IS NULL"
        );
        assert!(column_predicate(&values(&[], false)).is_err());
    }

    #[test]
    fn custom_joins_two_comparisons() {
        let filter = ColumnFilter {
            column: "n".into(),
            criterion: Criterion::Custom {
                first: compare(Operator::GreaterOrEqual, "10"),
                second: Some((Joiner::Or, compare(Operator::Like, "1%"))),
            },
        };
        assert_eq!(
            column_predicate(&filter).unwrap(),
            "\"n\" >= '10' OR \"n\"::text LIKE '1%'"
        );
    }
}
