//! Heuristic guard for statements that are easy to run by accident.
//!
//! It reads the SQL text only (no server round trip): strings, comments and dollar-quoted
//! bodies are ignored, so `select 'delete from t'` is never flagged. It is a safety net,
//! not a security boundary: `delete from t where true` passes, and a `where` inside a
//! sub-select hides a missing outer one.
use crate::lex::{
    is_escape_string, skip_block_comment, skip_dollar_quote, skip_line_comment, skip_quoted,
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Risk {
    DeleteWithoutWhere,
    UpdateWithoutWhere,
    /// `object` is e.g. "table" or "materialized view".
    Drop {
        object: String,
    },
    Truncate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// 1-based position of the statement in the script.
    pub statement: usize,
    pub risk: Risk,
}

pub fn find_risks(sql: &str) -> Vec<Finding> {
    code_statements(sql)
        .iter()
        .enumerate()
        .filter_map(|(index, code)| {
            classify(code).map(|risk| Finding {
                statement: index + 1,
                risk,
            })
        })
        .collect()
}

/// Each statement's code, lowercased, with literals and comments blanked out.
fn code_statements(sql: &str) -> Vec<String> {
    let bytes = sql.as_bytes();
    let (mut statements, mut current, mut at) = (Vec::new(), Vec::new(), 0);
    while at < bytes.len() {
        if let Some(next) = skip_construct(bytes, at) {
            current.push(b' ');
            at = next;
            continue;
        }
        if bytes[at] == b';' {
            statements.push(finish(&mut current));
        } else {
            current.push(bytes[at]);
        }
        at += 1;
    }
    statements.push(finish(&mut current));
    statements
}

/// Where the string, comment or dollar-quoted body starting at `at` ends; `None` for plain code.
fn skip_construct(bytes: &[u8], at: usize) -> Option<usize> {
    match bytes[at] {
        b'\'' => Some(skip_quoted(bytes, at, b'\'', is_escape_string(bytes, at))),
        b'"' => Some(skip_quoted(bytes, at, b'"', false)),
        b'-' if bytes.get(at + 1) == Some(&b'-') => Some(skip_line_comment(bytes, at)),
        b'/' if bytes.get(at + 1) == Some(&b'*') => Some(skip_block_comment(bytes, at)),
        b'$' => Some(skip_dollar_quote(bytes, at)).filter(|&next| next > at + 1),
        _ => None,
    }
}

fn finish(current: &mut Vec<u8>) -> String {
    let text = String::from_utf8_lossy(current).to_lowercase();
    current.clear();
    text
}

fn words(code: &str) -> Vec<&str> {
    code.split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .filter(|word| !word.is_empty())
        .collect()
}

fn classify(code: &str) -> Option<Risk> {
    let all = words(code);
    let start = effective_start(&all)?;
    let tail = &all[start..];
    let has_where = tail.contains(&"where");
    match *tail.first()? {
        "delete" if !has_where => Some(Risk::DeleteWithoutWhere),
        "update" if !has_where => Some(Risk::UpdateWithoutWhere),
        "drop" => Some(Risk::Drop {
            object: drop_object(&tail[1..]),
        }),
        "truncate" => Some(Risk::Truncate),
        _ => None,
    }
}

/// `with x as (delete ...)` and `explain analyze delete ...` really execute the inner statement.
fn effective_start(words: &[&str]) -> Option<usize> {
    let first = *words.first()?;
    let executes_inner = first == "with"
        || (first == "explain" && (words.contains(&"analyze") || words.contains(&"analyse")));
    if !executes_inner {
        return Some(0);
    }
    words
        .iter()
        .position(|word| matches!(*word, "delete" | "update" | "drop" | "truncate"))
}

fn drop_object(after_drop: &[&str]) -> String {
    match after_drop {
        ["materialized", "view", ..] => "materialized view".to_string(),
        ["foreign", "table", ..] => "foreign table".to_string(),
        [object, ..] => (*object).to_string(),
        [] => "object".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn risks(sql: &str) -> Vec<Risk> {
        find_risks(sql)
            .into_iter()
            .map(|finding| finding.risk)
            .collect()
    }

    #[test]
    fn flags_delete_and_update_without_where_only() {
        assert_eq!(risks("delete from t"), vec![Risk::DeleteWithoutWhere]);
        assert_eq!(risks("UPDATE t SET a = 1"), vec![Risk::UpdateWithoutWhere]);
        assert!(risks("delete from t where id = 1").is_empty());
        assert!(risks("update t set a = 1 where id = 2").is_empty());
    }

    #[test]
    fn flags_drop_with_its_object_and_truncate() {
        assert_eq!(
            risks("drop table if exists t"),
            vec![Risk::Drop {
                object: "table".into()
            }]
        );
        assert_eq!(
            risks("DROP MATERIALIZED VIEW v"),
            vec![Risk::Drop {
                object: "materialized view".into()
            }]
        );
        assert_eq!(risks("truncate t"), vec![Risk::Truncate]);
    }

    #[test]
    fn ignores_keywords_inside_strings_comments_and_dollar_quotes() {
        assert!(risks("select 'delete from t', \"drop\"").is_empty());
        assert!(risks("-- delete from t\nselect 1 /* drop table x */").is_empty());
        assert!(risks("select $$ truncate t $$").is_empty());
    }

    #[test]
    fn a_where_in_a_string_does_not_count() {
        assert_eq!(
            risks("delete from t -- where id = 1"),
            vec![Risk::DeleteWithoutWhere]
        );
        assert_eq!(
            risks("delete from t returning 'where'"),
            vec![Risk::DeleteWithoutWhere]
        );
    }

    #[test]
    fn numbers_each_statement_of_a_script() {
        let findings = find_risks("select 1; delete from a; select 2; drop table b;");
        let numbers: Vec<usize> = findings.iter().map(|finding| finding.statement).collect();
        assert_eq!(numbers, vec![2, 4]);
    }

    #[test]
    fn data_modifying_ctes_and_explain_analyze_execute_for_real() {
        assert_eq!(
            risks("with d as (delete from t returning *) select * from d"),
            vec![Risk::DeleteWithoutWhere]
        );
        assert_eq!(
            risks("explain analyze delete from t"),
            vec![Risk::DeleteWithoutWhere]
        );
        assert!(risks("explain delete from t").is_empty());
        assert!(risks("with c as (select 1) select * from c").is_empty());
    }

    #[test]
    fn plain_selects_and_inserts_are_quiet() {
        assert!(risks("select * from t; insert into t values (1)").is_empty());
        assert!(risks("").is_empty());
    }
}
