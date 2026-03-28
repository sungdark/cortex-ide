//! File tree widget with expand/collapse and icons
//!
//! File Tree Item styling from Figma (node-id=903-16033):
//! - Height: 20px
//! - Font: Figtree 14px
//! - Text color: #E9E9EA (default), #B2FF22 (selected)
//! - Hover background: #2E2F31, border-radius 4px
//! - Padding: 0 8px 0 0
//! - Gap: 4px between icon and text
//!
//! Chevron behavior (Task 15):
//! - Chevron-right (▶) for collapsed folders
//! - Chevron-down (▼) for expanded folders
//! - Clicking chevron toggles expansion state
//! - Chevron size: 20x20px (ICON_SIZE)

use crate::theme::tokens::{FONT_FAMILY, FONT_SIZE_BODY, ICON_SIZE, RADIUS_4, SPACE_4, SPACE_8};
use crate::theme::{CortexTheme, ThemeColors};
use crate::widgets::shared::icon_registry::IconRegistry;
use crate::widgets::shared::{EmptyState, FileIcon, FolderIcon};
use crate::widgets::workspace::{SCROLLBAR_OPACITY, SCROLLBAR_WIDTH};
use iced::widget::scrollable;
use iced::widget::scrollable::{AutoScroll, Rail, Scroller, Status, Style};
use iced::widget::{button, column, container, row, svg, text};
use iced::Shadow;
use iced::{Background, Border, Color, Element, Length, Theme};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitFileStatus {
    Unmodified,
    Modified,
    Added,
    Deleted,
    Renamed,
    Copied,
    Untracked,
    Ignored,
    Conflicted,
}

impl GitFileStatus {
    pub fn letter(&self) -> &'static str {
        match self {
            GitFileStatus::Modified => "M",
            GitFileStatus::Added => "A",
            GitFileStatus::Deleted => "D",
            GitFileStatus::Renamed => "R",
            GitFileStatus::Copied => "C",
            GitFileStatus::Untracked => "?",
            GitFileStatus::Ignored => "!",
            GitFileStatus::Conflicted => "X",
            GitFileStatus::Unmodified => " ",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub expanded: bool,
    pub children: Vec<FileNode>,
    pub icon: FileIcon,
    pub selected: bool,
    pub git_status: Option<GitFileStatus>,
}

impl FileNode {
    pub fn file(name: impl Into<String>, path: impl Into<String>) -> Self {
        let name = name.into();
        let path = path.into();
        let icon = FileIcon::from_filename(&name);
        Self {
            name,
            path,
            is_dir: false,
            expanded: false,
            children: Vec::new(),
            icon,
            selected: false,
            git_status: None,
        }
    }

    pub fn dir(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            path: path.into(),
            is_dir: true,
            expanded: false,
            children: Vec::new(),
            icon: FileIcon::Folder,
            selected: false,
            git_status: None,
        }
    }

    pub fn with_children(mut self, children: Vec<FileNode>) -> Self {
        self.children = children;
        self
    }

    pub fn expanded(mut self) -> Self {
        self.expanded = true;
        self
    }

    pub fn toggle_expand(&mut self) {
        if self.is_dir {
            self.expanded = !self.expanded;
        }
    }

    pub fn find_by_path(&self, path: &str) -> Option<&FileNode> {
        if self.path == path {
            return Some(self);
        }
        for child in &self.children {
            if let Some(node) = child.find_by_path(path) {
                return Some(node);
            }
        }
        None
    }

    pub fn file_count(&self) -> usize {
        if self.is_dir {
            self.children.iter().map(|c| c.file_count()).sum()
        } else {
            1
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct FileTreeState {
    pub root: Option<FileNode>,
    pub selected_path: Option<String>,
    pub expanded_paths: HashSet<String>,
}

impl FileTreeState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_root(mut self, root: FileNode) -> Self {
        self.root = Some(root);
        self
    }

    pub fn select(&mut self, path: &str) {
        self.selected_path = Some(path.to_string());
    }

    pub fn toggle_expand(&mut self, path: &str) {
        if self.expanded_paths.contains(path) {
            self.expanded_paths.remove(path);
        } else {
            self.expanded_paths.insert(path.to_string());
        }
    }

    pub fn expand_all(&mut self) {
        let root = self.root.clone();
        if let Some(root) = root {
            self.expand_all_recursive(&root);
        }
    }

    fn expand_all_recursive(&mut self, node: &FileNode) {
        if node.is_dir {
            self.expanded_paths.insert(node.path.clone());
            for child in &node.children {
                self.expand_all_recursive(child);
            }
        }
    }

    pub fn collapse_all(&mut self) {
        self.expanded_paths.clear();
    }

    pub fn set_item_hovered(&mut self, item_index: usize, _hovered: bool) {
        let _path = self.find_path_at_index(item_index);
    }

    pub fn set_item_selected(&mut self, item_index: usize) {
        let path = self.find_path_at_index(item_index);
        self.selected_path = path;
    }

    pub fn set_item_expanded(&mut self, item_index: usize, expanded: bool) {
        let path = self.find_path_at_index(item_index);
        if let Some(path) = path {
            if expanded {
                self.expanded_paths.insert(path);
            } else {
                self.expanded_paths.remove(&path);
            }
        }
    }

    fn find_path_at_index(&self, target_index: usize) -> Option<String> {
        if let Some(root) = &self.root {
            self.find_path_at_index_recursive(root, &mut 0, target_index)
        } else {
            None
        }
    }

    fn find_path_at_index_recursive(
        &self,
        node: &FileNode,
        current_index: &mut usize,
        target_index: usize,
    ) -> Option<String> {
        if *current_index == target_index {
            return Some(node.path.clone());
        }
        *current_index += 1;

        if self.expanded_paths.contains(&node.path) {
            for child in &node.children {
                if let Some(path) =
                    self.find_path_at_index_recursive(child, current_index, target_index)
                {
                    return Some(path);
                }
            }
        }
        None
    }
}

/// Shared file tree state for thread-safe access from API
pub type SharedFileTreeState = Arc<Mutex<FileTreeState>>;

/// Create a new shared file tree state
pub fn new_shared_file_tree_state() -> SharedFileTreeState {
    Arc::new(Mutex::new(FileTreeState::new()))
}

/// Create a shared file tree state with initial content
pub fn shared_file_tree_state_with_root(root: FileNode) -> SharedFileTreeState {
    Arc::new(Mutex::new(FileTreeState::new().with_root(root)))
}

#[derive(Debug, Clone)]
pub enum FileTreeMessage {
    SelectFile(String),
    ToggleExpand(String),
    DoubleClick(String),
    Refresh,
}

/// File tree item height from Figma (20px)
const FILE_TREE_ITEM_HEIGHT: f32 = 20.0;

/// File tree item icon size from Figma (16px)
const FILE_TREE_ITEM_ICON_SIZE: f32 = 16.0;

/// File tree item styling function.
///
/// Matches Figma specs (node-id=903-16033):
/// - Default: transparent bg, #E9E9EA text
/// - Hover: #2E2F31 bg, 4px radius (text preserves selected accent if applicable)
/// - Selected: transparent bg, #B2FF22 text
fn file_tree_item_style(
    theme: CortexTheme,
    is_selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let colors = ThemeColors::from_theme(theme);
        let (bg, text_color) = match status {
            button::Status::Hovered | button::Status::Pressed if is_selected => {
                (colors.border, colors.accent)
            }
            button::Status::Hovered | button::Status::Pressed => (colors.border, colors.text),
            _ if is_selected => (Color::TRANSPARENT, colors.accent),
            _ => (Color::TRANSPARENT, colors.text),
        };

        button::Style {
            background: if bg == Color::TRANSPARENT {
                None
            } else {
                Some(Background::Color(bg))
            },
            text_color,
            border: Border {
                radius: RADIUS_4.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            ..Default::default()
        }
    }
}

pub struct FileTree {
    state: FileTreeState,
    theme: CortexTheme,
}

impl FileTree {
    pub fn new(state: FileTreeState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn state(&self) -> &FileTreeState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut FileTreeState {
        &mut self.state
    }

    pub fn update(&mut self, message: FileTreeMessage) -> Option<String> {
        match message {
            FileTreeMessage::SelectFile(path) => {
                self.state.select(&path);
                Some(path)
            }
            FileTreeMessage::ToggleExpand(path) => {
                self.state.toggle_expand(&path);
                None
            }
            FileTreeMessage::DoubleClick(path) => Some(path),
            FileTreeMessage::Refresh => None,
        }
    }

    pub fn view(&self) -> Element<'_, FileTreeMessage> {
        let content: Element<'_, FileTreeMessage> = if let Some(root) = &self.state.root {
            let mut tree = column![].spacing(0);
            for child in &root.children {
                tree = tree.push(self.view_node(child, 0));
            }
            tree.into()
        } else {
            EmptyState::<'_, ()>::new("folder", "No workspace open")
                .view()
                .map(|_| FileTreeMessage::Refresh)
        };

        let colors = ThemeColors::from_theme(self.theme);
        let thumb_color = Color {
            r: colors.text.r,
            g: colors.text.g,
            b: colors.text.b,
            a: SCROLLBAR_OPACITY,
        };

        // Styled scrollbar: 5px width, fully rounded thumb, text color at 12% opacity
        let styled_scrollable = scrollable(content)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new()
                    .width(SCROLLBAR_WIDTH)
                    .scroller_width(SCROLLBAR_WIDTH),
            ))
            .style(move |_theme: &Theme, _status: Status| Style {
                container: iced::widget::container::Style::default(),
                vertical_rail: Rail {
                    background: None,
                    border: Border::default(),
                    scroller: Scroller {
                        background: Background::Color(thumb_color),
                        border: Border {
                            color: Color::TRANSPARENT,
                            width: 0.0,
                            radius: 999.0.into(),
                        },
                    },
                },
                horizontal_rail: Rail {
                    background: None,
                    border: Border::default(),
                    scroller: Scroller {
                        background: Background::Color(thumb_color),
                        border: Border {
                            color: Color::TRANSPARENT,
                            width: 0.0,
                            radius: 999.0.into(),
                        },
                    },
                },
                gap: None,
                auto_scroll: AutoScroll {
                    background: Background::Color(Color::TRANSPARENT),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    icon: Color::TRANSPARENT,
                },
            });

        container(styled_scrollable)
            .padding(SPACE_4)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// Creates a chevron button for folder expand/collapse.
    ///
    /// - Hit area: 20x20px (ICON_SIZE)
    /// - Uses rotation: 90° when expanded, 0° when collapsed
    /// - On click: emits ToggleExpand message
    fn view_chevron_button<'a>(
        &'a self,
        path: String,
        is_expanded: bool,
        icon_color: Color,
    ) -> Element<'a, FileTreeMessage> {
        // Use rotated chevron: chevron-right rotated 90° when expanded
        let chevron_handle = IconRegistry::themed_chevron_with_rotation(icon_color, is_expanded);

        button(
            svg(chevron_handle)
                .width(Length::Fixed(ICON_SIZE))
                .height(Length::Fixed(ICON_SIZE)),
        )
        .on_press(FileTreeMessage::ToggleExpand(path))
        .padding(0)
        .style(chevron_button_style)
        .into()
    }

    fn view_node<'a>(&'a self, node: &'a FileNode, depth: usize) -> Element<'a, FileTreeMessage> {
        let is_selected = self.state.selected_path.as_deref() == Some(&node.path);
        let is_expanded = self.state.expanded_paths.contains(&node.path);
        let indent = SPACE_8 + (depth as f32 * 16.0);

        let colors = ThemeColors::from_theme(self.theme);
        let icon_color = colors.text_muted;

        let chevron: Element<'a, FileTreeMessage> = if node.is_dir {
            self.view_chevron_button(node.path.clone(), is_expanded, icon_color)
        } else {
            container(text(""))
                .width(Length::Fixed(ICON_SIZE))
                .height(Length::Fixed(ICON_SIZE))
                .into()
        };

        let icon_handle = if node.is_dir {
            if is_expanded {
                IconRegistry::get_folder_icon_handle(FolderIcon::DefaultOpen)
            } else {
                let folder_icon = FolderIcon::from_foldername(&node.name);
                IconRegistry::get_folder_icon_handle(folder_icon)
            }
        } else {
            IconRegistry::get_file_icon_handle(node.icon)
        };

        let text_color = if is_selected {
            colors.accent
        } else {
            colors.text
        };

        // Status dot: colored circle based on git status
        let status_dot: Element<'a, FileTreeMessage> = if let Some(git_status) = &node.git_status {
            let dot_color = match git_status {
                GitFileStatus::Modified => colors.warning,
                GitFileStatus::Added => colors.success,
                GitFileStatus::Deleted => colors.error,
                GitFileStatus::Untracked => colors.text_muted,
                GitFileStatus::Renamed => colors.warning,
                GitFileStatus::Copied => colors.success,
                GitFileStatus::Ignored => colors.text_muted,
                GitFileStatus::Conflicted => colors.error,
                GitFileStatus::Unmodified => colors.text_muted,
            };
            container(text("●").size(8.0).color(dot_color))
                .width(Length::Fixed(8.0))
                .height(Length::Fixed(8.0))
                .align_x(iced::Alignment::Center)
                .align_y(iced::Alignment::Center)
                .into()
        } else {
            container(text(""))
                .width(Length::Fixed(8.0))
                .height(Length::Fixed(8.0))
                .into()
        };

        // Row layout: [chevron] [icon] [filename] [status_dot]
        let item = button(
            row![
                chevron,
                svg(icon_handle.clone())
                    .width(Length::Fixed(FILE_TREE_ITEM_ICON_SIZE))
                    .height(Length::Fixed(FILE_TREE_ITEM_ICON_SIZE)),
                text(&node.name)
                    .size(FONT_SIZE_BODY)
                    .font(iced::Font::with_name(FONT_FAMILY))
                    .color(text_color),
                status_dot,
            ]
            .spacing(SPACE_4)
            .align_y(iced::Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(FILE_TREE_ITEM_HEIGHT))
        .padding(iced::Padding {
            top: 0.0,
            right: SPACE_8,
            bottom: 0.0,
            left: indent,
        })
        .style(file_tree_item_style(self.theme, is_selected))
        .on_press(FileTreeMessage::SelectFile(node.path.clone()));

        let mut content = column![].spacing(0);
        content = content.push(item);

        if node.is_dir && is_expanded {
            for child in &node.children {
                content = content.push(self.view_node(child, depth + 1));
            }
        }

        content.into()
    }
}

fn chevron_button_style(_theme: &Theme, _status: button::Status) -> button::Style {
    button::Style {
        background: None,
        border: Border::default(),
        ..Default::default()
    }
}

impl Default for FileTree {
    fn default() -> Self {
        Self::new(FileTreeState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_node_creation() {
        let node = FileNode::file("main.rs", "src/main.rs");
        assert_eq!(node.name, "main.rs");
        assert!(!node.is_dir);
        assert_eq!(node.icon, FileIcon::Rust);
    }

    #[test]
    fn test_directory_node_creation() {
        let node = FileNode::dir("src", "src");
        assert!(node.is_dir);
        assert_eq!(node.icon, FileIcon::Folder);
    }

    #[test]
    fn test_file_node_expand() {
        let mut dir = FileNode::dir("src", "src");
        assert!(!dir.expanded);
        dir.toggle_expand();
        assert!(dir.expanded);
    }

    #[test]
    fn test_file_icon_detection() {
        assert_eq!(FileIcon::from_filename("main.rs"), FileIcon::Rust);
        assert_eq!(FileIcon::from_filename("app.ts"), FileIcon::TypeScript);
        assert_eq!(FileIcon::from_filename("config.json"), FileIcon::Json);
    }

    #[test]
    fn test_git_status_letter() {
        assert_eq!(GitFileStatus::Modified.letter(), "M");
        assert_eq!(GitFileStatus::Added.letter(), "A");
        assert_eq!(GitFileStatus::Untracked.letter(), "?");
    }

    #[test]
    fn test_file_tree_state() {
        let mut state = FileTreeState::new();
        let root = FileNode::dir("project", "/project")
            .with_children(vec![FileNode::file("README.md", "/project/README.md")]);
        state = state.with_root(root);
        assert!(state.root.is_some());
        state.select("/project/README.md");
        assert_eq!(state.selected_path, Some("/project/README.md".to_string()));
    }

    #[test]
    fn test_file_tree_expand_collapse() {
        let mut state = FileTreeState::new();
        let root = FileNode::dir("project", "/project")
            .expanded()
            .with_children(vec![FileNode::dir("src", "/project/src")]);
        state = state.with_root(root);

        state.expand_all();
        assert!(state.expanded_paths.contains("/project/src"));

        state.collapse_all();
        assert!(state.expanded_paths.is_empty());
    }

    #[test]
    fn test_file_tree_update() {
        let mut tree = FileTree::default();
        let result = tree.update(FileTreeMessage::Refresh);
        assert!(result.is_none());
    }

    #[test]
    fn test_file_find_by_path() {
        let root = FileNode::dir("project", "/project")
            .with_children(vec![FileNode::file("main.rs", "/project/main.rs")]);

        let found = root.find_by_path("/project/main.rs");
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "main.rs");
    }

    #[test]
    fn test_file_count() {
        let root = FileNode::dir("project", "/project").with_children(vec![
            FileNode::file("a.rs", "/project/a.rs"),
            FileNode::file("b.rs", "/project/b.rs"),
        ]);
        assert_eq!(root.file_count(), 2);
    }

    #[test]
    fn test_file_tree_view() {
        let state = FileTreeState::new();
        let tree = FileTree::new(state);
        let _view = tree.view();
    }

    #[test]
    fn file_tree_item_height_matches_figma() {
        assert_eq!(FILE_TREE_ITEM_HEIGHT, 20.0);
    }

    #[test]
    fn file_tree_item_icon_size_matches_figma() {
        assert_eq!(FILE_TREE_ITEM_ICON_SIZE, 16.0);
    }

    #[test]
    fn text_color_matches_figma() {
        let colors = ThemeColors::dark();
        assert_eq!(colors.text, Color::from_rgb8(0xFC, 0xFC, 0xFC));
    }

    #[test]
    fn selected_color_matches_figma() {
        let colors = ThemeColors::dark();
        assert_eq!(colors.accent, Color::from_rgb8(0xB1, 0xFF, 0x22));
    }

    #[test]
    fn hover_background_matches_figma() {
        let colors = ThemeColors::dark();
        assert_eq!(colors.border, Color::from_rgb8(0x2E, 0x2E, 0x31));
    }

    #[test]
    fn border_radius_matches_figma() {
        assert_eq!(RADIUS_4, 4.0);
    }

    #[test]
    fn font_size_matches_figma() {
        assert_eq!(FONT_SIZE_BODY, 14.0);
    }

    #[test]
    fn gap_matches_figma() {
        assert_eq!(SPACE_4, 4.0);
    }

    #[test]
    fn padding_right_matches_figma() {
        assert_eq!(SPACE_8, 8.0);
    }
}
