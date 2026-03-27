//! Keybindings management module
//!
//! Provides keybinding configuration, grouping, and conflict detection.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A single keybinding mapping
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeyBinding {
    /// Action identifier (e.g., "editor.save")
    pub action: String,
    /// Key sequence (e.g., "Ctrl+S", "Cmd+Shift+P")
    pub key_sequence: String,
    /// Context where this binding applies (e.g., "editor", "terminal")
    pub context: String,
    /// Optional condition for when this binding is enabled
    pub when_enabled: Option<String>,
}

impl Default for KeyBinding {
    fn default() -> Self {
        Self {
            action: String::new(),
            key_sequence: String::new(),
            context: String::new(),
            when_enabled: None,
        }
    }
}

impl KeyBinding {
    pub fn new(
        action: impl Into<String>,
        key_sequence: impl Into<String>,
        context: impl Into<String>,
    ) -> Self {
        Self {
            action: action.into(),
            key_sequence: key_sequence.into(),
            context: context.into(),
            when_enabled: None,
        }
    }

    pub fn with_condition(mut self, condition: impl Into<String>) -> Self {
        self.when_enabled = Some(condition.into());
        self
    }

    /// Check if this binding matches the given key in the given context
    pub fn matches(&self, key: &str, context: &str) -> bool {
        self.key_sequence.to_lowercase() == key.to_lowercase() && self.context == context
    }
}

/// A group of related keybindings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBindingGroup {
    /// Display name of the group
    pub name: String,
    /// Keybindings in this group
    pub bindings: Vec<KeyBinding>,
}

impl Default for KeyBindingGroup {
    fn default() -> Self {
        Self {
            name: String::new(),
            bindings: Vec::new(),
        }
    }
}

impl KeyBindingGroup {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            bindings: Vec::new(),
        }
    }

    pub fn add(&mut self, binding: KeyBinding) {
        self.bindings.push(binding);
    }

    pub fn find_by_key(&self, key_sequence: &str) -> Vec<&KeyBinding> {
        self.bindings
            .iter()
            .filter(|b| b.key_sequence.to_lowercase() == key_sequence.to_lowercase())
            .collect()
    }

    pub fn find_by_action(&self, action: &str) -> Option<&KeyBinding> {
        self.bindings.iter().find(|b| b.action == action)
    }
}

/// Detected keybinding conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBindingConflict {
    /// The key sequence that has conflicts
    pub key_sequence: String,
    /// The bindings that conflict
    pub conflicting_bindings: Vec<KeyBinding>,
}

impl KeyBindingConflict {
    pub fn new(key_sequence: impl Into<String>, bindings: Vec<KeyBinding>) -> Self {
        Self {
            key_sequence: key_sequence.into(),
            conflicting_bindings: bindings,
        }
    }
}

/// Global keybindings state manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBindingState {
    /// All keybinding groups
    pub groups: Vec<KeyBindingGroup>,
    /// Current filter/search query
    pub filter: String,
}

impl Default for KeyBindingState {
    fn default() -> Self {
        Self {
            groups: Vec::new(),
            filter: String::new(),
        }
    }
}

impl KeyBindingState {
    pub fn new(groups: Vec<KeyBindingGroup>) -> Self {
        Self {
            groups,
            filter: String::new(),
        }
    }

    /// Find all conflicts in the keybindings
    pub fn find_conflicts(&self) -> Vec<KeyBindingConflict> {
        let mut key_to_bindings: HashMap<String, Vec<KeyBinding>> = HashMap::new();

        // Group by key sequence (case insensitive)
        for group in &self.groups {
            for binding in &group.bindings {
                let key_lower = binding.key_sequence.to_lowercase();
                key_to_bindings
                    .entry(key_lower)
                    .or_insert_with(Vec::new)
                    .push(binding.clone());
            }
        }

        // Find conflicts (same key used for different actions)
        key_to_bindings
            .into_iter()
            .filter(|(_, bindings)| bindings.len() > 1)
            .map(|(key, bindings)| KeyBindingConflict::new(key, bindings))
            .collect()
    }

    /// Parse a key sequence string into normalized form
    /// e.g., "ctrl+shift+s" -> "Ctrl+Shift+S"
    pub fn parse_key_sequence(sequence: &str) -> String {
        let parts: Vec<&str> = sequence.split('+').collect();
        let normalized: Vec<String> = parts
            .into_iter()
            .map(|part| {
                let part = part.trim();
                // Capitalize special keys
                match part.to_lowercase().as_str() {
                    "ctrl" | "control" => "Ctrl".to_string(),
                    "alt" | "option" => "Alt".to_string(),
                    "shift" => "Shift".to_string(),
                    "cmd" | "command" | "meta" => "Cmd".to_string(),
                    "super" | "win" | "windows" => "Super".to_string(),
                    s => {
                        // Capitalize single letter keys
                        if s.len() == 1 {
                            s.to_uppercase()
                        } else {
                            // Title case for other keys like "Enter", "Escape"
                            let mut chars: Vec<char> = s.chars().collect();
                            if !chars.is_empty() {
                                chars[0] = chars[0].to_uppercase().next().unwrap_or(chars[0]);
                                for c in chars.iter_mut().skip(1) {
                                    *c = c.to_lowercase().next().unwrap_or(*c);
                                }
                            }
                            chars.into_iter().collect()
                        }
                    }
                }
            })
            .collect();
        normalized.join("+")
    }

    /// Find a binding for a key in a specific context
    pub fn find_binding(&self, key: &str, context: &str) -> Option<&KeyBinding> {
        for group in &self.groups {
            for binding in &group.bindings {
                if binding.matches(key, context) {
                    return Some(binding);
                }
            }
        }
        None
    }

    /// Search keybindings by action or key
    pub fn search(&self, query: &str) -> Vec<&KeyBinding> {
        let query_lower = query.to_lowercase();
        self.groups
            .iter()
            .flat_map(|g| g.bindings.iter())
            .filter(|b| {
                b.action.to_lowercase().contains(&query_lower)
                    || b.key_sequence.to_lowercase().contains(&query_lower)
            })
            .collect()
    }

    /// Get all bindings for a specific action
    pub fn get_bindings_for_action(&self, action: &str) -> Vec<&KeyBinding> {
        self.groups
            .iter()
            .flat_map(|g| g.bindings.iter())
            .filter(|b| b.action == action)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keybinding_creation() {
        let binding =
            KeyBinding::new("editor.save", "Ctrl+S", "editor").with_condition("editorHasFocus");

        assert_eq!(binding.action, "editor.save");
        assert_eq!(binding.key_sequence, "Ctrl+S");
        assert_eq!(binding.context, "editor");
        assert_eq!(binding.when_enabled, Some("editorHasFocus".to_string()));
    }

    #[test]
    fn test_keybinding_matches() {
        let binding = KeyBinding::new("editor.save", "Ctrl+S", "editor");

        assert!(binding.matches("Ctrl+S", "editor"));
        assert!(binding.matches("ctrl+s", "editor")); // Case insensitive
        assert!(!binding.matches("Ctrl+S", "terminal"));
        assert!(!binding.matches("Ctrl+P", "editor"));
    }

    #[test]
    fn test_keybinding_group() {
        let mut group = KeyBindingGroup::new("Editor");
        group.add(KeyBinding::new("editor.save", "Ctrl+S", "editor"));
        group.add(KeyBinding::new("editor.open", "Ctrl+O", "editor"));

        assert_eq!(group.bindings.len(), 2);
        assert!(group.find_by_action("editor.save").is_some());

        let ctrl_s = group.find_by_key("ctrl+s");
        assert_eq!(ctrl_s.len(), 1);
        assert_eq!(ctrl_s[0].action, "editor.save");
    }

    #[test]
    fn test_find_conflicts() {
        let mut group = KeyBindingGroup::new("Editor");
        group.add(KeyBinding::new("editor.save", "Ctrl+S", "editor"));
        group.add(KeyBinding::new("terminal.save", "Ctrl+S", "terminal")); // Conflict!
        group.add(KeyBinding::new("editor.open", "Ctrl+O", "editor"));

        let state = KeyBindingState::new(vec![group]);
        let conflicts = state.find_conflicts();

        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].key_sequence, "ctrl+s");
        assert_eq!(conflicts[0].conflicting_bindings.len(), 2);
    }

    #[test]
    fn test_parse_key_sequence() {
        assert_eq!(KeyBindingState::parse_key_sequence("ctrl+s"), "Ctrl+S");
        assert_eq!(
            KeyBindingState::parse_key_sequence("Ctrl+Shift+S"),
            "Ctrl+Shift+S"
        );
        assert_eq!(
            KeyBindingState::parse_key_sequence("cmd+option+enter"),
            "Cmd+Alt+Enter"
        );
        assert_eq!(
            KeyBindingState::parse_key_sequence("  ctrl  +  s  "),
            "Ctrl+S"
        );
        assert_eq!(KeyBindingState::parse_key_sequence("escape"), "Escape");
        assert_eq!(KeyBindingState::parse_key_sequence("F1"), "F1");
    }

    #[test]
    fn test_search_keybindings() {
        let mut group = KeyBindingGroup::new("Editor");
        group.add(KeyBinding::new("editor.save", "Ctrl+S", "editor"));
        group.add(KeyBinding::new("editor.open", "Ctrl+O", "editor"));

        let state = KeyBindingState::new(vec![group]);

        let results = state.search("save");
        assert_eq!(results.len(), 1);

        let results = state.search("ctrl");
        assert_eq!(results.len(), 2);

        let results = state.search("nonexistent");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_find_binding() {
        let mut group = KeyBindingGroup::new("Editor");
        group.add(KeyBinding::new("editor.save", "Ctrl+S", "editor"));

        let state = KeyBindingState::new(vec![group]);

        let binding = state.find_binding("Ctrl+S", "editor");
        assert!(binding.is_some());

        let binding = state.find_binding("Ctrl+S", "terminal");
        assert!(binding.is_none());
    }
}
