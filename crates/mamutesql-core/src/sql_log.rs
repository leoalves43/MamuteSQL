//! Spec 019: what the SQL monitor keeps. The driver reports every statement it sends; this module
//! holds the shared types, the bounded buffer and the redaction of passwords. Pure: the window and
//! the clock live elsewhere.
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Commands kept in memory; the oldest are dropped first.
pub const RING_CAPACITY: usize = 1000;
/// From here a command is marked slow.
pub const SLOW_MS: u64 = 1000;
const MASK: &str = "'********'";

/// Which part of the app sent the command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Editor,
    /// A table window's own reads.
    Grid,
    Navigator,
    Script,
    Import,
    Copy,
    Instance,
    Other,
}

/// What the driver knows about one statement once it has finished.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlReport {
    pub origin: Origin,
    pub duration_ms: u64,
    pub rows: Option<u64>,
    pub sql: String,
    pub error: Option<String>,
}

/// Where the driver reports to. Implemented by the app; a named fake in tests.
pub trait SqlSink: Send + Sync {
    fn record(&self, connection: &str, report: SqlReport);
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SqlEntry {
    pub id: u64,
    pub at_ms: u64,
    pub connection: String,
    pub origin: Origin,
    pub duration_ms: u64,
    pub rows: Option<u64>,
    pub sql: String,
    pub error: Option<String>,
    pub slow: bool,
}

/// The last `RING_CAPACITY` commands, oldest first.
#[derive(Debug, Default)]
pub struct SqlRing {
    entries: VecDeque<SqlEntry>,
    next_id: u64,
}

impl SqlRing {
    /// Keeps the report (passwords masked) and returns the entry to show.
    ///
    /// ```
    /// use mamutesql_core::sql_log::{Origin, SqlReport, SqlRing};
    /// let mut ring = SqlRing::default();
    /// let report = SqlReport { origin: Origin::Editor, duration_ms: 3, rows: Some(1), sql: "select 1".into(), error: None };
    /// assert_eq!(ring.push("db@host", 10, report).id, 1);
    /// ```
    pub fn push(&mut self, connection: &str, at_ms: u64, report: SqlReport) -> SqlEntry {
        self.next_id += 1;
        let entry = SqlEntry {
            id: self.next_id,
            at_ms,
            connection: connection.to_string(),
            origin: report.origin,
            duration_ms: report.duration_ms,
            rows: report.rows,
            slow: report.duration_ms >= SLOW_MS,
            sql: mask_passwords(&report.sql),
            error: report.error,
        };
        if self.entries.len() == RING_CAPACITY {
            self.entries.pop_front();
        }
        self.entries.push_back(entry.clone());
        entry
    }

    pub fn entries(&self) -> Vec<SqlEntry> {
        self.entries.iter().cloned().collect()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Replaces the string after `PASSWORD` (`CREATE ROLE … PASSWORD 'x'`, `ENCRYPTED PASSWORD E'x'`)
/// with a mask. Text based: a password written some other way (a dollar-quoted string) is not
/// recognised, which the spec's reconcile notes.
///
/// ```
/// use mamutesql_core::sql_log::mask_passwords;
/// assert_eq!(mask_passwords("alter role a password 'it''s'"), "alter role a password '********'");
/// ```
pub fn mask_passwords(sql: &str) -> String {
    let lower = sql.to_ascii_lowercase();
    let mut out = String::new();
    let mut from = 0;
    while let Some(found) = lower[from..].find("password") {
        let after = from + found + "password".len();
        let word_start = lower[..from + found].chars().next_back();
        let boundary = word_start.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let literal = boundary.then(|| literal_after(sql, after)).flatten();
        let Some((start, end)) = literal else {
            out.push_str(&sql[from..after]);
            from = after;
            continue;
        };
        out.push_str(&sql[from..start]);
        out.push_str(MASK);
        from = end;
    }
    out.push_str(&sql[from..]);
    out
}

/// Where the quoted string that follows `at` (after spaces, and an optional `E`) starts and
/// ends. A string never closed is masked to the end of the text, the safer way to be wrong.
fn literal_after(sql: &str, at: usize) -> Option<(usize, usize)> {
    let rest = &sql[at..];
    let spaces = rest.len() - rest.trim_start().len();
    if spaces == 0 {
        return None;
    }
    let start = at + spaces;
    let escaped = sql[start..].starts_with(['E', 'e']) && sql[start + 1..].starts_with('\'');
    let open = start + usize::from(escaped);
    if !sql[open..].starts_with('\'') {
        return None;
    }
    let mut chars = sql[open + 1..].char_indices();
    while let Some((offset, character)) = chars.next() {
        let end = open + 1 + offset + 1;
        match character {
            '\\' if escaped => {
                chars.next();
            }
            '\'' if sql[end..].starts_with('\'') => {
                chars.next();
            }
            '\'' => return Some((start, end)),
            _ => {}
        }
    }
    Some((start, sql.len()))
}

#[cfg(test)]
#[path = "sql_log_tests.rs"]
mod tests;
