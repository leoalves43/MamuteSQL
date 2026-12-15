//! Minimal PDF table writer: A4 landscape, built-in Helvetica (WinAnsi), header repeated per page.
//! Hand-rolled on purpose: a result table needs no fonts to embed, so a PDF library would be dead weight.
use mamutesql_core::driver::ResultSet;

const PAGE_WIDTH: f64 = 842.0;
const PAGE_HEIGHT: f64 = 595.0;
const MARGIN: f64 = 36.0;
const FONT_SIZE: f64 = 8.0;
const LINE_HEIGHT: f64 = 12.0;
const FOOTER_SPACE: f64 = 18.0;
/// Average Helvetica glyph is about half an em wide; good enough to size and truncate cells.
const CHAR_WIDTH: f64 = FONT_SIZE * 0.5;
const MIN_COLUMN_CHARS: usize = 4;
const MAX_COLUMN_CHARS: usize = 60;

/// One PDF string literal: printable ASCII as is, Latin-1 as octal escapes, anything else `?`.
pub(crate) fn pdf_text(text: &str) -> String {
    let mut out = String::from("(");
    for ch in text.chars() {
        match ch {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            ' '..='~' => out.push(ch),
            '\u{a0}'..='\u{ff}' => out.push_str(&format!("\\{:03o}", ch as u32)),
            c if c.is_control() => out.push(' '),
            _ => out.push('?'),
        }
    }
    out.push(')');
    out
}

fn fit(text: &str, chars: usize) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if flat.chars().count() <= chars {
        return flat;
    }
    let kept: String = flat.chars().take(chars.saturating_sub(3)).collect();
    format!("{kept}...")
}

/// Column widths in characters: wide enough for the longest cell (capped), scaled to the page.
fn column_chars(set: &ResultSet) -> Vec<usize> {
    let usable = ((PAGE_WIDTH - 2.0 * MARGIN) / CHAR_WIDTH) as usize;
    let wanted: Vec<usize> = (0..set.columns.len())
        .map(|index| {
            let cells = set.rows.iter().map(|row| {
                row.get(index)
                    .and_then(|c| c.as_deref())
                    .map_or(4, |c| c.chars().count())
            });
            let longest = cells
                .max()
                .unwrap_or(0)
                .max(set.columns[index].chars().count());
            longest.clamp(MIN_COLUMN_CHARS, MAX_COLUMN_CHARS) + 2
        })
        .collect();
    let total: usize = wanted.iter().sum();
    if total <= usable {
        return wanted;
    }
    wanted
        .iter()
        .map(|w| (w * usable / total).max(MIN_COLUMN_CHARS))
        .collect()
}

fn rows_per_page() -> usize {
    let height = PAGE_HEIGHT - 2.0 * MARGIN - FOOTER_SPACE;
    ((height / LINE_HEIGHT) as usize).saturating_sub(1)
}

fn page_stream(
    set: &ResultSet,
    widths: &[usize],
    rows: &[Vec<Option<String>>],
    number: usize,
    pages: usize,
) -> String {
    let mut out = String::new();
    let top = PAGE_HEIGHT - MARGIN;
    row_text(
        &mut out,
        "F2",
        top,
        widths,
        set.columns.iter().map(String::as_str),
    );
    for (index, row) in rows.iter().enumerate() {
        let y = top - LINE_HEIGHT * (index as f64 + 1.0);
        row_text(
            &mut out,
            "F1",
            y,
            widths,
            row.iter().map(|c| c.as_deref().unwrap_or("NULL")),
        );
    }
    let footer = format!("{number} / {pages}");
    out.push_str(&format!(
        "BT /F1 {FONT_SIZE} Tf {MARGIN} {} Td {} Tj ET\n",
        MARGIN / 2.0,
        pdf_text(&footer)
    ));
    out
}

fn row_text<'a>(
    out: &mut String,
    font: &str,
    y: f64,
    widths: &[usize],
    cells: impl Iterator<Item = &'a str>,
) {
    let mut x = MARGIN;
    for (cell, chars) in cells.zip(widths) {
        let shown = fit(cell, chars.saturating_sub(1));
        out.push_str(&format!(
            "BT /{font} {FONT_SIZE} Tf {x:.1} {y:.1} Td {} Tj ET\n",
            pdf_text(&shown)
        ));
        x += *chars as f64 * CHAR_WIDTH;
    }
}

/// Builds the file; object numbers are fixed: 1 catalog, 2 pages, 3-4 fonts, then page/content pairs.
pub fn render(set: &ResultSet) -> Vec<u8> {
    let widths = column_chars(set);
    let per_page = rows_per_page().max(1);
    let chunks: Vec<&[Vec<Option<String>>]> = if set.rows.is_empty() {
        vec![&[]]
    } else {
        set.rows.chunks(per_page).collect()
    };
    let mut objects: Vec<String> = vec![String::new(); 4];
    let mut kids = Vec::new();
    for (index, chunk) in chunks.iter().enumerate() {
        let stream = page_stream(set, &widths, chunk, index + 1, chunks.len());
        let page_id = objects.len() + 1;
        kids.push(format!("{page_id} 0 R"));
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
            page_id + 1
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{stream}endstream",
            stream.len()
        ));
    }
    objects[0] = "<< /Type /Catalog /Pages 2 0 R >>".into();
    objects[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        chunks.len()
    );
    objects[2] =
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into();
    objects[3] =
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .into();
    assemble(&objects)
}

/// Header, numbered objects, cross-reference table and trailer. Output is pure ASCII.
fn assemble(objects: &[String]) -> Vec<u8> {
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{body}\nendobj\n", index + 1));
    }
    let xref_at = out.len();
    out.push_str(&format!(
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len() + 1
    ));
    for offset in offsets {
        out.push_str(&format!("{offset:010} 00000 n \n"));
    }
    out.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n",
        objects.len() + 1
    ));
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(rows: usize) -> ResultSet {
        ResultSet {
            columns: vec!["id".into(), "nome".into()],
            rows: (0..rows)
                .map(|i| vec![Some(i.to_string()), Some(format!("João (n°{i})"))])
                .collect(),
            ..ResultSet::default()
        }
    }

    #[test]
    fn strings_escape_delimiters_and_encode_latin1_as_octal() {
        assert_eq!(pdf_text("a(b)\\"), "(a\\(b\\)\\\\)");
        assert_eq!(pdf_text("João"), "(Jo\\343o)");
        assert_eq!(pdf_text("€\n"), "(? )");
    }

    #[test]
    fn long_cells_are_truncated_with_dots() {
        assert_eq!(fit("abcdefghij", 6), "abc...");
        assert_eq!(fit("abc", 6), "abc");
    }

    #[test]
    fn output_is_a_pdf_with_correct_xref_offsets() {
        let bytes = render(&set(3));
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.starts_with("%PDF-1.4\n") && text.ends_with("%%EOF\n"));
        let xref = text.rfind("xref\n0 ").unwrap();
        let entries: Vec<&str> = text[xref..]
            .lines()
            .skip(3)
            .take_while(|l| l.ends_with(" n "))
            .collect();
        assert!(!entries.is_empty());
        for (index, entry) in entries.iter().enumerate() {
            let offset: usize = entry[..10].parse().unwrap();
            assert!(
                text[offset..].starts_with(&format!("{} 0 obj", index + 1)),
                "object {}",
                index + 1
            );
        }
        let start: usize = text
            .rsplit("startxref\n")
            .next()
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(start, xref);
    }

    #[test]
    fn rows_paginate_and_the_header_repeats_on_every_page() {
        let per_page = rows_per_page();
        let text = String::from_utf8(render(&set(per_page * 2 + 1))).unwrap();
        assert!(text.contains("/Count 3"));
        assert_eq!(
            text.matches("/F2 8 Tf").count(),
            2 * 3,
            "2 header cells on each of 3 pages"
        );
        assert!(text.contains("(3 / 3)"));
    }

    #[test]
    fn an_empty_result_still_makes_one_page_with_the_header() {
        let text = String::from_utf8(render(&set(0))).unwrap();
        assert!(text.contains("/Count 1") && text.contains("(nome)"));
    }

    #[test]
    fn very_wide_results_still_fit_the_page() {
        let wide = ResultSet {
            columns: (0..40).map(|i| format!("column_{i}")).collect(),
            rows: vec![vec![None; 40]],
            ..ResultSet::default()
        };
        let total: usize = column_chars(&wide).iter().sum();
        assert!(
            total as f64 * CHAR_WIDTH <= PAGE_WIDTH - MARGIN,
            "columns overflow the page"
        );
    }

    #[test]
    fn nulls_show_as_null() {
        let few = ResultSet {
            columns: vec!["a".into()],
            rows: vec![vec![None]],
            ..ResultSet::default()
        };
        assert!(String::from_utf8(render(&few)).unwrap().contains("(NULL)"));
    }
}
