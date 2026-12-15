//! Database-agnostic types exchanged between the UI and a database driver.
use crate::connection::SslMode;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Everything needed to open one session; the password comes from the `SecretStore`.
#[derive(Clone)]
pub struct ConnectionParams {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub password: String,
    pub ssl_mode: SslMode,
}

// Hand-written so a stray `{:?}` in a log line can never print the password.
impl fmt::Debug for ConnectionParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ConnectionParams({}@{}:{}/{}, ssl={:?}, password=***)",
            self.user, self.host, self.port, self.database, self.ssl_mode
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectKind {
    Table,
    View,
    MaterializedView,
    Sequence,
    ForeignTable,
    Function,
    Procedure,
    Domain,
    EnumType,
    CompositeType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CatalogObject {
    pub schema: String,
    pub name: String,
    pub kind: ObjectKind,
}

/// A metadata search match; `column` is set when the match is a column of `name`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MetadataHit {
    pub schema: String,
    pub name: String,
    pub kind: ObjectKind,
    pub column: Option<String>,
}

/// One privilege held on an object; `grantee` is `PUBLIC` for everyone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PrivilegeGrant {
    pub grantee: String,
    pub privilege: String,
    pub grantable: bool,
}

/// One backend from pg_stat_activity; `blocked_by` lists the pids it waits for.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BackendActivity {
    pub pid: i32,
    pub user: Option<String>,
    pub database: Option<String>,
    pub application: String,
    pub client: Option<String>,
    pub state: Option<String>,
    pub wait: Option<String>,
    pub query: String,
    pub query_seconds: Option<f64>,
    pub blocked_by: Vec<i32>,
}

/// A transaction left in PREPARED state (two-phase commit), which holds locks until resolved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreparedTransaction {
    pub gid: String,
    pub owner: String,
    pub database: String,
    pub prepared_at: String,
}

/// Which way to walk the dependency graph from an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DependencyDirection {
    /// Objects that need this one (views on it, tables with a foreign key to it).
    UsedBy,
    /// Objects this one needs.
    DependsOn,
}

/// One row of a dependency walk, in depth-first order; `depth` 1 are direct neighbours.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DependencyNode {
    pub schema: String,
    pub name: String,
    pub kind: ObjectKind,
    pub depth: i32,
}

/// Wraps `text` as a case-insensitive "contains" LIKE pattern, escaping `%`, `_` and `\`
/// so a user typing `a_b` searches for that literal text.
///
/// ```
/// use mamutesql_core::driver::contains_pattern;
/// assert_eq!(contains_pattern("a_b%"), "%a\\_b\\%%");
/// ```
pub fn contains_pattern(text: &str) -> String {
    let escaped: String = text
        .chars()
        .flat_map(|c| {
            let needs_escape = matches!(c, '%' | '_' | '\\');
            needs_escape.then_some('\\').into_iter().chain([c])
        })
        .collect();
    format!("%{escaped}%")
}

/// One statement's outcome. Cells are the server's text representation (`None` = NULL).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ResultSet {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Option<String>>>,
    pub rows_affected: u64,
    /// True when `rows` was cut at the row cap; `rows_affected` still holds the server's count.
    pub truncated: bool,
}

impl ResultSet {
    /// Keeps at most `max_rows` rows and flags the cut.
    pub fn capped(mut self, max_rows: usize) -> Self {
        if self.rows.len() > max_rows {
            self.rows.truncate(max_rows);
            self.truncated = true;
        }
        self
    }
}

/// One table-like object and its columns, for autocomplete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TableColumns {
    pub schema: String,
    pub name: String,
    pub columns: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DriverError {
    pub operation: &'static str,
    pub reason: String,
}

impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} failed: {}", self.operation, self.reason)
    }
}

impl std::error::Error for DriverError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_never_contains_the_password() {
        let params = ConnectionParams {
            host: "h".into(),
            port: 5432,
            database: "d".into(),
            user: "u".into(),
            password: "hunter2".into(),
            ssl_mode: SslMode::Prefer,
        };
        let text = format!("{params:?}");
        assert!(!text.contains("hunter2") && text.contains("u@h:5432/d"));
    }

    #[test]
    fn capped_truncates_and_flags_only_when_needed() {
        let set = ResultSet {
            rows: vec![vec![None]; 5],
            ..ResultSet::default()
        };
        assert!(!set.clone().capped(5).truncated);
        let cut = set.capped(2);
        assert_eq!((cut.rows.len(), cut.truncated), (2, true));
    }

    #[test]
    fn driver_error_names_operation_and_reason() {
        let error = DriverError {
            operation: "connect",
            reason: "timeout".into(),
        };
        assert_eq!(error.to_string(), "connect failed: timeout");
    }
}
