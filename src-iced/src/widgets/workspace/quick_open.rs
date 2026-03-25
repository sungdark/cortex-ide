//! Quick open fuzzy search modal

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Element, Length};

#[derive(Debug, Clone)]
pub struct QuickOpenItem {
    pub id: String,
    pub label: String,
    pub description: String,
    pub path: String,
    pub icon: Option<String>,
}

impl QuickOpenItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: String::new(),
            path: path.into(),
            icon: None,
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = desc.into();
        self
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct QuickOpenState {
    pub visible: bool,
    pub query: String,
    pub items: Vec<QuickOpenItem>,
    pub selected_index: usize,
    pub recent_files: Vec<String>,
}

impl QuickOpenState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self) {
        self.visible = true;
        self.query.clear();
        self.selected_index = 0;
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.query.clear();
    }

    pub fn set_items(&mut self, items: Vec<QuickOpenItem>) {
        self.items = items;
        self.selected_index = 0;
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.selected_index = 0;
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        } else if !self.items.is_empty() {
            self.selected_index = self.items.len() - 1;
        }
    }

    pub fn move_down(&mut self) {
        if !self.items.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.items.len();
        }
    }

    pub fn selected_item(&self) -> Option<&QuickOpenItem> {
        self.items.get(self.selected_index)
    }

    pub fn select(&mut self, index: usize) {
        if index < self.items.len() {
            self.selected_index = index;
        }
    }

    pub fn add_recent_file(&mut self, path: String) {
        self.recent_files.retain(|p| p != &path);
        self.recent_files.insert(0, path);
        if self.recent_files.len() > 20 {
            self.recent_files.truncate(20);
        }
    }

    pub fn item_count(&self) -> usize {
        self.items.len()
    }
}

pub fn fuzzy_match(pattern: &str, text: &str) -> bool {
    let pattern_chars: Vec<char> = pattern.chars().collect();
    let text_chars: Vec<char> = text.chars().collect();

    if pattern_chars.is_empty() {
        return true;
    }

    let mut pattern_idx = 0;
    for c in text_chars {
        if pattern_idx < pattern_chars.len() {
            // SAFETY: char::to_lowercase() always yields at least one character for valid Unicode
            let p = pattern_chars[pattern_idx]
                .to_lowercase()
                .next()
                .unwrap_or(pattern_chars[pattern_idx]);
            let t = c.to_lowercase().next().unwrap_or(c);
            if p == t {
                pattern_idx += 1;
            }
        }
    }
    pattern_idx == pattern_chars.len()
}

pub fn fuzzy_filter_items(items: &[QuickOpenItem], query: &str) -> Vec<QuickOpenItem> {
    if query.is_empty() {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|item| {
            let query_lower = query.to_lowercase();
            item.label.to_lowercase().contains(&query_lower)
                || item.path.to_lowercase().contains(&query_lower)
        })
        .cloned()
        .collect()
}

#[derive(Debug, Clone)]
pub enum QuickOpenMessage {
    Show,
    Hide,
    QueryChanged(String),
    SelectUp,
    SelectDown,
    SelectItem(usize),
    Confirm,
    OpenSelected,
}

pub struct QuickOpen {
    state: QuickOpenState,
    theme: CortexTheme,
}

impl QuickOpen {
    pub fn new(state: QuickOpenState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn state(&self) -> &QuickOpenState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut QuickOpenState {
        &mut self.state
    }

    pub fn update(&mut self, message: QuickOpenMessage) -> Option<String> {
        match message {
            QuickOpenMessage::Show => {
                self.state.show();
                None
            }
            QuickOpenMessage::Hide => {
                self.state.hide();
                None
            }
            QuickOpenMessage::QueryChanged(query) => {
                self.state.set_query(query);
                None
            }
            QuickOpenMessage::SelectUp => {
                self.state.move_up();
                None
            }
            QuickOpenMessage::SelectDown => {
                self.state.move_down();
                None
            }
            QuickOpenMessage::SelectItem(index) => {
                self.state.select(index);
                None
            }
            QuickOpenMessage::Confirm | QuickOpenMessage::OpenSelected => {
                if let Some(item) = self.state.selected_item() {
                    let path = item.path.clone();
                    self.state.add_recent_file(path.clone());
                    self.state.hide();
                    return Some(path);
                }
                None
            }
        }
    }

    pub fn view(&self) -> Element<'_, QuickOpenMessage> {
        if !self.state.visible {
            return container(text(""))
                .width(Length::Fixed(0.0))
                .height(Length::Fixed(0.0))
                .into();
        }

        let colors = ThemeColors::from_theme(self.theme);
        let input = text_input("Type to search...", &self.state.query)
            .on_input(QuickOpenMessage::QueryChanged)
            .padding(8)
            .width(Length::Fill);

        let content = column![input].spacing(8);

        container(content)
            .padding(12)
            .width(Length::Fixed(500.0))
            .max_height(400.0)
            .style(move |_theme| container::Style {
                background: Some(iced::Background::Color(colors.surface)),
                border: iced::Border {
                    radius: 8.0.into(),
                    width: 1.0,
                    color: colors.border,
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for QuickOpen {
    fn default() -> Self {
        Self::new(QuickOpenState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quick_open_item_creation() {
        let item = QuickOpenItem::new("1", "main.rs", "/src/main.rs");
        assert_eq!(item.id, "1");
        assert_eq!(item.label, "main.rs");
    }

    #[test]
    fn test_quick_open_item_with_description() {
        let item =
            QuickOpenItem::new("1", "main.rs", "/src/main.rs").with_description("Rust source file");
        assert_eq!(item.description, "Rust source file");
    }

    #[test]
    fn test_quick_open_state_new() {
        let state = QuickOpenState::new();
        assert!(!state.visible);
        assert!(state.query.is_empty());
    }

    #[test]
    fn test_quick_open_show_hide() {
        let mut state = QuickOpenState::new();
        state.show();
        assert!(state.visible);
        state.hide();
        assert!(!state.visible);
    }

    #[test]
    fn test_quick_open_navigation() {
        let mut state = QuickOpenState::new();
        state.set_items(vec![
            QuickOpenItem::new("1", "a.rs", "/a.rs"),
            QuickOpenItem::new("2", "b.rs", "/b.rs"),
            QuickOpenItem::new("3", "c.rs", "/c.rs"),
        ]);

        assert_eq!(state.selected_index, 0);
        state.move_down();
        assert_eq!(state.selected_index, 1);
        state.move_down();
        assert_eq!(state.selected_index, 2);
        state.move_down();
        assert_eq!(state.selected_index, 0);
        state.move_up();
        assert_eq!(state.selected_index, 2);
    }

    #[test]
    fn test_quick_open_selected_item() {
        let mut state = QuickOpenState::new();
        state.set_items(vec![QuickOpenItem::new("1", "a.rs", "/a.rs")]);
        let selected = state.selected_item();
        assert!(selected.is_some());
    }

    #[test]
    fn test_fuzzy_match_simple() {
        assert!(fuzzy_match("abc", "abc"));
        assert!(fuzzy_match("abc", "xxxabcxxx"));
        assert!(!fuzzy_match("xyz", "abc"));
    }

    #[test]
    fn test_fuzzy_match_case_insensitive() {
        assert!(fuzzy_match("ABC", "abc"));
        assert!(fuzzy_match("abc", "ABC"));
    }

    #[test]
    fn test_fuzzy_filter_items() {
        let items = vec![
            QuickOpenItem::new("1", "main.rs", "/src/main.rs"),
            QuickOpenItem::new("2", "lib.rs", "/src/lib.rs"),
        ];
        let filtered = fuzzy_filter_items(&items, "main");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].label, "main.rs");
    }

    #[test]
    fn test_quick_open_update_show() {
        let mut quick = QuickOpen::default();
        quick.update(QuickOpenMessage::Show);
        assert!(quick.state.visible);
    }

    #[test]
    fn test_quick_open_update_query() {
        let mut quick = QuickOpen::default();
        quick.update(QuickOpenMessage::QueryChanged("test".to_string()));
        assert_eq!(quick.state.query, "test");
    }

    #[test]
    fn test_quick_open_recent_files() {
        let mut state = QuickOpenState::new();
        state.add_recent_file("/a.rs".to_string());
        state.add_recent_file("/b.rs".to_string());
        state.add_recent_file("/a.rs".to_string());

        assert_eq!(state.recent_files.len(), 2);
        assert_eq!(state.recent_files[0], "/a.rs");
    }

    #[test]
    fn test_quick_open_recent_files_limit() {
        let mut state = QuickOpenState::new();
        for i in 0..25 {
            state.add_recent_file(format!("/{}.rs", i));
        }
        assert_eq!(state.recent_files.len(), 20);
    }

    #[test]
    fn test_quick_open_view() {
        let quick = QuickOpen::default();
        let _view = quick.view();
    }

    #[test]
    fn test_quick_open_item_count() {
        let mut state = QuickOpenState::new();
        state.set_items(vec![QuickOpenItem::new("1", "a.rs", "/a.rs")]);
        assert_eq!(state.item_count(), 1);
    }
}
