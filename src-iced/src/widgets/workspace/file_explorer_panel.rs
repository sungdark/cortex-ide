//! File Explorer Panel - Styled panel component for file navigation.
//!
//! Design reference: Figma node 1060:33330
//! Panel dimensions: 320x804px (desktop sidebar width)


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
        HeaderButton::NewFile | HeaderButton::NewFolder => IconRegistry::get_header_icon_handle("plus")
            .expect("plus icon must exist"),
        HeaderButton::Collapse => IconRegistry::get_ui_icon_handle("chevron-down")
            .expect("chevron-down icon must exist"),
        HeaderButton::Expand => IconRegistry::get_ui_icon_handle("chevron-right")
            .expect("chevron-right icon must exist"),
        HeaderButton::Refresh => IconRegistry::get_header_icon_handle("refresh")
            .expect("refresh icon must exist"),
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
        let header = self.view_header();

        // Get file tree data - clone everything needed
        let children: Vec<_> = {
            let tree_state = self.file_tree.lock().unwrap();
            match &tree_state.root {
                Some(root) => root.children.iter().map(|c| (c.name.clone(), c.is_dir)).collect(),
                None => vec![]
            }
        };
        
        let tree_content: Element<'_, FileExplorerMessage> = if !children.is_empty() {
            let mut col = column![].spacing(2);
            for (name, is_dir) in children {
                let icon_handle = if is_dir {
                    IconRegistry::get_folder_icon_handle(crate::widgets::shared::FolderIcon::from_foldername(&name)).clone()
                } else {
                    IconRegistry::get_file_icon_handle(crate::widgets::shared::FileIcon::from_filename(&name)).clone()
                };
                
                let text_color = colors.text;
                col = col.push(
                    row![
                        svg(icon_handle).width(Length::Fixed(16.0)).height(Length::Fixed(16.0)),
                        text(name).color(text_color),
                    ]
                    .spacing(4)
                    .align_y(iced::Alignment::Center)
                );
            }
            col.into()
        } else {
            text("Open a folder to see files")
                .size(FONT_SIZE_CAPTION)
                .color(colors.text_muted)
                .into()
        };

        container(column![header, tree_content].spacing(SPACE_8).padding(SPACE_8))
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
