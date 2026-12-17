//! XLSX sheets.
use crate::ReadError;
use calamine::{open_workbook, Data, Reader, Xlsx};
use mamutesql_core::import_cell::{Cell, FileRow};

pub fn sheet_names(path: &str) -> Result<Vec<String>, ReadError> {
    Ok(open(path)?.sheet_names())
}

/// Rows of one sheet; `line` is the spreadsheet's own row number. Empty rows are skipped.
pub fn read_sheet(path: &str, sheet: &str) -> Result<Vec<FileRow>, ReadError> {
    let range = open(path)?
        .worksheet_range(sheet)
        .map_err(|error| ReadError(format!("cannot read sheet {sheet:?} of {path}: {error}")))?;
    let first_row = range.start().map_or(0, |(row, _)| row);
    Ok(range
        .rows()
        .enumerate()
        .map(|(index, row)| FileRow {
            line: u64::from(first_row) + index as u64 + 1,
            cells: row.iter().map(cell).collect(),
        })
        .filter(|row| row.cells.iter().any(|cell| *cell != Cell::Empty))
        .collect())
}

fn open(path: &str) -> Result<Xlsx<std::io::BufReader<std::fs::File>>, ReadError> {
    open_workbook(path)
        .map_err(|error: calamine::XlsxError| ReadError(format!("cannot open {path}: {error}")))
}

fn cell(data: &Data) -> Cell {
    match data {
        Data::Empty => Cell::Empty,
        Data::String(text) if text.is_empty() => Cell::Empty,
        Data::String(text) => Cell::Text(text.clone()),
        Data::Int(value) => Cell::Typed(value.to_string()),
        Data::Float(value) => Cell::Typed(value.to_string()),
        Data::Bool(value) => Cell::Typed(value.to_string()),
        Data::DateTime(value) => Cell::Typed(timestamp(value.to_ymd_hms_milli())),
        other => Cell::Typed(other.to_string()),
    }
}

fn timestamp(
    (year, month, day, hour, minute, second, _): (u16, u8, u8, u8, u8, u8, u16),
) -> String {
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_xlsxwriter::{Format, Workbook};

    #[test]
    fn typed_cells_come_out_in_postgres_form_and_sheets_are_listed() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.xlsx").to_string_lossy().into_owned();
        let mut book = Workbook::new();
        let sheet = book.add_worksheet();
        sheet.write(0, 0, "nome").unwrap();
        sheet.write(1, 0, 1.5).unwrap();
        sheet.write(1, 1, true).unwrap();
        let date = rust_xlsxwriter::ExcelDateTime::from_ymd(2026, 12, 17).unwrap();
        let format = Format::new().set_num_format("dd/mm/yyyy");
        sheet
            .write_datetime_with_format(1, 2, date, &format)
            .unwrap();
        book.add_worksheet().set_name("outra").unwrap();
        book.save(&path).unwrap();

        assert_eq!(sheet_names(&path).unwrap(), ["Sheet1", "outra"]);
        let rows = read_sheet(&path, "Sheet1").unwrap();
        assert_eq!(rows[0].cells[0], Cell::Text("nome".into()));
        assert_eq!(
            rows[1].cells,
            [
                Cell::Typed("1.5".into()),
                Cell::Typed("true".into()),
                Cell::Typed("2026-12-17 00:00:00".into())
            ]
        );
        assert!(read_sheet(&path, "nope").unwrap_err().0.contains("nope"));
    }
}
