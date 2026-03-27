//! State management module
//!
//! Provides state interface types and snapshots.

use serde::{Deserialize, Serialize};
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

/// Trait for application state
pub trait AppState: Send + Sync + 'static {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn type_name(&self) -> &'static str;
}

/// Type-safe state reference
#[derive(Debug, Clone)]
pub struct StateRef<T: 'static> {
    inner: Arc<std::sync::RwLock<T>>,
}

impl<T: 'static> Default for StateRef<T>
where
    T: Default,
{
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T: 'static> StateRef<T> {
    pub fn new(value: T) -> Self {
        Self {
            inner: Arc::new(std::sync::RwLock::new(value)),
        }
    }

    pub fn read<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&T) -> R,
    {
        let guard = self.inner.read().unwrap();
        f(&*guard)
    }

    pub fn write<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&mut T) -> R,
    {
        let mut guard = self.inner.write().unwrap();
        f(&mut *guard)
    }

    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.read(|v| v.clone())
    }

    pub fn set(&self, value: T) {
        self.write(|v| *v = value);
    }

    pub fn update<F>(&self, f: F)
    where
        F: FnOnce(&mut T),
    {
        self.write(|v| f(v));
    }
}

/// State snapshot for queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateSnapshot {
    pub timestamp: u64,
    pub data: HashMap<String, serde_json::Value>,
    pub version: u32,
}

impl Default for StateSnapshot {
    fn default() -> Self {
        Self::new()
    }
}

impl StateSnapshot {
    pub fn new() -> Self {
        Self {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            data: HashMap::new(),
            version: 0,
        }
    }

    pub fn with_version(mut self, version: u32) -> Self {
        self.version = version;
        self
    }

    pub fn insert(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.data.insert(key.into(), value);
    }

    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        self.data.get(key)
    }

    pub fn get_as<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        self.data
            .get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    pub fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    pub fn remove(&mut self, key: &str) -> Option<serde_json::Value> {
        self.data.remove(key)
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub fn entry_count(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.data.keys()
    }

    pub fn touch(&mut self) {
        self.timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_ref_creation() {
        let state = StateRef::new(42i32);
        assert_eq!(state.get(), 42);
    }

    #[test]
    fn test_state_ref_default() {
        let state: StateRef<Vec<i32>> = StateRef::default();
        assert!(state.get().is_empty());
    }

    #[test]
    fn test_state_ref_read() {
        let state = StateRef::new(vec![1, 2, 3]);
        let len = state.read(|v| v.len());
        assert_eq!(len, 3);
    }

    #[test]
    fn test_state_ref_write() {
        let state = StateRef::new(0i32);
        state.write(|v| *v = 100);
        assert_eq!(state.get(), 100);
    }

    #[test]
    fn test_state_ref_set() {
        let state = StateRef::new("hello".to_string());
        state.set("world".to_string());
        assert_eq!(state.get(), "world");
    }

    #[test]
    fn test_state_ref_update() {
        let state = StateRef::new(vec![1, 2, 3]);
        state.update(|v| v.push(4));
        assert_eq!(state.get(), vec![1, 2, 3, 4]);
    }

    #[test]
    fn test_state_snapshot_creation() {
        let snapshot = StateSnapshot::new();
        assert!(snapshot.is_empty());
        assert_eq!(snapshot.version, 0);
    }

    #[test]
    fn test_state_snapshot_default() {
        let snapshot = StateSnapshot::default();
        assert!(snapshot.is_empty());
    }

    #[test]
    fn test_state_snapshot_insert_get() {
        let mut snapshot = StateSnapshot::new();
        snapshot.insert("count", serde_json::json!(42));

        assert!(snapshot.contains("count"));
        assert_eq!(snapshot.get("count"), Some(&serde_json::json!(42)));
        assert_eq!(snapshot.entry_count(), 1);
    }

    #[test]
    fn test_state_snapshot_get_as() {
        let mut snapshot = StateSnapshot::new();
        snapshot.insert("value", serde_json::json!("test"));

        let val: Option<String> = snapshot.get_as("value");
        assert_eq!(val, Some("test".to_string()));

        let missing: Option<String> = snapshot.get_as("missing");
        assert!(missing.is_none());
    }

    #[test]
    fn test_state_snapshot_remove() {
        let mut snapshot = StateSnapshot::new();
        snapshot.insert("key", serde_json::json!(1));

        let removed = snapshot.remove("key");
        assert_eq!(removed, Some(serde_json::json!(1)));
        assert!(snapshot.is_empty());
    }

    #[test]
    fn test_state_snapshot_clear() {
        let mut snapshot = StateSnapshot::new();
        snapshot.insert("a", serde_json::json!(1));
        snapshot.insert("b", serde_json::json!(2));

        snapshot.clear();
        assert!(snapshot.is_empty());
    }

    #[test]
    fn test_state_snapshot_with_version() {
        let snapshot = StateSnapshot::new().with_version(5);
        assert_eq!(snapshot.version, 5);
    }

    #[test]
    fn test_state_snapshot_keys() {
        let mut snapshot = StateSnapshot::new();
        snapshot.insert("a", serde_json::json!(1));
        snapshot.insert("b", serde_json::json!(2));

        let keys: Vec<_> = snapshot.keys().collect();
        assert_eq!(keys.len(), 2);
    }

    #[test]
    fn test_state_snapshot_touch() {
        let mut snapshot = StateSnapshot::new();
        let original_ts = snapshot.timestamp;

        std::thread::sleep(std::time::Duration::from_millis(1100));
        snapshot.touch();

        assert!(snapshot.timestamp >= original_ts);
    }
}
