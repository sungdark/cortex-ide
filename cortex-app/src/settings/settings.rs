//! Settings management module
//!
//! Provides structured settings with groups, entries, and search functionality.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A single settings entry with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsEntry {
    /// Unique key identifier for this setting
    pub key: String,
    /// Current value of the setting
    pub value: SettingsValue,
    /// Schema describing the expected type and constraints
    pub schema: SettingsSchema,
    /// Human-readable description
    pub description: String,
}

impl Default for SettingsEntry {
    fn default() -> Self {
        Self {
            key: String::new(),
            value: SettingsValue::String(String::new()),
            schema: SettingsSchema::default(),
            description: String::new(),
        }
    }
}

impl SettingsEntry {
    /// Create a new settings entry
    pub fn new(
        key: impl Into<String>,
        value: SettingsValue,
        schema: SettingsSchema,
        description: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            value,
            schema,
            description: description.into(),
        }
    }

    /// Check if this entry matches a search query
    pub fn matches_search(&self, query: &str) -> bool {
        let query_lower = query.to_lowercase();
        self.key.to_lowercase().contains(&query_lower)
            || self.description.to_lowercase().contains(&query_lower)
    }

    /// Validate the value against the schema
    pub fn validate(&self) -> bool {
        self.schema.validate(&self.value)
    }
}

/// Value types for settings
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum SettingsValue {
    String(String),
    Number(f64),
    Integer(i64),
    Boolean(bool),
    Array(Vec<SettingsValue>),
    Object(HashMap<String, SettingsValue>),
}

impl Default for SettingsValue {
    fn default() -> Self {
        SettingsValue::String(String::new())
    }
}

impl SettingsValue {
    pub fn as_string(&self) -> Option<&str> {
        match self {
            SettingsValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            SettingsValue::Boolean(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            SettingsValue::Number(n) => Some(*n),
            SettingsValue::Integer(i) => Some(*i as f64),
            _ => None,
        }
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            SettingsValue::Integer(i) => Some(*i),
            SettingsValue::Number(n) => Some(*n as i64),
            _ => None,
        }
    }
}

/// Schema describing valid values for a setting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsSchema {
    /// Type of the value
    pub value_type: SettingsValueType,
    /// Optional minimum value for numbers
    pub min: Option<f64>,
    /// Optional maximum value for numbers
    pub max: Option<f64>,
    /// Optional allowed values for enum types
    pub enum_values: Vec<String>,
    /// Default value
    pub default: Option<SettingsValue>,
}

impl Default for SettingsSchema {
    fn default() -> Self {
        Self {
            value_type: SettingsValueType::String,
            min: None,
            max: None,
            enum_values: Vec::new(),
            default: None,
        }
    }
}

impl SettingsSchema {
    /// Validate a value against this schema
    pub fn validate(&self, value: &SettingsValue) -> bool {
        // Check type matches
        let type_matches = match (&self.value_type, value) {
            (SettingsValueType::String, SettingsValue::String(_)) => true,
            (SettingsValueType::Number, SettingsValue::Number(_)) => true,
            (SettingsValueType::Number, SettingsValue::Integer(_)) => true,
            (SettingsValueType::Integer, SettingsValue::Integer(_)) => true,
            (SettingsValueType::Boolean, SettingsValue::Boolean(_)) => true,
            (SettingsValueType::Array, SettingsValue::Array(_)) => true,
            (SettingsValueType::Object, SettingsValue::Object(_)) => true,
            (SettingsValueType::Enum, SettingsValue::String(s)) => self.enum_values.contains(s),
            _ => false,
        };

        if !type_matches {
            return false;
        }

        // Check range for numbers
        if let Some(n) = value.as_number() {
            if let Some(min) = self.min {
                if n < min {
                    return false;
                }
            }
            if let Some(max) = self.max {
                if n > max {
                    return false;
                }
            }
        }

        true
    }
}

/// Types of setting values
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SettingsValueType {
    String,
    Number,
    Integer,
    Boolean,
    Array,
    Object,
    Enum,
}

/// A group of related settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsGroup {
    /// Display name of the group
    pub name: String,
    /// Settings entries in this group
    pub entries: Vec<SettingsEntry>,
}

impl Default for SettingsGroup {
    fn default() -> Self {
        Self {
            name: String::new(),
            entries: Vec::new(),
        }
    }
}

impl SettingsGroup {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            entries: Vec::new(),
        }
    }

    /// Add an entry to this group
    pub fn add(&mut self, entry: SettingsEntry) {
        self.entries.push(entry);
    }

    /// Get an entry by key
    pub fn get(&self, key: &str) -> Option<&SettingsEntry> {
        self.entries.iter().find(|e| e.key == key)
    }

    /// Get a mutable entry by key
    pub fn get_mut(&mut self, key: &str) -> Option<&mut SettingsEntry> {
        self.entries.iter_mut().find(|e| e.key == key)
    }

    /// Filter entries by search query
    pub fn filter_entries(&self, query: &str) -> Vec<&SettingsEntry> {
        if query.is_empty() {
            return self.entries.iter().collect();
        }
        self.entries
            .iter()
            .filter(|e| e.matches_search(query))
            .collect()
    }
}

/// Global settings state manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsState {
    /// All settings groups
    pub groups: Vec<SettingsGroup>,
    /// Current filter/search query
    pub filter: String,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            groups: Vec::new(),
            filter: String::new(),
        }
    }
}

impl SettingsState {
    pub fn new(groups: Vec<SettingsGroup>) -> Self {
        Self {
            groups,
            filter: String::new(),
        }
    }

    /// Get a setting value by key (searches all groups)
    pub fn get(&self, key: &str) -> Option<&SettingsEntry> {
        for group in &self.groups {
            if let Some(entry) = group.get(key) {
                return Some(entry);
            }
        }
        None
    }

    /// Set a setting value by key
    pub fn set(&mut self, key: &str, value: SettingsValue) -> bool {
        for group in &mut self.groups {
            if let Some(entry) = group.get_mut(key) {
                if entry.schema.validate(&value) {
                    entry.value = value;
                    return true;
                }
            }
        }
        false
    }

    /// Reset a setting to its default value
    pub fn reset(&mut self, key: &str) -> bool {
        for group in &mut self.groups {
            if let Some(entry) = group.get_mut(key) {
                if let Some(default) = &entry.schema.default {
                    entry.value = default.clone();
                    return true;
                }
            }
        }
        false
    }

    /// Search for settings matching a query
    pub fn search(&self, query: &str) -> Vec<(&SettingsGroup, &SettingsEntry)> {
        let mut results = Vec::new();
        for group in &self.groups {
            for entry in &group.entries {
                if entry.matches_search(query) {
                    results.push((group, entry));
                }
            }
        }
        results
    }

    /// Filter groups by search query
    pub fn filter_groups(&self, query: &str) -> Vec<&SettingsGroup> {
        if query.is_empty() {
            return self.groups.iter().collect();
        }
        self.groups
            .iter()
            .filter(|g| g.entries.iter().any(|e| e.matches_search(query)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_entry() -> SettingsEntry {
        SettingsEntry::new(
            "editor.fontSize",
            SettingsValue::Integer(14),
            SettingsSchema {
                value_type: SettingsValueType::Integer,
                min: Some(8.0),
                max: Some(72.0),
                enum_values: Vec::new(),
                default: Some(SettingsValue::Integer(14)),
            },
            "Font size in pixels",
        )
    }

    #[test]
    fn test_settings_entry_creation() {
        let entry = create_test_entry();
        assert_eq!(entry.key, "editor.fontSize");
        assert_eq!(entry.value.as_integer(), Some(14));
    }

    #[test]
    fn test_settings_entry_validation() {
        let entry = create_test_entry();

        assert!(entry.schema.validate(&SettingsValue::Integer(14)));
        assert!(entry.schema.validate(&SettingsValue::Integer(8)));
        assert!(entry.schema.validate(&SettingsValue::Integer(72)));
        assert!(!entry.schema.validate(&SettingsValue::Integer(7)));
        assert!(!entry.schema.validate(&SettingsValue::Integer(73)));
        assert!(
            !entry
                .schema
                .validate(&SettingsValue::String("large".to_string()))
        );
    }

    #[test]
    fn test_settings_entry_search() {
        let entry = create_test_entry();
        assert!(entry.matches_search("font"));
        assert!(entry.matches_search("fontSize"));
        assert!(entry.matches_search("pixels"));
        assert!(!entry.matches_search("margin"));
    }

    #[test]
    fn test_settings_group() {
        let mut group = SettingsGroup::new("Editor");
        group.add(SettingsEntry::new(
            "editor.tabSize",
            SettingsValue::Integer(4),
            SettingsSchema::default(),
            "Tab size",
        ));
        group.add(create_test_entry());

        assert_eq!(group.entries.len(), 2);
        assert!(group.get("editor.fontSize").is_some());
        assert!(group.get("editor.nonexistent").is_none());
    }

    #[test]
    fn test_settings_state() {
        let mut group = SettingsGroup::new("Editor");
        group.add(create_test_entry());

        let mut state = SettingsState::new(vec![group]);

        // Test get
        assert!(state.get("editor.fontSize").is_some());

        // Test set
        assert!(state.set("editor.fontSize", SettingsValue::Integer(16)));
        assert_eq!(
            state.get("editor.fontSize").unwrap().value.as_integer(),
            Some(16)
        );

        // Test invalid set (out of range)
        assert!(!state.set("editor.fontSize", SettingsValue::Integer(100)));

        // Test reset
        assert!(state.reset("editor.fontSize"));
        assert_eq!(
            state.get("editor.fontSize").unwrap().value.as_integer(),
            Some(14)
        );
    }

    #[test]
    fn test_settings_search() {
        let mut group = SettingsGroup::new("Editor");
        group.add(create_test_entry());

        let state = SettingsState::new(vec![group]);

        let results = state.search("font");
        assert_eq!(results.len(), 1);

        let results = state.search("nonexistent");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_settings_value_conversions() {
        let str_val = SettingsValue::String("hello".to_string());
        assert_eq!(str_val.as_string(), Some("hello"));
        assert!(str_val.as_number().is_none());

        let num_val = SettingsValue::Number(14.5);
        assert_eq!(num_val.as_number(), Some(14.5));
        assert_eq!(num_val.as_integer(), Some(14));

        let bool_val = SettingsValue::Boolean(true);
        assert_eq!(bool_val.as_bool(), Some(true));
    }
}
