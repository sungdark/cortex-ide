//! Keybinding editor widget

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Element, Length};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyBinding {
    pub command: String,
    pub key: String,
    pub when: Option<String>,
    pub label: String,
}

impl KeyBinding {
    pub fn new(command: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            key: key.into(),
            when: None,
            label: String::new(),
        }
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn display_key(&self) -> String {
        self.key
            .replace("Ctrl", "⌃")
            .replace("Alt", "⌥")
            .replace("Shift", "⇧")
    }

    pub fn matches_query(&self, query: &str) -> bool {
        let query_lower = query.to_lowercase();
        self.command.to_lowercase().contains(&query_lower)
            || self.key.to_lowercase().contains(&query_lower)
            || self.label.to_lowercase().contains(&query_lower)
    }
}

#[derive(Debug, Clone, Default)]
pub struct KeyBindingsState {
    pub bindings: Vec<KeyBinding>,
    pub search_query: String,
    pub selected_command: Option<String>,
}

impl KeyBindingsState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, binding: KeyBinding) {
        self.bindings.push(binding);
    }

    pub fn set_key(&mut self, command: &str, key: String) {
        if let Some(binding) = self.bindings.iter_mut().find(|b| b.command == command) {
            binding.key = key;
        }
    }

    pub fn remove(&mut self, command: &str) -> Option<KeyBinding> {
        if let Some(pos) = self.bindings.iter().position(|b| b.command == command) {
            Some(self.bindings.remove(pos))
        } else {
            None
        }
    }

    pub fn reset(&mut self, command: &str, default_key: &str) {
        if let Some(binding) = self.bindings.iter_mut().find(|b| b.command == command) {
            binding.key = default_key.to_string();
        }
    }

    pub fn select(&mut self, command: &str) {
        self.selected_command = Some(command.to_string());
    }

    pub fn set_search(&mut self, query: String) {
        self.search_query = query;
    }

    pub fn filtered_bindings(&self) -> Vec<&KeyBinding> {
        if self.search_query.is_empty() {
            self.bindings.iter().collect()
        } else {
            self.bindings
                .iter()
                .filter(|b| b.matches_query(&self.search_query))
                .collect()
        }
    }

    pub fn binding_count(&self) -> usize {
        self.bindings.len()
    }
}

#[derive(Debug, Clone)]
pub enum KeyBindingsMessage {
    SetKey(String, String),
    Remove(String),
    Reset(String),
    ResetAll,
    Search(String),
    Select(String),
}

pub struct KeyBindings {
    state: KeyBindingsState,
    theme: CortexTheme,
}

impl KeyBindings {
    pub fn new(state: KeyBindingsState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn state(&self) -> &KeyBindingsState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut KeyBindingsState {
        &mut self.state
    }

    pub fn update(&mut self, message: KeyBindingsMessage) -> Option<String> {
        match message {
            KeyBindingsMessage::SetKey(command, key) => {
                self.state.set_key(&command, key);
                Some(command)
            }
            KeyBindingsMessage::Remove(command) => {
                self.state.remove(&command);
                None
            }
            KeyBindingsMessage::Reset(command) => Some(command),
            KeyBindingsMessage::ResetAll => None,
            KeyBindingsMessage::Search(query) => {
                self.state.set_search(query);
                None
            }
            KeyBindingsMessage::Select(command) => {
                self.state.select(&command);
                Some(command)
            }
        }
    }

    pub fn view(&self) -> Element<'_, KeyBindingsMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        let search = text_input("Search keybindings...", &self.state.search_query)
            .on_input(KeyBindingsMessage::Search)
            .padding(8)
            .width(Length::Fill);

        let mut bindings_list = column![].spacing(2);

        for binding in self.state.filtered_bindings() {
            let label = if binding.label.is_empty() {
                &binding.command
            } else {
                &binding.label
            };
            bindings_list = bindings_list.push(
                container(
                    row![
                        text(label).size(12),
                        text(binding.display_key()).size(12).color(colors.accent),
                    ]
                    .spacing(8),
                )
                .padding(8)
                .width(Length::Fill),
            );
        }

        let content = column![search, scrollable(bindings_list)]
            .spacing(8)
            .width(Length::Fill);

        container(content)
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self::new(KeyBindingsState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keybinding_creation() {
        let kb = KeyBinding::new("editor.save", "Ctrl+S");
        assert_eq!(kb.command, "editor.save");
        assert_eq!(kb.key, "Ctrl+S");
    }

    #[test]
    fn test_keybinding_with_label() {
        let kb = KeyBinding::new("editor.save", "Ctrl+S").with_label("Save");
        assert_eq!(kb.label, "Save");
    }

    #[test]
    fn test_keybinding_display_key() {
        let kb = KeyBinding::new("test", "Ctrl+Alt+Shift+S");
        assert_eq!(kb.display_key(), "⌃+⌥+⇧+S");
    }

    #[test]
    fn test_keybinding_matches_query() {
        let kb = KeyBinding::new("editor.save", "Ctrl+S").with_label("Save File");
        assert!(kb.matches_query("save"));
        assert!(kb.matches_query("Ctrl"));
        assert!(!kb.matches_query("delete"));
    }

    #[test]
    fn test_keybindings_state_new() {
        let state = KeyBindingsState::new();
        assert!(state.bindings.is_empty());
    }

    #[test]
    fn test_keybindings_state_add() {
        let mut state = KeyBindingsState::new();
        state.add(KeyBinding::new("editor.save", "Ctrl+S"));
        assert_eq!(state.binding_count(), 1);
    }

    #[test]
    fn test_keybindings_state_set_key() {
        let mut state = KeyBindingsState::new();
        state.add(KeyBinding::new("editor.save", "Ctrl+S"));
        state.set_key("editor.save", "Ctrl+Shift+S".to_string());
        assert_eq!(state.bindings[0].key, "Ctrl+Shift+S");
    }

    #[test]
    fn test_keybindings_state_remove() {
        let mut state = KeyBindingsState::new();
        state.add(KeyBinding::new("editor.save", "Ctrl+S"));
        let removed = state.remove("editor.save");
        assert!(removed.is_some());
        assert!(state.bindings.is_empty());
    }

    #[test]
    fn test_keybindings_state_reset() {
        let mut state = KeyBindingsState::new();
        state.add(KeyBinding::new("editor.save", "Ctrl+Shift+S"));
        state.reset("editor.save", "Ctrl+S");
        assert_eq!(state.bindings[0].key, "Ctrl+S");
    }

    #[test]
    fn test_keybindings_state_select() {
        let mut state = KeyBindingsState::new();
        state.add(KeyBinding::new("editor.save", "Ctrl+S"));
        state.select("editor.save");
        assert_eq!(state.selected_command, Some("editor.save".to_string()));
    }

    #[test]
    fn test_keybindings_state_filtered() {
        let mut state = KeyBindingsState::new();
        state.add(KeyBinding::new("editor.save", "Ctrl+S"));
        state.add(KeyBinding::new("terminal.clear", "Ctrl+K"));
        state.set_search("editor".to_string());
        let filtered = state.filtered_bindings();
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn test_keybindings_update_set_key() {
        let mut kb = KeyBindings::default();
        kb.state_mut().add(KeyBinding::new("editor.save", "Ctrl+S"));
        kb.update(KeyBindingsMessage::SetKey(
            "editor.save".to_string(),
            "Ctrl+Shift+S".to_string(),
        ));
        assert_eq!(kb.state.bindings[0].key, "Ctrl+Shift+S");
    }

    #[test]
    fn test_keybindings_view() {
        let mut kb = KeyBindings::default();
        kb.state_mut().add(KeyBinding::new("editor.save", "Ctrl+S"));
        let _view = kb.view();
    }
}
