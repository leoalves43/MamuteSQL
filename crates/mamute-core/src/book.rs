//! The set of registered servers, with unique ids.
use crate::connection::{ConnectionError, ServerEntry};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionBook {
    #[serde(default)]
    servers: Vec<ServerEntry>,
}

impl ConnectionBook {
    pub fn servers(&self) -> &[ServerEntry] {
        &self.servers
    }

    pub fn get(&self, id: &str) -> Option<&ServerEntry> {
        self.servers.iter().find(|server| server.id == id)
    }

    pub fn add(&mut self, server: ServerEntry) -> Result<(), ConnectionError> {
        if self.get(&server.id).is_some() {
            return Err(ConnectionError::DuplicateServer(server.id));
        }
        self.servers.push(server);
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> Option<ServerEntry> {
        let position = self.servers.iter().position(|server| server.id == id)?;
        Some(self.servers.remove(position))
    }

    /// Call after deserializing: a hand-edited file may hold duplicate ids.
    pub fn validate(&self) -> Result<(), ConnectionError> {
        let mut seen: Vec<&str> = Vec::new();
        for server in &self.servers {
            if seen.contains(&server.id.as_str()) {
                return Err(ConnectionError::DuplicateServer(server.id.clone()));
            }
            seen.push(&server.id);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str) -> ServerEntry {
        ServerEntry::new(id, "h", 5432, "u").unwrap()
    }

    #[test]
    fn add_get_remove_round_trip() {
        let mut book = ConnectionBook::default();
        book.add(entry("a")).unwrap();
        assert!(book.get("a").is_some());
        assert_eq!(book.remove("a").map(|s| s.id), Some("a".to_string()));
        assert!(book.remove("a").is_none());
    }

    #[test]
    fn duplicate_id_is_rejected_on_add_and_on_validate() {
        let mut book = ConnectionBook::default();
        book.add(entry("a")).unwrap();
        assert_eq!(
            book.add(entry("a")),
            Err(ConnectionError::DuplicateServer("a".into()))
        );
        book.servers.push(entry("a"));
        assert_eq!(
            book.validate(),
            Err(ConnectionError::DuplicateServer("a".into()))
        );
    }
}
