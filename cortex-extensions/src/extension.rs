//! Extension management module
//!
//! Provides extension metadata, lifecycle management, and state tracking.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Metadata for a single extension
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionMeta {
    /// Unique identifier (e.g., "com.vendor.extension-name")
    pub id: String,
    /// Human-readable display name
    pub name: String,
    /// Semantic version string
    pub version: String,
    /// Short description of what the extension does
    pub description: String,
    /// Author or organization name
    pub author: String,
    /// Whether the extension is currently enabled
    pub enabled: bool,
    /// Path to the extension directory
    pub path: Option<String>,
    /// Extension dependencies
    pub dependencies: Vec<String>,
    /// Extension capabilities/features
    pub capabilities: Vec<String>,
}

impl Default for ExtensionMeta {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            version: String::new(),
            description: String::new(),
            author: String::new(),
            enabled: false,
            path: None,
            dependencies: Vec::new(),
            capabilities: Vec::new(),
        }
    }
}

impl ExtensionMeta {
    /// Create a new extension with minimal required fields
    pub fn new(id: impl Into<String>, name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            version: version.into(),
            ..Self::default()
        }
    }

    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Set the author
    pub fn with_author(mut self, author: impl Into<String>) -> Self {
        self.author = author.into();
        self
    }

    /// Set the path
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Add a dependency
    pub fn add_dependency(&mut self, dependency: impl Into<String>) {
        self.dependencies.push(dependency.into());
    }

    /// Add a capability
    pub fn add_capability(&mut self, capability: impl Into<String>) {
        self.capabilities.push(capability.into());
    }

    /// Check if this extension has a specific capability
    pub fn has_capability(&self, capability: &str) -> bool {
        self.capabilities.iter().any(|c| c == capability)
    }
}

/// Load state for an extension
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtensionLoadState {
    /// Extension is not loaded
    Unloaded,
    /// Extension is currently loading
    Loading,
    /// Extension is loaded and ready
    Loaded,
    /// Extension failed to load
    Failed,
    /// Extension is being unloaded
    Unloading,
}

impl Default for ExtensionLoadState {
    fn default() -> Self {
        Self::Unloaded
    }
}

/// Global extension system state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionState {
    /// All registered extensions
    pub extensions: HashMap<String, ExtensionMeta>,
    /// Currently active extension ID
    pub active_id: Option<String>,
    /// Load state for each extension
    pub load_states: HashMap<String, ExtensionLoadState>,
    /// Error messages for failed extensions
    pub errors: HashMap<String, String>,
    /// Currently loading extensions count
    pub loading_count: usize,
}

impl Default for ExtensionState {
    fn default() -> Self {
        Self::new()
    }
}

impl ExtensionState {
    /// Create a new empty extension state
    pub fn new() -> Self {
        Self {
            extensions: HashMap::new(),
            active_id: None,
            load_states: HashMap::new(),
            errors: HashMap::new(),
            loading_count: 0,
        }
    }

    /// Register a new extension
    pub fn register(&mut self, extension: ExtensionMeta) {
        let id = extension.id.clone();
        self.extensions.insert(id.clone(), extension);
        self.load_states.insert(id, ExtensionLoadState::Unloaded);
    }

    /// Unregister an extension
    pub fn unregister(&mut self, id: &str) -> Option<ExtensionMeta> {
        self.load_states.remove(id);
        self.errors.remove(id);
        if self.active_id.as_deref() == Some(id) {
            self.active_id = None;
        }
        self.extensions.remove(id)
    }

    /// Load an extension
    pub fn load(&mut self, id: &str) -> Result<(), String> {
        let extension = self.extensions.get(id)
            .ok_or_else(|| format!("Extension '{}' not found", id))?;

        // Check dependencies
        for dep in &extension.dependencies {
            if !self.is_loaded(dep) {
                return Err(format!("Dependency '{}' not loaded", dep));
            }
        }

        self.load_states.insert(id.to_string(), ExtensionLoadState::Loading);
        self.loading_count += 1;

        // Simulate async load completion (in real impl, this would be async)
        self.loading_count -= 1;
        self.load_states.insert(id.to_string(), ExtensionLoadState::Loaded);
        self.errors.remove(id);

        Ok(())
    }

    /// Enable an extension
    pub fn enable(&mut self, id: &str) -> Result<(), String> {
        if !self.extensions.contains_key(id) {
            return Err(format!("Extension '{}' not found", id));
        }

        if !self.is_loaded(id) {
            return Err(format!("Extension '{}' is not loaded", id));
        }

        self.extensions.get_mut(id).unwrap().enabled = true;
        Ok(())
    }

    /// Disable an extension
    pub fn disable(&mut self, id: &str) -> Result<(), String> {
        let extension = self.extensions.get_mut(id)
            .ok_or_else(|| format!("Extension '{}' not found", id))?;

        extension.enabled = false;

        // Deactivate if this was the active extension
        if self.active_id.as_deref() == Some(id) {
            self.active_id = None;
        }

        Ok(())
    }

    /// Unload an extension
    pub fn unload(&mut self, id: &str) -> Result<(), String> {
        if !self.extensions.contains_key(id) {
            return Err(format!("Extension '{}' not found", id));
        }

        for (ext_id, ext) in &self.extensions {
            if ext.dependencies.contains(&id.to_string()) {
                if self.is_loaded(ext_id) {
                    return Err(format!("Extension '{}' depends on '{}'", ext_id, id));
                }
            }
        }

        self.load_states.insert(id.to_string(), ExtensionLoadState::Unloading);
        self.load_states.insert(id.to_string(), ExtensionLoadState::Unloaded);

        // Disable if it was enabled
        if let Some(ext) = self.extensions.get_mut(id) {
            ext.enabled = false;
        }

        Ok(())
    }

    /// Set an extension as the active extension
    pub fn set_active(&mut self, id: &str) -> bool {
        if self.extensions.contains_key(id) && self.is_loaded(id) {
            self.active_id = Some(id.to_string());
            true
        } else {
            false
        }
    }

    /// Check if an extension is loaded
    pub fn is_loaded(&self, id: &str) -> bool {
        matches!(
            self.load_states.get(id),
            Some(ExtensionLoadState::Loaded)
        )
    }

    /// Check if an extension is enabled
    pub fn is_enabled(&self, id: &str) -> bool {
        self.extensions.get(id).map(|e| e.enabled).unwrap_or(false)
    }

    /// Get an extension by ID
    pub fn get(&self, id: &str) -> Option<&ExtensionMeta> {
        self.extensions.get(id)
    }

    /// Get a mutable extension by ID
    pub fn get_mut(&mut self, id: &str) -> Option<&mut ExtensionMeta> {
        self.extensions.get_mut(id)
    }

    /// Get all loaded extensions
    pub fn loaded_extensions(&self) -> Vec<&ExtensionMeta> {
        self.extensions
            .values()
            .filter(|e| self.is_loaded(&e.id))
            .collect()
    }

    /// Get all enabled extensions
    pub fn enabled_extensions(&self) -> Vec<&ExtensionMeta> {
        self.extensions
            .values()
            .filter(|e| e.enabled)
            .collect()
    }

    /// Set an error for an extension
    pub fn set_error(&mut self, id: &str, error: impl Into<String>) {
        self.errors.insert(id.to_string(), error.into());
        self.load_states.insert(id.to_string(), ExtensionLoadState::Failed);
    }

    /// Clear an error for an extension
    pub fn clear_error(&mut self, id: &str) {
        self.errors.remove(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_extension(id: &str) -> ExtensionMeta {
        ExtensionMeta::new(id, "Test Extension", "1.0.0")
            .with_description("A test extension")
            .with_author("Test Author")
    }

    #[test]
    fn test_extension_meta_creation() {
        let ext = create_test_extension("test.ext");
        assert_eq!(ext.id, "test.ext");
        assert_eq!(ext.name, "Test Extension");
        assert_eq!(ext.version, "1.0.0");
        assert!(!ext.enabled);
    }

    #[test]
    fn test_extension_meta_default() {
        let ext = ExtensionMeta::default();
        assert!(!ext.enabled);
        assert!(ext.dependencies.is_empty());
        assert!(ext.capabilities.is_empty());
    }

    #[test]
    fn test_extension_meta_capabilities() {
        let mut ext = create_test_extension("test.ext");
        ext.add_capability("ui");
        ext.add_capability("commands");
        assert!(ext.has_capability("ui"));
        assert!(!ext.has_capability("network"));
    }

    #[test]
    fn test_extension_state_register() {
        let mut state = ExtensionState::new();
        let ext = create_test_extension("test.ext");
        state.register(ext);
        assert!(state.extensions.contains_key("test.ext"));
        assert_eq!(state.load_states.get("test.ext"), Some(&ExtensionLoadState::Unloaded));
    }

    #[test]
    fn test_extension_state_load() {
        let mut state = ExtensionState::new();
        state.register(create_test_extension("test.ext"));
        
        let result = state.load("test.ext");
        assert!(result.is_ok());
        assert!(state.is_loaded("test.ext"));
    }

    #[test]
    fn test_extension_state_enable() {
        let mut state = ExtensionState::new();
        state.register(create_test_extension("test.ext"));
        state.load("test.ext").unwrap();
        
        let result = state.enable("test.ext");
        assert!(result.is_ok());
        assert!(state.is_enabled("test.ext"));
    }

    #[test]
    fn test_extension_state_disable() {
        let mut state = ExtensionState::new();
        state.register(create_test_extension("test.ext"));
        state.load("test.ext").unwrap();
        state.enable("test.ext").unwrap();
        
        let result = state.disable("test.ext");
        assert!(result.is_ok());
        assert!(!state.is_enabled("test.ext"));
    }

    #[test]
    fn test_extension_state_unload() {
        let mut state = ExtensionState::new();
        state.register(create_test_extension("test.ext"));
        state.load("test.ext").unwrap();
        
        let result = state.unload("test.ext");
        assert!(result.is_ok());
        assert!(!state.is_loaded("test.ext"));
    }

    #[test]
    fn test_extension_state_dependencies() {
        let mut state = ExtensionState::new();
        
        // Create parent extension
        let mut parent = create_test_extension("parent.ext");
        parent.dependencies.push("child.ext".to_string());
        state.register(parent);
        
        // Create child extension
        state.register(create_test_extension("child.ext"));
        
        // Try to load parent without loading child - should fail
        let result = state.load("parent.ext");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Dependency"));
        
        // Load child first
        state.load("child.ext").unwrap();
        
        // Now parent should load successfully
        let result = state.load("parent.ext");
        assert!(result.is_ok());
    }

    #[test]
    fn test_extension_state_active() {
        let mut state = ExtensionState::new();
        state.register(create_test_extension("test.ext"));
        state.load("test.ext").unwrap();
        
        assert!(state.set_active("test.ext"));
        assert_eq!(state.active_id, Some("test.ext".to_string()));
    }

    #[test]
    fn test_extension_state_errors() {
        let mut state = ExtensionState::new();
        state.register(create_test_extension("test.ext"));
        
        state.set_error("test.ext", "Failed to load");
        assert_eq!(state.load_states.get("test.ext"), Some(&ExtensionLoadState::Failed));
        assert!(state.errors.contains_key("test.ext"));
        
        state.clear_error("test.ext");
        assert!(!state.errors.contains_key("test.ext"));
    }

    #[test]
    fn test_extension_state_lists() {
        let mut state = ExtensionState::new();
        state.register(create_test_extension("ext1"));
        state.register(create_test_extension("ext2"));
        state.register(create_test_extension("ext3"));
        
        state.load("ext1").unwrap();
        state.load("ext2").unwrap();
        state.enable("ext1").unwrap();
        
        assert_eq!(state.loaded_extensions().len(), 2);
        assert_eq!(state.enabled_extensions().len(), 1);
    }

    #[test]
    fn test_extension_unregister() {
        let mut state = ExtensionState::new();
        state.register(create_test_extension("test.ext"));
        
        let removed = state.unregister("test.ext");
        assert!(removed.is_some());
        assert!(!state.extensions.contains_key("test.ext"));
        assert!(!state.load_states.contains_key("test.ext"));
    }
}
