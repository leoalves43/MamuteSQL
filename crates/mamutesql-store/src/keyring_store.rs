//! Password storage in the OS credential store (Secret Service default collection on
//! Linux, i.e. GNOME Keyring; Keychain on macOS; Credential Manager on Windows).
use keyring::Entry;
use mamutesql_core::secrets::{SecretError, SecretStore};

pub struct KeyringSecretStore {
    service: String,
}

impl KeyringSecretStore {
    /// `service` namespaces entries, e.g. `"mamutesql"`.
    pub fn new(service: &str) -> Self {
        Self {
            service: service.to_string(),
        }
    }

    fn entry(&self, operation: &'static str, server_id: &str) -> Result<Entry, SecretError> {
        Entry::new(&self.service, server_id).map_err(|error| failure(operation, server_id, &error))
    }
}

fn failure(operation: &'static str, server_id: &str, error: &keyring::Error) -> SecretError {
    SecretError {
        operation,
        server_id: server_id.to_string(),
        reason: error.to_string(),
    }
}

impl SecretStore for KeyringSecretStore {
    fn save(&self, server_id: &str, password: &str) -> Result<(), SecretError> {
        let entry = self.entry("save", server_id)?;
        entry
            .set_password(password)
            .map_err(|error| failure("save", server_id, &error))
    }

    fn load(&self, server_id: &str) -> Result<Option<String>, SecretError> {
        match self.entry("load", server_id)?.get_password() {
            Ok(password) => Ok(Some(password)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(failure("load", server_id, &error)),
        }
    }

    fn remove(&self, server_id: &str) -> Result<(), SecretError> {
        match self.entry("remove", server_id)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(failure("remove", server_id, &error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs a running Secret Service (GNOME Keyring). Run: `cargo test -p mamutesql-store -- --ignored`.
    #[test]
    #[ignore = "touches the real OS keyring"]
    fn real_keyring_round_trip_and_idempotent_remove() {
        let store = KeyringSecretStore::new("mamutesql-test");
        store.save("t3-roundtrip", "s3cret").unwrap();
        assert_eq!(
            store.load("t3-roundtrip").unwrap().as_deref(),
            Some("s3cret")
        );
        store.remove("t3-roundtrip").unwrap();
        store.remove("t3-roundtrip").unwrap();
        assert_eq!(store.load("t3-roundtrip").unwrap(), None);
    }
}
