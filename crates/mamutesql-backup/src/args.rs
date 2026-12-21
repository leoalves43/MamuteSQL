//! Arguments and environment for each program. The connection travels in the environment, so
//! the password is never on a command line and a database name is never read as options.

use mamutesql_core::connection::SslMode;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// The tunnel's local end when the server is reached through SSH.
    pub host: String,
    pub port: u16,
    pub user: String,
    pub database: String,
    pub password: Option<String>,
    pub ssl_mode: SslMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DumpFormat {
    /// Compressed `.dump`, read by `pg_restore`.
    Custom,
    /// Plain `.sql`, read by `psql`.
    Plain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Content {
    Everything,
    StructureOnly,
    DataOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DumpRequest {
    pub file: PathBuf,
    pub format: DumpFormat,
    pub content: Content,
    /// Empty means the whole database.
    pub schemas: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct RestoreOptions {
    /// Drop existing objects first (`.dump` only, AC81).
    pub clean: bool,
    /// One transaction that stops at the first error (AC82).
    pub all_or_nothing: bool,
}

/// Every `PG*` variable the programs need. Callers drop the inherited ones first.
pub fn connection_env(connection: &Connection) -> Vec<(&'static str, String)> {
    let ssl = match connection.ssl_mode {
        SslMode::Disable => "disable",
        SslMode::Prefer => "prefer",
        SslMode::Require => "require",
    };
    let mut env = vec![
        ("PGHOST", connection.host.clone()),
        ("PGPORT", connection.port.to_string()),
        ("PGUSER", connection.user.clone()),
        ("PGDATABASE", connection.database.clone()),
        ("PGSSLMODE", ssl.to_string()),
        ("PGAPPNAME", "MamuteSQL".to_string()),
    ];
    if let Some(password) = &connection.password {
        env.push(("PGPASSWORD", password.clone()));
    }
    env
}

fn owned(args: &[&str]) -> Vec<String> {
    args.iter().map(ToString::to_string).collect()
}

// pg_dump reads -n as a pattern: quoting keeps case, dots and wildcards literal.
fn schema_pattern(schema: &str) -> String {
    format!("\"{}\"", schema.replace('"', "\"\""))
}

/// `pg_dump` arguments. `--no-password` makes a wrong password fail instead of waiting.
pub fn dump_args(request: &DumpRequest) -> Vec<String> {
    let format = match request.format {
        DumpFormat::Custom => "--format=custom",
        DumpFormat::Plain => "--format=plain",
    };
    let mut args = owned(&["--no-password", "--verbose", format]);
    match request.content {
        Content::Everything => {}
        Content::StructureOnly => args.push("--schema-only".into()),
        Content::DataOnly => args.push("--data-only".into()),
    }
    for schema in &request.schemas {
        args.extend(["--schema".into(), schema_pattern(schema)]);
    }
    args.extend(["--file".into(), request.file.display().to_string()]);
    args
}

/// `pg_restore` arguments that turn a `.dump` into SQL on standard output.
pub fn script_args(file: &Path, options: RestoreOptions) -> Vec<String> {
    let mut args = owned(&["--verbose", "--file=-"]);
    if options.clean {
        args.extend(owned(&["--clean", "--if-exists"]));
    }
    args.push(file.display().to_string());
    args
}

/// `psql` arguments that run SQL from standard input. `-X` ignores the user's `.psqlrc`.
pub fn psql_args(options: RestoreOptions) -> Vec<String> {
    let mut args = owned(&["--no-psqlrc", "--no-password", "--quiet", "--file=-"]);
    if options.all_or_nothing {
        args.extend(owned(&["--single-transaction", "--set=ON_ERROR_STOP=1"]));
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connection() -> Connection {
        Connection {
            host: "127.0.0.1".into(),
            port: 6000,
            user: "app".into(),
            database: "a=b".into(),
            password: Some("s3cret".into()),
            ssl_mode: SslMode::Require,
        }
    }

    #[test]
    fn password_and_database_travel_in_the_environment() {
        let env = connection_env(&connection());
        assert!(env.contains(&("PGPASSWORD", "s3cret".into())));
        assert!(env.contains(&("PGDATABASE", "a=b".into())));
        assert!(env.contains(&("PGSSLMODE", "require".into())));
    }

    #[test]
    fn dump_of_chosen_schemas_quotes_them() {
        let args = dump_args(&DumpRequest {
            file: "x.sql".into(),
            format: DumpFormat::Plain,
            content: Content::StructureOnly,
            schemas: vec!["My\"S".into()],
        });
        let expected = [
            "--schema-only",
            "--schema",
            "\"My\"\"S\"",
            "--file",
            "x.sql",
        ];
        assert!(args.ends_with(&owned(&expected)), "{args:?}");
        assert!(args.contains(&"--format=plain".to_string()));
    }

    #[test]
    fn restore_flags_follow_the_options() {
        let safe = RestoreOptions {
            clean: false,
            all_or_nothing: true,
        };
        assert!(psql_args(safe).contains(&"--single-transaction".to_string()));
        assert!(!script_args(Path::new("a.dump"), safe).contains(&"--clean".to_string()));
        let loose = RestoreOptions {
            clean: true,
            all_or_nothing: false,
        };
        assert!(!psql_args(loose).contains(&"--set=ON_ERROR_STOP=1".to_string()));
        assert!(script_args(Path::new("a.dump"), loose).contains(&"--if-exists".to_string()));
    }
}
