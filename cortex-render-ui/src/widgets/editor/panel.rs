//! Editor panel with tabs and content area - pixel-perfect from Figma.
//!
//! Figma specs:
//! - Tab bar height: 32px (TAB_HEIGHT)
//! - Tab gap: 2px (SPACE_2)
//! - Active tab bg: #252628 (BG_ELEVATED)
//! - Active indicator: 2px #2A7CE6 (TAB_INDICATOR_COLOR)
//! - Inactive/hover: #1C1C1D (TAB_BG_HOVER)
//! - Editor bg: #141415 (BG_PRIMARY)

use crate::theme::tokens::{BG_ELEVATED, BG_PRIMARY, SPACE_2, TAB_BG_HOVER, TEXT_SECONDARY};
use iced::widget::{Column, button, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

pub use crate::theme::tokens::{TAB_HEIGHT, TAB_PADDING};

pub const CLOSE_BUTTON_SIZE: f32 = 14.0;

pub struct EditorTab {
    pub id: String,
    pub filename: String,
    pub path: String,
    pub modified: bool,
}

impl EditorTab {
    pub fn new(
        id: impl Into<String>,
        filename: impl Into<String>,
        path: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            filename: filename.into(),
            path: path.into(),
            modified: false,
        }
    }

    pub fn with_modified(mut self, modified: bool) -> Self {
        self.modified = modified;
        self
    }

    pub fn display_text(&self) -> String {
        if self.modified {
            format!("{} ●", self.filename)
        } else {
            self.filename.clone()
        }
    }
}

#[derive(Debug, Clone)]
pub enum EditorPanelMessage {
    SelectTab(String),
    CloseTab(String),
    TabHovered(Option<String>),
}

pub struct EditorPanelState {
    pub tabs: Vec<EditorTab>,
    pub active_tab_id: Option<String>,
    pub hovered_tab_id: Option<String>,
}

impl EditorPanelState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_tab(&mut self, tab: EditorTab) {
        let id = tab.id.clone();
        if !self.tabs.iter().any(|t| t.id == id) {
            self.tabs.push(tab);
            self.active_tab_id = Some(id);
        }
    }

    pub fn remove_tab(&mut self, id: &str) -> Option<EditorTab> {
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

    pub fn active_tab(&self) -> Option<&EditorTab> {
        self.active_tab_id
            .as_ref()
            .and_then(|id| self.tabs.iter().find(|t| &t.id == id))
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }
}

impl Default for EditorPanelState {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active_tab_id: None,
            hovered_tab_id: None,
        }
    }
}

pub struct EditorPanel {
    state: EditorPanelState,
}

impl EditorPanel {
    pub fn new(state: EditorPanelState) -> Self {
        Self { state }
    }

    pub fn empty() -> Self {
        Self::new(EditorPanelState::new())
    }

    pub fn state(&self) -> &EditorPanelState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut EditorPanelState {
        &mut self.state
    }

    pub fn update(&mut self, message: EditorPanelMessage) {
        match message {
            EditorPanelMessage::SelectTab(id) => {
                self.state.select_tab(&id);
            }
            EditorPanelMessage::CloseTab(id) => {
                self.state.remove_tab(&id);
            }
            EditorPanelMessage::TabHovered(id) => {
                self.state.hovered_tab_id = id;
            }
        }
    }

    pub fn view(&self) -> Element<'_, EditorPanelMessage> {
        let tab_bar = self.view_tab_bar();
        let editor_area = self.view_editor_area();

        Column::with_children(vec![tab_bar.into(), editor_area.into()])
            .spacing(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_tab_bar(&self) -> Element<'_, EditorPanelMessage> {
        if self.state.tabs.is_empty() {
            return container(text("").size(12))
                .height(Length::Fixed(TAB_HEIGHT))
                .width(Length::Fill)
                .into();
        }

        let mut tabs_row = row![].spacing(SPACE_2).align_y(Alignment::Center);

        for tab in &self.state.tabs {
            let is_active = self.state.active_tab_id.as_deref() == Some(&tab.id);
            let is_hovered = self.state.hovered_tab_id.as_deref() == Some(&tab.id);
            tabs_row = tabs_row.push(self.view_tab(tab, is_active, is_hovered));
        }

        let scrollable_tabs = scrollable(tabs_row)
            .direction(iced::widget::scrollable::Direction::Horizontal(
                iced::widget::scrollable::Scrollbar::new()
                    .width(0)
                    .scroller_width(0),
            ))
            .width(Length::Fill);

        container(scrollable_tabs)
            .height(Length::Fixed(TAB_HEIGHT))
            .width(Length::Fill)
            .padding([4, 0])
            .into()
    }

    fn view_tab(
        &self,
        tab: &EditorTab,
        is_active: bool,
        is_hovered: bool,
    ) -> Element<'_, EditorPanelMessage> {
        let bg_color = if is_active {
            Color::parse(BG_ELEVATED).unwrap_or_else(|| Color::from_rgb8(0x25, 0x26, 0x28))
        } else if is_hovered {
            Color::parse(TAB_BG_HOVER).unwrap_or_else(|| Color::from_rgb8(0x1C, 0x1C, 0x1D))
        } else {
            Color::TRANSPARENT
        };

        let mut content = row![].spacing(4).align_y(Alignment::Center);
        content = content.push(text(tab.display_text()).size(12));

        if is_active || is_hovered || tab.modified {
            let close_text = if tab.modified { "●" } else { "×" };
            content = content.push(
                button(text(close_text).size(10))
                    .on_press(EditorPanelMessage::CloseTab(tab.id.clone()))
                    .padding([2, 4])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(Color::TRANSPARENT)),
                        border: Border::default(),
                        text_color: Color::parse(TEXT_SECONDARY)
                            .unwrap_or_else(|| Color::from_rgb8(0x8C, 0x8D, 0x8F)),
                        ..Default::default()
                    }),
            );
        }

        button(content)
            .on_press(EditorPanelMessage::SelectTab(tab.id.clone()))
            .padding([4, TAB_PADDING as u16])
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

    fn view_editor_area(&self) -> Element<'_, EditorPanelMessage> {
        match self.state.active_tab() {
            Some(tab) => {
                let content = Column::with_children(vec![
                    text(&tab.filename).size(14).into(),
                    text(&tab.path)
                        .size(12)
                        .color(
                            Color::parse(TEXT_SECONDARY)
                                .unwrap_or_else(|| Color::from_rgb8(0x8C, 0x8D, 0x8F)),
                        )
                        .into(),
                ])
                .spacing(8)
                .align_x(Alignment::Center);

                container(content)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(32)
                    .style(Self::editor_area_style)
                    .into()
            }
            None => {
                let placeholder = Column::with_children(vec![
                    text("No file selected")
                        .size(16)
                        .color(
                            Color::parse(TEXT_SECONDARY)
                                .unwrap_or_else(|| Color::from_rgb8(0x8C, 0x8D, 0x8F)),
                        )
                        .into(),
                ])
                .spacing(8)
                .align_x(Alignment::Center);

                container(placeholder)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .style(Self::editor_area_style)
                    .into()
            }
        }
    }

    fn editor_area_style(_theme: &Theme) -> container::Style {
        container::Style {
            background: Some(Background::Color(
                Color::parse(BG_PRIMARY).unwrap_or_else(|| Color::from_rgb8(0x14, 0x14, 0x15)),
            )),
            ..Default::default()
        }
    }
}

impl Default for EditorPanel {
    fn default() -> Self {
        Self::empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tab_height_matches_figma() {
        assert_eq!(TAB_HEIGHT, 32.0, "Tab height must be 32px per Figma");
    }

    #[test]
    fn test_tab_padding_matches_figma() {
        assert_eq!(TAB_PADDING, 8.0, "Tab padding must be 8px");
    }

    #[test]
    fn test_editor_tab_creation() {
        let tab = EditorTab::new("1", "main.rs", "/src/main.rs");
        assert_eq!(tab.id, "1");
        assert_eq!(tab.filename, "main.rs");
        assert_eq!(tab.path, "/src/main.rs");
        assert!(!tab.modified);
    }

    #[test]
    fn test_modified_tab_display() {
        let tab = EditorTab::new("1", "main.rs", "/src/main.rs").with_modified(true);
        assert!(tab.modified);
        assert!(tab.display_text().contains("●"));
    }

    #[test]
    fn test_unmodified_tab_display() {
        let tab = EditorTab::new("1", "main.rs", "/src/main.rs");
        assert_eq!(tab.display_text(), "main.rs");
    }

    #[test]
    fn test_empty_state() {
        let state = EditorPanelState::new();
        assert!(state.is_empty());
        assert_eq!(state.tab_count(), 0);
        assert!(state.active_tab().is_none());
    }

    #[test]
    fn test_add_tabs() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));
        state.add_tab(EditorTab::new("2", "b.rs", "/b.rs"));

        assert_eq!(state.tab_count(), 2);
        assert_eq!(state.active_tab_id, Some("2".to_string()));
    }

    #[test]
    fn test_duplicate_tab() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));

        assert_eq!(state.tab_count(), 1);
    }

    #[test]
    fn test_remove_tab() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));
        state.add_tab(EditorTab::new("2", "b.rs", "/b.rs"));

        let removed = state.remove_tab("1");
        assert!(removed.is_some());
        assert_eq!(state.tab_count(), 1);
        assert_eq!(state.active_tab_id, Some("2".to_string()));
    }

    #[test]
    fn test_select_tab() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));
        state.add_tab(EditorTab::new("2", "b.rs", "/b.rs"));

        state.select_tab("1");
        assert_eq!(state.active_tab_id, Some("1".to_string()));
    }

    #[test]
    fn test_active_tab() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));

        let active = state.active_tab();
        assert!(active.is_some());
        assert_eq!(active.unwrap().filename, "a.rs");
    }

    #[test]
    fn test_editor_panel_empty() {
        let panel = EditorPanel::empty();
        assert!(panel.state().is_empty());
        let _view = panel.view();
    }

    #[test]
    fn test_editor_panel_with_tabs() {
        let mut panel = EditorPanel::empty();
        panel
            .state_mut()
            .add_tab(EditorTab::new("1", "main.rs", "/src/main.rs"));
        panel
            .state_mut()
            .add_tab(EditorTab::new("2", "lib.rs", "/src/lib.rs"));

        assert_eq!(panel.state().tab_count(), 2);
        let _view = panel.view();
    }

    #[test]
    fn test_editor_panel_update() {
        let mut panel = EditorPanel::empty();
        panel
            .state_mut()
            .add_tab(EditorTab::new("1", "a.rs", "/a.rs"));
        panel
            .state_mut()
            .add_tab(EditorTab::new("2", "b.rs", "/b.rs"));

        panel.update(EditorPanelMessage::SelectTab("1".to_string()));
        assert_eq!(panel.state().active_tab_id, Some("1".to_string()));

        panel.update(EditorPanelMessage::CloseTab("1".to_string()));
        assert_eq!(panel.state().tab_count(), 1);

        panel.update(EditorPanelMessage::TabHovered(Some("2".to_string())));
        assert_eq!(panel.state().hovered_tab_id, Some("2".to_string()));
    }

    #[test]
    fn test_default() {
        let panel = EditorPanel::default();
        assert!(panel.state().is_empty());
    }

    #[test]
    fn test_remove_active_tab() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));
        state.add_tab(EditorTab::new("2", "b.rs", "/b.rs"));
        state.add_tab(EditorTab::new("3", "c.rs", "/c.rs"));

        state.select_tab("3");
        assert_eq!(state.active_tab_id, Some("3".to_string()));

        state.remove_tab("3");
        assert_eq!(state.active_tab_id, Some("2".to_string()));
    }

    #[test]
    fn test_many_tabs() {
        let mut state = EditorPanelState::new();
        for i in 0..20 {
            state.add_tab(EditorTab::new(
                format!("tab-{}", i),
                format!("file{}.rs", i),
                format!("/src/file{}.rs", i),
            ));
        }

        assert_eq!(state.tab_count(), 20);
        let panel = EditorPanel::new(state);
        let _view = panel.view();
    }
}
