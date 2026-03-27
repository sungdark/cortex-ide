//! Git settings panel types.

use serde::{Deserialize, Serialize};

/// A git configuration entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitConfigEntry {
    pub key: String,
    pub value: String,
    pub scope: ConfigScope,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConfigScope {
    System,
    Global,
    Local,
    Worktree,
}

impl Default for ConfigScope {
    fn default() -> Self {
        Self::Local
    }
}

/// State for the git settings panel.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitSettingsState {
    pub entries: Vec<GitConfigEntry>,
    pub filter: String,
    pub scope_filter: Option<ConfigScope>,
    pub editing_key: Option<String>,
    pub editing_value: String,
}

impl GitSettingsState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn filtered_entries(&self) -> Vec<&GitConfigEntry> {
        self.entries
            .iter()
            .filter(|e| {
                let matches_filter = self.filter.is_empty()
                    || e.key.to_lowercase().contains(&self.filter.to_lowercase())
                    || e.value.to_lowercase().contains(&self.filter.to_lowercase());
                let matches_scope =
                    self.scope_filter.is_none() || self.scope_filter == Some(e.scope);
                matches_filter && matches_scope
            })
            .collect()
    }

    pub fn get(&self, key: &str) -> Option<&GitConfigEntry> {
        self.entries.iter().find(|e| e.key == key)
    }

    pub fn get_value(&self, key: &str) -> Option<&str> {
        self.get(key).map(|e| e.value.as_str())
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>, scope: ConfigScope) {
        let key = key.into();
        if let Some(entry) = self.entries.iter_mut().find(|e| e.key == key) {
            entry.value = value.into();
            entry.scope = scope;
        } else {
            self.entries.push(GitConfigEntry {
                key,
                value: value.into(),
                scope,
                source: None,
            });
        }
    }

    pub fn unset(&mut self, key: &str) -> Option<GitConfigEntry> {
        if let Some(pos) = self.entries.iter().position(|e| e.key == key) {
            Some(self.entries.remove(pos))
        } else {
            None
        }
    }

    pub fn user_name(&self) -> Option<&str> {
        self.get_value("user.name")
    }

    pub fn user_email(&self) -> Option<&str> {
        self.get_value("user.email")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_scope_default() {
        let scope = ConfigScope::default();
        assert_eq!(scope, ConfigScope::Local);
    }

    #[test]
    fn test_git_settings_state_set() {
        let mut state = GitSettingsState::new();
        state.set("user.name", "Test User", ConfigScope::Global);
        state.set("user.email", "test@example.com", ConfigScope::Global);

        assert_eq!(state.entries.len(), 2);
        assert_eq!(state.user_name(), Some("Test User"));
        assert_eq!(state.user_email(), Some("test@example.com"));
    }

    #[test]
    fn test_git_settings_state_update() {
        let mut state = GitSettingsState::new();
        state.set("core.editor", "vim", ConfigScope::Global);
        state.set("core.editor", "nano", ConfigScope::Local);

        assert_eq!(state.entries.len(), 1);
        assert_eq!(state.get_value("core.editor"), Some("nano"));
        assert_eq!(state.get("core.editor").unwrap().scope, ConfigScope::Local);
    }

    #[test]
    fn test_git_settings_state_filter() {
        let mut state = GitSettingsState::new();
        state.set("user.name", "Test", ConfigScope::Global);
        state.set("core.editor", "vim", ConfigScope::Local);
        state.filter = "user".into();

        let filtered = state.filtered_entries();
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn test_git_settings_state_unset() {
        let mut state = GitSettingsState::new();
        state.set("test.key", "value", ConfigScope::Local);
        let removed = state.unset("test.key");
        assert!(removed.is_some());
        assert_eq!(state.entries.len(), 0);
    }
}
