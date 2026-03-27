use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileNodeType {
    File,
    Directory,
    Symlink,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTreeNode {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub node_type: FileNodeType,
    pub children: Vec<FileTreeNode>,
    pub is_expanded: bool,
    pub is_selected: bool,
    pub git_status: Option<String>,
}

impl FileTreeNode {
    pub fn new_file(id: String, name: String, path: PathBuf) -> Self {
        Self {
            id,
            name,
            path,
            node_type: FileNodeType::File,
            children: Vec::new(),
            is_expanded: false,
            is_selected: false,
            git_status: None,
        }
    }

    pub fn new_directory(id: String, name: String, path: PathBuf) -> Self {
        Self {
            id,
            name,
            path,
            node_type: FileNodeType::Directory,
            children: Vec::new(),
            is_expanded: false,
            is_selected: false,
            git_status: None,
        }
    }

    pub fn with_git_status(mut self, status: String) -> Self {
        self.git_status = Some(status);
        self
    }

    pub fn is_directory(&self) -> bool {
        self.node_type == FileNodeType::Directory
    }

    pub fn toggle_expanded(&mut self) {
        if self.is_directory() {
            self.is_expanded = !self.is_expanded;
        }
    }

    pub fn expand_all(&mut self) {
        if self.is_directory() {
            self.is_expanded = true;
            for child in &mut self.children {
                child.expand_all();
            }
        }
    }

    pub fn collapse_all(&mut self) {
        if self.is_directory() {
            self.is_expanded = false;
            for child in &mut self.children {
                child.collapse_all();
            }
        }
    }

    pub fn find_by_path(&self, path: &PathBuf) -> Option<&FileTreeNode> {
        if &self.path == path {
            return Some(self);
        }
        for child in &self.children {
            if let Some(node) = child.find_by_path(path) {
                return Some(node);
            }
        }
        None
    }

    pub fn find_mut_by_path(&mut self, path: &PathBuf) -> Option<&mut FileTreeNode> {
        if &self.path == path {
            return Some(self);
        }
        for child in &mut self.children {
            if let Some(node) = child.find_mut_by_path(path) {
                return Some(node);
            }
        }
        None
    }
}

impl Default for FileTreeNode {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            path: PathBuf::new(),
            node_type: FileNodeType::File,
            children: Vec::new(),
            is_expanded: false,
            is_selected: false,
            git_status: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTreeState {
    pub roots: Vec<FileTreeNode>,
    pub selected_paths: HashSet<PathBuf>,
    pub expanded_paths: HashSet<PathBuf>,
    pub filter: Option<String>,
}

impl FileTreeState {
    pub fn new() -> Self {
        Self {
            roots: Vec::new(),
            selected_paths: HashSet::new(),
            expanded_paths: HashSet::new(),
            filter: None,
        }
    }

    pub fn with_roots(mut self, roots: Vec<FileTreeNode>) -> Self {
        self.roots = roots;
        self
    }

    pub fn select(&mut self, path: &PathBuf) {
        self.selected_paths.clear();
        self.selected_paths.insert(path.clone());
        self.update_node_selection(path, true);
    }

    pub fn select_multiple(&mut self, paths: &[PathBuf]) {
        for path in paths {
            self.selected_paths.insert(path.clone());
            self.update_node_selection(path, true);
        }
    }

    pub fn deselect(&mut self, path: &PathBuf) {
        self.selected_paths.remove(path);
        self.update_node_selection(path, false);
    }

    pub fn toggle_selection(&mut self, path: &PathBuf) {
        if self.selected_paths.contains(path) {
            self.deselect(path);
        } else {
            self.select(path);
        }
    }

    fn update_node_selection(&mut self, path: &PathBuf, selected: bool) {
        for root in &mut self.roots {
            if let Some(node) = root.find_mut_by_path(path) {
                node.is_selected = selected;
                break;
            }
        }
    }

    pub fn expand(&mut self, path: &PathBuf) {
        self.expanded_paths.insert(path.clone());
        for root in &mut self.roots {
            if let Some(node) = root.find_mut_by_path(path) {
                node.is_expanded = true;
                break;
            }
        }
    }

    pub fn collapse(&mut self, path: &PathBuf) {
        self.expanded_paths.remove(path);
        for root in &mut self.roots {
            if let Some(node) = root.find_mut_by_path(path) {
                node.is_expanded = false;
                break;
            }
        }
    }

    pub fn toggle_expand(&mut self, path: &PathBuf) {
        if self.expanded_paths.contains(path) {
            self.collapse(path);
        } else {
            self.expand(path);
        }
    }

    pub fn expand_all(&mut self) {
        fn expand_recursive(node: &mut FileTreeNode, expanded_paths: &mut HashSet<PathBuf>) {
            if node.is_directory() {
                node.is_expanded = true;
                expanded_paths.insert(node.path.clone());
                for child in &mut node.children {
                    expand_recursive(child, expanded_paths);
                }
            }
        }
        for root in &mut self.roots {
            expand_recursive(root, &mut self.expanded_paths);
        }
    }

    pub fn collapse_all(&mut self) {
        fn collapse_recursive(node: &mut FileTreeNode, expanded_paths: &mut HashSet<PathBuf>) {
            node.is_expanded = false;
            expanded_paths.remove(&node.path);
            for child in &mut node.children {
                collapse_recursive(child, expanded_paths);
            }
        }
        for root in &mut self.roots {
            collapse_recursive(root, &mut self.expanded_paths);
        }
    }

    pub fn set_filter(&mut self, filter: Option<String>) {
        self.filter = filter;
    }

    pub fn matches_filter(&self, node: &FileTreeNode) -> bool {
        match &self.filter {
            Some(f) if !f.is_empty() => node.name.to_lowercase().contains(&f.to_lowercase()),
            _ => true,
        }
    }

    pub fn get_selected_nodes(&self) -> Vec<&FileTreeNode> {
        let mut nodes = Vec::new();
        for root in &self.roots {
            self.collect_selected_nodes(root, &mut nodes);
        }
        nodes
    }

    fn collect_selected_nodes<'a>(
        &'a self,
        node: &'a FileTreeNode,
        nodes: &mut Vec<&'a FileTreeNode>,
    ) {
        if node.is_selected {
            nodes.push(node);
        }
        for child in &node.children {
            self.collect_selected_nodes(child, nodes);
        }
    }
}

impl Default for FileTreeState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_tree() -> FileTreeNode {
        let mut root =
            FileTreeNode::new_directory("root".into(), "project".into(), PathBuf::from("/project"));
        let src_dir =
            FileTreeNode::new_directory("src".into(), "src".into(), PathBuf::from("/project/src"));
        let main_file = FileTreeNode::new_file(
            "main".into(),
            "main.rs".into(),
            PathBuf::from("/project/src/main.rs"),
        );
        let lib_file = FileTreeNode::new_file(
            "lib".into(),
            "lib.rs".into(),
            PathBuf::from("/project/src/lib.rs"),
        );
        let mut src_dir = src_dir;
        src_dir.children.push(main_file);
        src_dir.children.push(lib_file);
        root.children.push(src_dir);
        root
    }

    #[test]
    fn test_file_tree_node_creation() {
        let node =
            FileTreeNode::new_file("test".into(), "test.rs".into(), PathBuf::from("/test.rs"));
        assert_eq!(node.id, "test");
        assert_eq!(node.name, "test.rs");
        assert_eq!(node.node_type, FileNodeType::File);
        assert!(!node.is_directory());
    }

    #[test]
    fn test_directory_node_creation() {
        let node = FileTreeNode::new_directory("src".into(), "src".into(), PathBuf::from("/src"));
        assert!(node.is_directory());
        assert!(!node.is_expanded);
    }

    #[test]
    fn test_file_tree_state_selection() {
        let root = create_test_tree();
        let state = FileTreeState::new().with_roots(vec![root]);
        let mut state = state;
        let path = PathBuf::from("/project/src/main.rs");
        state.select(&path);
        assert!(state.selected_paths.contains(&path));
        assert_eq!(state.selected_paths.len(), 1);
    }

    #[test]
    fn test_file_tree_state_expand_collapse() {
        let root = create_test_tree();
        let state = FileTreeState::new().with_roots(vec![root]);
        let mut state = state;
        let path = PathBuf::from("/project/src");
        state.expand(&path);
        assert!(state.expanded_paths.contains(&path));
        state.collapse(&path);
        assert!(!state.expanded_paths.contains(&path));
    }

    #[test]
    fn test_find_node_by_path() {
        let tree = create_test_tree();
        let path = PathBuf::from("/project/src/main.rs");
        let node = tree.find_by_path(&path);
        assert!(node.is_some());
        assert_eq!(node.unwrap().name, "main.rs");
    }

    #[test]
    fn test_filter_matching() {
        let mut state = FileTreeState::new();
        state.set_filter(Some("main".into()));
        let node = FileTreeNode::new_file("1".into(), "main.rs".into(), PathBuf::from("/main.rs"));
        assert!(state.matches_filter(&node));
        let other = FileTreeNode::new_file("2".into(), "lib.rs".into(), PathBuf::from("/lib.rs"));
        assert!(!state.matches_filter(&other));
    }
}
