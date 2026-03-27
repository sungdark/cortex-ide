//! File tree widget with expand/collapse and icons

use crate::theme::tokens::{SPACE_2, SPACE_4};
use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{column, container, row, scrollable, text};
use iced::{Element, Length};
use std::collections::HashSet;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileIcon {
    Folder,
    FolderOpen,
    File,
    Rust,
    TypeScript,
    JavaScript,
    Python,
    Json,
    Markdown,
    Image,
    Config,
    Git,
}

impl FileIcon {
    pub fn from_filename(filename: &str) -> Self {
        let lower = filename.to_lowercase();
        if lower.ends_with(".rs") {
            FileIcon::Rust
        } else if lower.ends_with(".ts") || lower.ends_with(".tsx") {
            FileIcon::TypeScript
        } else if lower.ends_with(".js") || lower.ends_with(".jsx") {
            FileIcon::JavaScript
        } else if lower.ends_with(".py") {
            FileIcon::Python
        } else if lower.ends_with(".json") {
            FileIcon::Json
        } else if lower.ends_with(".md") {
            FileIcon::Markdown
        } else if lower.ends_with(".toml") || lower.ends_with(".yaml") || lower.ends_with(".yml") {
            FileIcon::Config
        } else {
            FileIcon::File
        }
    }

    pub fn glyph(&self) -> &'static str {
        match self {
            FileIcon::Folder => "📁",
            FileIcon::FolderOpen => "📂",
            FileIcon::File => "📄",
            FileIcon::Rust => "🦀",
            FileIcon::TypeScript => "🔷",
            FileIcon::JavaScript => "🟨",
            FileIcon::Python => "🐍",
            FileIcon::Json => "📋",
            FileIcon::Markdown => "📝",
            FileIcon::Image => "🖼️",
            FileIcon::Config => "⚙️",
            FileIcon::Git => "🌿",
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
}

#[derive(Debug, Clone)]
pub enum FileTreeMessage {
    SelectFile(String),
    ToggleExpand(String),
    DoubleClick(String),
    Refresh,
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
        let colors = ThemeColors::from_theme(self.theme);

        let content = if let Some(root) = &self.state.root {
            let mut tree = column![].spacing(0);
            for child in &root.children {
                let is_selected = self.state.selected_path.as_deref() == Some(&child.path);
                tree = tree.push(
                    container(
                        row![
                            text(child.icon.glyph()).size(14),
                            text(&child.name).size(13).color(if is_selected {
                                colors.accent
                            } else {
                                colors.text
                            }),
                        ]
                        .spacing(SPACE_4),
                    )
                    .padding([SPACE_2, SPACE_4]),
                );
            }
            tree
        } else {
            column![text("No workspace open").color(colors.text_muted)]
        };

        container(scrollable(content))
            .padding(SPACE_4)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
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
}
