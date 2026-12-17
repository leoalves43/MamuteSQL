//! CSV and other delimited text.
use crate::ReadError;
use mamutesql_core::import_cell::{Cell, FileRow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Encoding {
    Utf8,
    Windows1252,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CsvOptions {
    pub delimiter: char,
    pub quote: char,
    pub encoding: Encoding,
}

/// Delimiter and encoding the file most likely uses (the user can change both).
///
/// `guess_delimited(b"id;nome\n1;ana\n").delimiter == ';'`
pub fn guess_delimited(bytes: &[u8]) -> CsvOptions {
    let encoding = match std::str::from_utf8(bytes) {
        Ok(_) => Encoding::Utf8,
        Err(_) => Encoding::Windows1252,
    };
    let first_line = bytes.split(|byte| *byte == b'\n').next().unwrap_or(bytes);
    let count = |wanted: u8| first_line.iter().filter(|byte| **byte == wanted).count();
    // Ties go to the earlier one: ";" is what Brazilian spreadsheets write.
    let delimiter = *b";\t|,";
    let delimiter = delimiter
        .into_iter()
        .rev()
        .max_by_key(|candidate| count(*candidate))
        .filter(|candidate| count(*candidate) > 0)
        .unwrap_or(b';');
    CsvOptions {
        delimiter: delimiter as char,
        quote: '"',
        encoding,
    }
}

/// All records of the file; blank lines are skipped and short records stay short.
pub fn read_delimited(bytes: &[u8], options: &CsvOptions) -> Result<Vec<FileRow>, ReadError> {
    let text = decode(bytes, options.encoding)?;
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(ascii(options.delimiter, "delimiter")?)
        .quote(ascii(options.quote, "quote")?)
        .from_reader(text.as_bytes());
    reader
        .records()
        .map(|record| {
            let record = record.map_err(|error| ReadError(format!("invalid CSV: {error}")))?;
            Ok(FileRow {
                line: record.position().map_or(0, |position| position.line()),
                cells: record.iter().map(cell).collect(),
            })
        })
        .collect()
}

fn cell(text: &str) -> Cell {
    if text.is_empty() {
        Cell::Empty
    } else {
        Cell::Text(text.to_string())
    }
}

fn ascii(value: char, what: &str) -> Result<u8, ReadError> {
    u8::try_from(value)
        .ok()
        .filter(u8::is_ascii)
        .ok_or_else(|| ReadError(format!("{what} {value:?} must be one ASCII character")))
}

fn decode(bytes: &[u8], encoding: Encoding) -> Result<String, ReadError> {
    let decoder = match encoding {
        Encoding::Utf8 => encoding_rs::UTF_8,
        Encoding::Windows1252 => encoding_rs::WINDOWS_1252,
    };
    // `decode` also drops a UTF-8 BOM, which Excel writes.
    let (text, _, failed) = decoder.decode(bytes);
    if failed {
        return Err(ReadError(
            "the file is not valid UTF-8; choose the Windows-1252 encoding".to_string(),
        ));
    }
    Ok(text.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(row: &FileRow) -> Vec<&str> {
        row.cells
            .iter()
            .map(|cell| match cell {
                Cell::Text(text) | Cell::Typed(text) => text.as_str(),
                Cell::Empty => "",
            })
            .collect()
    }

    #[test]
    fn guesses_semicolon_comma_tab_and_both_encodings() {
        assert_eq!(guess_delimited(b"a;b,c;d\n").delimiter, ';');
        assert_eq!(guess_delimited(b"a,b,c\n").delimiter, ',');
        assert_eq!(guess_delimited(b"a\tb\n").delimiter, '\t');
        assert_eq!(guess_delimited(b"only\n").delimiter, ';');
        assert_eq!(
            guess_delimited(b"jo\xe3o;1\n").encoding,
            Encoding::Windows1252
        );
        assert_eq!(
            guess_delimited("joão;1\n".as_bytes()).encoding,
            Encoding::Utf8
        );
    }

    #[test]
    fn reads_windows_1252_quotes_and_keeps_line_numbers() {
        let bytes = b"nome;obs\njo\xe3o;\"duas\nlinhas; ok\"\nana;\n";
        let rows = read_delimited(bytes, &guess_delimited(bytes)).unwrap();
        assert_eq!(texts(&rows[1]), ["joão", "duas\nlinhas; ok"]);
        assert_eq!((rows[1].line, rows[2].line), (2, 4));
        assert_eq!(rows[2].cells[1], Cell::Empty);
    }

    #[test]
    fn a_bom_is_dropped_and_bad_utf8_or_delimiter_are_named() {
        let options = guess_delimited(b"\xef\xbb\xbfid;a\n");
        let rows = read_delimited(b"\xef\xbb\xbfid;a\n", &options).unwrap();
        assert_eq!(texts(&rows[0]), ["id", "a"]);
        assert!(read_delimited(b"\xff", &options)
            .unwrap_err()
            .0
            .contains("UTF-8"));
        let odd = CsvOptions {
            delimiter: 'é',
            ..options
        };
        assert!(read_delimited(b"a", &odd).unwrap_err().0.contains('é'));
    }
}
