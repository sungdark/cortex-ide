//! Language-specific settings module
//!
//! Provides configuration for programming languages (tab size, formatting, etc.)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Configuration for a specific language
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageConfig {
    /// Language identifier (e.g., "rust", "typescript", "python")
    pub language_id: String,
    /// Tab size (number of spaces)
    pub tab_size: u32,
    /// Whether to insert spaces instead of tabs
    pub insert_spaces: bool,
    /// Default formatter (e.g., "rustfmt", "prettier")
    pub formatter: Option<String>,
    /// File extensions for this language
    pub extensions: Vec<String>,
    /// Comment style
    pub comment_style: CommentStyle,
}

impl Default for LanguageConfig {
    fn default() -> Self {
        Self {
            language_id: String::new(),
            tab_size: 4,
            insert_spaces: true,
            formatter: None,
            extensions: Vec::new(),
            comment_style: CommentStyle::Line("//".to_string()),
        }
    }
}

impl LanguageConfig {
    pub fn new(language_id: impl Into<String>) -> Self {
        Self {
            language_id: language_id.into(),
            ..Default::default()
        }
    }

    pub fn tab_size(mut self, size: u32) -> Self {
        self.tab_size = size;
        self
    }

    pub fn insert_spaces(mut self, spaces: bool) -> Self {
        self.insert_spaces = spaces;
        self
    }

    pub fn formatter(mut self, formatter: impl Into<String>) -> Self {
        self.formatter = Some(formatter.into());
        self
    }

    pub fn extensions(mut self, exts: Vec<&str>) -> Self {
        self.extensions = exts.into_iter().map(String::from).collect();
        self
    }

    pub fn comment_style(mut self, style: CommentStyle) -> Self {
        self.comment_style = style;
        self
    }

    /// Check if a file extension matches this language
    pub fn matches_extension(&self, extension: &str) -> bool {
        let ext_lower = extension.to_lowercase().trim_start_matches('.').to_string();
        self.extensions.iter().any(|e| {
            e.to_lowercase().trim_start_matches('.') == ext_lower
        })
    }

    /// Get the effective tab string
    pub fn tab_string(&self) -> String {
        if self.insert_spaces {
            " ".repeat(self.tab_size as usize)
        } else {
            "\t".to_string()
        }
    }

    /// Preset configs for common languages
    pub fn rust() -> Self {
        Self::new("rust")
            .tab_size(4)
            .insert_spaces(true)
            .formatter("rustfmt")
            .extensions(vec!["rs"])
            .comment_style(CommentStyle::Line("//".to_string()))
    }

    pub fn python() -> Self {
        Self::new("python")
            .tab_size(4)
            .insert_spaces(true)
            .formatter("black")
            .extensions(vec!["py", "pyw"])
            .comment_style(CommentStyle::Line("#".to_string()))
    }

    pub fn javascript() -> Self {
        Self::new("javascript")
            .tab_size(2)
            .insert_spaces(true)
            .formatter("prettier")
            .extensions(vec!["js", "jsx", "mjs", "cjs"])
            .comment_style(CommentStyle::both("//", "/*", "*/"))
    }

    pub fn typescript() -> Self {
        Self::new("typescript")
            .tab_size(2)
            .insert_spaces(true)
            .formatter("prettier")
            .extensions(vec!["ts", "tsx", "mts", "cts"])
            .comment_style(CommentStyle::both("//", "/*", "*/"))
    }

    pub fn json() -> Self {
        Self::new("json")
            .tab_size(2)
            .insert_spaces(true)
            .extensions(vec!["json", "jsonc"])
            .comment_style(CommentStyle::None)
    }

    pub fn yaml() -> Self {
        Self::new("yaml")
            .tab_size(2)
            .insert_spaces(true)
            .extensions(vec!["yaml", "yml"])
            .comment_style(CommentStyle::Line("#".to_string()))
    }

    pub fn markdown() -> Self {
        Self::new("markdown")
            .tab_size(2)
            .insert_spaces(true)
            .extensions(vec!["md", "markdown"])
            .comment_style(CommentStyle::both("<!--", "<!--", "-->"))
    }

    pub fn go() -> Self {
        Self::new("go")
            .tab_size(4)
            .insert_spaces(false) // Go uses tabs
            .formatter("gofmt")
            .extensions(vec!["go"])
            .comment_style(CommentStyle::Line("//".to_string()))
    }

    pub fn toml() -> Self {
        Self::new("toml")
            .tab_size(2)
            .insert_spaces(true)
            .extensions(vec!["toml"])
            .comment_style(CommentStyle::Line("#".to_string()))
    }
}

/// Comment style configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommentStyle {
    /// No comment support
    None,
    /// Line comment (e.g., "//", "#")
    Line(String),
    /// Block comment (e.g., "/*", "*/")
    Block { start: String, end: String },
    /// Both line and block comments
    Both { line: String, block_start: String, block_end: String },
}

impl CommentStyle {
    pub fn line(marker: impl Into<String>) -> Self {
        CommentStyle::Line(marker.into())
    }

    pub fn block(start: impl Into<String>, end: impl Into<String>) -> Self {
        CommentStyle::Block {
            start: start.into(),
            end: end.into(),
        }
    }

    pub fn both(line: impl Into<String>, block_start: impl Into<String>, block_end: impl Into<String>) -> Self {
        CommentStyle::Both {
            line: line.into(),
            block_start: block_start.into(),
            block_end: block_end.into(),
        }
    }

    /// Get line comment prefix, if available
    pub fn line_prefix(&self) -> Option<&str> {
        match self {
            CommentStyle::Line(prefix) => Some(prefix),
            CommentStyle::Both { line, .. } => Some(line),
            _ => None,
        }
    }

    /// Get block comment markers, if available
    pub fn block_markers(&self) -> Option<(&str, &str)> {
        match self {
            CommentStyle::Block { start, end } => Some((start, end)),
            CommentStyle::Both { block_start, block_end, .. } => Some((block_start, block_end)),
            _ => None,
        }
    }
}

/// Default language configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefaultLanguageConfig {
    /// Default tab size
    pub tab_size: u32,
    /// Default insert spaces
    pub insert_spaces: bool,
    /// Word wrap
    pub word_wrap: bool,
    /// Auto indent
    pub auto_indent: bool,
}

impl Default for DefaultLanguageConfig {
    fn default() -> Self {
        Self {
            tab_size: 4,
            insert_spaces: true,
            word_wrap: false,
            auto_indent: true,
        }
    }
}

/// Global language settings state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageSettingsState {
    /// Language-specific configurations
    pub configs: HashMap<String, LanguageConfig>,
    /// Default configuration for unknown languages
    pub default_config: DefaultLanguageConfig,
}

impl Default for LanguageSettingsState {
    fn default() -> Self {
        let mut configs = HashMap::new();
        
        // Add presets
        configs.insert("rust".to_string(), LanguageConfig::rust());
        configs.insert("python".to_string(), LanguageConfig::python());
        configs.insert("javascript".to_string(), LanguageConfig::javascript());
        configs.insert("typescript".to_string(), LanguageConfig::typescript());
        configs.insert("json".to_string(), LanguageConfig::json());
        configs.insert("yaml".to_string(), LanguageConfig::yaml());
        configs.insert("markdown".to_string(), LanguageConfig::markdown());
        configs.insert("go".to_string(), LanguageConfig::go());
        configs.insert("toml".to_string(), LanguageConfig::toml());
        
        Self {
            configs,
            default_config: DefaultLanguageConfig::default(),
        }
    }
}

impl LanguageSettingsState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Get configuration for a language
    pub fn get_config(&self, language_id: &str) -> Option<&LanguageConfig> {
        self.configs.get(language_id)
    }

    /// Get mutable configuration for a language
    pub fn get_config_mut(&mut self, language_id: &str) -> Option<&mut LanguageConfig> {
        self.configs.get_mut(language_id)
    }

    /// Set configuration for a language
    pub fn set_config(&mut self, config: LanguageConfig) {
        self.configs.insert(config.language_id.clone(), config);
    }

    /// Remove configuration for a language
    pub fn remove_config(&mut self, language_id: &str) -> Option<LanguageConfig> {
        self.configs.remove(language_id)
    }

    /// Get config for a file extension
    pub fn get_config_by_extension(&self, extension: &str) -> Option<&LanguageConfig> {
        self.configs.values()
            .find(|c| c.matches_extension(extension))
    }

    /// Get available language IDs
    pub fn language_ids(&self) -> Vec<&str> {
        self.configs.keys().map(String::as_str).collect()
    }

    /// Check if a language is configured
    pub fn has_language(&self, language_id: &str) -> bool {
        self.configs.contains_key(language_id)
    }

    /// Get effective tab size for a language (fallback to default)
    pub fn effective_tab_size(&self, language_id: &str) -> u32 {
        self.configs.get(language_id)
            .map(|c| c.tab_size)
            .unwrap_or(self.default_config.tab_size)
    }

    /// Get effective insert_spaces for a language (fallback to default)
    pub fn effective_insert_spaces(&self, language_id: &str) -> bool {
        self.configs.get(language_id)
            .map(|c| c.insert_spaces)
            .unwrap_or(self.default_config.insert_spaces)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_config_creation() {
        let config = LanguageConfig::new("rust")
            .tab_size(4)
            .insert_spaces(true);
        
        assert_eq!(config.language_id, "rust");
        assert_eq!(config.tab_size, 4);
        assert!(config.insert_spaces);
    }

    #[test]
    fn test_language_config_extension_match() {
        let config = LanguageConfig::rust();
        
        assert!(config.matches_extension("rs"));
        assert!(config.matches_extension(".rs"));
        assert!(!config.matches_extension("py"));
    }

    #[test]
    fn test_language_config_tab_string() {
        let spaces = LanguageConfig::new("test")
            .tab_size(4)
            .insert_spaces(true);
        assert_eq!(spaces.tab_string(), "    ");
        
        let tabs = LanguageConfig::new("test")
            .tab_size(4)
            .insert_spaces(false);
        assert_eq!(tabs.tab_string(), "\t");
    }

    #[test]
    fn test_language_presets() {
        let rust = LanguageConfig::rust();
        assert_eq!(rust.language_id, "rust");
        assert_eq!(rust.tab_size, 4);
        assert!(rust.insert_spaces);
        assert_eq!(rust.formatter, Some("rustfmt".to_string()));
        
        let python = LanguageConfig::python();
        assert_eq!(python.tab_size, 4);
        assert_eq!(python.formatter, Some("black".to_string()));
        
        let js = LanguageConfig::javascript();
        assert_eq!(js.tab_size, 2);
        assert_eq!(js.formatter, Some("prettier".to_string()));
        
        let go = LanguageConfig::go();
        assert!(!go.insert_spaces); // Go uses tabs
    }

    #[test]
    fn test_comment_style() {
        let line = CommentStyle::line("//");
        assert_eq!(line.line_prefix(), Some("//"));
        assert!(line.block_markers().is_none());
        
        let block = CommentStyle::block("/*", "*/");
        assert!(block.line_prefix().is_none());
        assert_eq!(block.block_markers(), Some(("/*", "*/")));
        
        let both = CommentStyle::both("//", "/*", "*/");
        assert_eq!(both.line_prefix(), Some("//"));
        assert_eq!(both.block_markers(), Some(("/*", "*/")));
    }

    #[test]
    fn test_language_settings_state() {
        let state = LanguageSettingsState::default();
        assert!(state.has_language("rust"));
        assert!(state.has_language("python"));
        assert!(state.has_language("javascript"));
    }

    #[test]
    fn test_language_settings_get_config() {
        let state = LanguageSettingsState::default();
        
        let rust = state.get_config("rust");
        assert!(rust.is_some());
        assert_eq!(rust.unwrap().tab_size, 4);
        
        let unknown = state.get_config("unknown");
        assert!(unknown.is_none());
    }

    #[test]
    fn test_language_settings_set_config() {
        let mut state = LanguageSettingsState::new();
        
        let custom = LanguageConfig::new("custom")
            .tab_size(8)
            .insert_spaces(false);
        
        state.set_config(custom);
        assert!(state.has_language("custom"));
        
        let config = state.get_config("custom");
        assert_eq!(config.unwrap().tab_size, 8);
    }

    #[test]
    fn test_language_settings_remove_config() {
        let mut state = LanguageSettingsState::default();
        
        let removed = state.remove_config("rust");
        assert!(removed.is_some());
        assert!(!state.has_language("rust"));
        
        let removed = state.remove_config("nonexistent");
        assert!(removed.is_none());
    }

    #[test]
    fn test_language_settings_by_extension() {
        let state = LanguageSettingsState::default();
        
        let rust = state.get_config_by_extension("rs");
        assert!(rust.is_some());
        assert_eq!(rust.unwrap().language_id, "rust");
        
        let py = state.get_config_by_extension(".py");
        assert!(py.is_some());
        assert_eq!(py.unwrap().language_id, "python");
    }

    #[test]
    fn test_language_settings_effective_values() {
        let state = LanguageSettingsState::default();
        
        assert_eq!(state.effective_tab_size("rust"), 4);
        assert_eq!(state.effective_tab_size("javascript"), 2);
        
        // Default fallback
        assert_eq!(state.effective_tab_size("unknown"), 4);
        
        assert!(state.effective_insert_spaces("rust"));
        assert!(!state.effective_insert_spaces("go"));
    }

    #[test]
    fn test_language_settings_language_ids() {
        let state = LanguageSettingsState::default();
        let ids = state.language_ids();
        
        assert!(!ids.is_empty());
        assert!(ids.contains(&"rust"));
        assert!(ids.contains(&"python"));
    }

    #[test]
    fn test_default_language_config() {
        let default = DefaultLanguageConfig::default();
        
        assert_eq!(default.tab_size, 4);
        assert!(default.insert_spaces);
        assert!(!default.word_wrap);
        assert!(default.auto_indent);
    }
}
