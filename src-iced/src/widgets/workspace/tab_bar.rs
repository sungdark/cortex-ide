//! Tab bar widget with close buttons

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, container, row, scrollable, space, text};
use iced::{Element, Length};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tab {
    pub id: String,
    pub title: String,
    pub path: String,
    pub modified: bool,
    pub icon: Option<String>,
}

impl Tab {
    pub fn new(id: impl Into<String>, title: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            path: path.into(),
            modified: false,
            icon: None,
        }
    }

    pub fn modified(mut self) -> Self {
        self.modified = true;
        self
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn display_title(&self) -> String {
        if self.modified {
            format!("{} ●", self.title)
        } else {
            self.title.clone()
        }
    }

    pub fn is_modified(&self) -> bool {
        self.modified
    }

    pub fn set_modified(&mut self, modified: bool) {
        self.modified = modified;
    }
}

#[derive(Debug, Clone, Default)]
pub struct TabBarState {
    pub tabs: Vec<Tab>,
    pub active_tab_id: Option<String>,
    pub hovered_tab_id: Option<String>,
}

impl TabBarState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_tab(&mut self, tab: Tab) {
        let id = tab.id.clone();
        if !self.tabs.iter().any(|t| t.id == id) {
            self.tabs.push(tab);
            self.active_tab_id = Some(id);
        }
    }

    pub fn remove_tab(&mut self, id: &str) -> Option<Tab> {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            let removed = self.tabs.remove(pos);
            if self.active_tab_id.as_deref() == Some(id) {
                self.active_tab_id = self.tabs.get(pos.saturating_sub(1)).map(|t| t.id.clone());
            }
            Some(removed)
        } else {
            None
        }
    }

    pub fn select_tab(&mut self, id: &str) {
        if self.tabs.iter().any(|t| t.id == id) {
            self.active_tab_id = Some(id.to_string());
        }
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.active_tab_id
            .as_ref()
            .and_then(|id| self.tabs.iter().find(|t| &t.id == id))
    }

    pub fn active_tab_index(&self) -> Option<usize> {
        self.active_tab_id
            .as_ref()
            .and_then(|id| self.tabs.iter().position(|t| &t.id == id))
    }

    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    pub fn has_tabs(&self) -> bool {
        !self.tabs.is_empty()
    }

    pub fn close_all_tabs(&mut self) {
        self.tabs.clear();
        self.active_tab_id = None;
    }

    pub fn close_other_tabs(&mut self, keep_id: &str) {
        self.tabs.retain(|t| t.id == keep_id);
        self.active_tab_id = Some(keep_id.to_string());
    }

    pub fn close_tabs_to_right(&mut self, id: &str) {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            self.tabs.truncate(pos + 1);
        }
    }

    pub fn close_tabs_to_left(&mut self, id: &str) {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            self.tabs = self.tabs.split_off(pos);
        }
    }

    pub fn move_tab(&mut self, from: usize, to: usize) {
        if from < self.tabs.len() && to < self.tabs.len() {
            let tab = self.tabs.remove(from);
            self.tabs.insert(to, tab);
        }
    }

    pub fn get_modified_tabs(&self) -> Vec<&Tab> {
        self.tabs.iter().filter(|t| t.modified).collect()
    }

    pub fn find_by_path(&self, path: &str) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.path == path)
    }
}

#[derive(Debug, Clone)]
pub enum TabBarMessage {
    SelectTab(String),
    CloseTab(String),
    CloseOtherTabs(String),
    CloseAllTabs,
    CloseTabsToRight(String),
    CloseTabsToLeft(String),
    MiddleClick(String),
    TabDrag(String),
    TabDrop(usize),
}

pub struct TabBar {
    state: TabBarState,
    theme: CortexTheme,
}

impl TabBar {
    pub fn new(state: TabBarState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &TabBarState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut TabBarState {
        &mut self.state
    }

    pub fn update(&mut self, message: TabBarMessage) -> Option<String> {
        match message {
            TabBarMessage::SelectTab(id) => {
                self.state.select_tab(&id);
                Some(id)
            }
            TabBarMessage::CloseTab(id) => {
                let removed = self.state.remove_tab(&id);
                removed.map(|t| t.path)
            }
            TabBarMessage::CloseOtherTabs(id) => {
                self.state.close_other_tabs(&id);
                None
            }
            TabBarMessage::CloseAllTabs => {
                self.state.close_all_tabs();
                None
            }
            TabBarMessage::CloseTabsToRight(id) => {
                self.state.close_tabs_to_right(&id);
                None
            }
            TabBarMessage::CloseTabsToLeft(id) => {
                self.state.close_tabs_to_left(&id);
                None
            }
            TabBarMessage::MiddleClick(id) => {
                self.state.remove_tab(&id);
                None
            }
            TabBarMessage::TabDrag(id) => Some(id),
            TabBarMessage::TabDrop(pos) => {
                if let Some(current_pos) = self.state.active_tab_index() {
                    self.state.move_tab(current_pos, pos);
                }
                None
            }
        }
    }

    pub fn view(&self) -> Element<'_, TabBarMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        if self.state.tabs.is_empty() {
            return container(text("")).height(Length::Fixed(32.0)).into();
        }

        let mut tabs_row = row![].spacing(0);

        for tab in &self.state.tabs {
            let is_active = self.state.active_tab_id.as_deref() == Some(&tab.id);
            let is_hovered = self.state.hovered_tab_id.as_deref() == Some(&tab.id);

            let bg = if is_active {
                colors.elevated
            } else if is_hovered {
                colors.surface
            } else {
                colors.background
            };

            let mut tab_content = row![].spacing(4).align_y(iced::Alignment::Center);

            if let Some(icon) = &tab.icon {
                tab_content = tab_content.push(text(icon).size(12).color(colors.text));
            }

            tab_content = tab_content.push(text(tab.display_title()).size(12).color(colors.text));

            if tab.modified || is_hovered {
                let close_text = if tab.modified { "●" } else { "×" };
                tab_content = tab_content.push(
                    button(text(close_text).size(10))
                        .on_press(TabBarMessage::CloseTab(tab.id.clone()))
                        .padding([2, 4])
                        .style(|_, _| button::Style::default()),
                );
            }

            let tab_btn = button(tab_content)
                .on_press(TabBarMessage::SelectTab(tab.id.clone()))
                .padding([4, 8])
                .style(move |_, _| button::Style {
                    background: Some(iced::Background::Color(bg)),
                    border: iced::Border {
                        radius: 4.0.into(),
                        width: if is_active { 1.0 } else { 0.0 },
                        color: if is_active {
                            colors.accent
                        } else {
                            iced::Color::TRANSPARENT
                        },
                    },
                    ..Default::default()
                });

            tabs_row = tabs_row.push(tab_btn);
        }

        tabs_row = tabs_row.push(iced::widget::Space::new().width(Length::Fill));

        container(scrollable(tabs_row))
            .padding([2, 4])
            .height(Length::Fixed(32.0))
            .width(Length::Fill)
            .into()
    }
}

impl Default for TabBar {
    fn default() -> Self {
        Self::new(TabBarState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tab_creation() {
        let tab = Tab::new("1", "main.rs", "/src/main.rs");
        assert_eq!(tab.id, "1");
        assert_eq!(tab.title, "main.rs");
        assert!(!tab.modified);
    }

    #[test]
    fn test_tab_modified() {
        let tab = Tab::new("1", "test.rs", "/test.rs").modified();
        assert!(tab.modified);
        assert!(tab.display_title().contains("●"));
    }

    #[test]
    fn test_tab_with_icon() {
        let tab = Tab::new("1", "main.rs", "/main.rs").with_icon("🦀");
        assert_eq!(tab.icon, Some("🦀".to_string()));
    }

    #[test]
    fn test_display_title_unmodified() {
        let tab = Tab::new("1", "main.rs", "/main.rs");
        assert_eq!(tab.display_title(), "main.rs");
    }

    #[test]
    fn test_display_title_modified() {
        let tab = Tab::new("1", "main.rs", "/main.rs").modified();
        assert_eq!(tab.display_title(), "main.rs ●");
    }

    #[test]
    fn test_tab_bar_state_new() {
        let state = TabBarState::new();
        assert!(state.tabs.is_empty());
        assert!(state.active_tab_id.is_none());
    }

    #[test]
    fn test_tab_bar_add_tab() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));

        assert_eq!(state.tab_count(), 2);
        assert_eq!(state.active_tab_id, Some("2".to_string()));
    }

    #[test]
    fn test_tab_bar_add_duplicate() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));

        assert_eq!(state.tab_count(), 1);
    }

    #[test]
    fn test_tab_bar_remove_tab() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));

        let removed = state.remove_tab("1");
        assert!(removed.is_some());
        assert_eq!(state.tab_count(), 1);
    }

    #[test]
    fn test_tab_bar_select_tab() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));

        state.select_tab("1");
        assert_eq!(state.active_tab_id, Some("1".to_string()));
    }

    #[test]
    fn test_tab_bar_close_all() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));

        state.close_all_tabs();
        assert!(state.tabs.is_empty());
    }

    #[test]
    fn test_tab_bar_close_other() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));
        state.add_tab(Tab::new("3", "c.rs", "/c.rs"));

        state.close_other_tabs("2");

        assert_eq!(state.tab_count(), 1);
        assert_eq!(state.tabs[0].id, "2");
    }

    #[test]
    fn test_tab_bar_move_tab() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));
        state.add_tab(Tab::new("3", "c.rs", "/c.rs"));

        state.move_tab(0, 2);

        assert_eq!(state.tabs[0].id, "2");
        assert_eq!(state.tabs[1].id, "3");
        assert_eq!(state.tabs[2].id, "1");
    }

    #[test]
    fn test_tab_bar_get_modified() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs").modified());
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));

        let modified = state.get_modified_tabs();
        assert_eq!(modified.len(), 1);
        assert_eq!(modified[0].id, "1");
    }

    #[test]
    fn test_tab_bar_find_by_path() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/src/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/src/b.rs"));

        let found = state.find_by_path("/src/a.rs");
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, "1");

        let not_found = state.find_by_path("/nonexistent.rs");
        assert!(not_found.is_none());
    }

    #[test]
    fn test_tab_bar_update_select() {
        let mut bar = TabBar::default();
        bar.state_mut().add_tab(Tab::new("1", "a.rs", "/a.rs"));

        let result = bar.update(TabBarMessage::SelectTab("1".to_string()));
        assert_eq!(result, Some("1".to_string()));
    }

    #[test]
    fn test_tab_bar_update_close() {
        let mut bar = TabBar::default();
        bar.state_mut().add_tab(Tab::new("1", "a.rs", "/a.rs"));

        let result = bar.update(TabBarMessage::CloseTab("1".to_string()));
        assert_eq!(result, Some("/a.rs".to_string()));
    }

    #[test]
    fn test_tab_bar_view_empty() {
        let bar = TabBar::default();
        let _view = bar.view();
    }

    #[test]
    fn test_tab_bar_view_with_tabs() {
        let mut bar = TabBar::default();
        bar.state_mut().add_tab(Tab::new("1", "a.rs", "/a.rs"));
        bar.state_mut().add_tab(Tab::new("2", "b.rs", "/b.rs"));
        let _view = bar.view();
    }

    #[test]
    fn test_close_tabs_to_right() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));
        state.add_tab(Tab::new("3", "c.rs", "/c.rs"));
        state.add_tab(Tab::new("4", "d.rs", "/d.rs"));

        state.close_tabs_to_right("2");

        assert_eq!(state.tab_count(), 2);
        assert_eq!(state.tabs[0].id, "1");
        assert_eq!(state.tabs[1].id, "2");
    }

    #[test]
    fn test_close_tabs_to_left() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));
        state.add_tab(Tab::new("3", "c.rs", "/c.rs"));

        state.close_tabs_to_left("2");

        assert_eq!(state.tab_count(), 2);
        assert_eq!(state.tabs[0].id, "2");
        assert_eq!(state.tabs[1].id, "3");
    }

    #[test]
    fn test_active_tab_index() {
        let mut state = TabBarState::new();
        state.add_tab(Tab::new("1", "a.rs", "/a.rs"));
        state.add_tab(Tab::new("2", "b.rs", "/b.rs"));

        state.select_tab("2");
        assert_eq!(state.active_tab_index(), Some(1));

        state.select_tab("1");
        assert_eq!(state.active_tab_index(), Some(0));
    }
}
