use crate::number::is_plain_number;
use mamutesql_core::driver::ResultSet;
use mamutesql_core::identifiers::{quote_identifier, quote_literal};

/// One `INSERT` per row. `table` may be `schema.table`; every part is quoted.
pub fn render(set: &ResultSet, table: &str) -> Vec<u8> {
    let target: Vec<String> = table.split('.').map(quote_identifier).collect();
    let columns: Vec<String> = set
        .columns
        .iter()
        .map(|column| quote_identifier(column))
        .collect();
    let head = format!(
        "INSERT INTO {} ({}) VALUES (",
        target.join("."),
        columns.join(", ")
    );
    let mut text = String::new();
    for row in &set.rows {
        let values: Vec<String> = row.iter().map(|cell| literal(cell.as_deref())).collect();
        text.push_str(&format!("{head}{});\n", values.join(", ")));
    }
    text.into_bytes()
}

fn literal(cell: Option<&str>) -> String {
    match cell {
        None => "NULL".to_string(),
        Some(text) if is_plain_number(text) => text.to_string(),
        Some(text) => quote_literal(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_inserts_with_quoted_names_numbers_bare_and_text_escaped() {
        let set = ResultSet {
            columns: vec!["id".into(), "Nome".into()],
            rows: vec![
                vec![Some("7".into()), Some("o'brien".into())],
                vec![Some("007".into()), None],
            ],
            ..ResultSet::default()
        };
        let text = String::from_utf8(render(&set, "geo.people")).unwrap();
        assert_eq!(
            text,
            "INSERT INTO \"geo\".\"people\" (\"id\", \"Nome\") VALUES (7, 'o''brien');\n\
             INSERT INTO \"geo\".\"people\" (\"id\", \"Nome\") VALUES ('007', NULL);\n"
        );
    }
}
