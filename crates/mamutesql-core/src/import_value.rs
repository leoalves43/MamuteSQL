//! Turns file text into what PostgreSQL reads, following the user's date and decimal rules.
use crate::import_cell::Cell;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DateOrder {
    /// dd/mm/yyyy
    DayMonthYear,
    Iso,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ValueFormat {
    pub date_order: DateOrder,
    pub decimal: char,
    /// Text that means NULL; empty makes empty cells NULL.
    pub null_text: String,
}

/// `None` is NULL. `type_name` is the column type as `format_type` prints it.
///
/// `convert(&Cell::Text("1,5".into()), "numeric", &pt_br) == Ok(Some("1.5".into()))`
pub fn convert(
    cell: &Cell,
    type_name: &str,
    format: &ValueFormat,
) -> Result<Option<String>, String> {
    let text = match cell {
        Cell::Typed(text) => return Ok(Some(text.clone())),
        Cell::Text(text) => text.as_str(),
        Cell::Empty => "",
    };
    if text == format.null_text {
        return Ok(None);
    }
    if text.is_empty() {
        return Ok(Some(String::new()));
    }
    if is_date(type_name) && format.date_order == DateOrder::DayMonthYear {
        return day_first(text.trim()).map(Some);
    }
    if is_number(type_name) && format.decimal == ',' {
        return comma_number(text.trim()).map(Some);
    }
    Ok(Some(text.to_string()))
}

fn is_date(type_name: &str) -> bool {
    !type_name.ends_with(']') && (type_name == "date" || type_name.starts_with("timestamp"))
}

fn is_number(type_name: &str) -> bool {
    const NUMBERS: [&str; 6] = [
        "smallint",
        "integer",
        "bigint",
        "numeric",
        "real",
        "double precision",
    ];
    !type_name.ends_with(']') && NUMBERS.iter().any(|name| type_name.starts_with(name))
}

fn day_first(text: &str) -> Result<String, String> {
    let wrong = || format!("{text:?} is not a date in dd/mm/yyyy form");
    let (date, time) = text.split_once(' ').unwrap_or((text, ""));
    let parts: Vec<&str> = date.split('/').collect();
    let [day, month, year] = parts[..] else {
        return Err(wrong());
    };
    let number = |part: &str, max: u32| {
        part.parse::<u32>()
            .ok()
            .filter(|value| (1..=max).contains(value))
            .ok_or_else(wrong)
    };
    if year.len() != 4 {
        return Err(wrong());
    }
    let iso = format!(
        "{:04}-{:02}-{:02}",
        number(year, 9999)?,
        number(month, 12)?,
        number(day, 31)?
    );
    Ok(format!("{iso} {time}").trim_end().to_string())
}

/// "1.234,5" -> "1234.5". A dot that is not a thousands separator is refused, never dropped.
fn comma_number(text: &str) -> Result<String, String> {
    let (whole, fraction) = text.split_once(',').unwrap_or((text, ""));
    let groups: Vec<&str> = whole.trim_start_matches(['-', '+']).split('.').collect();
    let grouped = groups.len() == 1
        || (matches!(groups[0].len(), 1..=3) && groups[1..].iter().all(|group| group.len() == 3));
    if !grouped || fraction.contains(['.', ',']) {
        return Err(format!(
            "{text:?} is not a number with \",\" as the decimal separator"
        ));
    }
    let whole = whole.replace('.', "");
    Ok(if fraction.is_empty() {
        whole
    } else {
        format!("{whole}.{fraction}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt_br() -> ValueFormat {
        ValueFormat {
            date_order: DateOrder::DayMonthYear,
            decimal: ',',
            null_text: String::new(),
        }
    }

    fn run(text: &str, type_name: &str) -> Result<Option<String>, String> {
        convert(&Cell::Text(text.into()), type_name, &pt_br())
    }

    fn some(text: &str) -> Result<Option<String>, String> {
        Ok(Some(text.to_string()))
    }

    #[test]
    fn brazilian_dates_and_numbers_become_postgres_text() {
        assert_eq!(run("17/12/2026", "date"), some("2026-12-17"));
        assert_eq!(
            run("1/2/2026 08:30", "timestamp without time zone"),
            some("2026-02-01 08:30")
        );
        assert_eq!(run("-1.234.567,5", "numeric(12,2)"), some("-1234567.5"));
        assert_eq!(run("1.500", "integer"), some("1500"));
        assert_eq!(run("17/12/2026 1,5", "text"), some("17/12/2026 1,5"));
    }

    #[test]
    fn ambiguous_or_wrong_values_are_refused_not_guessed() {
        assert!(run("1.5", "numeric").unwrap_err().contains("1.5"));
        assert!(run("2026-12-17", "date")
            .unwrap_err()
            .contains("dd/mm/yyyy"));
        assert!(run("31/13/2026", "date").is_err());
        assert!(run("1/1/26", "date").is_err());
    }

    #[test]
    fn null_text_decides_between_null_and_empty() {
        assert_eq!(convert(&Cell::Empty, "text", &pt_br()), Ok(None));
        let custom = ValueFormat {
            null_text: "NULL".into(),
            ..pt_br()
        };
        assert_eq!(convert(&Cell::Empty, "text", &custom), some(""));
        assert_eq!(
            convert(&Cell::Text("NULL".into()), "text", &custom),
            Ok(None)
        );
        let typed = Cell::Typed("1.5".into());
        assert_eq!(convert(&typed, "numeric", &pt_br()), some("1.5"));
    }
}
