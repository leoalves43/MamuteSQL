//! Spec 019: what the SQL monitor keeps. The driver reports every statement it sends; this module
//! holds the shared types, the bounded buffer and the redaction of passwords. Pure: the window and
//! the clock live elsewhere.
use crate::lex::{skip_block_comment, skip_dollar_quote, skip_line_comment, skip_quoted};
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

/// Replaces the string after `PASSWORD` (`CREATE ROLE … PASSWORD 'x'`, `E'x'`, `$$x$$`, with
/// comments in between) with a mask. Text based: a password passed any other way (a parameter,
/// a string built by a function) is not recognised.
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

/// Where the string that follows `at` (after spaces and comments) starts and ends. A string
/// never closed is masked to the end of the text, the safer way to be wrong.
fn literal_after(sql: &str, at: usize) -> Option<(usize, usize)> {
    let bytes = sql.as_bytes();
    let start = skip_blank(bytes, at);
    match bytes.get(start..)? {
        [b'\'', ..] => Some((start, skip_quoted(bytes, start, b'\'', false))),
        [b'E' | b'e', b'\'', ..] if start > at => {
            Some((start, skip_quoted(bytes, start + 1, b'\'', true)))
        }
        // `password$x$` is one identifier, so a dollar quote needs a gap before it.
        [b'$', ..] if start > at => {
            Some((start, skip_dollar_quote(bytes, start))).filter(|&(_, end)| end > start + 1)
        }
        _ => None,
    }
}

/// The first byte at or after `from` that is neither white space nor part of a comment.
fn skip_blank(bytes: &[u8], mut from: usize) -> usize {
    loop {
        from = match bytes.get(from..) {
            Some([space, ..]) if space.is_ascii_whitespace() => from + 1,
            Some([b'-', b'-', ..]) => skip_line_comment(bytes, from),
            Some([b'/', b'*', ..]) => skip_block_comment(bytes, from),
            _ => return from,
        };
    }
}

#[cfg(test)]
#[path = "sql_log_tests.rs"]
mod tests;
