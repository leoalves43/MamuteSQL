//! SQL identifier helpers shared by every feature that builds statements from user choices.

/// `my "schema"` -> `"my ""schema"""`. Always quotes: safe for any name, including `$user`.
///
/// ```
/// use mamutesql_core::identifiers::quote_identifier;
/// assert_eq!(quote_identifier("My Schema"), "\"My Schema\"");
/// ```
pub fn quote_identifier(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// `'it''s'`; text with a backslash uses `E'..'` so it is safe whatever
/// `standard_conforming_strings` is set to.
pub fn quote_literal(text: &str) -> String {
    let quoted = text.replace('\'', "''");
    if text.contains('\\') {
        return format!("E'{}'", quoted.replace('\\', "\\\\"));
    }
    format!("'{quoted}'")
}

/// Parses the text of `SHOW search_path`, e.g. `"$user", public, "My ""S"""`.
pub fn parse_search_path(text: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    let mut in_quotes = false;
    while let Some(character) = chars.next() {
        match (character, in_quotes) {
            ('"', true) if chars.peek() == Some(&'"') => {
                current.push('"');
                chars.next();
            }
            ('"', _) => in_quotes = !in_quotes,
            (',', false) => push_item(&mut items, &mut current),
            (other, _) => current.push(other),
        }
    }
    push_item(&mut items, &mut current);
    items
}

fn push_item(items: &mut Vec<String>, current: &mut String) {
    let item = std::mem::take(current);
    let item = item.trim();
    if !item.is_empty() {
        items.push(item.to_string());
    }
}

/// The statement that makes `schemas` the session's search path (empty = server default).
pub fn set_search_path_sql(schemas: &[String]) -> String {
    if schemas.is_empty() {
        return "reset search_path".to_string();
    }
    let quoted: Vec<String> = schemas
        .iter()
        .map(|schema| quote_identifier(schema))
        .collect();
    format!("set search_path to {}", quoted.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quote_literal_escapes_quotes_and_uses_e_strings_for_backslashes() {
        assert_eq!(quote_literal("it's"), "'it''s'");
        assert_eq!(quote_literal("a\\b"), "E'a\\\\b'");
    }

    #[test]
    fn quote_doubles_embedded_quotes() {
        assert_eq!(quote_identifier("a\"b"), "\"a\"\"b\"");
        assert_eq!(quote_identifier("$user"), "\"$user\"");
    }

    #[test]
    fn parses_server_output_with_quotes_spaces_and_commas() {
        assert_eq!(
            parse_search_path("\"$user\", public"),
            vec!["$user", "public"]
        );
        assert_eq!(
            parse_search_path("\"My \"\"S\"\", x\", b"),
            vec!["My \"S\", x", "b"]
        );
        assert_eq!(parse_search_path("  a ,b  "), vec!["a", "b"]);
        assert!(parse_search_path("").is_empty());
    }

    #[test]
    fn set_statement_quotes_every_schema_and_resets_when_empty() {
        let path = vec!["geo".to_string(), "pub\"lic".to_string()];
        assert_eq!(
            set_search_path_sql(&path),
            "set search_path to \"geo\", \"pub\"\"lic\""
        );
        assert_eq!(set_search_path_sql(&[]), "reset search_path");
    }

    #[test]
    fn generated_statement_parses_back_to_the_same_path() {
        let path = vec!["a b".to_string(), "c\"d".to_string()];
        let sql = set_search_path_sql(&path);
        let list = sql.trim_start_matches("set search_path to ");
        assert_eq!(parse_search_path(list), path);
    }
}
