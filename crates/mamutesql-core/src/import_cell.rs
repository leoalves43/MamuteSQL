//! One value read from an imported file (spec 004).

/// `Text` still needs the user's date/decimal rules; `Typed` came from a spreadsheet's own number,
/// date or boolean cell and is already in the form PostgreSQL reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Text(String),
    Typed(String),
}

/// A file row with the line it started on, so errors can point back at the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    pub line: u64,
    pub cells: Vec<Cell>,
}
