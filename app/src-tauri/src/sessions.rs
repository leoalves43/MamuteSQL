//! Open database sessions, one per query tab, addressed by an opaque id.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

pub struct SessionRegistry<S> {
    next_id: AtomicU64,
    sessions: Mutex<HashMap<String, Arc<S>>>,
}

impl<S> Default for SessionRegistry<S> {
    fn default() -> Self {
        Self {
            next_id: AtomicU64::new(1),
            sessions: Mutex::new(HashMap::new()),
        }
    }
}

impl<S> SessionRegistry<S> {
    pub fn insert(&self, session: S) -> String {
        let id = format!("session-{}", self.next_id.fetch_add(1, Ordering::Relaxed));
        self.lock().insert(id.clone(), Arc::new(session));
        id
    }

    pub fn get(&self, id: &str) -> Result<Arc<S>, String> {
        self.lock()
            .get(id)
            .cloned()
            .ok_or_else(|| format!("no open session {id:?}; reopen the tab's connection"))
    }

    /// Dropping the last `Arc` closes the connection.
    pub fn remove(&self, id: &str) {
        self.lock().remove(id);
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Arc<S>>> {
        self.sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_get_remove_with_unique_ids() {
        let registry = SessionRegistry::<&str>::default();
        let first = registry.insert("a");
        let second = registry.insert("b");
        assert_ne!(first, second);
        assert_eq!(*registry.get(&first).unwrap(), "a");
        registry.remove(&first);
        assert!(registry.get(&first).unwrap_err().contains(&first));
        assert_eq!(*registry.get(&second).unwrap(), "b");
    }
}
