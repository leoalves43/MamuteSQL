//! Password storage port. Real backends (OS keyring) live in `mamutesql-store`.
use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;

#[derive(Debug, PartialEq, Eq)]
pub struct SecretError {
    pub operation: &'static str,
    pub server_id: String,
    pub reason: String,
}

impl fmt::Display for SecretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "secret store failed to {} for server {:?}: {}",
            self.operation, self.server_id, self.reason
        )
    }
}

impl std::error::Error for SecretError {}

/// Keyed by server id. `remove` is idempotent; `load` returns `None` when nothing is saved.
pub trait SecretStore {
    fn save(&self, server_id: &str, password: &str) -> Result<(), SecretError>;
    fn load(&self, server_id: &str) -> Result<Option<String>, SecretError>;
    fn remove(&self, server_id: &str) -> Result<(), SecretError>;
}

/// Session-only store: used by tests and as the fallback when no keyring is available.
#[derive(Default)]
pub struct InMemorySecretStore {
    secrets: Mutex<HashMap<String, String>>,
}

impl InMemorySecretStore {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.secrets
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl SecretStore for InMemorySecretStore {
    fn save(&self, server_id: &str, password: &str) -> Result<(), SecretError> {
        self.lock()
            .insert(server_id.to_string(), password.to_string());
        Ok(())
    }

    fn load(&self, server_id: &str) -> Result<Option<String>, SecretError> {
        Ok(self.lock().get(server_id).cloned())
    }

    fn remove(&self, server_id: &str) -> Result<(), SecretError> {
        self.lock().remove(server_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_load_remove_round_trip() {
        let store = InMemorySecretStore::default();
        assert_eq!(store.load("s1").unwrap(), None);
        store.save("s1", "pw").unwrap();
        assert_eq!(store.load("s1").unwrap().as_deref(), Some("pw"));
        store.remove("s1").unwrap();
        store.remove("s1").unwrap();
        assert_eq!(store.load("s1").unwrap(), None);
    }

    #[test]
    fn error_message_names_operation_server_and_reason() {
        let error = SecretError {
            operation: "save",
            server_id: "s1".into(),
            reason: "locked".into(),
        };
        let message = error.to_string();
        assert!(message.contains("save") && message.contains("s1") && message.contains("locked"));
    }
}
