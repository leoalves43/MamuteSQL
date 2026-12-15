//! Server and database registration entries.
//!
//! A server is shown by its alias (falling back to the host), so users never have to
//! remember IP addresses. Passwords are never part of these types: see `secrets`.
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SslMode {
    Disable,
    #[default]
    Prefer,
    Require,
}

/// Drives the colour marker in the UI (see DESIGN.md `env.*` tokens).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    #[default]
    Dev,
    Staging,
    Prod,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConnectionError {
    EmptyField(&'static str),
    InvalidPort(u16),
    DuplicateDatabase(String),
    DuplicateServer(String),
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField(field) => {
                write!(f, "field `{field}` is empty; expected non-blank text")
            }
            Self::InvalidPort(port) => write!(f, "invalid port {port}; expected 1..=65535"),
            Self::DuplicateDatabase(name) => {
                write!(f, "database {name:?} is already registered on this server")
            }
            Self::DuplicateServer(id) => write!(
                f,
                "server id {id:?} is already registered; expected a unique id"
            ),
        }
    }
}

impl std::error::Error for ConnectionError {}

/// Reach the database through an SSH jump host. Authentication is key/agent based only
/// (the system `ssh` runs non-interactively), so no SSH password is ever stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SshTunnelConfig {
    pub host: String,
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    pub user: String,
    /// Private key file; `None` lets ssh use the agent and `~/.ssh/config`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_path: Option<String>,
}

fn default_ssh_port() -> u16 {
    22
}

impl SshTunnelConfig {
    pub fn new(
        host: &str,
        port: u16,
        user: &str,
        key_path: Option<&str>,
    ) -> Result<Self, ConnectionError> {
        if port == 0 {
            return Err(ConnectionError::InvalidPort(port));
        }
        Ok(Self {
            host: require_text("ssh.host", host)?,
            port,
            user: require_text("ssh.user", user)?,
            key_path: key_path
                .map(str::trim)
                .filter(|path| !path.is_empty())
                .map(str::to_string),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseEntry {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// Schemas the user chose to work with; empty means "all".
    #[serde(default)]
    pub schemas: Vec<String>,
}

impl DatabaseEntry {
    pub fn new(name: &str) -> Result<Self, ConnectionError> {
        Ok(Self {
            name: require_text("database.name", name)?,
            alias: None,
            schemas: Vec::new(),
        })
    }

    pub fn display_name(&self) -> &str {
        self.alias.as_deref().unwrap_or(&self.name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerEntry {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    pub host: String,
    pub port: u16,
    pub user: String,
    #[serde(default)]
    pub ssl_mode: SslMode,
    #[serde(default)]
    pub environment: Environment,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default)]
    pub databases: Vec<DatabaseEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssh: Option<SshTunnelConfig>,
}

impl ServerEntry {
    pub fn new(id: &str, host: &str, port: u16, user: &str) -> Result<Self, ConnectionError> {
        if port == 0 {
            return Err(ConnectionError::InvalidPort(port));
        }
        Ok(Self {
            id: require_text("server.id", id)?,
            alias: None,
            host: require_text("server.host", host)?,
            port,
            user: require_text("server.user", user)?,
            ssl_mode: SslMode::default(),
            environment: Environment::default(),
            read_only: false,
            databases: Vec::new(),
            ssh: None,
        })
    }

    pub fn display_name(&self) -> &str {
        self.alias.as_deref().unwrap_or(&self.host)
    }

    pub fn add_database(&mut self, entry: DatabaseEntry) -> Result<(), ConnectionError> {
        if self
            .databases
            .iter()
            .any(|existing| existing.name == entry.name)
        {
            return Err(ConnectionError::DuplicateDatabase(entry.name));
        }
        self.databases.push(entry);
        Ok(())
    }
}

fn require_text(field: &'static str, value: &str) -> Result<String, ConnectionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ConnectionError::EmptyField(field));
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> ServerEntry {
        ServerEntry::new("s1", " 10.0.0.5 ", 5432, "leo").unwrap()
    }

    #[test]
    fn new_server_trims_text_and_defaults_safely() {
        let entry = server();
        assert_eq!(entry.host, "10.0.0.5");
        assert_eq!(
            (entry.ssl_mode, entry.environment, entry.read_only),
            (SslMode::Prefer, Environment::Dev, false)
        );
    }

    #[test]
    fn rejects_blank_fields_and_port_zero_naming_the_value() {
        assert_eq!(
            ServerEntry::new("s1", "  ", 5432, "u"),
            Err(ConnectionError::EmptyField("server.host"))
        );
        let message = ServerEntry::new("s1", "h", 0, "u").unwrap_err().to_string();
        assert!(message.contains('0') && message.contains("1..=65535"));
    }

    #[test]
    fn ssh_config_trims_defaults_and_rejects_blank_values() {
        let config = SshTunnelConfig::new(" jump.example ", 22, "leo", Some("  ")).unwrap();
        assert_eq!(
            (config.host.as_str(), config.key_path),
            ("jump.example", None)
        );
        assert_eq!(
            SshTunnelConfig::new("", 22, "leo", None),
            Err(ConnectionError::EmptyField("ssh.host"))
        );
        assert!(SshTunnelConfig::new("h", 0, "u", None)
            .unwrap_err()
            .to_string()
            .contains("1..=65535"));
    }

    #[test]
    fn old_book_entries_without_ssh_still_load() {
        let toml_free = r#"{"id":"s","host":"h","port":5432,"user":"u"}"#;
        let entry: ServerEntry = serde_json::from_str(toml_free).unwrap();
        assert!(entry.ssh.is_none());
    }

    #[test]
    fn display_name_prefers_alias_over_host_and_name() {
        let mut entry = server();
        assert_eq!(entry.display_name(), "10.0.0.5");
        entry.alias = Some("Producao Embras".into());
        assert_eq!(entry.display_name(), "Producao Embras");
        let mut db = DatabaseEntry::new("geosiap").unwrap();
        assert_eq!(db.display_name(), "geosiap");
        db.alias = Some("Geo".into());
        assert_eq!(db.display_name(), "Geo");
    }

    #[test]
    fn several_databases_on_one_server_reject_duplicates() {
        let mut entry = server();
        entry
            .add_database(DatabaseEntry::new("a").unwrap())
            .unwrap();
        entry
            .add_database(DatabaseEntry::new("b").unwrap())
            .unwrap();
        let again = entry.add_database(DatabaseEntry::new("a").unwrap());
        assert_eq!(again, Err(ConnectionError::DuplicateDatabase("a".into())));
        assert_eq!(entry.databases.len(), 2);
    }
}
