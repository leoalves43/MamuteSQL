//! Splits a script into statements with their positions, for statement-by-statement runs.
//! Semicolons inside strings, quoted identifiers, comments and dollar-quoted bodies never split.
use crate::lex::skip_construct;
use serde::Serialize;

/// One statement. `from`/`to` are UTF-16 offsets (what the editor counts), `to` exclusive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatementSpan {
    pub from: usize,
    pub to: usize,
    pub text: String,
}

/// Statements in order; pieces holding only whitespace or comments are skipped.
///
/// ```
/// use mamutesql_core::script::split_statements;
/// let spans = split_statements("select 1; -- done\nselect ';'");
/// assert_eq!(spans.len(), 2);
/// assert_eq!(spans[1].text, "-- done\nselect ';'");
/// ```
pub fn split_statements(sql: &str) -> Vec<StatementSpan> {
    let bytes = sql.as_bytes();
    let (mut spans, mut start, mut at, mut has_code) = (Vec::new(), 0, 0, false);
    while at < bytes.len() {
        if let Some(next) = skip_construct(bytes, at) {
            has_code |= !is_comment(bytes, at);
            at = next;
        } else if bytes[at] == b';' {
            push_span(&mut spans, sql, start, at, has_code);
            (start, has_code, at) = (at + 1, false, at + 1);
        } else {
            has_code |= !bytes[at].is_ascii_whitespace();
            at += 1;
        }
    }
    push_span(&mut spans, sql, start, bytes.len(), has_code);
    spans
}

fn is_comment(bytes: &[u8], at: usize) -> bool {
    matches!(
        (bytes[at], bytes.get(at + 1)),
        (b'-', Some(b'-')) | (b'/', Some(b'*'))
    )
}

fn push_span(spans: &mut Vec<StatementSpan>, sql: &str, start: usize, end: usize, has_code: bool) {
    if !has_code {
        return;
    }
    let piece = &sql[start..end];
    let lead = piece.len() - piece.trim_start().len();
    let text = piece.trim();
    let from = utf16_offset(sql, start + lead);
    spans.push(StatementSpan {
        from,
        to: from + text.encode_utf16().count(),
        text: text.to_string(),
    });
}

fn utf16_offset(sql: &str, byte: usize) -> usize {
    sql[..byte].encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(sql: &str) -> Vec<String> {
        split_statements(sql).into_iter().map(|s| s.text).collect()
    }

    #[test]
    fn splits_on_semicolons_and_drops_empty_and_comment_only_pieces() {
        assert_eq!(
            texts("select 1;; select 2; -- tail\n"),
            ["select 1", "select 2"]
        );
        assert!(texts("  \n -- nothing\n /* here */ ").is_empty());
    }

    #[test]
    fn semicolons_inside_literals_comments_and_dollar_bodies_do_not_split() {
        let sql = "select ';', \";\"; select 1 /* ; */; do $$ begin perform 1; end $$";
        assert_eq!(split_statements(sql).len(), 3);
    }

    #[test]
    fn offsets_point_at_the_statement_in_utf16_units() {
        let sql = "select 'ação'; select 2";
        let spans = split_statements(sql);
        let units: Vec<u16> = sql.encode_utf16().collect();
        let second = String::from_utf16(&units[spans[1].from..spans[1].to]).unwrap();
        assert_eq!(second, "select 2");
    }

    #[test]
    fn a_statement_keeps_its_leading_comment() {
        assert_eq!(
            texts("select 1; -- why\nselect 2"),
            ["select 1", "-- why\nselect 2"]
        );
    }
}
