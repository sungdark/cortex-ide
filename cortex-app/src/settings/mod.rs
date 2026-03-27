//! Settings module
//!
//! This module provides comprehensive settings management including:
//! - General settings with groups, entries, and search
//! - Keybinding configuration and conflict detection
//! - Theme management with colors and syntax highlighting
//! - Font configuration and discovery
//! - Language-specific settings

pub mod fonts;
pub mod keybindings;
pub mod language;
#[allow(clippy::module_inception)]
pub mod settings;
pub mod theme;

// Re-export main types for convenience
pub use fonts::{FontFamily, FontPreview, FontSettings, FontState};
pub use keybindings::{KeyBinding, KeyBindingConflict, KeyBindingGroup, KeyBindingState};
pub use language::{CommentStyle, DefaultLanguageConfig, LanguageConfig, LanguageSettingsState};
pub use settings::{
    SettingsEntry, SettingsGroup, SettingsSchema, SettingsState, SettingsValue, SettingsValueType,
};
pub use theme::{Theme, ThemeColor, ThemeOverrides, ThemeState, ThemeToken};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_exports() {
        // Test that all exports are accessible
        let _entry = SettingsEntry::default();
        let _value = SettingsValue::default();
        let _schema = SettingsSchema::default();
        let _group = SettingsGroup::default();
        let _state = SettingsState::default();

        let _binding = KeyBinding::default();
        let _kb_group = KeyBindingGroup::default();
        let _kb_state = KeyBindingState::default();
        let _conflict = KeyBindingConflict::new("Ctrl+S", vec![]);

        let _color = ThemeColor::default();
        let _token = ThemeToken::default();
        let _theme = Theme::default();
        let _overrides = ThemeOverrides::default();
        let _theme_state = ThemeState::default();

        let _font = FontFamily::default();
        let _font_settings = FontSettings::default();
        let _font_preview = FontPreview::new("Test");
        let _font_state = FontState::default();

        let _lang_config = LanguageConfig::default();
        let _comment = CommentStyle::None;
        let _default_config = DefaultLanguageConfig::default();
        let _lang_state = LanguageSettingsState::default();
    }
}
