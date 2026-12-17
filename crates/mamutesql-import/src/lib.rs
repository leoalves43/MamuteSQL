//! File readers for data import. The only place that knows the CSV, encoding and XLSX libraries.
mod delimited;
mod workbook;

pub use delimited::{guess_delimited, read_delimited, CsvOptions, Encoding};
pub use workbook::{read_sheet, sheet_names};

/// What could not be read, with the offending path or value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadError(pub String);

impl std::fmt::Display for ReadError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(&self.0)
    }
}

impl std::error::Error for ReadError {}

/// True for the file names read as a spreadsheet rather than as delimited text.
pub fn is_workbook(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".xlsx")
}
