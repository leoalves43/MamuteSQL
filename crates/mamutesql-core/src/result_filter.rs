//! Filters a query's whole result on the server by wrapping it in an outer `WHERE` (spec 003).
//!
//! The checks here read the SQL text only. They stop slips (a second statement, a re-run
//! `DELETE`), not a hostile user: whoever types the condition can already run any SQL.
use crate::column_filter::{column_predicate, ColumnFilter};
use crate::lex::skip_construct;
use crate::safety::{code_statements, words};
use crate::script::split_statements;
use serde::Deserialize;
use std::fmt;

/// What the user asked for: the condition box plus the column funnels, all combined with AND.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct ResultFilter {
    #[serde(default)]
    pub condition: String,
    #[serde(default)]
    pub columns: Vec<ColumnFilter>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterError {
    NotOneStatement(usize),
    NotAQuery(String),
    ChangesData(String),
    SecondStatement(String),
    Parentheses(String),
    NothingTicked(String),
}

impl fmt::Display for FilterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOneStatement(count) => {
                write!(f, "only a single query can be filtered, got {count} statements")
            }
            Self::NotAQuery(word) => write!(
                f,
                "only SELECT, WITH, VALUES and TABLE can be filtered, got {word:?}"
            ),
            Self::ChangesData(word) => write!(
                f,
                "a statement containing {word:?} would change data if run again, so it is not filtered"
            ),
            Self::SecondStatement(text) => write!(
                f,
                "expected one condition, got a second statement after ';' in {text:?}"
            ),
            Self::Parentheses(text) => write!(f, "unbalanced parentheses in condition {text:?}"),
            Self::NothingTicked(column) => write!(
                f,
                "expected a ticked value or NULL for column {column:?}, got none"
            ),
        }
    }
}

impl std::error::Error for FilterError {}

const QUERY_STARTS: [&str; 4] = ["select", "with", "values", "table"];
const CHANGING_WORDS: [&str; 8] = [
    "insert", "update", "delete", "into", "truncate", "drop", "alter", "create",
];

/// The statement without its `;`, if running it again is harmless.
///
/// ```
/// use mamutesql_core::result_filter::filterable;
/// assert_eq!(filterable("select 1;").unwrap(), "select 1");
/// assert!(filterable("delete from t").is_err());
/// ```
pub fn filterable(sql: &str) -> Result<String, FilterError> {
    let mut statements = split_statements(sql);
    if statements.len() != 1 {
        return Err(FilterError::NotOneStatement(statements.len()));
    }
    let statement = statements.remove(0).text;
    let code = code_statements(&statement).concat();
    let all = words(&code);
    let first = all.first().copied().unwrap_or_default();
    if !QUERY_STARTS.contains(&first) {
        return Err(FilterError::NotAQuery(first.to_string()));
    }
    match all.iter().find(|word| CHANGING_WORDS.contains(word)) {
        Some(word) => Err(FilterError::ChangesData(word.to_string())),
        None => Ok(statement),
    }
}

/// The SQL that returns only the matching rows; the statement itself when nothing filters.
///
/// ```
/// use mamutesql_core::result_filter::{filtered_sql, ResultFilter};
/// let filter = ResultFilter { condition: "a = 1".into(), columns: vec![] };
/// assert!(filtered_sql("select 1 as a", &filter).unwrap().contains("WHERE (\na = 1\n)"));
/// ```
pub fn filtered_sql(sql: &str, filter: &ResultFilter) -> Result<String, FilterError> {
    let predicates = predicates(filter)?;
    if predicates.is_empty() {
        return Ok(sql.to_string());
    }
    let statement = filterable(sql)?;
    // Newlines keep a trailing `-- comment` from swallowing the closing parenthesis.
    let condition = predicates.join("\n) AND (\n");
    Ok(format!(
        "SELECT * FROM (\n{statement}\n) AS mamute_filter WHERE (\n{condition}\n)"
    ))
}

fn predicates(filter: &ResultFilter) -> Result<Vec<String>, FilterError> {
    let mut all = Vec::new();
    let condition = filter.condition.trim();
    if !condition.is_empty() {
        check_condition(condition)?;
        all.push(condition.to_string());
    }
    for column in &filter.columns {
        all.push(column_predicate(column)?);
    }
    Ok(all)
}

/// The text goes inside `WHERE (...)` of a multi-statement protocol: it must not leave it.
fn check_condition(condition: &str) -> Result<(), FilterError> {
    let bytes = condition.as_bytes();
    let (mut depth, mut at) = (0_i32, 0);
    while at < bytes.len() {
        if let Some(next) = skip_construct(bytes, at) {
            at = next;
            continue;
        }
        match bytes[at] {
            b';' => return Err(FilterError::SecondStatement(condition.to_string())),
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            break;
        }
        at += 1;
    }
    match depth {
        0 => Ok(()),
        _ => Err(FilterError::Parentheses(condition.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn condition(text: &str) -> ResultFilter {
        ResultFilter {
            condition: text.into(),
            columns: vec![],
        }
    }

    fn wrapped(statement: &str, text: &str) -> String {
        filtered_sql(statement, &condition(text)).unwrap()
    }

    #[test]
    fn wraps_the_statement_without_its_semicolon_or_trailing_comment() {
        let expected = "SELECT * FROM (\nselect 1 as a\n) AS mamute_filter WHERE (\na::int = 1\n)";
        assert_eq!(wrapped("select 1 as a;", "a::int = 1"), expected);
        assert_eq!(wrapped("select 1 as a; -- done", "a::int = 1"), expected);
    }

    #[test]
    fn a_trailing_line_comment_cannot_swallow_the_wrapper() {
        assert!(wrapped("select 1 -- c", "x = 1 -- d").ends_with("x = 1 -- d\n)"));
    }

    #[test]
    fn an_empty_filter_leaves_the_statement_alone() {
        assert_eq!(wrapped("delete from t", "  "), "delete from t");
    }

    #[test]
    fn a_second_statement_is_refused_but_semicolons_in_strings_are_not() {
        let breakout = filtered_sql("select 1", &condition("1=1); delete from t; --"));
        assert!(breakout.is_err());
        assert!(filtered_sql("select 1", &condition("a = ';)'")).is_ok());
        assert!(filtered_sql("select 1", &condition("a = 1) or (true")).is_err());
        assert!(filtered_sql("select 1", &condition("(a = 1")).is_err());
    }

    #[test]
    fn only_one_read_query_is_filterable() {
        for sql in [
            "with x as (select 1) select * from x",
            "(select 1)",
            "table t",
        ] {
            assert!(filterable(sql).is_ok(), "{sql}");
        }
        for sql in [
            "select 1; select 2",
            "explain select 1",
            "show search_path",
            "with x as (delete from t returning *) select * from x",
            "select * into copy from t",
            "",
        ] {
            assert!(filterable(sql).is_err(), "{sql}");
        }
        assert!(filterable("select 'delete' as \"into\"").is_ok());
    }
}
