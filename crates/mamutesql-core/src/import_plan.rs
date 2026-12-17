//! Which file column goes to which table column, and the rows as they will be sent.
use crate::import_cell::{Cell, FileRow};
use crate::import_value::{convert, ValueFormat};
use serde::Serialize;

/// More than this and the user has a settings problem, not twenty separate ones.
const MAX_PROBLEMS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportColumn {
    pub name: String,
    pub type_name: String,
    /// NOT NULL with no default: an import that skips it cannot succeed.
    pub required: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportPlan {
    pub headers: Vec<String>,
    /// Target column of each file column.
    pub mapping: Vec<Option<String>>,
    /// Target columns in the order the values of each row follow.
    pub targets: Vec<String>,
    pub rows: Vec<(u64, Vec<Option<String>>)>,
    pub problems: Vec<String>,
}

/// Matches headers to columns by name, ignoring case and surrounding spaces.
pub fn auto_map(headers: &[String], columns: &[ImportColumn]) -> Vec<Option<String>> {
    headers
        .iter()
        .map(|header| {
            let wanted = header.trim().to_lowercase();
            columns
                .iter()
                .find(|column| column.name.to_lowercase() == wanted)
                .map(|column| column.name.clone())
        })
        .collect()
}

/// Builds what will be sent. `mapping` is the user's choice; `None` means "match by name".
pub fn plan_import(
    mut file: Vec<FileRow>,
    has_header: bool,
    mapping: Option<Vec<Option<String>>>,
    columns: &[ImportColumn],
    format: &ValueFormat,
) -> ImportPlan {
    let headers = take_headers(&mut file, has_header);
    let mapping = mapping
        .filter(|chosen| chosen.len() == headers.len())
        .unwrap_or_else(|| auto_map(&headers, columns));
    let mut plan = ImportPlan {
        problems: mapping_problems(&mapping, columns),
        headers,
        mapping,
        ..ImportPlan::default()
    };
    let chosen = chosen_columns(&plan.mapping, columns);
    plan.targets = chosen
        .iter()
        .map(|(_, column)| column.name.clone())
        .collect();
    for row in file {
        convert_row(&mut plan, &row, &chosen, format);
    }
    plan
}

fn take_headers(file: &mut Vec<FileRow>, has_header: bool) -> Vec<String> {
    let width = file.iter().map(|row| row.cells.len()).max().unwrap_or(0);
    let first = (has_header && !file.is_empty()).then(|| file.remove(0));
    let width = first.as_ref().map_or(width, |row| row.cells.len());
    (0..width)
        .map(
            |index| match first.as_ref().and_then(|row| row.cells.get(index)) {
                Some(Cell::Text(text) | Cell::Typed(text)) => text.clone(),
                _ => format!("#{}", index + 1),
            },
        )
        .collect()
}

fn chosen_columns<'a>(
    mapping: &[Option<String>],
    columns: &'a [ImportColumn],
) -> Vec<(usize, &'a ImportColumn)> {
    mapping
        .iter()
        .enumerate()
        .filter_map(|(index, target)| {
            let target = target.as_deref()?;
            Some((index, columns.iter().find(|column| column.name == target)?))
        })
        .collect()
}

fn mapping_problems(mapping: &[Option<String>], columns: &[ImportColumn]) -> Vec<String> {
    let used: Vec<&str> = mapping.iter().flatten().map(String::as_str).collect();
    let mut problems = Vec::new();
    if used.is_empty() {
        problems.push("no file column is mapped to a table column".to_string());
    }
    for column in columns {
        let times = used.iter().filter(|name| **name == column.name).count();
        if times > 1 {
            problems.push(format!("column {} is mapped {times} times", column.name));
        } else if times == 0 && column.required {
            problems.push(format!("required column {} is not mapped", column.name));
        }
    }
    problems
}

fn convert_row(
    plan: &mut ImportPlan,
    row: &FileRow,
    chosen: &[(usize, &ImportColumn)],
    format: &ValueFormat,
) {
    // Data beyond the header would be dropped without a word.
    if row
        .cells
        .iter()
        .skip(plan.headers.len())
        .any(|cell| *cell != Cell::Empty)
    {
        let found = row.cells.len();
        report(
            plan,
            format!(
                "line {}: {found} values, more than the header has",
                row.line
            ),
        );
    }
    let values = chosen
        .iter()
        .map(|(index, column)| {
            let cell = row.cells.get(*index).unwrap_or(&Cell::Empty);
            convert(cell, &column.type_name, format).unwrap_or_else(|reason| {
                let message = format!("line {}, column {}: {reason}", row.line, column.name);
                report(plan, message);
                None
            })
        })
        .collect();
    plan.rows.push((row.line, values));
}

fn report(plan: &mut ImportPlan, problem: String) {
    if plan.problems.len() < MAX_PROBLEMS {
        plan.problems.push(problem);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import_value::DateOrder;

    fn column(name: &str, type_name: &str, required: bool) -> ImportColumn {
        ImportColumn {
            name: name.into(),
            type_name: type_name.into(),
            required,
        }
    }

    fn row(line: u64, cells: &[&str]) -> FileRow {
        let cells = cells.iter().map(|text| Cell::Text(text.to_string()));
        FileRow {
            line,
            cells: cells.collect(),
        }
    }

    fn format() -> ValueFormat {
        ValueFormat {
            date_order: DateOrder::DayMonthYear,
            decimal: ',',
            null_text: String::new(),
        }
    }

    #[test]
    fn maps_by_name_and_converts_only_mapped_columns() {
        let columns = [
            column("id", "integer", true),
            column("valor", "numeric", false),
        ];
        let file = vec![
            row(1, &[" VALOR ", "extra", "Id"]),
            row(2, &["2,5", "x", "7"]),
        ];
        let plan = plan_import(file, true, None, &columns, &format());
        assert_eq!(plan.targets, ["valor", "id"]);
        assert_eq!(plan.rows, [(2, vec![Some("2.5".into()), Some("7".into())])]);
        assert!(plan.problems.is_empty(), "{:?}", plan.problems);
    }

    #[test]
    fn missing_required_duplicates_bad_values_and_long_rows_are_reported() {
        let columns = [column("id", "integer", true), column("d", "date", false)];
        let file = vec![row(1, &["x", "y"]), row(3, &["amanhã", "b", "sobra"])];
        let mapping = Some(vec![Some("d".into()), Some("d".into())]);
        let plan = plan_import(file, true, mapping, &columns, &format());
        let all = plan.problems.join("\n");
        for wanted in [
            "required column id",
            "mapped 2 times",
            "line 3, column d",
            "3 values",
        ] {
            assert!(all.contains(wanted), "{all}");
        }
    }

    #[test]
    fn without_a_header_columns_are_numbered() {
        let plan = plan_import(vec![row(1, &["a"])], false, None, &[], &format());
        assert_eq!(plan.headers, ["#1"]);
        assert!(plan.problems[0].contains("no file column"));
    }
}
