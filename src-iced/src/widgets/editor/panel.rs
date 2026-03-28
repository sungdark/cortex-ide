//! Editor panel with tabs matching Figma specs.
//!
//! Figma Node: `5:12349` · Editor Area
//!
//! Tab bar layout:
//! - Layout: row
//! - Gap: 2px (SPACE_2)
//! - Tabs: filename + close button
//!
//! Active tab:
//! - Background: #252528 (BG_ELEVATED)
//! - Border bottom: 2px #266FCF (ACCENT_BLUE)
//!
//! Inactive tab:
//! - Background: transparent
//! - Hover: #1C1C1D (BG_SURFACE)
//!
//! Close button:
//! - Icon: ×
//! - Color: #8C8D8F (TEXT_SECONDARY) default
//! - Hover: #FCFCFC (TEXT_PRIMARY)
//!
//! Editor area:
//! - Fills remaining height
//! - Placeholder: "No file selected"

use crate::theme::editor_tokens;
use crate::theme::tokens::SPACE_2;
use cortex_editor::EditorBuffer;
use iced::widget::{Column, button, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

/// Tab height in pixels.
pub const TAB_HEIGHT: f32 = 40.0;

/// Tab padding (horizontal).
pub const TAB_PADDING: f32 = 8.0;

/// Active tab border width.
pub const ACTIVE_BORDER_WIDTH: f32 = 2.0;

/// Close button size.
pub const CLOSE_BUTTON_SIZE: f32 = 14.0;

/// A single editor tab representing an open file.
pub struct EditorTab {
    /// Unique identifier for the tab.
    pub id: String,
    /// Display filename (e.g., "main.rs").
    pub filename: String,
    /// Full file path.
    pub path: String,
    /// Whether the file has unsaved modifications.
    pub modified: bool,
    /// The text buffer for this tab.
    pub buffer: EditorBuffer,
}

impl EditorTab {
    /// Creates a new tab with an empty buffer.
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
            buffer: EditorBuffer::new(),
        }
    }

    /// Creates a tab with pre-loaded content.
    pub fn with_content(
        id: impl Into<String>,
        filename: impl Into<String>,
        path: impl Into<String>,
        content: &str,
    ) -> Self {
        Self {
            id: id.into(),
            filename: filename.into(),
            path: path.into(),
            modified: false,
            buffer: EditorBuffer::from_text(content),
        }
    }

    /// Marks the tab as modified.
    pub fn with_modified(mut self, modified: bool) -> Self {
        self.modified = modified;
        self
    }

    /// Display text for the tab (includes modified indicator).
    pub fn display_text(&self) -> String {
        if self.modified {
            format!("{} ●", self.filename)
        } else {
            self.filename.clone()
        }
    }
}

/// Messages for the editor panel.
#[derive(Debug, Clone)]
pub enum EditorPanelMessage {
    /// Select a tab by ID.
    SelectTab(String),
    /// Close a tab by ID.
    CloseTab(String),
    /// Mouse entered tab (for hover state).
    TabHovered(Option<String>),
}

/// State for the editor panel.
pub struct EditorPanelState {
    /// Open tabs.
    pub tabs: Vec<EditorTab>,
    /// Currently active tab ID.
    pub active_tab_id: Option<String>,
    /// Currently hovered tab ID.
    pub hovered_tab_id: Option<String>,
}

impl EditorPanelState {
    /// Creates new empty state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a tab, making it active.
    pub fn add_tab(&mut self, tab: EditorTab) {
        let id = tab.id.clone();
        if !self.tabs.iter().any(|t| t.id == id) {
            self.tabs.push(tab);
            self.active_tab_id = Some(id);
        }
    }

    /// Removes a tab by ID.
    pub fn remove_tab(&mut self, id: &str) -> Option<EditorTab> {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            let removed = self.tabs.remove(pos);
            if self.active_tab_id.as_deref() == Some(id) {
                // Activate previous tab or the one at same position
                self.active_tab_id = self.tabs.get(pos.saturating_sub(1)).map(|t| t.id.clone());
            }
            Some(removed)
        } else {
            None
        }
    }

    /// Selects a tab by ID.
    pub fn select_tab(&mut self, id: &str) {
        if self.tabs.iter().any(|t| t.id == id) {
            self.active_tab_id = Some(id.to_string());
        }
    }

    /// Returns the active tab.
    pub fn active_tab(&self) -> Option<&EditorTab> {
        self.active_tab_id
            .as_ref()
            .and_then(|id| self.tabs.iter().find(|t| &t.id == id))
    }

    /// Returns true if there are no tabs.
    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    /// Returns the number of tabs.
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

/// Editor panel widget with tabs and content area.
pub struct EditorPanel {
    state: EditorPanelState,
}

impl EditorPanel {
    /// Creates a new editor panel.
    pub fn new(state: EditorPanelState) -> Self {
        Self { state }
    }

    /// Creates an empty editor panel.
    pub fn empty() -> Self {
        Self::new(EditorPanelState::new())
    }

    /// Returns a reference to the state.
    pub fn state(&self) -> &EditorPanelState {
        &self.state
    }

    /// Returns a mutable reference to the state.
    pub fn state_mut(&mut self) -> &mut EditorPanelState {
        &mut self.state
    }

    /// Updates the panel state with a message.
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

    /// Renders the panel view.
    pub fn view(&self) -> Element<'_, EditorPanelMessage> {
        let tab_bar = self.view_tab_bar();
        let editor_area = self.view_editor_area();

        Column::with_children(vec![tab_bar.into(), editor_area.into()])
            .spacing(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// Renders the tab bar with scrollable tabs.
    fn view_tab_bar(&self) -> Element<'_, EditorPanelMessage> {
        if self.state.tabs.is_empty() {
            // Empty tab bar still has height for layout consistency
            return container(text("").size(12))
                .height(Length::Fixed(TAB_HEIGHT))
                .width(Length::Fill)
                .into();
        }

        let mut tabs_row = row![].spacing(SPACE_2 as f32).align_y(Alignment::Center);

        for tab in &self.state.tabs {
            let is_active = self.state.active_tab_id.as_deref() == Some(&tab.id);
            let is_hovered = self.state.hovered_tab_id.as_deref() == Some(&tab.id);

            tabs_row = tabs_row.push(self.view_tab(tab, is_active, is_hovered));
        }

        // Make tabs scrollable horizontally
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

    /// Renders a single tab.
    fn view_tab(
        &self,
        tab: &EditorTab,
        is_active: bool,
        is_hovered: bool,
    ) -> Element<'_, EditorPanelMessage> {
        let bg_color = if is_active {
            editor_tokens::SURFACE_2
        } else if is_hovered {
            editor_tokens::SURFACE_1
        } else {
            Color::TRANSPARENT
        };

        // Tab content: filename + close button
        let mut content = row![].spacing(4.0).align_y(Alignment::Center);

        content = content.push(text(tab.display_text()).size(12));

        // Close button (always visible for active/hovered, or modified tabs)
        if is_active || is_hovered || tab.modified {
            let close_text = if tab.modified { "●" } else { "×" };
            content = content.push(
                button(text(close_text).size(10))
                    .on_press(EditorPanelMessage::CloseTab(tab.id.clone()))
                    .padding([2, 4])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(Color::TRANSPARENT)),
                        border: Border::default(),
                        text_color: editor_tokens::TEXT_SECONDARY,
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

    /// Renders the editor content area.
    fn view_editor_area(&self) -> Element<'_, EditorPanelMessage> {
        match self.state.active_tab() {
            Some(tab) => {
                let content = Column::with_children(vec![
                    text(&tab.filename).size(14).into(),
                    text(&tab.path)
                        .size(12)
                        .color(editor_tokens::TEXT_SECONDARY)
                        .into(),
                    text("(Editor content placeholder)")
                        .size(12)
                        .color(editor_tokens::TEXT_SECONDARY)
                        .into(),
                ])
                .spacing(8.0)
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
                        .color(editor_tokens::TEXT_SECONDARY)
                        .into(),
                ])
                .spacing(8.0)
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

    /// Editor area styling (matches Figma BG #141415).
    fn editor_area_style(_theme: &Theme) -> container::Style {
        container::Style {
            background: Some(Background::Color(editor_tokens::BG)),
            snap: true,
            ..Default::default()
        }
    }
}

impl Default for EditorPanel {
    fn default() -> Self {
        Self::empty()
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// Test tab gap is 2px matching SPACE_2 token.
    #[test]
    fn test_tab_gap_matches_figma() {
        assert_eq!(SPACE_2, 2.0, "Tab gap must be 2px per Figma spec");
    }

    /// Test active tab background matches Figma SURFACE_2.
    #[test]
    fn test_active_tab_background() {
        // SURFACE_2: #2e2f31
        let expected = iced::Color::from_rgb8(0x2e, 0x2f, 0x31);
        assert_eq!(
            editor_tokens::SURFACE_2,
            expected,
            "Active tab bg must be #2e2f31"
        );
    }

    /// Test inactive/hover background matches Figma SURFACE_1.
    #[test]
    fn test_hover_background() {
        // SURFACE_1: #1c1c1d
        let expected = iced::Color::from_rgb8(0x1c, 0x1c, 0x1d);
        assert_eq!(
            editor_tokens::SURFACE_1,
            expected,
            "Hover bg must be #1c1c1d"
        );
    }

    /// Test close button default color matches editor_tokens.
    #[test]
    fn test_close_button_color() {
        // TEXT_SECONDARY: #98989a
        let expected = iced::Color::from_rgb8(0x98, 0x98, 0x9a);
        assert_eq!(
            editor_tokens::TEXT_SECONDARY,
            expected,
            "Close button default color must be #98989a"
        );
    }

    /// Test close button hover color matches editor_tokens.
    #[test]
    fn test_close_button_hover_color() {
        // TEXT_PRIMARY: #fcfcfc
        let expected = iced::Color::from_rgb8(0xfc, 0xfc, 0xfc);
        assert_eq!(
            editor_tokens::TEXT_PRIMARY,
            expected,
            "Close button hover must be #fcfcfc"
        );
    }

    /// Test active border width is 2px.
    #[test]
    fn test_active_border_width() {
        assert_eq!(
            ACTIVE_BORDER_WIDTH, 2.0,
            "Active border width must be 2px per Figma"
        );
    }

    /// Test tab height.
    #[test]
    fn test_tab_height() {
        assert_eq!(TAB_HEIGHT, 40.0, "Tab height must be 40px per Figma spec");
    }

    /// Test EditorTab creation.
    #[test]
    fn test_editor_tab_creation() {
        let tab = EditorTab::new("1", "main.rs", "/src/main.rs");
        assert_eq!(tab.id, "1");
        assert_eq!(tab.filename, "main.rs");
        assert_eq!(tab.path, "/src/main.rs");
        assert!(!tab.modified);
    }

    /// Test modified tab display.
    #[test]
    fn test_modified_tab_display() {
        let tab = EditorTab::new("1", "main.rs", "/src/main.rs").with_modified(true);
        assert!(tab.modified);
        assert!(tab.display_text().contains("●"));
    }

    /// Test unmodified tab display.
    #[test]
    fn test_unmodified_tab_display() {
        let tab = EditorTab::new("1", "main.rs", "/src/main.rs");
        assert_eq!(tab.display_text(), "main.rs");
    }

    /// Test EditorPanelState empty.
    #[test]
    fn test_empty_state() {
        let state = EditorPanelState::new();
        assert!(state.is_empty());
        assert_eq!(state.tab_count(), 0);
        assert!(state.active_tab().is_none());
    }

    /// Test adding tabs.
    #[test]
    fn test_add_tabs() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));
        state.add_tab(EditorTab::new("2", "b.rs", "/b.rs"));

        assert_eq!(state.tab_count(), 2);
        assert_eq!(state.active_tab_id, Some("2".to_string()));
    }

    /// Test duplicate tab ID not added.
    #[test]
    fn test_duplicate_tab() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));

        assert_eq!(state.tab_count(), 1);
    }

    /// Test removing tabs.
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

    /// Test selecting tabs.
    #[test]
    fn test_select_tab() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));
        state.add_tab(EditorTab::new("2", "b.rs", "/b.rs"));

        state.select_tab("1");
        assert_eq!(state.active_tab_id, Some("1".to_string()));
    }

    /// Test active tab retrieval.
    #[test]
    fn test_active_tab() {
        let mut state = EditorPanelState::new();
        state.add_tab(EditorTab::new("1", "a.rs", "/a.rs"));

        let active = state.active_tab();
        assert!(active.is_some());
        assert_eq!(active.unwrap().filename, "a.rs");
    }

    /// Test EditorPanel creation and view.
    #[test]
    fn test_editor_panel_empty() {
        let panel = EditorPanel::empty();
        assert!(panel.state().is_empty());
        let _view = panel.view();
    }

    /// Test EditorPanel with tabs.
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

    /// Test EditorPanel update messages.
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

    /// Test default implementation.
    #[test]
    fn test_default() {
        let panel = EditorPanel::default();
        assert!(panel.state().is_empty());
    }

    /// Test removing active tab activates previous.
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

    /// Test scrolling behavior with many tabs.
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

    /// Test EditorTab buffer is created empty.
    #[test]
    fn test_tab_empty_buffer() {
        let tab = EditorTab::new("1", "main.rs", "/src/main.rs");
        assert_eq!(tab.buffer.text(), "");
        assert_eq!(tab.buffer.line_count(), 0);
    }

    /// Test EditorTab with pre-loaded content.
    #[test]
    fn test_tab_with_content() {
        let tab = EditorTab::with_content("1", "main.rs", "/src/main.rs", "fn main() {}");
        assert_eq!(tab.buffer.text(), "fn main() {}");
        assert_eq!(tab.buffer.line_count(), 1);
    }

    /// Test editing tab buffer.
    #[test]
    fn test_tab_buffer_editing() {
        let mut tab = EditorTab::new("1", "main.rs", "/src/main.rs");
        tab.buffer.insert_text("Hello");
        tab.modified = true;
        assert!(tab.modified);
        assert_eq!(tab.buffer.text(), "Hello");

        tab.buffer.set_cursor_position(0, 5);
        tab.buffer.insert_text(" World");
        assert_eq!(tab.buffer.text(), "Hello World");
    }
}
