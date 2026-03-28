//! Tab bar widget matching Figma Node 1115:21897 specs.
//!
//! Figma specs:
//! - Height: 40px
//! - Background: #1C1C1D (BG_SURFACE)
//! - Tab items: file icon + filename + close button
//! - Active tab bg: #252628 (BG_ELEVATED)
//! - Inactive tab bg: transparent
//! - Tab height: 32px, padding 8px, radius 8px
//! - Font: Figtree, 14px, weight 500
//! - Active text: #E9E9EA (TEXT_INPUT)
//! - Inactive text: #8C8D8F (TEXT_SECONDARY)
//! - Right section: "Edit in AI" button + more menu icon
//! - Divider: 1px, #2E2F31 (BORDER_DEFAULT)

use crate::theme::tokens::{self, parse_color, RADIUS_8, SPACE_4, SPACE_8};
use iced::widget::{button, container, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

// ============================================================================
// CONSTANTS FROM FIGMA SPECS
// ============================================================================

/// Tab bar height in pixels (40px from Figma).
pub const TAB_BAR_HEIGHT: f32 = 40.0;

/// Tab item height in pixels (32px from Figma).
pub const TAB_ITEM_HEIGHT: f32 = 32.0;

/// Tab item padding in pixels (8px from Figma).
pub const TAB_PADDING: f32 = 8.0;

/// Tab gap in pixels (4px from Figma).
pub const TAB_GAP: f32 = 4.0;

/// Close button size in pixels (16px from Figma).
pub const CLOSE_BUTTON_SIZE: f32 = 16.0;

/// Icon container size (16px from Figma).
pub const ICON_SIZE: f32 = 16.0;

/// Font size for tab text (14px from Figma).
pub const TAB_FONT_SIZE: f32 = 14.0;

/// Divider width between tab groups (1px from Figma).
pub const DIVIDER_WIDTH: f32 = 1.0;

/// Divider height (20px from Figma).
pub const DIVIDER_HEIGHT: f32 = 20.0;

/// "Edit in AI" button width (86px from Figma).
pub const EDIT_BUTTON_WIDTH: f32 = 86.0;

/// More icon button size (20px from Figma).
pub const MORE_BUTTON_SIZE: f32 = 20.0;

/// Add tab button size (20px from Figma).
pub const ADD_TAB_BUTTON_SIZE: f32 = 20.0;

// ============================================================================
// COLOR CONSTANTS FROM FIGMA SPECS
// ============================================================================

/// Active tab background color (#252628).
fn active_tab_bg() -> Color {
    Color::from_rgb8(0x25, 0x26, 0x28)
}

/// Tab bar background color (#1C1C1D).
fn tab_bar_bg() -> Color {
    parse_color(tokens::BG_SURFACE)
}

/// Active text color (#E9E9EA).
fn active_text_color() -> Color {
    parse_color(tokens::TEXT_INPUT)
}

/// Inactive text color (#8C8D8F).
fn inactive_text_color() -> Color {
    parse_color(tokens::TEXT_SECONDARY)
}

/// Divider color (#2E2F31).
fn divider_color() -> Color {
    parse_color(tokens::BORDER_DEFAULT)
}

// ============================================================================
// FILE ICON ENUM
// ============================================================================

/// File icon types for different file extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FileIcon {
    /// React/TypeScript (.tsx, .jsx)
    React,
    /// Rust (.rs)
    Rust,
    /// TOML (.toml)
    Toml,
    /// JSON (.json)
    Json,
    /// Markdown (.md)
    Markdown,
    /// Python (.py)
    Python,
    /// JavaScript (.js, .ts)
    JavaScript,
    /// Default/unknown file type
    #[default]
    Default,
    /// AI/chat tab (claude icon)
    Claude,
}

impl FileIcon {
    /// Returns the icon character/emoji for display.
    pub fn display(&self) -> &'static str {
        match self {
            FileIcon::React => "⚛",       // React atom symbol
            FileIcon::Rust => "🦀",       // Rust crab
            FileIcon::Toml => "📄",       // Document icon
            FileIcon::Json => "{ }",      // JSON braces
            FileIcon::Markdown => "📝",   // Memo
            FileIcon::Python => "🐍",     // Python snake
            FileIcon::JavaScript => "JS", // JS text
            FileIcon::Claude => "✨",     // Sparkles for AI
            FileIcon::Default => "📄",    // Default document
        }
    }

    /// Infers the file icon from a filename extension.
    pub fn from_filename(filename: &str) -> Self {
        let lower = filename.to_lowercase();
        if lower.ends_with(".tsx") || lower.ends_with(".jsx") {
            FileIcon::React
        } else if lower.ends_with(".rs") {
            FileIcon::Rust
        } else if lower.ends_with(".toml") {
            FileIcon::Toml
        } else if lower.ends_with(".json") {
            FileIcon::Json
        } else if lower.ends_with(".md") || lower.ends_with(".markdown") {
            FileIcon::Markdown
        } else if lower.ends_with(".py") {
            FileIcon::Python
        } else if lower.ends_with(".ts") || lower.ends_with(".js") {
            FileIcon::JavaScript
        } else if lower.contains("chat") || lower.contains("claude") {
            FileIcon::Claude
        } else {
            FileIcon::Default
        }
    }
}

// ============================================================================
// TAB ITEM
// ============================================================================

/// A single tab item in the tab bar.
#[derive(Debug, Clone)]
pub struct TabItem {
    /// Unique identifier for the tab.
    pub id: String,
    /// Display filename (e.g., "main.rs").
    pub file_name: String,
    /// Whether the file has unsaved modifications.
    pub is_modified: bool,
    /// The file icon type.
    pub icon_type: FileIcon,
    /// Optional group identifier for divider placement.
    pub group_id: Option<String>,
}

impl TabItem {
    /// Creates a new tab item with an auto-detected icon.
    pub fn new(id: impl Into<String>, file_name: impl Into<String>) -> Self {
        let file_name = file_name.into();
        let icon_type = FileIcon::from_filename(&file_name);
        Self {
            id: id.into(),
            file_name,
            is_modified: false,
            icon_type,
            group_id: None,
        }
    }

    /// Creates a new tab item with a specific icon type.
    pub fn with_icon(
        id: impl Into<String>,
        file_name: impl Into<String>,
        icon_type: FileIcon,
    ) -> Self {
        Self {
            id: id.into(),
            file_name: file_name.into(),
            is_modified: false,
            icon_type,
            group_id: None,
        }
    }

    /// Sets the modified state.
    pub fn modified(mut self, is_modified: bool) -> Self {
        self.is_modified = is_modified;
        self
    }

    /// Sets the group ID for divider placement.
    pub fn with_group(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = Some(group_id.into());
        self
    }

    /// Returns the display text for the tab (includes modified indicator).
    pub fn display_text(&self) -> String {
        if self.is_modified {
            format!("{} ●", self.file_name)
        } else {
            self.file_name.clone()
        }
    }
}

// ============================================================================
// MESSAGES
// ============================================================================

/// Messages for the tab bar widget.
#[derive(Debug, Clone)]
pub enum TabBarMessage {
    /// Select a tab by ID.
    SelectTab(String),
    /// Close a tab by ID.
    CloseTab(String),
    /// Mouse entered a tab (for hover state).
    TabHovered(Option<String>),
    /// Add tab button clicked.
    AddTab,
    /// Edit in AI button clicked.
    EditInAI,
    /// More menu button clicked.
    MoreMenu,
}

// ============================================================================
// TAB BAR STATE
// ============================================================================

/// State for the tab bar widget.
#[derive(Debug, Clone, Default)]
pub struct TabBarState {
    /// All tabs in the bar.
    pub tabs: Vec<TabItem>,
    /// Currently active tab index.
    pub active_index: Option<usize>,
    /// Currently hovered tab index.
    pub hovered_index: Option<usize>,
    /// Whether the tab bar itself is hovered (for add button visibility).
    pub is_bar_hovered: bool,
}

impl TabBarState {
    /// Creates new empty state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a tab, making it active.
    pub fn add_tab(&mut self, tab: TabItem) {
        let id = tab.id.clone();
        if !self.tabs.iter().any(|t| t.id == id) {
            self.tabs.push(tab);
            self.active_index = Some(self.tabs.len() - 1);
        }
    }

    /// Removes a tab by ID.
    pub fn remove_tab(&mut self, id: &str) -> Option<TabItem> {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            let removed = self.tabs.remove(pos);
            if self.active_index == Some(pos) {
                // Activate previous tab or the one at same position
                self.active_index = if self.tabs.is_empty() {
                    None
                } else {
                    Some(pos.saturating_sub(1).min(self.tabs.len() - 1))
                };
            } else if let Some(active) = self.active_index {
                if active > pos {
                    self.active_index = Some(active - 1);
                }
            }
            Some(removed)
        } else {
            None
        }
    }

    /// Selects a tab by ID.
    pub fn select_tab(&mut self, id: &str) {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            self.active_index = Some(pos);
        }
    }

    /// Returns the active tab.
    pub fn active_tab(&self) -> Option<&TabItem> {
        self.active_index.and_then(|i| self.tabs.get(i))
    }

    /// Returns true if there are no tabs.
    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    /// Returns the number of tabs.
    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    /// Sets the hovered tab by ID.
    pub fn set_hovered(&mut self, id: Option<&str>) {
        self.hovered_index = id.and_then(|id| self.tabs.iter().position(|t| t.id == id));
    }
}

// ============================================================================
// TAB BAR WIDGET
// ============================================================================

/// Tab bar widget matching Figma Node 1115:21897.
pub struct TabBar {
    state: TabBarState,
}

impl TabBar {
    /// Creates a new tab bar with the given state.
    pub fn new(state: TabBarState) -> Self {
        Self { state }
    }

    /// Creates an empty tab bar.
    pub fn empty() -> Self {
        Self::new(TabBarState::new())
    }

    /// Returns a reference to the state.
    pub fn state(&self) -> &TabBarState {
        &self.state
    }

    /// Returns a mutable reference to the state.
    pub fn state_mut(&mut self) -> &mut TabBarState {
        &mut self.state
    }

    /// Updates the state with a message.
    pub fn update(&mut self, message: TabBarMessage) {
        match message {
            TabBarMessage::SelectTab(id) => {
                self.state.select_tab(&id);
            }
            TabBarMessage::CloseTab(id) => {
                self.state.remove_tab(&id);
            }
            TabBarMessage::TabHovered(id) => {
                self.state.set_hovered(id.as_deref());
            }
            TabBarMessage::AddTab | TabBarMessage::EditInAI | TabBarMessage::MoreMenu => {
                // These are handled by the parent component
            }
        }
    }

    /// Renders the tab bar view.
    pub fn view(&self) -> Element<'_, TabBarMessage> {
        let left_section = self.view_tabs_section();
        let right_section = self.view_right_section();

        let content = row![
            left_section,
            Space::new().width(Length::Fill),
            right_section
        ]
        .spacing(TAB_GAP)
        .align_y(Alignment::Center);

        container(content)
            .height(Length::Fixed(TAB_BAR_HEIGHT))
            .width(Length::Fill)
            .padding(iced::Padding::new(SPACE_4).left(SPACE_8).right(SPACE_8))
            .style(Self::tab_bar_style)
            .into()
    }

    /// Renders the tabs section (left side).
    fn view_tabs_section(&self) -> Element<'_, TabBarMessage> {
        let mut tabs_row = row![].spacing(TAB_GAP).align_y(Alignment::Center);

        let mut last_group: Option<String> = None;

        for (index, tab) in self.state.tabs.iter().enumerate() {
            // Add divider if group changes
            if let (Some(current_group), Some(prev_group)) = (&tab.group_id, &last_group) {
                if current_group != prev_group {
                    tabs_row = tabs_row.push(self.view_divider());
                }
            }
            last_group = tab.group_id.clone();

            let is_active = self.state.active_index == Some(index);
            let is_hovered = self.state.hovered_index == Some(index);

            tabs_row = tabs_row.push(self.view_tab(tab, is_active, is_hovered));
        }

        // Add the "+" button when bar is hovered and has tabs
        if self.state.is_bar_hovered && !self.state.tabs.is_empty() {
            tabs_row = tabs_row.push(self.view_add_button());
        }

        tabs_row.into()
    }

    /// Renders a single tab.
    fn view_tab<'a>(
        &'a self,
        tab: &'a TabItem,
        is_active: bool,
        is_hovered: bool,
    ) -> Element<'a, TabBarMessage> {
        let bg_color = if is_active {
            active_tab_bg()
        } else if is_hovered {
            tab_bar_bg()
        } else {
            Color::TRANSPARENT
        };

        let text_color = if is_active {
            active_text_color()
        } else {
            inactive_text_color()
        };

        // Icon
        let icon = text(tab.icon_type.display()).size(12.0).color(text_color);

        // Filename
        let filename = text(&tab.file_name).size(TAB_FONT_SIZE).color(text_color);

        // Close button (visible for active, hovered, or modified)
        let close_visible = is_active || is_hovered || tab.is_modified;
        let tab_id = tab.id.clone();
        let close_button = if close_visible {
            let close_text = if tab.is_modified { "●" } else { "×" };
            let btn_text_color = text_color;
            let close_tab_id = tab_id.clone();
            Some(
                button(text(close_text).size(10).color(btn_text_color))
                    .on_press(TabBarMessage::CloseTab(close_tab_id))
                    .padding([2, 4])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(Color::TRANSPARENT)),
                        border: Border::default(),
                        text_color: btn_text_color,
                        ..Default::default()
                    }),
            )
        } else {
            None
        };

        let mut content = row![].spacing(SPACE_4).align_y(Alignment::Center);
        content = content.push(icon);
        content = content.push(filename);
        if let Some(btn) = close_button {
            content = content.push(btn);
        }

        let btn_text_color = text_color;
        button(content)
            .on_press(TabBarMessage::SelectTab(tab_id))
            .padding([TAB_PADDING as u16 / 2, TAB_PADDING as u16])
            .height(Length::Fixed(TAB_ITEM_HEIGHT))
            .style(move |_, _| button::Style {
                background: Some(Background::Color(bg_color)),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                text_color: btn_text_color,
                ..Default::default()
            })
            .into()
    }

    /// Renders a divider between tab groups.
    fn view_divider(&self) -> Element<'_, TabBarMessage> {
        container(
            Space::new()
                .width(Length::Fixed(DIVIDER_WIDTH))
                .height(Length::Fixed(DIVIDER_HEIGHT)),
        )
        .style(|_| container::Style {
            background: Some(Background::Color(divider_color())),
            ..Default::default()
        })
        .into()
    }

    /// Renders the add tab button.
    fn view_add_button(&self) -> Element<'_, TabBarMessage> {
        button(text("+").size(16).color(inactive_text_color()))
            .on_press(TabBarMessage::AddTab)
            .padding([2, 6])
            .style(|_, _| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: 4.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                text_color: inactive_text_color(),
                ..Default::default()
            })
            .into()
    }

    /// Renders the right section with "Edit in AI" button and more menu.
    fn view_right_section(&self) -> Element<'_, TabBarMessage> {
        // "Edit in AI" button with gradient
        let edit_button = button(
            row![
                text("✨").size(12).color(Color::WHITE),
                text("Edit in AI").size(12).color(Color::WHITE),
            ]
            .spacing(2)
            .align_y(Alignment::Center),
        )
        .on_press(TabBarMessage::EditInAI)
        .padding(2)
        .height(Length::Fixed(20.0))
        .style(|_, _| button::Style {
            // Gradient approximation with a purple-ish color
            background: Some(Background::Color(Color::from_rgb8(0x95, 0x51, 0xB0))),
            border: Border {
                radius: 999.0.into(), // Pill shape
                width: 2.0,
                color: Color::from_rgb8(0x14, 0x14, 0x15), // Border shadow
            },
            text_color: Color::WHITE,
            ..Default::default()
        });

        // More menu button
        let more_button = button(text("⋮").size(14).color(inactive_text_color()))
            .on_press(TabBarMessage::MoreMenu)
            .padding(iced::Padding::new(2.0).left(8.0).right(10.0))
            .width(Length::Fixed(MORE_BUTTON_SIZE))
            .height(Length::Fixed(MORE_BUTTON_SIZE))
            .style(|_, _| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: 4.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                text_color: inactive_text_color(),
                ..Default::default()
            });

        row![edit_button, more_button]
            .spacing(SPACE_4)
            .align_y(Alignment::Center)
            .into()
    }

    /// Tab bar background style.
    fn tab_bar_style(_: &Theme) -> container::Style {
        container::Style {
            background: Some(Background::Color(tab_bar_bg())),
            ..Default::default()
        }
    }
}

impl Default for TabBar {
    fn default() -> Self {
        Self::empty()
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// Test tab bar height matches Figma.
    #[test]
    fn test_tab_bar_height() {
        assert_eq!(
            TAB_BAR_HEIGHT, 40.0,
            "Tab bar height must be 40px per Figma"
        );
    }

    /// Test tab item height matches Figma.
    #[test]
    fn test_tab_item_height() {
        assert_eq!(
            TAB_ITEM_HEIGHT, 32.0,
            "Tab item height must be 32px per Figma"
        );
    }

    /// Test active tab background color matches Figma.
    #[test]
    fn test_active_tab_bg_color() {
        let color = active_tab_bg();
        assert_eq!(
            color,
            Color::from_rgb8(0x25, 0x26, 0x28),
            "Active tab bg must be #252628"
        );
    }

    /// Test active text color matches Figma.
    #[test]
    fn test_active_text_color() {
        let color = active_text_color();
        assert_eq!(
            color,
            Color::from_rgb8(0xE9, 0xE9, 0xEA),
            "Active text must be #E9E9EA"
        );
    }

    /// Test inactive text color matches Figma.
    #[test]
    fn test_inactive_text_color() {
        let color = inactive_text_color();
        assert_eq!(
            color,
            Color::from_rgb8(0x8C, 0x8D, 0x8F),
            "Inactive text must be #8C8D8F"
        );
    }

    /// Test divider color matches Figma.
    #[test]
    fn test_divider_color() {
        let color = divider_color();
        assert_eq!(
            color,
            Color::from_rgb8(0x2E, 0x2F, 0x31),
            "Divider must be #2E2F31"
        );
    }

    /// Test FileIcon inference from filename.
    #[test]
    fn test_file_icon_rust() {
        assert_eq!(FileIcon::from_filename("main.rs"), FileIcon::Rust);
    }

    #[test]
    fn test_file_icon_react() {
        assert_eq!(FileIcon::from_filename("App.tsx"), FileIcon::React);
        assert_eq!(FileIcon::from_filename("Component.jsx"), FileIcon::React);
    }

    #[test]
    fn test_file_icon_toml() {
        assert_eq!(FileIcon::from_filename("Cargo.toml"), FileIcon::Toml);
    }

    #[test]
    fn test_file_icon_json() {
        assert_eq!(FileIcon::from_filename("package.json"), FileIcon::Json);
    }

    #[test]
    fn test_file_icon_python() {
        assert_eq!(FileIcon::from_filename("script.py"), FileIcon::Python);
    }

    #[test]
    fn test_file_icon_javascript() {
        assert_eq!(FileIcon::from_filename("index.js"), FileIcon::JavaScript);
        assert_eq!(FileIcon::from_filename("utils.ts"), FileIcon::JavaScript);
    }

    #[test]
    fn test_file_icon_default() {
        assert_eq!(FileIcon::from_filename("README"), FileIcon::Default);
        assert_eq!(FileIcon::from_filename("unknown.xyz"), FileIcon::Default);
    }

    /// Test TabItem creation.
    #[test]
    fn test_tab_item_creation() {
        let tab = TabItem::new("1", "main.rs");
        assert_eq!(tab.id, "1");
        assert_eq!(tab.file_name, "main.rs");
        assert_eq!(tab.icon_type, FileIcon::Rust);
        assert!(!tab.is_modified);
    }

    /// Test TabItem with custom icon.
    #[test]
    fn test_tab_item_with_icon() {
        let tab = TabItem::with_icon("2", "config", FileIcon::Toml);
        assert_eq!(tab.icon_type, FileIcon::Toml);
    }

    /// Test TabItem modified state.
    #[test]
    fn test_tab_item_modified() {
        let tab = TabItem::new("1", "main.rs").modified(true);
        assert!(tab.is_modified);
        assert!(tab.display_text().contains("●"));
    }

    /// Test TabItem display text.
    #[test]
    fn test_tab_item_display_text() {
        let unmodified = TabItem::new("1", "main.rs");
        assert_eq!(unmodified.display_text(), "main.rs");

        let modified = TabItem::new("1", "main.rs").modified(true);
        assert_eq!(modified.display_text(), "main.rs ●");
    }

    /// Test TabBarState empty.
    #[test]
    fn test_tab_bar_state_empty() {
        let state = TabBarState::new();
        assert!(state.is_empty());
        assert_eq!(state.tab_count(), 0);
        assert!(state.active_tab().is_none());
    }

    /// Test adding tabs.
    #[test]
    fn test_tab_bar_state_add_tabs() {
        let mut state = TabBarState::new();
        state.add_tab(TabItem::new("1", "main.rs"));
        state.add_tab(TabItem::new("2", "lib.rs"));

        assert_eq!(state.tab_count(), 2);
        assert_eq!(state.active_index, Some(1));
    }

    /// Test duplicate tab ID prevention.
    #[test]
    fn test_tab_bar_state_duplicate() {
        let mut state = TabBarState::new();
        state.add_tab(TabItem::new("1", "main.rs"));
        state.add_tab(TabItem::new("1", "main.rs"));

        assert_eq!(state.tab_count(), 1);
    }

    /// Test removing tabs.
    #[test]
    fn test_tab_bar_state_remove_tab() {
        let mut state = TabBarState::new();
        state.add_tab(TabItem::new("1", "main.rs"));
        state.add_tab(TabItem::new("2", "lib.rs"));

        let removed = state.remove_tab("1");
        assert!(removed.is_some());
        assert_eq!(state.tab_count(), 1);
        assert_eq!(state.active_index, Some(0));
    }

    /// Test selecting tabs.
    #[test]
    fn test_tab_bar_state_select_tab() {
        let mut state = TabBarState::new();
        state.add_tab(TabItem::new("1", "main.rs"));
        state.add_tab(TabItem::new("2", "lib.rs"));

        state.select_tab("1");
        assert_eq!(state.active_index, Some(0));

        state.select_tab("2");
        assert_eq!(state.active_index, Some(1));
    }

    /// Test active tab retrieval.
    #[test]
    fn test_tab_bar_state_active_tab() {
        let mut state = TabBarState::new();
        state.add_tab(TabItem::new("1", "main.rs"));
        state.add_tab(TabItem::new("2", "lib.rs"));

        state.select_tab("1");
        let active = state.active_tab();
        assert!(active.is_some());
        assert_eq!(active.unwrap().file_name, "main.rs");
    }

    /// Test TabBar widget creation.
    #[test]
    fn test_tab_bar_creation() {
        let bar = TabBar::empty();
        assert!(bar.state().is_empty());
    }

    /// Test TabBar widget with tabs.
    #[test]
    fn test_tab_bar_with_tabs() {
        let mut state = TabBarState::new();
        state.add_tab(TabItem::new("1", "SurveyQuestion.tsx"));
        state.add_tab(TabItem::new("2", "Cargo.toml"));
        state.add_tab(TabItem::new("3", "Build.rs"));

        let bar = TabBar::new(state);
        assert_eq!(bar.state().tab_count(), 3);

        // Verify icons are inferred correctly
        assert_eq!(bar.state().tabs[0].icon_type, FileIcon::React);
        assert_eq!(bar.state().tabs[1].icon_type, FileIcon::Toml);
        assert_eq!(bar.state().tabs[2].icon_type, FileIcon::Rust);
    }

    /// Test TabBar view rendering.
    #[test]
    fn test_tab_bar_view_empty() {
        let bar = TabBar::empty();
        let _view = bar.view();
    }

    #[test]
    fn test_tab_bar_view_with_tabs() {
        let mut state = TabBarState::new();
        state.add_tab(TabItem::new("1", "main.rs"));
        state.add_tab(TabItem::new("2", "lib.rs"));
        let bar = TabBar::new(state);
        let _view = bar.view();
    }

    /// Test TabBar update messages.
    #[test]
    fn test_tab_bar_update() {
        let mut bar = TabBar::empty();
        bar.state_mut().add_tab(TabItem::new("1", "a.rs"));
        bar.state_mut().add_tab(TabItem::new("2", "b.rs"));

        bar.update(TabBarMessage::SelectTab("1".to_string()));
        assert_eq!(bar.state().active_index, Some(0));

        bar.update(TabBarMessage::CloseTab("1".to_string()));
        assert_eq!(bar.state().tab_count(), 1);

        bar.update(TabBarMessage::TabHovered(Some("2".to_string())));
        assert_eq!(bar.state().hovered_index, Some(0));
    }

    /// Test TabBar default.
    #[test]
    fn test_tab_bar_default() {
        let bar = TabBar::default();
        assert!(bar.state().is_empty());
    }

    /// Test removing active tab activates previous.
    #[test]
    fn test_remove_active_tab() {
        let mut state = TabBarState::new();
        state.add_tab(TabItem::new("1", "a.rs"));
        state.add_tab(TabItem::new("2", "b.rs"));
        state.add_tab(TabItem::new("3", "c.rs"));

        state.select_tab("3");
        assert_eq!(state.active_index, Some(2));

        state.remove_tab("3");
        assert_eq!(state.active_index, Some(1));
    }

    /// Test tab with group ID.
    #[test]
    fn test_tab_item_with_group() {
        let tab = TabItem::new("1", "main.rs").with_group("editor");
        assert_eq!(tab.group_id, Some("editor".to_string()));
    }

    /// Test edit button width matches Figma.
    #[test]
    fn test_edit_button_width() {
        assert_eq!(
            EDIT_BUTTON_WIDTH, 86.0,
            "Edit button width must be 86px per Figma"
        );
    }

    /// Test more button size matches Figma.
    #[test]
    fn test_more_button_size() {
        assert_eq!(
            MORE_BUTTON_SIZE, 20.0,
            "More button size must be 20px per Figma"
        );
    }

    /// Test divider dimensions match Figma.
    #[test]
    fn test_divider_dimensions() {
        assert_eq!(DIVIDER_WIDTH, 1.0, "Divider width must be 1px");
        assert_eq!(DIVIDER_HEIGHT, 20.0, "Divider height must be 20px");
    }
}
