//! Reads and writes the connection book as TOML. Passwords are never written here.
use mamutesql_core::book::ConnectionBook;
use mamutesql_core::connection::ConnectionError;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum StoreError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    Parse {
        path: PathBuf,
        reason: String,
    },
    Invalid {
        path: PathBuf,
        source: ConnectionError,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "cannot access {}: {source}", path.display()),
            Self::Parse { path, reason } => write!(
                f,
                "{} is not a valid connection book (expected TOML): {reason}",
                path.display()
            ),
            Self::Invalid { path, source } => write!(
                f,
                "{} holds an invalid connection book: {source}",
                path.display()
            ),
        }
    }
}

impl std::error::Error for StoreError {}

/// A missing file is a fresh install: it yields an empty book, not an error.
pub fn load_book(path: &Path) -> Result<ConnectionBook, StoreError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(ConnectionBook::default())
        }
        Err(source) => {
            return Err(StoreError::Io {
                path: path.into(),
                source,
            })
        }
    };
    let book: ConnectionBook = toml::from_str(&text).map_err(|error| StoreError::Parse {
        path: path.into(),
        reason: error.to_string(),
    })?;
    book.validate().map_err(|source| StoreError::Invalid {
        path: path.into(),
        source,
    })?;
    Ok(book)
}

/// Writes to a temp file next to the target, then renames: a crash never leaves half a file.
pub fn save_book(path: &Path, book: &ConnectionBook) -> Result<(), StoreError> {
    let text = toml::to_string_pretty(book).map_err(|error| StoreError::Parse {
        path: path.into(),
        reason: error.to_string(),
    })?;
    write_atomically(path, &text).map_err(|source| StoreError::Io {
        path: path.into(),
        source,
    })
}

fn write_atomically(path: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("toml.tmp");
    fs::write(&temp, text)?;
    fs::rename(&temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamutesql_core::connection::{DatabaseEntry, Environment, ServerEntry};

    fn sample_book() -> ConnectionBook {
        let mut server = ServerEntry::new("s1", "187.0.0.1", 5432, "leo").unwrap();
        server.alias = Some("Producao".into());
        server.environment = Environment::Prod;
        let mut db = DatabaseEntry::new("geo").unwrap();
        db.alias = Some("Geo".into());
        server.add_database(db).unwrap();
        let mut book = ConnectionBook::default();
        book.add(server).unwrap();
        book
    }

    #[test]
    fn missing_file_yields_empty_book() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            load_book(&dir.path().join("none.toml")).unwrap(),
            ConnectionBook::default()
        );
    }

    #[test]
    fn save_then_load_round_trips_in_nested_dir() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/b/connections.toml");
        save_book(&path, &sample_book()).unwrap();
        assert_eq!(load_book(&path).unwrap(), sample_book());
    }

    #[test]
    fn saved_text_has_no_password_field() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("c.toml");
        save_book(&path, &sample_book()).unwrap();
        assert!(!fs::read_to_string(&path)
            .unwrap()
            .to_lowercase()
            .contains("pass"));
    }

    #[test]
    fn garbage_and_duplicate_ids_report_path_and_reason() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.toml");
        fs::write(&path, "servers = 5").unwrap();
        assert!(matches!(load_book(&path), Err(StoreError::Parse { .. })));
        let one = "[[servers]]\nid=\"a\"\nhost=\"h\"\nport=1\nuser=\"u\"\n";
        fs::write(&path, format!("{one}{one}")).unwrap();
        let message = load_book(&path).unwrap_err().to_string();
        assert!(message.contains("bad.toml") && message.contains("\"a\""));
    }
}
