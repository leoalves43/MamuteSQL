//! HTML and XML renderers: both are escaped text, so they share one escaper.
use crate::json::unique_names;
use mamutesql_core::driver::ResultSet;

/// Escapes markup characters and drops control characters XML 1.0 cannot carry.
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c if c.is_control() && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

pub fn render_html(set: &ResultSet) -> Vec<u8> {
    let mut html = String::from("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>MamuteSQL export</title></head>\n<body><table border=\"1\">\n<thead><tr>");
    for column in &set.columns {
        html.push_str(&format!("<th>{}</th>", escape(column)));
    }
    html.push_str("</tr></thead>\n<tbody>\n");
    for row in &set.rows {
        html.push_str("<tr>");
        for cell in row {
            html.push_str(&match cell {
                Some(text) => format!("<td>{}</td>", escape(text)),
                None => "<td class=\"null\"></td>".to_string(),
            });
        }
        html.push_str("</tr>\n");
    }
    html.push_str("</tbody></table></body></html>\n");
    html.into_bytes()
}

/// `<field name="col">value</field>`: column names go in an attribute, so any name is valid XML.
pub fn render_xml(set: &ResultSet) -> Vec<u8> {
    let names = unique_names(&set.columns);
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<resultset>\n");
    for row in &set.rows {
        xml.push_str("  <row>");
        for (name, cell) in names.iter().zip(row) {
            xml.push_str(&match cell {
                Some(text) => format!("<field name=\"{}\">{}</field>", escape(name), escape(text)),
                None => format!("<field name=\"{}\" null=\"true\"/>", escape(name)),
            });
        }
        xml.push_str("</row>\n");
    }
    xml.push_str("</resultset>\n");
    xml.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set() -> ResultSet {
        ResultSet {
            columns: vec!["a<b".into()],
            rows: vec![
                vec![Some("x & \"y\" <z>".into())],
                vec![None],
                vec![Some("bell\u{7}".into())],
            ],
            ..ResultSet::default()
        }
    }

    #[test]
    fn html_escapes_cells_and_headers_and_marks_null() {
        let html = String::from_utf8(render_html(&set())).unwrap();
        assert!(html.contains("<th>a&lt;b</th>"));
        assert!(html.contains("<td>x &amp; &quot;y&quot; &lt;z&gt;</td>"));
        assert!(html.contains("<td class=\"null\"></td>") && html.contains("<td>bell</td>"));
    }

    #[test]
    fn xml_uses_attributes_for_names_and_flags_null() {
        let xml = String::from_utf8(render_xml(&set())).unwrap();
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(xml.contains("<field name=\"a&lt;b\">x &amp; &quot;y&quot; &lt;z&gt;</field>"));
        assert!(xml.contains("<field name=\"a&lt;b\" null=\"true\"/>"));
    }
}
