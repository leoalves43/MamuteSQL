use crate::number::is_plain_number;
use mamutesql_core::driver::ResultSet;
use rust_xlsxwriter::{Format, Workbook, XlsxError};

const MAX_DATA_ROWS: usize = 1_048_575; // Excel allows 1,048,576 rows; one is the header.
const MAX_COLUMNS: usize = 16_384;
const MIN_WIDTH: f64 = 8.0;
const MAX_WIDTH: f64 = 50.0;

/// One sheet: bold frozen header, plain decimals as numbers (so Excel can sum them), everything
/// else as text, NULL as an empty cell.
pub fn render(set: &ResultSet) -> Result<Vec<u8>, XlsxError> {
    if set.rows.len() > MAX_DATA_ROWS || set.columns.len() > MAX_COLUMNS {
        return Err(XlsxError::ParameterError(format!(
            "result has {} rows x {} columns; a sheet holds at most {MAX_DATA_ROWS} rows x {MAX_COLUMNS} columns",
            set.rows.len(),
            set.columns.len()
        )));
    }
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    let bold = Format::new().set_bold();
    for (column, name) in set.columns.iter().enumerate() {
        let index = column as u16;
        sheet.write_string_with_format(0, index, name, &bold)?;
        sheet.set_column_width(index, width_for(name))?;
    }
    sheet.set_freeze_panes(1, 0)?;
    for (row_index, row) in set.rows.iter().enumerate() {
        for (column, cell) in row.iter().enumerate() {
            write_cell(sheet, row_index as u32 + 1, column as u16, cell.as_deref())?;
        }
    }
    workbook.save_to_buffer()
}

fn write_cell(
    sheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    column: u16,
    cell: Option<&str>,
) -> Result<(), XlsxError> {
    match cell {
        None => Ok(()),
        Some(text) => match text.parse::<f64>() {
            Ok(number) if is_plain_number(text) => {
                sheet.write_number(row, column, number).map(|_| ())
            }
            _ => sheet.write_string(row, column, text).map(|_| ()),
        },
    }
}

fn width_for(header: &str) -> f64 {
    (header.chars().count() as f64 + 4.0).clamp(MIN_WIDTH, MAX_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Read};

    fn sheet_xml(bytes: Vec<u8>) -> String {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a valid zip container");
        let mut xml = String::new();
        archive
            .by_name("xl/worksheets/sheet1.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        xml
    }

    #[test]
    fn produces_a_zip_with_numbers_text_and_empty_cells() {
        let set = ResultSet {
            columns: vec!["id".into(), "code".into(), "note".into()],
            rows: vec![
                vec![Some("42".into()), Some("007".into()), None],
                vec![Some("3.5".into()), Some("<b>".into()), Some("x".into())],
            ],
            ..ResultSet::default()
        };
        let bytes = render(&set).unwrap();
        assert!(bytes.starts_with(b"PK"));
        let xml = sheet_xml(bytes);
        assert!(
            xml.contains("<v>42</v>") && xml.contains("<v>3.5</v>"),
            "plain numbers are numeric"
        );
        assert!(!xml.contains("<c r=\"C2\""), "NULL leaves the cell empty");
        assert!(xml.contains("<pane"), "header row is frozen");
    }

    #[test]
    fn a_large_result_still_exports() {
        let rows = (0..100_000)
            .map(|i| vec![Some(i.to_string()), Some(format!("row {i}"))])
            .collect();
        let set = ResultSet {
            columns: vec!["n".into(), "label".into()],
            rows,
            ..ResultSet::default()
        };
        let xml = sheet_xml(render(&set).unwrap());
        assert!(xml.contains("<dimension ref=\"A1:B100001\"/>"));
    }

    #[test]
    fn too_many_columns_is_reported_with_the_limits() {
        let set = ResultSet {
            columns: vec!["c".to_string(); MAX_COLUMNS + 1],
            ..ResultSet::default()
        };
        let message = render(&set).unwrap_err().to_string();
        assert!(message.contains("16384") && message.contains(&(MAX_COLUMNS + 1).to_string()));
    }
}
