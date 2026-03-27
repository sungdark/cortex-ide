//! Extension settings module
//!
//! Provides per-extension settings with schema validation and storage.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Value types for extension settings
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SettingValue {
    String(String),
    Number(f64),
    Integer(i64),
    Boolean(bool),
    Array(Vec<SettingValue>),
    Object(HashMap<String, SettingValue>),
}

impl Default for SettingValue {
    fn default() -> Self {
        SettingValue::String(String::new())
    }
}

impl SettingValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            SettingValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            SettingValue::Boolean(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            SettingValue::Number(n) => Some(*n),
            SettingValue::Integer(i) => Some(*i as f64),
            _ => None,
        }
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            SettingValue::Integer(i) => Some(*i),
            SettingValue::Number(n) => Some(*n as i64),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&Vec<SettingValue>> {
        match self {
            SettingValue::Array(arr) => Some(arr),
            _ => None,
        }
    }
}

/// Schema for a setting value
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingSchema {
    pub value_type: SettingType,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub enum_values: Vec<String>,
    pub default: Option<SettingValue>,
    pub description: Option<String>,
}

impl Default for SettingSchema {
    fn default() -> Self {
        Self {
            value_type: SettingType::String,
            min: None,
            max: None,
            enum_values: Vec::new(),
            default: None,
            description: None,
        }
    }
}

impl SettingSchema {
    pub fn new(value_type: SettingType) -> Self {
        Self {
            value_type,
            ..Self::default()
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn with_default(mut self, value: SettingValue) -> Self {
        self.default = Some(value);
        self
    }

    pub fn with_range(mut self, min: f64, max: f64) -> Self {
        self.min = Some(min);
        self.max = Some(max);
        self
    }

    pub fn with_enum(mut self, values: Vec<String>) -> Self {
        self.enum_values = values;
        self
    }

    pub fn validate(&self, value: &SettingValue) -> bool {
        let type_matches = match (&self.value_type, value) {
            (SettingType::String, SettingValue::String(_)) => true,
            (SettingType::Number, SettingValue::Number(_)) => true,
            (SettingType::Number, SettingValue::Integer(_)) => true,
            (SettingType::Integer, SettingValue::Integer(_)) => true,
            (SettingType::Boolean, SettingValue::Boolean(_)) => true,
            (SettingType::Array, SettingValue::Array(_)) => true,
            (SettingType::Object, SettingValue::Object(_)) => true,
            (SettingType::Enum, SettingValue::String(s)) => self.enum_values.contains(s),
            _ => false,
        };

        if !type_matches {
            return false;
        }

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

/// Setting value types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettingType {
    String,
    Number,
    Integer,
    Boolean,
    Array,
    Object,
    Enum,
}

/// A single extension setting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionSetting {
    pub key: String,
    pub value: SettingValue,
    pub schema: SettingSchema,
    pub extension_id: String,
}

impl ExtensionSetting {
    pub fn new(
        extension_id: impl Into<String>,
        key: impl Into<String>,
        value: SettingValue,
        schema: SettingSchema,
    ) -> Self {
        Self {
            extension_id: extension_id.into(),
            key: key.into(),
            value,
            schema,
        }
    }

    pub fn validate(&self) -> bool {
        self.schema.validate(&self.value)
    }

    pub fn set(&mut self, value: SettingValue) -> bool {
        if self.schema.validate(&value) {
            self.value = value;
            true
        } else {
            false
        }
    }

    pub fn reset_to_default(&mut self) -> bool {
        if let Some(default) = &self.schema.default.clone() {
            self.value = default.clone();
            true
        } else {
            false
        }
    }
}

/// Extension settings manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionSettings {
    pub settings: HashMap<String, HashMap<String, ExtensionSetting>>,
}

impl Default for ExtensionSettings {
    fn default() -> Self {
        Self::new()
    }
}

impl ExtensionSettings {
    pub fn new() -> Self {
        Self {
            settings: HashMap::new(),
        }
    }

    pub fn register_setting(&mut self, setting: ExtensionSetting) {
        let ext_settings = self
            .settings
            .entry(setting.extension_id.clone())
            .or_insert_with(HashMap::new);
        let key = setting.key.clone();
        ext_settings.insert(key, setting);
    }

    pub fn unregister_setting(
        &mut self,
        extension_id: &str,
        key: &str,
    ) -> Option<ExtensionSetting> {
        if let Some(ext_settings) = self.settings.get_mut(extension_id) {
            ext_settings.remove(key)
        } else {
            None
        }
    }

    pub fn unregister_extension(&mut self, extension_id: &str) {
        self.settings.remove(extension_id);
    }

    pub fn get(&self, extension_id: &str, key: &str) -> Option<&ExtensionSetting> {
        self.settings.get(extension_id).and_then(|ext| ext.get(key))
    }

    pub fn get_mut(&mut self, extension_id: &str, key: &str) -> Option<&mut ExtensionSetting> {
        self.settings
            .get_mut(extension_id)
            .and_then(|ext| ext.get_mut(key))
    }

    pub fn get_value(&self, extension_id: &str, key: &str) -> Option<&SettingValue> {
        self.get(extension_id, key).map(|s| &s.value)
    }

    pub fn set(&mut self, extension_id: &str, key: &str, value: SettingValue) -> bool {
        if let Some(setting) = self.get_mut(extension_id, key) {
            setting.set(value)
        } else {
            false
        }
    }

    pub fn get_extension_settings(&self, extension_id: &str) -> Vec<&ExtensionSetting> {
        self.settings
            .get(extension_id)
            .map(|ext| ext.values().collect())
            .unwrap_or_default()
    }

    pub fn get_all_settings(&self) -> Vec<&ExtensionSetting> {
        self.settings
            .values()
            .flat_map(|ext| ext.values())
            .collect()
    }

    pub fn reset_extension(&mut self, extension_id: &str) {
        if let Some(ext_settings) = self.settings.get_mut(extension_id) {
            for setting in ext_settings.values_mut() {
                setting.reset_to_default();
            }
        }
    }

    pub fn reset_all(&mut self) {
        for ext_settings in self.settings.values_mut() {
            for setting in ext_settings.values_mut() {
                setting.reset_to_default();
            }
        }
    }

    pub fn setting_count(&self) -> usize {
        self.settings.values().map(|ext| ext.len()).sum()
    }

    pub fn extension_count(&self) -> usize {
        self.settings.len()
    }

    pub fn has_extension_settings(&self, extension_id: &str) -> bool {
        self.settings.contains_key(extension_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_schema() -> SettingSchema {
        SettingSchema::new(SettingType::Integer)
            .with_description("Font size")
            .with_default(SettingValue::Integer(14))
            .with_range(8.0, 72.0)
    }

    fn create_test_setting() -> ExtensionSetting {
        ExtensionSetting::new(
            "test.ext",
            "fontSize",
            SettingValue::Integer(14),
            create_test_schema(),
        )
    }

    #[test]
    fn test_setting_value_conversions() {
        let str_val = SettingValue::String("hello".to_string());
        assert_eq!(str_val.as_str(), Some("hello"));
        assert!(str_val.as_number().is_none());

        let num_val = SettingValue::Number(14.5);
        assert_eq!(num_val.as_number(), Some(14.5));
        assert_eq!(num_val.as_integer(), Some(14));

        let bool_val = SettingValue::Boolean(true);
        assert_eq!(bool_val.as_bool(), Some(true));
    }

    #[test]
    fn test_schema_validation() {
        let schema = create_test_schema();

        assert!(schema.validate(&SettingValue::Integer(14)));
        assert!(schema.validate(&SettingValue::Integer(8)));
        assert!(schema.validate(&SettingValue::Integer(72)));
        assert!(!schema.validate(&SettingValue::Integer(7)));
        assert!(!schema.validate(&SettingValue::Integer(73)));
        assert!(!schema.validate(&SettingValue::String("large".to_string())));
    }

    #[test]
    fn test_schema_enum_validation() {
        let schema = SettingSchema::new(SettingType::Enum)
            .with_enum(vec!["light".to_string(), "dark".to_string()]);

        assert!(schema.validate(&SettingValue::String("light".to_string())));
        assert!(schema.validate(&SettingValue::String("dark".to_string())));
        assert!(!schema.validate(&SettingValue::String("blue".to_string())));
    }

    #[test]
    fn test_extension_setting_creation() {
        let setting = create_test_setting();
        assert_eq!(setting.extension_id, "test.ext");
        assert_eq!(setting.key, "fontSize");
        assert!(setting.validate());
    }

    #[test]
    fn test_extension_setting_set() {
        let mut setting = create_test_setting();

        assert!(setting.set(SettingValue::Integer(16)));
        assert_eq!(setting.value.as_integer(), Some(16));

        assert!(!setting.set(SettingValue::Integer(100)));
        assert_eq!(setting.value.as_integer(), Some(16));
    }

    #[test]
    fn test_extension_setting_reset() {
        let mut setting = create_test_setting();
        setting.set(SettingValue::Integer(24));

        assert!(setting.reset_to_default());
        assert_eq!(setting.value.as_integer(), Some(14));
    }

    #[test]
    fn test_extension_settings_register() {
        let mut settings = ExtensionSettings::new();
        settings.register_setting(create_test_setting());

        assert!(settings.has_extension_settings("test.ext"));
        assert!(settings.get("test.ext", "fontSize").is_some());
    }

    #[test]
    fn test_extension_settings_unregister() {
        let mut settings = ExtensionSettings::new();
        settings.register_setting(create_test_setting());

        let removed = settings.unregister_setting("test.ext", "fontSize");
        assert!(removed.is_some());
        assert!(settings.get("test.ext", "fontSize").is_none());
    }

    #[test]
    fn test_extension_settings_unregister_extension() {
        let mut settings = ExtensionSettings::new();
        settings.register_setting(create_test_setting());

        settings.unregister_extension("test.ext");
        assert!(!settings.has_extension_settings("test.ext"));
    }

    #[test]
    fn test_extension_settings_set() {
        let mut settings = ExtensionSettings::new();
        settings.register_setting(create_test_setting());

        assert!(settings.set("test.ext", "fontSize", SettingValue::Integer(20)));
        let value = settings.get_value("test.ext", "fontSize");
        assert_eq!(value.unwrap().as_integer(), Some(20));
    }

    #[test]
    fn test_extension_settings_get_extension_settings() {
        let mut settings = ExtensionSettings::new();
        settings.register_setting(ExtensionSetting::new(
            "test.ext",
            "fontSize",
            SettingValue::Integer(14),
            create_test_schema(),
        ));
        settings.register_setting(ExtensionSetting::new(
            "test.ext",
            "theme",
            SettingValue::String("dark".to_string()),
            SettingSchema::new(SettingType::String),
        ));

        let ext_settings = settings.get_extension_settings("test.ext");
        assert_eq!(ext_settings.len(), 2);
    }

    #[test]
    fn test_extension_settings_reset() {
        let mut settings = ExtensionSettings::new();
        settings.register_setting(create_test_setting());
        settings.set("test.ext", "fontSize", SettingValue::Integer(24));

        settings.reset_extension("test.ext");
        let value = settings.get_value("test.ext", "fontSize");
        assert_eq!(value.unwrap().as_integer(), Some(14));
    }

    #[test]
    fn test_extension_settings_counts() {
        let mut settings = ExtensionSettings::new();
        settings.register_setting(create_test_setting());
        settings.register_setting(ExtensionSetting::new(
            "other.ext",
            "setting",
            SettingValue::Boolean(true),
            SettingSchema::new(SettingType::Boolean),
        ));

        assert_eq!(settings.setting_count(), 2);
        assert_eq!(settings.extension_count(), 2);
    }
}
