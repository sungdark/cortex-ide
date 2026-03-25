//! Tab bar widget - pixel-perfect from Figma.
//!
//! Figma specs:
//! - Tab gap: 2px (SPACE_2)
//! - Tab height: 32px
//! - Active tab bg: #252628
//! - Active tab border-bottom: 2px #266FCF
//! - Inactive tab: transparent bg
//! - Hover: #1C1C1D
//! - Close button: ×, color #8C8D8F, hover #FCFCFC

use crate::theme::tokens::{BG_ELEVATED, SPACE_2, TAB_BG_HOVER, TAB_HEIGHT, TEXT_SECONDARY};
use iced::widget::{button, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Length};

#[derive(Debug, Clone)]
pub struct Tab {
    pub id: String,
    pub label: String,
    pub modified: bool,
    pub icon: Option<String>,
}

impl Tab {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            modified: false,
            icon: None,
        }
    }

    pub fn with_modified(mut self, modified: bool) -> Self {
        self.modified = modified;
        self
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn display_text(&self) -> String {
        if self.modified {
            format!("{} ●", self.label)
        } else {
            self.label.clone()
        }
    }
}

#[derive(Debug, Clone)]
pub enum TabBarMessage {
    Select(String),
    Close(String),
    Hover(Option<String>),
}

#[derive(Debug, Clone)]
pub struct TabBarState {
    pub tabs: Vec<Tab>,
    pub active_id: Option<String>,
    pub hovered_id: Option<String>,
}

impl TabBarState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, tab: Tab) {
        let id = tab.id.clone();
        if !self.tabs.iter().any(|t| t.id == id) {
            self.tabs.push(tab);
            self.active_id = Some(id);
        }
    }

    pub fn remove(&mut self, id: &str) -> Option<Tab> {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            let removed = self.tabs.remove(pos);
            if self.active_id.as_deref() == Some(id) {
                self.active_id = self.tabs.get(pos.saturating_sub(1)).map(|t| t.id.clone());
            }
            Some(removed)
        } else {
            None
        }
    }

    pub fn select(&mut self, id: &str) {
        if self.tabs.iter().any(|t| t.id == id) {
            self.active_id = Some(id.to_string());
        }
    }

    pub fn active(&self) -> Option<&Tab> {
        self.active_id
            .as_ref()
            .and_then(|id| self.tabs.iter().find(|t| &t.id == id))
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    pub fn count(&self) -> usize {
        self.tabs.len()
    }
}

impl Default for TabBarState {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active_id: None,
            hovered_id: None,
        }
    }
}

pub struct TabBar {
    state: TabBarState,
}

impl TabBar {
    pub fn new(state: TabBarState) -> Self {
        Self { state }
    }

    pub fn empty() -> Self {
        Self::new(TabBarState::new())
    }

    pub fn state(&self) -> &TabBarState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut TabBarState {
        &mut self.state
    }

    pub fn update(&mut self, message: TabBarMessage) {
        match message {
            TabBarMessage::Select(id) => self.state.select(&id),
            TabBarMessage::Close(id) => {
                self.state.remove(&id);
            }
            TabBarMessage::Hover(id) => self.state.hovered_id = id,
        }
    }

    pub fn view(&self) -> Element<'_, TabBarMessage> {
        if self.state.tabs.is_empty() {
            return container(text("").size(12))
                .height(Length::Fixed(TAB_HEIGHT))
                .width(Length::Fill)
                .into();
        }

        let mut tabs_row = row![].spacing(SPACE_2).align_y(Alignment::Center);

        for tab in &self.state.tabs {
            let is_active = self.state.active_id.as_deref() == Some(&tab.id);
            let is_hovered = self.state.hovered_id.as_deref() == Some(&tab.id);
            tabs_row = tabs_row.push(self.view_tab(tab, is_active, is_hovered));
        }

        scrollable(tabs_row)
            .direction(iced::widget::scrollable::Direction::Horizontal(
                iced::widget::scrollable::Scrollbar::new()
                    .width(0)
                    .scroller_width(0),
            ))
            .width(Length::Fill)
            .height(Length::Fixed(TAB_HEIGHT))
            .into()
    }

    fn view_tab<'a>(
        &self,
        tab: &'a Tab,
        is_active: bool,
        is_hovered: bool,
    ) -> Element<'a, TabBarMessage> {
        let bg_color = if is_active {
            Color::parse(BG_ELEVATED).unwrap_or_else(|| Color::from_rgb8(0x25, 0x26, 0x28))
        } else if is_hovered {
            Color::parse(TAB_BG_HOVER).unwrap_or_else(|| Color::from_rgb8(0x1C, 0x1C, 0x1D))
        } else {
            Color::TRANSPARENT
        };

        let mut content = row![].spacing(4).align_y(Alignment::Center);

        if let Some(ref icon) = tab.icon {
            content = content.push(text(icon.clone()).size(12));
        }

        content = content.push(text(tab.display_text()).size(12));

        let tab_id = tab.id.clone();
        let close_text = if tab.modified { "●" } else { "×" };

        if is_active || is_hovered || tab.modified {
            content = content.push(
                button(text(close_text).size(10))
                    .on_press(TabBarMessage::Close(tab_id.clone()))
                    .padding([2, 4])
                    .style(|_, _| button::Style {
                        background: Some(Background::Color(Color::TRANSPARENT)),
                        border: Border::default(),
                        text_color: Color::parse(TEXT_SECONDARY)
                            .unwrap_or_else(|| Color::from_rgb8(0x8C, 0x8D, 0x8F)),
                        ..Default::default()
                    }),
            );
        }

        button(content)
            .on_press(TabBarMessage::Select(tab_id))
            .padding([4, 8])
            .style(move |_, _| button::Style {
                background: Some(Background::Color(bg_color)),
                border: Border {
                    radius: 0.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for TabBar {
    fn default() -> Self {
        Self::empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tab_creation() {
        let tab = Tab::new("1", "main.rs");
        assert_eq!(tab.id, "1");
        assert_eq!(tab.label, "main.rs");
        assert!(!tab.modified);
        assert!(tab.icon.is_none());
    }

    #[test]
    fn test_tab_with_modified() {
        let tab = Tab::new("1", "main.rs").with_modified(true);
        assert!(tab.modified);
        assert!(tab.display_text().contains("●"));
    }

    #[test]
    fn test_tab_with_icon() {
        let tab = Tab::new("1", "main.rs").with_icon("📄");
        assert_eq!(tab.icon, Some("📄".to_string()));
    }

    #[test]
    fn test_empty_state() {
        let state = TabBarState::new();
        assert!(state.is_empty());
        assert_eq!(state.count(), 0);
        assert!(state.active().is_none());
    }

    #[test]
    fn test_add_tabs() {
        let mut state = TabBarState::new();
        state.add(Tab::new("1", "a.rs"));
        state.add(Tab::new("2", "b.rs"));

        assert_eq!(state.count(), 2);
        assert_eq!(state.active_id, Some("2".to_string()));
    }

    #[test]
    fn test_duplicate_tab() {
        let mut state = TabBarState::new();
        state.add(Tab::new("1", "a.rs"));
        state.add(Tab::new("1", "a.rs"));

        assert_eq!(state.count(), 1);
    }

    #[test]
    fn test_remove_tab() {
        let mut state = TabBarState::new();
        state.add(Tab::new("1", "a.rs"));
        state.add(Tab::new("2", "b.rs"));

        let removed = state.remove("1");
        assert!(removed.is_some());
        assert_eq!(state.count(), 1);
    }

    #[test]
    fn test_select_tab() {
        let mut state = TabBarState::new();
        state.add(Tab::new("1", "a.rs"));
        state.add(Tab::new("2", "b.rs"));

        state.select("1");
        assert_eq!(state.active_id, Some("1".to_string()));
    }

    #[test]
    fn test_active_tab() {
        let mut state = TabBarState::new();
        state.add(Tab::new("1", "a.rs"));

        let active = state.active();
        assert!(active.is_some());
        assert_eq!(active.unwrap().label, "a.rs");
    }

    #[test]
    fn test_tab_bar_empty() {
        let bar = TabBar::empty();
        assert!(bar.state().is_empty());
        let _view = bar.view();
    }

    #[test]
    fn test_tab_bar_update() {
        let mut bar = TabBar::empty();
        bar.state_mut().add(Tab::new("1", "a.rs"));
        bar.state_mut().add(Tab::new("2", "b.rs"));

        bar.update(TabBarMessage::Select("1".to_string()));
        assert_eq!(bar.state().active_id, Some("1".to_string()));

        bar.update(TabBarMessage::Close("1".to_string()));
        assert_eq!(bar.state().count(), 1);

        bar.update(TabBarMessage::Hover(Some("2".to_string())));
        assert_eq!(bar.state().hovered_id, Some("2".to_string()));
    }

    #[test]
    fn test_default() {
        let bar = TabBar::default();
        assert!(bar.state().is_empty());
    }
}
