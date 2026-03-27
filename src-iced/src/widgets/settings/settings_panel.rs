//! Settings editor panel widget

use crate::theme::tokens::{SPACE_12, SPACE_8};
use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{column, container, scrollable, text, text_input};
use iced::{Element, Length};

#[derive(Debug, Clone, PartialEq)]
pub enum SettingValue {
    Boolean(bool),
    String(String),
    Number(f64),
}

#[derive(Debug, Clone)]
pub struct Setting {
    pub key: String,
    pub label: String,
    pub value: SettingValue,
}

impl Setting {
    pub fn new(key: impl Into<String>, label: impl Into<String>, value: SettingValue) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            value,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SettingsPanelState {
    pub settings: Vec<Setting>,
    pub search_query: String,
}

impl SettingsPanelState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, setting: Setting) {
        self.settings.push(setting);
    }

    pub fn get(&self, key: &str) -> Option<&Setting> {
        self.settings.iter().find(|s| s.key == key)
    }

    pub fn setting_count(&self) -> usize {
        self.settings.len()
    }
}

#[derive(Debug, Clone)]
pub enum SettingsMessage {
    Search(String),
    Set(String, SettingValue),
    Reset(String),
}

pub struct SettingsPanel {
    state: SettingsPanelState,
    theme: CortexTheme,
}

impl SettingsPanel {
    pub fn new(state: SettingsPanelState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn state(&self) -> &SettingsPanelState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut SettingsPanelState {
        &mut self.state
    }

    pub fn view(&self) -> Element<'_, SettingsMessage> {
        let _colors = ThemeColors::from_theme(self.theme);

        let search = text_input("Search settings...", &self.state.search_query)
            .on_input(SettingsMessage::Search)
            .padding(SPACE_8)
            .width(Length::Fill);

        let mut content = column![search].spacing(8);

        for setting in &self.state.settings {
            content = content.push(text(&setting.label).size(12));
        }

        container(scrollable(content))
            .padding(SPACE_12)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for SettingsPanel {
    fn default() -> Self {
        Self::new(SettingsPanelState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_setting_value_as_bool() {
        let v = SettingValue::Boolean(true);
        match v {
            SettingValue::Boolean(b) => assert!(b),
            _ => panic!("Expected Boolean"),
        }
    }

    #[test]
    fn test_setting_creation() {
        let s = Setting::new("editor.fontSize", "Font Size", SettingValue::Number(14.0));
        assert_eq!(s.key, "editor.fontSize");
        assert_eq!(s.label, "Font Size");
    }

    #[test]
    fn test_settings_panel_state_new() {
        let state = SettingsPanelState::new();
        assert!(state.settings.is_empty());
    }

    #[test]
    fn test_settings_panel_add() {
        let mut state = SettingsPanelState::new();
        state.add(Setting::new("test", "Test", SettingValue::Boolean(true)));
        assert_eq!(state.setting_count(), 1);
    }

    #[test]
    fn test_settings_panel_get() {
        let mut state = SettingsPanelState::new();
        state.add(Setting::new("test", "Test", SettingValue::Boolean(true)));
        let found = state.get("test");
        assert!(found.is_some());
    }

    #[test]
    fn test_settings_panel_view() {
        let panel = SettingsPanel::default();
        let _view = panel.view();
    }
}
