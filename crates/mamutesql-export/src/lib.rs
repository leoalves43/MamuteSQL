//! Result-set exporters: XLSX, CSV, JSON, SQL, HTML, XML, PDF. Pure: bytes in memory, no file I/O.
mod csv;
mod json;
mod markup;
mod number;
mod pdf;
mod sql;
mod xlsx;

use mamutesql_core::driver::ResultSet;
use serde::Deserialize;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Format {
    Xlsx,
    Csv {
        delimiter: char,
        bom: bool,
    },
    Json,
    /// `table` may be `schema.table`.
    Sql {
        table: String,
    },
    Html,
    Xml,
    Pdf,
}

impl Format {
    /// Default file extension, without the dot.
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Xlsx => "xlsx",
            Self::Csv { .. } => "csv",
            Self::Json => "json",
            Self::Sql { .. } => "sql",
            Self::Html => "html",
            Self::Xml => "xml",
            Self::Pdf => "pdf",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ExportError {
    pub format: &'static str,
    pub reason: String,
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot export as {}: {}", self.format, self.reason)
    }
}

impl std::error::Error for ExportError {}

/// Renders `set` in `format`.
///
/// ```
/// use mamutesql_core::driver::ResultSet;
/// use mamutesql_export::{render, Format};
/// let set = ResultSet { columns: vec!["a".into()], rows: vec![vec![Some("1".into())]], ..ResultSet::default() };
/// let bytes = render(&set, &Format::Csv { delimiter: ',', bom: false }).unwrap();
/// assert_eq!(bytes, b"a\r\n1\r\n");
/// ```
pub fn render(set: &ResultSet, format: &Format) -> Result<Vec<u8>, ExportError> {
    let failed = |reason: String| ExportError {
        format: format.extension(),
        reason,
    };
    match format {
        Format::Xlsx => xlsx::render(set).map_err(|error| failed(error.to_string())),
        Format::Csv { delimiter, bom } => Ok(csv::render(set, *delimiter, *bom)),
        Format::Json => json::render(set).map_err(|error| failed(error.to_string())),
        Format::Sql { table } if table.trim().is_empty() => Err(failed(
            "table name is empty; expected e.g. \"geo.people\"".into(),
        )),
        Format::Sql { table } => Ok(sql::render(set, table.trim())),
        Format::Html => Ok(markup::render_html(set)),
        Format::Xml => Ok(markup::render_xml(set)),
        Format::Pdf => Ok(pdf::render(set)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_format_renders_the_same_two_rows() {
        let set = ResultSet {
            columns: vec!["a".into()],
            rows: vec![vec![Some("1".into())], vec![None]],
            ..ResultSet::default()
        };
        let formats = [
            Format::Xlsx,
            Format::Csv {
                delimiter: ';',
                bom: false,
            },
            Format::Json,
            Format::Sql { table: "t".into() },
            Format::Html,
            Format::Xml,
            Format::Pdf,
        ];
        for format in formats {
            assert!(!render(&set, &format).unwrap().is_empty(), "{format:?}");
        }
    }

    #[test]
    fn sql_without_a_table_name_explains_what_is_expected() {
        let error = render(&ResultSet::default(), &Format::Sql { table: "  ".into() }).unwrap_err();
        assert!(
            error.to_string().contains("table name") && error.to_string().contains("geo.people")
        );
    }

    #[test]
    fn format_deserializes_from_the_ui_shape() {
        let csv: Format =
            serde_json::from_str(r#"{"kind":"csv","delimiter":";","bom":true}"#).unwrap();
        assert_eq!(
            csv,
            Format::Csv {
                delimiter: ';',
                bom: true
            }
        );
        assert_eq!(
            serde_json::from_str::<Format>(r#"{"kind":"xlsx"}"#)
                .unwrap()
                .extension(),
            "xlsx"
        );
    }
}
