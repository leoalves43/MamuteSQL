//! Spec 021: the statements that change server settings and pg_hba.conf. Pure: text in, SQL out.
use crate::identifiers::quote_literal;

/// Settings whose value is a list: quoted as one string, the server would read a single name.
const LIST_SETTINGS: [&str; 6] = [
    "local_preload_libraries",
    "search_path",
    "session_preload_libraries",
    "shared_preload_libraries",
    "temp_tablespaces",
    "unix_socket_directories",
];
/// Bytes the COPY that writes pg_hba uses as quote, delimiter and null: they must not be in it.
const COPY_MARKERS: [char; 3] = ['\u{1}', '\u{2}', '\u{3}'];

/// `ALTER SYSTEM SET name = value`, or `RESET name` when `value` is `None`.
///
/// ```
/// use mamutesql_core::server_config::setting_statement;
/// assert_eq!(setting_statement("work_mem", Some("8MB")).unwrap(), "ALTER SYSTEM SET work_mem = '8MB'");
/// ```
pub fn setting_statement(name: &str, value: Option<&str>) -> Result<String, String> {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
    if name.is_empty() || !name.chars().all(plain) {
        return Err(format!(
            "setting name {name:?} is invalid; expected letters, digits, _ or ."
        ));
    }
    let Some(value) = value else {
        return Ok(format!("ALTER SYSTEM RESET {name}"));
    };
    let literal = if LIST_SETTINGS.contains(&name.to_ascii_lowercase().as_str()) {
        list_literal(value)
    } else {
        quote_literal(value)
    };
    Ok(format!("ALTER SYSTEM SET {name} = {literal}"))
}

/// `"$user", public` -> `'$user', 'public'`.
fn list_literal(value: &str) -> String {
    let items: Vec<String> = value
        .split(',')
        .map(|item| quote_literal(item.trim().trim_matches('"')))
        .collect();
    items.join(", ")
}

/// pg_hba text with Unix line ends and a final one, refused when saving it would lock everyone out.
pub fn normalize_hba(content: &str) -> Result<String, String> {
    if let Some(marker) = content.chars().find(|c| COPY_MARKERS.contains(c)) {
        return Err(format!(
            "pg_hba.conf holds the control character {marker:?}; expected plain text"
        ));
    }
    let lines: Vec<&str> = content.lines().collect();
    let rule = |line: &&str| !line.trim().is_empty() && !line.trim_start().starts_with('#');
    if !lines.iter().any(rule) {
        return Err(format!(
            "pg_hba.conf with {} lines has no rule; expected at least one, or nobody could connect",
            lines.len()
        ));
    }
    Ok(format!("{}\n", lines.join("\n")))
}

/// Writes `content` to the server file `path`, one row per line. CSV with impossible quote and
/// delimiter leaves every line exactly as it is (text format would escape tabs and backslashes).
pub fn write_file_statement(path: &str, content: &str) -> String {
    let rows: Vec<String> = content
        .lines()
        .enumerate()
        .map(|(at, line)| format!("({at}, {})", quote_literal(line)))
        .collect();
    format!(
        "COPY (SELECT line FROM (VALUES {}) AS file(n, line) ORDER BY n) TO {} \
         WITH (FORMAT csv, QUOTE E'\\x01', DELIMITER E'\\x02', NULL E'\\x03')",
        rows.join(", "),
        quote_literal(path)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_reset_and_list_settings() {
        assert_eq!(
            setting_statement("a.b", Some("x'y")).unwrap(),
            "ALTER SYSTEM SET a.b = 'x''y'"
        );
        assert_eq!(
            setting_statement("work_mem", None).unwrap(),
            "ALTER SYSTEM RESET work_mem"
        );
        assert_eq!(
            setting_statement("search_path", Some("\"$user\", public")).unwrap(),
            "ALTER SYSTEM SET search_path = '$user', 'public'"
        );
        assert!(setting_statement("x; drop", None)
            .unwrap_err()
            .contains("x; drop"));
    }

    #[test]
    fn hba_needs_a_rule_and_gets_unix_line_ends() {
        assert_eq!(
            normalize_hba("# a\r\nlocal all all trust").unwrap(),
            "# a\nlocal all all trust\n"
        );
        assert!(normalize_hba("# only\n\n").is_err());
        assert!(normalize_hba("local\u{1}").is_err());
    }

    #[test]
    fn the_file_is_written_line_by_line() {
        let sql = write_file_statement("/d/pg_hba.conf", "a\nb'c\n");
        assert!(sql.starts_with("COPY (SELECT line FROM (VALUES (0, 'a'), (1, 'b''c'))"));
        assert!(sql.contains("TO '/d/pg_hba.conf' WITH (FORMAT csv, QUOTE E'\\x01'"));
    }
}
