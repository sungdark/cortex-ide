//! File Explorer Panel - Styled panel component for file navigation.
//!
//! Design reference: Figma node 1060:33330
//! Panel dimensions: 320x804px (desktop sidebar width)

use crate::theme::CortexTheme;

use super::filetree::SharedFileTreeState;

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

    /// Get a clone of the underlying file tree state
    pub fn file_tree_state(&self) -> super::filetree::FileTreeState {
        self.file_tree.lock().unwrap().clone()
    }

    /// Update the file tree state
    pub fn set_file_tree_state(&self, state: super::filetree::FileTreeState) {
        let mut tree = self.file_tree.lock().unwrap();
        *tree = state;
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
}
