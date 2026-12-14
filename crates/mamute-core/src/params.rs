//! Detects query parameters (`:name`) in SQL text.
//!
//! The prefix is configurable (default `:`). Text inside string literals, quoted
//! identifiers, comments and dollar-quoted bodies is never scanned, and a doubled
//! prefix (`::` in PostgreSQL, the cast operator) is skipped, never read as a parameter.
//!
//! ```
//! use mamute_core::params::{find_params, ParamPrefix};
//! let found = find_params("select :id, '{}'::jsonb", ParamPrefix::COLON);
//! assert_eq!(found[0].name, "id");
//! ```
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// Prefix characters that cannot clash with SQL lexical syntax (quotes, `$`, `-`, `/`, `*`).
const ALLOWED_PREFIXES: &str = ":@#&!?~";

/// Validated parameter prefix character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamPrefix(u8);

#[derive(Debug, PartialEq, Eq)]
pub enum ParamError {
    InvalidPrefix(char),
    MissingValue(String),
}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPrefix(found) => write!(
                f,
                "invalid parameter prefix {found:?}; expected one of {ALLOWED_PREFIXES:?}"
            ),
            Self::MissingValue(name) => write!(
                f,
                "no value given for parameter {name:?}; expected one value per parameter"
            ),
        }
    }
}

impl std::error::Error for ParamError {}

impl ParamPrefix {
    pub const COLON: ParamPrefix = ParamPrefix(b':');

    pub fn new(candidate: char) -> Result<Self, ParamError> {
        if ALLOWED_PREFIXES.contains(candidate) {
            return Ok(Self(candidate as u8));
        }
        Err(ParamError::InvalidPrefix(candidate))
    }
}

/// One parameter occurrence; `start..end` is the byte range including the prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamRef {
    pub name: String,
    pub start: usize,
    pub end: usize,
}

pub fn find_params(sql: &str, prefix: ParamPrefix) -> Vec<ParamRef> {
    let bytes = sql.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        at = match bytes[at] {
            b'\'' => skip_quoted(bytes, at, b'\'', is_escape_string(bytes, at)),
            b'"' => skip_quoted(bytes, at, b'"', false),
            b'-' if bytes.get(at + 1) == Some(&b'-') => skip_line_comment(bytes, at),
            b'/' if bytes.get(at + 1) == Some(&b'*') => skip_block_comment(bytes, at),
            b'$' => skip_dollar_quote(bytes, at),
            current if current == prefix.0 => read_param(sql, at, &mut found),
            _ => at + 1,
        };
    }
    found
}

/// Distinct names in first-seen order: what the "input parameters" dialog should ask for.
pub fn unique_names(params: &[ParamRef]) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();
    for param in params {
        if !names.contains(&param.name.as_str()) {
            names.push(&param.name);
        }
    }
    names
}

/// What the user typed for one parameter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "lowercase")]
pub enum ParamValue {
    /// Becomes a quoted string literal; PostgreSQL coerces it to the column type (`id = '5'`).
    Text(String),
    /// Inserted as typed: for expressions such as `1, 2, 3` or `now()`.
    Raw(String),
    Null,
}

impl ParamValue {
    fn to_sql(&self) -> String {
        match self {
            Self::Text(text) => quote_literal(text),
            Self::Raw(expression) => expression.clone(),
            Self::Null => "NULL".to_string(),
        }
    }
}

/// `'it''s'`; text with a backslash uses `E'..'` so it is safe whatever
/// `standard_conforming_strings` is set to.
fn quote_literal(text: &str) -> String {
    let quoted = text.replace('\'', "''");
    if text.contains('\\') {
        return format!("E'{}'", quoted.replace('\\', "\\\\"));
    }
    format!("'{quoted}'")
}

/// Replaces every parameter occurrence with its value; fails on the first one without a value.
///
/// ```
/// use mamute_core::params::{substitute, ParamPrefix, ParamValue};
/// use std::collections::HashMap;
/// let values = HashMap::from([("id".to_string(), ParamValue::Text("5".into()))]);
/// let sql = substitute("select :id::int", ParamPrefix::COLON, &values).unwrap();
/// assert_eq!(sql, "select '5'::int");
/// ```
pub fn substitute(
    sql: &str,
    prefix: ParamPrefix,
    values: &HashMap<String, ParamValue>,
) -> Result<String, ParamError> {
    let mut output = String::with_capacity(sql.len());
    let mut copied_up_to = 0;
    for param in find_params(sql, prefix) {
        let value = values
            .get(&param.name)
            .ok_or_else(|| ParamError::MissingValue(param.name.clone()))?;
        output.push_str(&sql[copied_up_to..param.start]);
        output.push_str(&value.to_sql());
        copied_up_to = param.end;
    }
    output.push_str(&sql[copied_up_to..]);
    Ok(output)
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

/// A run of the prefix (`::`, `@@`) is an operator, not a parameter.
fn read_param(sql: &str, at: usize, found: &mut Vec<ParamRef>) -> usize {
    let bytes = sql.as_bytes();
    let prefix = bytes[at];
    if bytes.get(at + 1) == Some(&prefix) {
        return skip_run(bytes, at, prefix);
    }
    let name_end = bytes[at + 1..]
        .iter()
        .position(|&byte| !is_name_byte(byte))
        .map_or(bytes.len(), |offset| at + 1 + offset);
    let starts_like_name = bytes.get(at + 1).is_some_and(|b| !b.is_ascii_digit());
    if name_end == at + 1 || !starts_like_name {
        return at + 1;
    }
    found.push(ParamRef {
        name: sql[at + 1..name_end].to_string(),
        start: at,
        end: name_end,
    });
    name_end
}

fn skip_run(bytes: &[u8], from: usize, byte: u8) -> usize {
    bytes[from..]
        .iter()
        .position(|&b| b != byte)
        .map_or(bytes.len(), |n| from + n)
}

/// `E'...'` strings honour backslash escapes; standard strings do not.
fn is_escape_string(bytes: &[u8], quote_at: usize) -> bool {
    let is_e = quote_at > 0 && matches!(bytes[quote_at - 1], b'E' | b'e');
    let before_is_name = quote_at > 1 && is_name_byte(bytes[quote_at - 2]);
    is_e && !before_is_name
}

fn skip_quoted(bytes: &[u8], open: usize, quote: u8, backslash_escapes: bool) -> usize {
    let mut at = open + 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' if backslash_escapes => at += 2,
            byte if byte == quote && bytes.get(at + 1) == Some(&quote) => at += 2,
            byte if byte == quote => return at + 1,
            _ => at += 1,
        }
    }
    bytes.len()
}

fn skip_line_comment(bytes: &[u8], from: usize) -> usize {
    bytes[from..]
        .iter()
        .position(|&b| b == b'\n')
        .map_or(bytes.len(), |n| from + n)
}

/// PostgreSQL block comments nest.
fn skip_block_comment(bytes: &[u8], open: usize) -> usize {
    let (mut depth, mut at) = (1, open + 2);
    while at + 1 < bytes.len() && depth > 0 {
        match (bytes[at], bytes[at + 1]) {
            (b'/', b'*') => (depth, at) = (depth + 1, at + 2),
            (b'*', b'/') => (depth, at) = (depth - 1, at + 2),
            _ => at += 1,
        }
    }
    if depth == 0 {
        at
    } else {
        bytes.len()
    }
}

/// `$tag$ ... $tag$` body; a lone `$1` is a positional parameter and is left alone.
fn skip_dollar_quote(bytes: &[u8], open: usize) -> usize {
    let tag_start = open + 1;
    if bytes.get(tag_start).is_some_and(u8::is_ascii_digit) {
        return open + 1;
    }
    let tag_len = bytes[tag_start..]
        .iter()
        .take_while(|&&b| is_name_byte(b))
        .count();
    let tag_end = tag_start + tag_len;
    if bytes.get(tag_end) != Some(&b'$') {
        return open + 1;
    }
    let tag = &bytes[open..=tag_end];
    let body = &bytes[tag_end + 1..];
    body.windows(tag.len())
        .position(|w| w == tag)
        .map_or(bytes.len(), |n| tag_end + 1 + n + tag.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(sql: &str) -> Vec<String> {
        find_params(sql, ParamPrefix::COLON)
            .into_iter()
            .map(|p| p.name)
            .collect()
    }

    #[test]
    fn finds_simple_parameter_with_byte_range() {
        let found = find_params("select :id", ParamPrefix::COLON);
        assert_eq!(
            found,
            vec![ParamRef {
                name: "id".into(),
                start: 7,
                end: 10
            }]
        );
    }

    #[test]
    fn double_colon_cast_is_not_a_parameter() {
        assert!(names("select x::int, y::text::varchar").is_empty());
        assert!(names("select :::").is_empty());
    }

    #[test]
    fn parameter_followed_by_cast_keeps_only_the_parameter() {
        assert_eq!(names("select :id::text"), vec!["id"]);
        assert_eq!(names("select :id, '{}'::jsonb"), vec!["id"]);
    }

    #[test]
    fn ignores_strings_and_quoted_identifiers() {
        assert_eq!(names("select ':a', \":b\", 'it''s :c', :d"), vec!["d"]);
    }

    #[test]
    fn escape_string_honours_backslash_but_standard_string_does_not() {
        assert_eq!(names(r"select E'\' :a', :b"), vec!["b"]);
        assert_eq!(names(r"select 'a\', :b"), vec!["b"]);
    }

    #[test]
    fn ignores_line_and_nested_block_comments() {
        assert_eq!(names("-- :a\nselect /* :b /* :c */ :d */ :e"), vec!["e"]);
    }

    #[test]
    fn ignores_dollar_quoted_bodies_and_positional_parameters() {
        assert_eq!(names("select $$ :a $$, $t$ :b $t$, $1, :c"), vec!["c"]);
    }

    #[test]
    fn unterminated_literals_swallow_the_rest_without_panicking() {
        assert!(names("select 'abc :a").is_empty());
        assert!(names("select /* :a").is_empty());
        assert!(names("select $x$ :a").is_empty());
    }

    #[test]
    fn digits_and_bare_prefix_are_not_names() {
        assert!(names("select a[1:2], :, :1").is_empty());
    }

    #[test]
    fn custom_prefix_replaces_colon_semantics() {
        let at = ParamPrefix::new('@').unwrap();
        let found: Vec<String> = find_params("select @id, a::int, x@@y, :z", at)
            .into_iter()
            .map(|p| p.name)
            .collect();
        assert_eq!(found, vec!["id"]);
    }

    #[test]
    fn invalid_prefix_error_names_value_and_expected_set() {
        let message = ParamPrefix::new('x').unwrap_err().to_string();
        assert!(message.contains("'x'") && message.contains(ALLOWED_PREFIXES));
    }

    #[test]
    fn unicode_names_keep_valid_byte_ranges() {
        let sql = "select 'ç', :nome_ç";
        let found = find_params(sql, ParamPrefix::COLON);
        assert_eq!(&sql[found[0].start..found[0].end], ":nome_ç");
    }

    #[test]
    fn unique_names_keeps_first_seen_order() {
        let found = find_params(":b :a :b :c :a", ParamPrefix::COLON);
        assert_eq!(unique_names(&found), vec!["b", "a", "c"]);
    }

    fn values(pairs: &[(&str, ParamValue)]) -> HashMap<String, ParamValue> {
        pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect()
    }

    #[test]
    fn substitute_quotes_text_and_keeps_casts_and_literals_untouched() {
        let given = values(&[("id", ParamValue::Text("5".into()))]);
        let sql = substitute(
            "select :id::int, ':id', x::text",
            ParamPrefix::COLON,
            &given,
        )
        .unwrap();
        assert_eq!(sql, "select '5'::int, ':id', x::text");
    }

    #[test]
    fn substitute_escapes_quotes_and_backslashes() {
        let given = values(&[
            ("n", ParamValue::Text("o'brien".into())),
            ("p", ParamValue::Text("a\\b".into())),
        ]);
        assert_eq!(
            substitute(":n :p", ParamPrefix::COLON, &given).unwrap(),
            "'o''brien' E'a\\\\b'"
        );
    }

    #[test]
    fn substitute_supports_raw_and_null_and_repeated_parameters() {
        let given = values(&[
            ("ids", ParamValue::Raw("1, 2".into())),
            ("x", ParamValue::Null),
        ]);
        let sql = substitute(
            "where a in (:ids) and b is not distinct from :x or c = :x",
            ParamPrefix::COLON,
            &given,
        )
        .unwrap();
        assert_eq!(
            sql,
            "where a in (1, 2) and b is not distinct from NULL or c = NULL"
        );
    }

    #[test]
    fn substitute_reports_the_missing_parameter_by_name() {
        let error = substitute(
            "select :a, :b",
            ParamPrefix::COLON,
            &values(&[("a", ParamValue::Null)]),
        )
        .unwrap_err();
        assert_eq!(error, ParamError::MissingValue("b".into()));
        assert!(error.to_string().contains("\"b\""));
    }

    #[test]
    fn substitute_without_parameters_returns_the_text_unchanged() {
        let sql = "select 'x'::text -- :c";
        assert_eq!(
            substitute(sql, ParamPrefix::COLON, &HashMap::new()).unwrap(),
            sql
        );
    }
}
