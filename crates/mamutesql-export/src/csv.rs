use mamutesql_core::driver::ResultSet;

/// RFC 4180 quoting. `delimiter` is `;` for Brazilian Excel; `bom` lets that Excel read UTF-8.
pub fn render(set: &ResultSet, delimiter: char, bom: bool) -> Vec<u8> {
    let mut text = String::new();
    if bom {
        text.push('\u{feff}');
    }
    push_line(&mut text, set.columns.iter().map(String::as_str), delimiter);
    for row in &set.rows {
        push_line(
            &mut text,
            row.iter().map(|cell| cell.as_deref().unwrap_or("")),
            delimiter,
        );
    }
    text.into_bytes()
}

fn push_line<'a>(text: &mut String, cells: impl Iterator<Item = &'a str>, delimiter: char) {
    let line: Vec<String> = cells.map(|cell| escape(cell, delimiter)).collect();
    text.push_str(&line.join(&delimiter.to_string()));
    text.push_str("\r\n");
}

fn escape(cell: &str, delimiter: char) -> String {
    let needs_quotes =
        cell.contains([delimiter, '"', '\n', '\r']) || cell.starts_with(' ') || cell.ends_with(' ');
    if needs_quotes {
        return format!("\"{}\"", cell.replace('"', "\"\""));
    }
    cell.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set() -> ResultSet {
        ResultSet {
            columns: vec!["id".into(), "note".into()],
            rows: vec![
                vec![Some("1".into()), Some("a, \"b\"\nc".into())],
                vec![Some("2".into()), None],
            ],
            ..ResultSet::default()
        }
    }

    #[test]
    fn quotes_delimiters_quotes_and_newlines_and_leaves_null_empty() {
        let text = String::from_utf8(render(&set(), ',', false)).unwrap();
        assert_eq!(text, "id,note\r\n1,\"a, \"\"b\"\"\nc\"\r\n2,\r\n");
    }

    #[test]
    fn semicolon_delimiter_only_quotes_what_needs_it_and_bom_is_optional() {
        let bytes = render(&set(), ';', true);
        assert!(bytes.starts_with("\u{feff}".as_bytes()));
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("id;note") && text.contains("1;\"a, \"\"b\"\"\nc\""));
    }
}
