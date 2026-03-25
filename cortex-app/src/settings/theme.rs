//! Theme management module
//!
//! Provides theme colors, tokens, and state management for UI theming.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A single theme color definition
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThemeColor {
    /// Color name (e.g., "background", "foreground")
    pub name: String,
    /// Hex color value (e.g., "#1E1E1E")
    pub value: String,
}

impl Default for ThemeColor {
    fn default() -> Self {
        Self {
            name: String::new(),
            value: "#000000".to_string(),
        }
    }
}

impl ThemeColor {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }

    /// Parse the hex value to RGB components
    pub fn to_rgb(&self) -> Option<(u8, u8, u8)> {
        let hex = self.value.trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some((r, g, b))
        } else {
            None
        }
    }

    /// Check if the hex value is valid
    pub fn is_valid_hex(&self) -> bool {
        let hex = self.value.trim_start_matches('#');
        hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit())
    }
}

/// A theme token for syntax highlighting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeToken {
    /// Token name (e.g., "keyword", "string", "comment")
    pub name: String,
    /// Fonts styles for this token (italic, bold, etc.)
    pub font_style: Option<String>,
    /// Foreground color
    pub foreground: Option<String>,
    /// Background color
    pub background: Option<String>,
}

impl Default for ThemeToken {
    fn default() -> Self {
        Self {
            name: String::new(),
            font_style: None,
            foreground: None,
            background: None,
        }
    }
}

impl ThemeToken {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }

    pub fn foreground(mut self, color: impl Into<String>) -> Self {
        self.foreground = Some(color.into());
        self
    }

    pub fn background(mut self, color: impl Into<String>) -> Self {
        self.background = Some(color.into());
        self
    }

    pub fn font_style(mut self, style: impl Into<String>) -> Self {
        self.font_style = Some(style.into());
        self
    }
}

/// A complete theme definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    /// Theme name
    pub name: String,
    /// Color definitions
    pub colors: HashMap<String, String>,
    /// Syntax highlighting token colors
    pub token_colors: Vec<ThemeToken>,
    /// Whether this is a dark theme
    pub is_dark: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            name: String::new(),
            colors: HashMap::new(),
            token_colors: Vec::new(),
            is_dark: false,
        }
    }
}

impl Theme {
    pub fn new(name: impl Into<String>, is_dark: bool) -> Self {
        Self {
            name: name.into(),
            colors: HashMap::new(),
            token_colors: Vec::new(),
            is_dark,
        }
    }

    /// Add a color to the theme
    pub fn color(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.colors.insert(name.into(), value.into());
        self
    }

    /// Add a token color
    pub fn token(mut self, token: ThemeToken) -> Self {
        self.token_colors.push(token);
        self
    }

    /// Get a color by name
    pub fn get_color(&self, name: &str) -> Option<&str> {
        self.colors.get(name).map(|s| s.as_str())
    }

    /// Create a dark theme with defaults
    pub fn dark_default() -> Self {
        Self::new("Dark Default", true)
            .color("background", "#1E1E1E")
            .color("foreground", "#D4D4D4")
            .color("editor.background", "#1E1E1E")
            .color("editor.foreground", "#D4D4D4")
            .color("editor.selectionBackground", "#264F78")
            .color("editor.lineHighlightBackground", "#2A2A2A")
            .color("activityBar.background", "#333333")
            .color("sideBar.background", "#252526")
            .color("statusBar.background", "#007ACC")
            .token(ThemeToken::new("keyword").foreground("#569CD6"))
            .token(ThemeToken::new("string").foreground("#CE9178"))
            .token(ThemeToken::new("comment").foreground("#6A9955").font_style("italic"))
            .token(ThemeToken::new("number").foreground("#B5CEA8"))
    }

    /// Create a light theme with defaults
    pub fn light_default() -> Self {
        Self::new("Light Default", false)
            .color("background", "#FFFFFF")
            .color("foreground", "#333333")
            .color("editor.background", "#FFFFFF")
            .color("editor.foreground", "#333333")
            .color("editor.selectionBackground", "#ADD6FF")
            .color("editor.lineHighlightBackground", "#F0F0F0")
            .color("activityBar.background", "#F3F3F3")
            .color("sideBar.background", "#F3F3F3")
            .color("statusBar.background", "#007ACC")
            .token(ThemeToken::new("keyword").foreground("#0000FF"))
            .token(ThemeToken::new("string").foreground("#A31515"))
            .token(ThemeToken::new("comment").foreground("#008000").font_style("italic"))
            .token(ThemeToken::new("number").foreground("#098658"))
    }
}

/// Custom theme overrides
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ThemeOverrides {
    /// Color overrides
    pub colors: HashMap<String, String>,
    /// Token color overrides
    pub token_colors: Vec<ThemeToken>,
}

impl ThemeOverrides {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_color(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.colors.insert(name.into(), value.into());
        self
    }

    pub fn add_token(mut self, token: ThemeToken) -> Self {
        self.token_colors.push(token);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.colors.is_empty() && self.token_colors.is_empty()
    }
}

/// Global theme state manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeState {
    /// Available themes
    pub themes: Vec<Theme>,
    /// Currently active theme name
    pub current_theme: String,
    /// Custom overrides for the current theme
    pub custom_overrides: ThemeOverrides,
}

impl Default for ThemeState {
    fn default() -> Self {
        let themes = vec![
            Theme::dark_default(),
            Theme::light_default(),
        ];
        Self {
            themes,
            current_theme: "Dark Default".to_string(),
            custom_overrides: ThemeOverrides::new(),
        }
    }
}

impl ThemeState {
    pub fn new(themes: Vec<Theme>) -> Self {
        let current_theme = themes.first()
            .map(|t| t.name.clone())
            .unwrap_or_default();
        Self {
            themes,
            current_theme,
            custom_overrides: ThemeOverrides::new(),
        }
    }

    /// Get the current theme
    pub fn current(&self) -> Option<&Theme> {
        self.themes.iter().find(|t| t.name == self.current_theme)
    }

    /// Get a merged theme with custom overrides
    pub fn merged_theme(&self) -> Option<Theme> {
        let base = self.current()?.clone();
        let mut merged = base.clone();
        
        // Apply color overrides
        for (name, value) in &self.custom_overrides.colors {
            merged.colors.insert(name.clone(), value.clone());
        }
        
        // Apply token overrides (extend existing)
        for token in &self.custom_overrides.token_colors {
            merged.token_colors.push(token.clone());
        }
        
        Some(merged)
    }

    /// Set the current theme by name
    pub fn set_theme(&mut self, name: &str) -> bool {
        if self.themes.iter().any(|t| t.name == name) {
            self.current_theme = name.to_string();
            true
        } else {
            false
        }
    }

    /// Add a new theme
    pub fn add_theme(&mut self, theme: Theme) {
        // Remove existing theme with same name
        self.themes.retain(|t| t.name != theme.name);
        self.themes.push(theme);
    }

    /// Remove a theme by name
    pub fn remove_theme(&mut self, name: &str) -> bool {
        let count = self.themes.len();
        self.themes.retain(|t| t.name != name);
        self.themes.len() < count
    }

    /// Get names of all available themes
    pub fn theme_names(&self) -> Vec<&str> {
        self.themes.iter().map(|t| t.name.as_str()).collect()
    }

    /// Check if current theme is dark
    pub fn is_dark(&self) -> bool {
        self.current().map(|t| t.is_dark).unwrap_or(false)
    }

    /// Get a specific color from the merged theme
    pub fn get_effective_color(&self, name: &str) -> Option<String> {
        // Check overrides first
        if let Some(value) = self.custom_overrides.colors.get(name) {
            return Some(value.clone());
        }
        // Then base theme
        self.current().and_then(|t| t.colors.get(name).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_color() {
        let color = ThemeColor::new("background", "#1E1E1E");
        assert_eq!(color.name, "background");
        assert_eq!(color.value, "#1E1E1E");
    }

    #[test]
    fn test_theme_color_hex_validation() {
        let valid = ThemeColor::new("bg", "#FFFFFF");
        assert!(valid.is_valid_hex());
        
        let valid2 = ThemeColor::new("bg", "ABCDEF");
        assert!(valid2.is_valid_hex());
        
        let invalid = ThemeColor::new("bg", "#GGGGGG");
        assert!(!invalid.is_valid_hex());
        
        let invalid2 = ThemeColor::new("bg", "#FFF");
        assert!(!invalid2.is_valid_hex());
    }

    #[test]
    fn test_theme_color_rgb() {
        let color = ThemeColor::new("bg", "#FF8040");
        assert_eq!(color.to_rgb(), Some((255, 128, 64)));
        
        let invalid = ThemeColor::new("bg", "invalid");
        assert_eq!(invalid.to_rgb(), None);
    }

    #[test]
    fn test_theme_token() {
        let token = ThemeToken::new("keyword")
            .foreground("#569CD6")
            .font_style("bold");
        
        assert_eq!(token.name, "keyword");
        assert_eq!(token.foreground, Some("#569CD6".to_string()));
        assert_eq!(token.font_style, Some("bold".to_string()));
    }

    #[test]
    fn test_theme() {
        let theme = Theme::dark_default();
        assert_eq!(theme.name, "Dark Default");
        assert!(theme.is_dark);
        assert!(theme.get_color("background").is_some());
        assert!(theme.get_color("nonexistent").is_none());
    }

    #[test]
    fn test_theme_builder() {
        let theme = Theme::new("Custom Dark", true)
            .color("background", "#000000")
            .color("foreground", "#FFFFFF")
            .token(ThemeToken::new("keyword").foreground("#FF0000"));
        
        assert_eq!(theme.name, "Custom Dark");
        assert_eq!(theme.colors.len(), 2);
        assert_eq!(theme.token_colors.len(), 1);
    }

    #[test]
    fn test_theme_state() {
        let state = ThemeState::default();
        assert!(!state.themes.is_empty());
        assert!(state.current().is_some());
    }

    #[test]
    fn test_theme_state_set_theme() {
        let mut state = ThemeState::default();
        
        assert!(state.set_theme("Light Default"));
        assert_eq!(state.current_theme, "Light Default");
        assert!(state.set_theme("Dark Default"));
        assert_eq!(state.current_theme, "Dark Default");
        assert!(!state.set_theme("Nonexistent"));
    }

    #[test]
    fn test_theme_state_add_remove() {
        let mut state = ThemeState::default();
        let initial_count = state.themes.len();
        
        state.add_theme(Theme::new("Custom", true));
        assert_eq!(state.themes.len(), initial_count + 1);
        
        assert!(state.remove_theme("Custom"));
        assert_eq!(state.themes.len(), initial_count);
        
        assert!(!state.remove_theme("Nonexistent"));
    }

    #[test]
    fn test_theme_overrides() {
        let overrides = ThemeOverrides::new()
            .set_color("background", "#000000")
            .add_token(ThemeToken::new("comment").foreground("#AAAAAA"));
        
        assert_eq!(overrides.colors.len(), 1);
        assert_eq!(overrides.token_colors.len(), 1);
    }

    #[test]
    fn test_merged_theme() {
        let mut state = ThemeState::default();
        state.custom_overrides = ThemeOverrides::new()
            .set_color("background", "#000000");
        
        let merged = state.merged_theme().unwrap();
        assert_eq!(merged.colors.get("background"), Some(&"#000000".to_string()));
    }

    #[test]
    fn test_get_effective_color() {
        let mut state = ThemeState::default();
        let base_color = state.get_effective_color("background").unwrap();
        
        state.custom_overrides = ThemeOverrides::new()
            .set_color("background", "#000000");
        
        let effective = state.get_effective_color("background").unwrap();
        assert_ne!(base_color, effective);
        assert_eq!(effective, "#000000");
    }

    #[test]
    fn test_is_dark() {
        let mut state = ThemeState::default();
        state.set_theme("Dark Default");
        assert!(state.is_dark());
        
        state.set_theme("Light Default");
        assert!(!state.is_dark());
    }
}
