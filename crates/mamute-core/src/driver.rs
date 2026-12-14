//! Database-agnostic types exchanged between the UI and a database driver.
use crate::connection::SslMode;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    Table,
    View,
    MaterializedView,
    Sequence,
    ForeignTable,
    Function,
    Procedure,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogObject {
    pub schema: String,
    pub name: String,
    pub kind: ObjectKind,
}

/// One statement's outcome. Cells are the server's text representation (`None` = NULL).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResultSet {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Option<String>>>,
    pub rows_affected: u64,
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
    fn driver_error_names_operation_and_reason() {
        let error = DriverError {
            operation: "connect",
            reason: "timeout".into(),
        };
        assert_eq!(error.to_string(), "connect failed: timeout");
    }
}
