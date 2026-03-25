//! Font management module
//!
//! Provides font family discovery, settings, and preview capabilities.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A font family definition
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FontFamily {
    /// Display name of the font
    pub name: String,
    /// Path to the font file (if applicable)
    pub path: Option<String>,
    /// Whether this is a monospace font
    pub is_monospace: bool,
}

impl Default for FontFamily {
    fn default() -> Self {
        Self {
            name: String::new(),
            path: None,
            is_monospace: false,
        }
    }
}

impl FontFamily {
    pub fn new(name: impl Into<String>, is_monospace: bool) -> Self {
        Self {
            name: name.into(),
            path: None,
            is_monospace,
        }
    }

    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Check if this font is a system font (no path)
    pub fn is_system_font(&self) -> bool {
        self.path.is_none()
    }
}

/// Font settings configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontSettings {
    /// Font family name
    pub family: String,
    /// Font size in pixels
    pub size: u32,
    /// Font weight (100-900, or "normal", "bold")
    pub weight: String,
    /// Line height multiplier (e.g., 1.5)
    pub line_height: f32,
    /// Whether to enable font ligatures
    pub ligatures: bool,
}

impl Default for FontSettings {
    fn default() -> Self {
        Self {
            family: "Monaco".to_string(),
            size: 14,
            weight: "normal".to_string(),
            line_height: 1.5,
            ligatures: true,
        }
    }
}

impl FontSettings {
    pub fn new(family: impl Into<String>) -> Self {
        Self {
            family: family.into(),
            ..Default::default()
        }
    }

    pub fn size(mut self, size: u32) -> Self {
        self.size = size;
        self
    }

    pub fn weight(mut self, weight: impl Into<String>) -> Self {
        self.weight = weight.into();
        self
    }

    pub fn line_height(mut self, height: f32) -> Self {
        self.line_height = height;
        self
    }

    pub fn ligatures(mut self, enabled: bool) -> Self {
        self.ligatures = enabled;
        self
    }

    /// Calculate the actual line height in pixels
    pub fn actual_line_height(&self) -> f32 {
        self.size as f32 * self.line_height
    }

    /// Parse weight to numeric value
    pub fn weight_value(&self) -> u32 {
        match self.weight.to_lowercase().as_str() {
            "thin" => 100,
            "extralight" | "extra light" => 200,
            "light" => 300,
            "normal" | "regular" => 400,
            "medium" => 500,
            "semibold" | "semi bold" => 600,
            "bold" => 700,
            "extrabold" | "extra bold" => 800,
            "black" | "heavy" => 900,
            s => s.parse().unwrap_or(400),
        }
    }

    /// Default editor font settings
    pub fn editor_default() -> Self {
        Self::new("Monaco")
            .size(14)
            .ligatures(true)
    }

    /// Default terminal font settings
    pub fn terminal_default() -> Self {
        Self::new("Monaco")
            .size(13)
            .ligatures(false)
    }
}

/// Font preview information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontPreview {
    /// Font family name
    pub family: String,
    /// Sample text rendered with this font (pre-rendered or URL)
    pub sample: String,
    /// Available weights for this font family
    pub available_weights: Vec<String>,
}

impl FontPreview {
    pub fn new(family: impl Into<String>) -> Self {
        Self {
            family: family.into(),
            sample: String::new(),
            available_weights: vec!["normal".to_string(), "bold".to_string()],
        }
    }

    pub fn sample(mut self, text: impl Into<String>) -> Self {
        self.sample = text.into();
        self
    }

    pub fn weights(mut self, weights: Vec<String>) -> Self {
        self.available_weights = weights;
        self
    }
}

/// Global font state manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontState {
    /// Available font families
    pub available_fonts: Vec<FontFamily>,
    /// Editor font settings
    pub editor_settings: FontSettings,
    /// Terminal font settings
    pub terminal_settings: FontSettings,
    /// Font previews (cached)
    pub previews: HashMap<String, FontPreview>,
}

impl Default for FontState {
    fn default() -> Self {
        let available_fonts = vec![
            FontFamily::new("Monaco", true),
            FontFamily::new("Menlo", true),
            FontFamily::new("Courier New", true),
            FontFamily::new("SF Mono", true),
            FontFamily::new("Fira Code", true),
            FontFamily::new("JetBrains Mono", true),
            FontFamily::new("Consolas", true),
            FontFamily::new("Source Code Pro", true),
        ];
        
        Self {
            available_fonts,
            editor_settings: FontSettings::editor_default(),
            terminal_settings: FontSettings::terminal_default(),
            previews: HashMap::new(),
        }
    }
}

impl FontState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a font family to available fonts
    pub fn add_font(&mut self, font: FontFamily) {
        if !self.available_fonts.iter().any(|f| f.name == font.name) {
            self.available_fonts.push(font);
        }
    }

    /// Remove a font family
    pub fn remove_font(&mut self, name: &str) -> bool {
        let count = self.available_fonts.len();
        self.available_fonts.retain(|f| f.name != name);
        self.available_fonts.len() < count
    }

    /// Check if a font is available
    pub fn has_font(&self, name: &str) -> bool {
        self.available_fonts.iter().any(|f| f.name == name)
    }

    /// Get monospace fonts only
    pub fn monospace_fonts(&self) -> Vec<&FontFamily> {
        self.available_fonts.iter().filter(|f| f.is_monospace).collect()
    }

    /// Set editor font family
    pub fn set_editor_font(&mut self, family: impl Into<String>) -> bool {
        let family = family.into();
        if self.has_font(&family) {
            self.editor_settings.family = family;
            true
        } else {
            false
        }
    }

    /// Set terminal font family
    pub fn set_terminal_font(&mut self, family: impl Into<String>) -> bool {
        let family = family.into();
        if self.has_font(&family) {
            self.terminal_settings.family = family;
            true
        } else {
            false
        }
    }

    /// Set editor font size
    pub fn set_editor_size(&mut self, size: u32) {
        self.editor_settings.size = size.clamp(8, 72);
    }

    /// Set terminal font size
    pub fn set_terminal_size(&mut self, size: u32) {
        self.terminal_settings.size = size.clamp(8, 72);
    }

    /// Get or create a font preview
    pub fn get_preview(&mut self, family: &str) -> &FontPreview {
        if !self.previews.contains_key(family) {
            let preview = FontPreview::new(family)
                .sample("The quick brown fox jumps over the lazy dog 0123456789");
            self.previews.insert(family.to_string(), preview);
        }
        self.previews.get(family).unwrap()
    }

    /// Get font family by name
    pub fn get_font(&self, name: &str) -> Option<&FontFamily> {
        self.available_fonts.iter().find(|f| f.name == name)
    }

    /// Get all font names
    pub fn font_names(&self) -> Vec<&str> {
        self.available_fonts.iter().map(|f| f.name.as_str()).collect()
    }

    /// Search fonts by name
    pub fn search(&self, query: &str) -> Vec<&FontFamily> {
        let query_lower = query.to_lowercase();
        self.available_fonts.iter()
            .filter(|f| f.name.to_lowercase().contains(&query_lower))
            .collect()
    }

    /// Create a FontState with custom fonts
    pub fn with_fonts(fonts: Vec<FontFamily>) -> Self {
        Self {
            available_fonts: fonts,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_family() {
        let font = FontFamily::new("Monaco", true);
        assert_eq!(font.name, "Monaco");
        assert!(font.is_monospace);
        assert!(font.is_system_font());
    }

    #[test]
    fn test_font_family_with_path() {
        let font = FontFamily::new("CustomFont", false)
            .with_path("/path/to/font.ttf");
        assert!(font.path.is_some());
        assert!(!font.is_system_font());
    }

    #[test]
    fn test_font_settings() {
        let settings = FontSettings::new("Monaco")
            .size(16)
            .weight("bold")
            .line_height(1.6)
            .ligatures(false);
        
        assert_eq!(settings.family, "Monaco");
        assert_eq!(settings.size, 16);
        assert_eq!(settings.weight, "bold");
        assert_eq!(settings.line_height, 1.6);
        assert!(!settings.ligatures);
    }

    #[test]
    fn test_font_settings_line_height() {
        let settings = FontSettings::new("Monaco").size(14).line_height(1.5);
        assert_eq!(settings.actual_line_height(), 21.0);
    }

    #[test]
    fn test_font_settings_weight_value() {
        let settings = FontSettings::new("Monaco").weight("bold");
        assert_eq!(settings.weight_value(), 700);
        
        let settings = FontSettings::new("Monaco").weight("normal");
        assert_eq!(settings.weight_value(), 400);
        
        let settings = FontSettings::new("Monaco").weight("600");
        assert_eq!(settings.weight_value(), 600);
    }

    #[test]
    fn test_font_state() {
        let state = FontState::default();
        assert!(!state.available_fonts.is_empty());
    }

    #[test]
    fn test_font_state_add_remove() {
        let mut state = FontState::new();
        let initial_count = state.available_fonts.len();
        
        state.add_font(FontFamily::new("CustomFont", true));
        assert_eq!(state.available_fonts.len(), initial_count + 1);
        
        // Adding same font again should not duplicate
        state.add_font(FontFamily::new("CustomFont", true));
        assert_eq!(state.available_fonts.len(), initial_count + 1);
        
        assert!(state.remove_font("CustomFont"));
        assert_eq!(state.available_fonts.len(), initial_count);
    }

    #[test]
    fn test_font_state_has_font() {
        let state = FontState::default();
        assert!(state.has_font("Monaco"));
        assert!(!state.has_font("NonexistentFont"));
    }

    #[test]
    fn test_font_state_monospace() {
        let state = FontState::default();
        let mono = state.monospace_fonts();
        assert!(!mono.is_empty());
        assert!(mono.iter().all(|f| f.is_monospace));
    }

    #[test]
    fn test_font_state_set_font() {
        let mut state = FontState::default();
        
        assert!(state.set_editor_font("Monaco"));
        assert_eq!(state.editor_settings.family, "Monaco");
        
        assert!(!state.set_editor_font("Nonexistent"));
        
        assert!(state.set_terminal_font("Fira Code"));
        assert_eq!(state.terminal_settings.family, "Fira Code");
    }

    #[test]
    fn test_font_state_size_clamping() {
        let mut state = FontState::default();
        
        state.set_editor_size(100);
        assert_eq!(state.editor_settings.size, 72);
        
        state.set_editor_size(4);
        assert_eq!(state.editor_settings.size, 8);
        
        state.set_editor_size(20);
        assert_eq!(state.editor_settings.size, 20);
    }

    #[test]
    fn test_font_preview() {
        let preview = FontPreview::new("Monaco")
            .sample("Hello World")
            .weights(vec!["normal".to_string(), "bold".to_string()]);
        
        assert_eq!(preview.family, "Monaco");
        assert_eq!(preview.sample, "Hello World");
        assert_eq!(preview.available_weights.len(), 2);
    }

    #[test]
    fn test_font_state_get_preview() {
        let mut state = FontState::default();
        let preview = state.get_preview("Monaco");
        assert_eq!(preview.family, "Monaco");
        assert!(!preview.sample.is_empty());
    }

    #[test]
    fn test_font_state_search() {
        let mut state = FontState::default();
        state.add_font(FontFamily::new("CustomMonoFont", true));
        
        let results = state.search("mono");
        assert!(!results.is_empty());
        assert!(results.iter().any(|f| f.name == "CustomMonoFont"));
    }

    #[test]
    fn test_font_state_font_names() {
        let state = FontState::default();
        let names = state.font_names();
        assert!(!names.is_empty());
        assert!(names.contains(&"Monaco"));
    }
}
