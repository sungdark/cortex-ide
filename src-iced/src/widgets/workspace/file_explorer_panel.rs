//! File Explorer Panel - Styled panel component for file navigation.
//!
//! Design reference: Figma node 1060:33330
//! Panel dimensions: 320x804px (desktop sidebar width)

use std::sync::LazyLock;

use crate::theme::tokens::{FONT_SIZE_BODY, FONT_SIZE_CAPTION, INNER_ICON_SIZE, SPACE_4, SPACE_8};
use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, row, svg, text};
use iced::{Element, Length, Theme};
use iced::widget::svg::Handle;
use iced::alignment::{Horizontal, Vertical};

use super::filetree::SharedFileTreeState;
use crate::widgets::shared::{IconRegistry, IconSize, IconRadius, ButtonStyleFn, ButtonStyle};

// Re-export for message wrapping
pub use super::filetree::FileTreeMessage;

// ============================================================================
// DESIGN TOKENS - Panel Dimensions
// ============================================================================

/// Panel width from Figma (320px)
pub const PANEL_WIDTH: f32 = 320.0;

/// Panel header height from Figma (30px)
pub const PANEL_HEADER_HEIGHT: f32 = 30.0;

/// Scrollbar width for the file explorer panel
pub const SCROLLBAR_WIDTH: f32 = 5.0;

/// Scrollbar opacity for subtle visual appearance
pub const SCROLLBAR_OPACITY: f32 = 0.12;

// ============================================================================
// HEADER ACTION ICONS
// ============================================================================

/// SVG content for the new file icon.
const NEW_FILE_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M2.17 11.47V4.54c0-.55 0-.98.03-1.34.03-.36.1-.67.26-.97a2.67 2.67 0 0 1 1.1-1.1c.3-.15.6-.23.96-.26.36-.03.8-.03 1.34-.03h2.13c.47 0 .78 0 1.08.07.3.07.58.18.83.35.36.24.65.57.98.9l2.13 2.13c.33.33.66.62.9.98.17.25.28.53.35.83.07.3.07.61.07 1.08v4.23c0 .55 0 .98-.03 1.34-.03.36-.1.67-.26.97a2.67 2.67 0 0 1-1.1 1.1c-.3.15-.6.23-.96.26-.36.03-.8.03-1.34.03H4.57c-.55 0-.98 0-1.34-.03-.36-.03-.67-.1-.97-.26a2.67 2.67 0 0 1-1.1-1.1c-.15-.3-.23-.6-.26-.96-.03-.36-.03-.8-.03-1.34zm1.33-6.93v6.93c0 .57 0 .9.03 1.15.02.24.07.38.13.49.09.18.23.32.41.41.11.06.25.1.49.13.25.02.58.03 1.15.03h4.26c.57 0 .9-.01 1.15-.03.24-.03.38-.07.49-.13a.93.93 0 0 0 .41-.41c.06-.11.1-.25.13-.49.02-.25.03-.58.03-1.15V7.66h-2.4c-.22 0-.41 0-.58-.02a1.4 1.4 0 0 1-.6-.19 1.37 1.37 0 0 1-.53-.54 1.4 1.4 0 0 1-.2-.6c-.01-.16-.02-.35-.02-.57V3.67H4.87c-.57 0-.9 0-1.15.03-.24.02-.38.07-.49.13a.93.93 0 0 0-.41.41c-.06.11-.1.25-.13.49-.02.25-.03.58-.03 1.15zM8.6 3.87v2.4c0 .17 0 .27.01.34a.28.28 0 0 0 .03.09c0 .01.01.02.04.04a.2.2 0 0 0 .1.03c.06.01.16.01.33.01h2.4c-.02-.14-.04-.28-.08-.42-.06-.2-.15-.37-.3-.51l-2-2a.95.95 0 0 0-.52-.3 2.33 2.33 0 0 0-.4-.08h.4v2.3z" fill="currentColor"/></svg>"#;

/// SVG content for the new folder icon.
const NEW_FOLDER_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M1 4.5v8a1.5 1.5 0 001.5 1.5h11a1.5 1.5 0 001.5-1.5v-6a1.5 1.5 0 00-1.5-1.5H7.5l-1.5-2h-4A1.5 1.5 0 001 4.5z" fill="currentColor"/></svg>"#;

/// SVG content for the refresh icon.
const REFRESH_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M13.65 2.35A8 8 0 1 0 15.94 7H8v2h7.94A8 8 0 0 1 .59 5.59 8 8 0 0 1 13.65 2.35z" fill="currentColor" transform="rotate(90 8 8)"/><path d="M8 1l2 2-2 2V1z" fill="currentColor"/><path d="M14 8l-2 2 2 2V8z" fill="currentColor"/></svg>"#;

/// Lazy-loaded SVG handle for new file icon.
static NEW_FILE_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(NEW_FILE_ICON_SVG.as_bytes().to_vec())
});

/// Lazy-loaded SVG handle for new folder icon.
static NEW_FOLDER_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(NEW_FOLDER_ICON_SVG.as_bytes().to_vec())
});

/// Lazy-loaded SVG handle for refresh icon.
static REFRESH_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(REFRESH_ICON_SVG.as_bytes().to_vec())
});

// ============================================================================
// HEADER ACTIONS
// ============================================================================

/// Action buttons in the file explorer header.
///
/// These represent the toolbar actions available at the top of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderButton {
    /// Create a new file in the current directory
    NewFile,
    /// Create a new folder in the current directory
    NewFolder,
    /// Collapse all expanded folders in the tree
    Collapse,
    /// Expand all collapsed folders in the tree
    Expand,
    /// Refresh the file tree from disk
    Refresh,
}

/// Get the SVG handle for a header button icon.
fn header_button_icon(button: HeaderButton) -> &'static Handle {
    match button {
        HeaderButton::NewFile => &NEW_FILE_HANDLE,
        HeaderButton::NewFolder => &NEW_FOLDER_HANDLE,
        HeaderButton::Collapse => IconRegistry::get_ui_icon_handle("chevron-down")
            .expect("chevron-down icon must exist"),
        HeaderButton::Expand => IconRegistry::get_ui_icon_handle("chevron-right")
            .expect("chevron-right icon must exist"),
        HeaderButton::Refresh => &REFRESH_HANDLE,
    }
}

// ============================================================================
// PANEL MESSAGES
// ============================================================================

/// Messages for file explorer panel interactions.
///
/// This enum wraps all user interactions with the file explorer panel,
/// including header actions and tree navigation events.
#[derive(Debug, Clone)]
pub enum FileExplorerMessage {
    /// Header action button was clicked.
    ///
    /// Used for toolbar actions like creating files, collapsing, etc.
    HeaderButtonClicked(HeaderButton),

    /// File tree interaction message.
    ///
    /// Wraps the existing [`FileTreeMessage`] for tree-level events
    /// (selection, expansion, double-click).
    TreeMessage(FileTreeMessage),

    /// Collapse all expanded folders in the tree.
    CollapseAll,

    /// Expand all collapsed folders in the tree.
    ExpandAll,

    /// Refresh the file tree contents from disk.
    Refresh,

    /// Project path was selected.
    ///
    /// Emitted when a project is chosen from a project selector dropdown.
    ProjectSelected(String),
}

// ============================================================================
// TYPES
// ============================================================================

/// File Explorer Panel - wraps FileTreeState with styled header and project context.
///
/// This panel provides a complete file navigation component with:
/// - Project name display in header
/// - Project path for context
/// - Wrapped FileTreeState for tree operations
/// - Theme support for styling
#[derive(Debug, Clone)]
pub struct FileExplorerPanel {
    /// Project name displayed in the panel header
    pub project_name: String,
    /// Root path of the project
    pub project_path: String,
    /// Shared file tree state for thread-safe access
    pub file_tree: SharedFileTreeState,
    /// Current theme for styling
    pub theme: CortexTheme,
}

impl FileExplorerPanel {
    /// Create a new FileExplorerPanel with default empty state
    pub fn new() -> Self {
        Self {
            project_name: String::new(),
            project_path: String::new(),
            file_tree: super::filetree::new_shared_file_tree_state(),
            theme: CortexTheme::default(),
        }
    }

    /// Set the project name and path
    pub fn with_project(mut self, name: impl Into<String>, path: impl Into<String>) -> Self {
        self.project_name = name.into();
        self.project_path = path.into();
        self
    }

    /// Set the file tree state
    pub fn with_tree(mut self, state: super::filetree::FileTreeState) -> Self {
        self.file_tree = super::filetree::shared_file_tree_state_with_root(
            state.root.unwrap_or_else(|| super::filetree::FileNode::dir("empty", ""))
        );
        self
    }

    /// Set the theme
    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }


    /// Set the shared file tree state directly (shares Arc reference)
    pub fn with_shared_tree(mut self, state: SharedFileTreeState) -> Self {
        self.file_tree = state;
        self
    }
    /// Get a clone of the underlying file tree state
    pub fn file_tree_state(&self) -> super::filetree::FileTreeState {
        self.file_tree.lock().unwrap().clone()
    }

    /// Update the file tree state
    pub fn set_file_tree_state(&self, state: super::filetree::FileTreeState) {
        let mut tree = self.file_tree.lock().unwrap();
        *tree = state;
    }

    /// Set the project name
    pub fn set_project_name(&mut self, name: impl Into<String>) {
        self.project_name = name.into();
    }

    /// Set the project path
    pub fn set_project_path(&mut self, path: impl Into<String>) {
        self.project_path = path.into();
    }

    /// Set project name and path together
    pub fn set_project(&mut self, name: impl Into<String>, path: impl Into<String>) {
        self.project_name = name.into();
        self.project_path = path.into();
    }

    /// Render a single header icon button (24x24px, radius 8px)
    fn view_header_button(&self, btn: HeaderButton) -> Element<'_, FileExplorerMessage> {
        let icon_handle = header_button_icon(btn).clone();
        let size = IconSize::Small;
        let radius = IconRadius::Small;
        let size_px = size.pixels();

        button(
            svg(icon_handle)
                .width(Length::Fixed(INNER_ICON_SIZE))
                .height(Length::Fixed(INNER_ICON_SIZE)),
        )
        .width(Length::Fixed(size_px))
        .height(Length::Fixed(size_px))
        .padding(0)
        .on_press(FileExplorerMessage::HeaderButtonClicked(btn))
        .style(move |_theme: &Theme, status: button::Status| {
            ButtonStyleFn::appearance(ButtonStyle::Icon { size, radius }, status)
        })
        .into()
    }

    /// Render the file explorer panel header.
    ///
    /// Creates a styled header with:
    /// - Height: 30px (PANEL_HEADER_HEIGHT)
    /// - Layout: horizontal row, space_between alignment
    /// - Left: project name (prominent) + project path (muted)
    /// - Right: row of 5 action icon buttons
    fn view_header(&self) -> Element<'_, FileExplorerMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        // Left side: project name and path in a column
        let name = text(&self.project_name)
            .size(FONT_SIZE_BODY)
            .color(colors.text);

        let path = text(&self.project_path)
            .size(FONT_SIZE_CAPTION)
            .color(colors.text_muted);

        let left_side = column![name, path]
            .spacing(0)
            .align_x(Horizontal::Left);

        // Right side: icon buttons
        let buttons = [
            HeaderButton::Collapse,
            HeaderButton::Expand,
            HeaderButton::NewFile,
            HeaderButton::NewFolder,
            HeaderButton::Refresh,
        ];

        let button_elements: Vec<Element<'_, FileExplorerMessage>> = buttons
            .iter()
            .map(|&btn| self.view_header_button(btn))
            .collect();

        let right_side = row(button_elements)
            .spacing(SPACE_4)
            .align_y(Vertical::Center);

        // Header container: horizontal layout with space_between
        container(
            row![
                container(left_side)
                    .align_x(Horizontal::Left)
                    .align_y(Vertical::Center)
                    .width(Length::Fill),
                right_side,
            ]
            .spacing(SPACE_8)
            .align_y(Vertical::Center),
        )
        .height(Length::Fixed(PANEL_HEADER_HEIGHT))
        .padding(iced::Padding {
            top: 0.0,
            right: SPACE_8,
            bottom: 0.0,
            left: SPACE_8,
        })
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
    }

    /// Render the file explorer panel.
    ///
    /// Creates a styled container with:
    /// - Border: 1px #2E2F31 (BORDER_DEFAULT via theme.colors().border)
    /// - Radius: 12px (RADIUS_12 token)
    /// - Background: #1C1C1D (BG_SURFACE via theme.colors().surface)
    /// - Width: 320px (PANEL_WIDTH constant)
    /// - Padding: 12px internal
    /// - Layout: vertical column, header at top, scrollable area below
    pub fn view(&self) -> Element<'_, FileExplorerMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        // Header with project name and action buttons
        let header = self.view_header();

        // Tree placeholder - will be scrollable file tree
        let tree_placeholder = text("Files will appear here")
            .size(FONT_SIZE_CAPTION)
            .color(colors.text_muted);

        let content = column![header, tree_placeholder]
            .spacing(SPACE_8)
            .padding(SPACE_8);

        container(content)
            .width(Length::Fixed(PANEL_WIDTH))
            .height(Length::Fill)
            .style(move |_| panel_container_style(colors))
            .into()
    }
}

// ============================================================================
// PRIVATE STYLE FUNCTIONS
// ============================================================================

/// Panel container style matching Figma specs.
///
/// Design tokens:
/// - Border: 1px #2E2F31 (BORDER_DEFAULT)
/// - Radius: 12px (RADIUS_12)
/// - Background: #1C1C1D (BG_SURFACE)
fn panel_container_style(colors: ThemeColors) -> container::Style {
    use crate::theme::tokens::RADIUS_12;

    container::Style {
        background: Some(iced::Background::Color(colors.surface)),
        border: iced::Border {
            radius: RADIUS_12.into(),
            width: 1.0,
            color: colors.border,
        },
        ..Default::default()
    }
}

impl Default for FileExplorerPanel {

    fn default() -> Self {
        Self::new()
    }
}

/// UI state for the file explorer panel
#[derive(Debug, Clone, Default)]
pub struct FileExplorerPanelState {
    /// Whether the panel is currently visible
    pub visible: bool,
    /// Whether the panel is focused
    pub focused: bool,
    /// Scroll offset for the file tree
    pub scroll_offset: f32,
}

impl FileExplorerPanelState {
    /// Create a new state with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Set visibility
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Set focused state
    pub fn with_focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Toggle panel visibility
    pub fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::filetree::{FileNode, FileTreeState};

    #[test]
    fn test_file_explorer_panel_new() {
        let panel = FileExplorerPanel::new();
        assert!(panel.project_name.is_empty());
        assert!(panel.project_path.is_empty());
    }

    #[test]
    fn test_file_explorer_panel_with_project() {
        let panel = FileExplorerPanel::new()
            .with_project("my-project", "/path/to/project");
        assert_eq!(panel.project_name, "my-project");
        assert_eq!(panel.project_path, "/path/to/project");
    }

    #[test]
    fn test_file_explorer_panel_with_tree() {
        let root = FileNode::dir("root", "/root");
        let state = FileTreeState::new().with_root(root);
        let panel = FileExplorerPanel::new().with_tree(state);
        
        let tree_state = panel.file_tree_state();
        assert!(tree_state.root.is_some());
    }

    #[test]
    fn test_file_explorer_panel_default() {
        let panel = FileExplorerPanel::default();
        assert!(panel.project_name.is_empty());
    }

    #[test]
    fn test_file_explorer_panel_state_default() {
        let state = FileExplorerPanelState::default();
        assert!(!state.visible);
        assert!(!state.focused);
        assert_eq!(state.scroll_offset, 0.0);
    }

    #[test]
    fn test_file_explorer_panel_state_with_visibility() {
        let state = FileExplorerPanelState::new().with_visible(true);
        assert!(state.visible);
    }

    #[test]
    fn test_file_explorer_panel_state_toggle() {
        let mut state = FileExplorerPanelState::new();
        assert!(!state.visible);
        state.toggle_visibility();
        assert!(state.visible);
        state.toggle_visibility();
        assert!(!state.visible);
    }
    
    #[test]
    fn test_header_button_variants() {
        // Test that all HeaderButton variants exist and can be created
        let _ = HeaderButton::NewFile;
        let _ = HeaderButton::NewFolder;
        let _ = HeaderButton::Collapse;
        let _ = HeaderButton::Expand;
        let _ = HeaderButton::Refresh;
    }
    
    #[test]
    fn test_file_explorer_message_header_clicked() {
        let msg = FileExplorerMessage::HeaderButtonClicked(HeaderButton::NewFile);
        if let FileExplorerMessage::HeaderButtonClicked(btn) = msg {
            assert_eq!(btn, HeaderButton::NewFile);
        } else {
            panic!("Expected HeaderButtonClicked variant");
        }
    }
    
    #[test]
    fn test_file_explorer_message_tree_message() {
        let tree_msg = FileTreeMessage::SelectFile("test.rs".to_string());
        let msg = FileExplorerMessage::TreeMessage(tree_msg);
        if let FileExplorerMessage::TreeMessage(inner) = msg {
            if let FileTreeMessage::SelectFile(path) = inner {
                assert_eq!(path, "test.rs");
            } else {
                panic!("Expected SelectFile variant");
            }
        } else {
            panic!("Expected TreeMessage variant");
        }
    }
    
    #[test]
    fn test_file_explorer_message_other_variants() {
        // Test other message variants
        let _ = FileExplorerMessage::CollapseAll;
        let _ = FileExplorerMessage::ExpandAll;
        let _ = FileExplorerMessage::Refresh;
        let _ = FileExplorerMessage::ProjectSelected("/path/to/project".to_string());
    }

    #[test]
    fn test_header_button_icon_returns_handles() {
        // Test that all header button icons return valid handles
        let _ = header_button_icon(HeaderButton::NewFile);
        let _ = header_button_icon(HeaderButton::NewFolder);
        let _ = header_button_icon(HeaderButton::Collapse);
        let _ = header_button_icon(HeaderButton::Expand);
        let _ = header_button_icon(HeaderButton::Refresh);
    }

    #[test]
    fn test_view_header_with_project() {
        let panel = FileExplorerPanel::new()
            .with_project("test-project", "/test/path");
        // Should not panic when rendering
        let _ = panel.view_header();
    }

    #[test]
    fn test_view_header_button() {
        let panel = FileExplorerPanel::new();
        // Should not panic when rendering each button
        let _ = panel.view_header_button(HeaderButton::NewFile);
        let _ = panel.view_header_button(HeaderButton::NewFolder);
        let _ = panel.view_header_button(HeaderButton::Collapse);
        let _ = panel.view_header_button(HeaderButton::Expand);
        let _ = panel.view_header_button(HeaderButton::Refresh);
    }
}
