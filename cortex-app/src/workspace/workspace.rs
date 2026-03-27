use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceRoot {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub is_trusted: bool,
    pub is_active: bool,
}

impl WorkspaceRoot {
    pub fn new(id: String, name: String, path: PathBuf) -> Self {
        Self {
            id,
            name,
            path,
            is_trusted: false,
            is_active: false,
        }
    }

    pub fn trusted(mut self) -> Self {
        self.is_trusted = true;
        self
    }

    pub fn active(mut self) -> Self {
        self.is_active = true;
        self
    }

    pub fn set_trusted(&mut self, trusted: bool) {
        self.is_trusted = trusted;
    }

    pub fn set_active(&mut self, active: bool) {
        self.is_active = active;
    }
}

impl Default for WorkspaceRoot {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            path: PathBuf::new(),
            is_trusted: false,
            is_active: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum WorkspaceStatus {
    Loading,
    Ready,
    Error,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceState {
    pub roots: Vec<WorkspaceRoot>,
    pub active_root_id: Option<String>,
    pub status: WorkspaceStatus,
    pub settings: HashMap<String, serde_json::Value>,
    pub recently_opened: Vec<PathBuf>,
}

impl WorkspaceState {
    pub fn new() -> Self {
        Self {
            roots: Vec::new(),
            active_root_id: None,
            status: WorkspaceStatus::Ready,
            settings: HashMap::new(),
            recently_opened: Vec::new(),
        }
    }

    pub fn with_root(mut self, root: WorkspaceRoot) -> Self {
        self.roots.push(root);
        self
    }

    pub fn add_root(&mut self, root: WorkspaceRoot) {
        if !self.roots.iter().any(|r| r.path == root.path) {
            self.roots.push(root);
        }
    }

    pub fn remove_root(&mut self, id: &str) -> Option<WorkspaceRoot> {
        if let Some(pos) = self.roots.iter().position(|r| r.id == id) {
            let removed = self.roots.remove(pos);
            if self.active_root_id.as_deref() == Some(id) {
                self.active_root_id = self.roots.first().map(|r| r.id.clone());
            }
            Some(removed)
        } else {
            None
        }
    }

    pub fn set_active_root(&mut self, id: &str) -> bool {
        let exists = self.roots.iter().any(|r| r.id == id);
        if !exists {
            return false;
        }
        for r in &mut self.roots {
            r.is_active = r.id == id;
        }
        self.active_root_id = Some(id.to_string());
        true
    }

    pub fn get_active_root(&self) -> Option<&WorkspaceRoot> {
        self.active_root_id
            .as_ref()
            .and_then(|id| self.roots.iter().find(|r| &r.id == id))
    }

    pub fn get_root_by_path(&self, path: &PathBuf) -> Option<&WorkspaceRoot> {
        self.roots.iter().find(|r| &r.path == path)
    }

    pub fn get_root_by_id(&self, id: &str) -> Option<&WorkspaceRoot> {
        self.roots.iter().find(|r| r.id == id)
    }

    pub fn set_status(&mut self, status: WorkspaceStatus) {
        self.status = status;
    }

    pub fn set_trust(&mut self, id: &str, trusted: bool) -> bool {
        if let Some(root) = self.roots.iter_mut().find(|r| r.id == id) {
            root.is_trusted = trusted;
            true
        } else {
            false
        }
    }

    pub fn add_recent(&mut self, path: PathBuf) {
        self.recently_opened.retain(|p| p != &path);
        self.recently_opened.insert(0, path);
        if self.recently_opened.len() > 20 {
            self.recently_opened.truncate(20);
        }
    }

    pub fn clear_recents(&mut self) {
        self.recently_opened.clear();
    }

    pub fn set_setting(&mut self, key: String, value: serde_json::Value) {
        self.settings.insert(key, value);
    }

    pub fn get_setting(&self, key: &str) -> Option<&serde_json::Value> {
        self.settings.get(key)
    }

    pub fn is_multi_root(&self) -> bool {
        self.roots.len() > 1
    }

    pub fn root_count(&self) -> usize {
        self.roots.len()
    }
}

impl Default for WorkspaceState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_workspace() -> WorkspaceState {
        WorkspaceState::new()
    }

    #[test]
    fn test_workspace_root_creation() {
        let root = WorkspaceRoot::new(
            "ws-1".into(),
            "my-project".into(),
            PathBuf::from("/home/user/my-project"),
        );
        assert_eq!(root.id, "ws-1");
        assert_eq!(root.name, "my-project");
        assert!(!root.is_trusted);
        assert!(!root.is_active);
    }

    #[test]
    fn test_workspace_root_builder() {
        let root = WorkspaceRoot::new("ws-1".into(), "project".into(), PathBuf::from("/project"))
            .trusted()
            .active();
        assert!(root.is_trusted);
        assert!(root.is_active);
    }

    #[test]
    fn test_workspace_state_add_root() {
        let mut state = create_test_workspace();
        let root = WorkspaceRoot::new("ws-1".into(), "project".into(), PathBuf::from("/project"));
        state.add_root(root);
        assert_eq!(state.root_count(), 1);
    }

    #[test]
    fn test_workspace_state_prevent_duplicate_roots() {
        let mut state = create_test_workspace();
        let root1 = WorkspaceRoot::new("ws-1".into(), "project".into(), PathBuf::from("/project"));
        let root2 = WorkspaceRoot::new("ws-2".into(), "project".into(), PathBuf::from("/project"));
        state.add_root(root1);
        state.add_root(root2);
        assert_eq!(state.root_count(), 1);
    }

    #[test]
    fn test_workspace_state_set_active_root() {
        let mut state = create_test_workspace();
        let root1 =
            WorkspaceRoot::new("ws-1".into(), "project1".into(), PathBuf::from("/project1"));
        let root2 =
            WorkspaceRoot::new("ws-2".into(), "project2".into(), PathBuf::from("/project2"));
        state.add_root(root1);
        state.add_root(root2);
        assert!(state.set_active_root("ws-2"));
        let active = state.get_active_root();
        assert!(active.is_some());
        assert_eq!(active.unwrap().id, "ws-2");
    }

    #[test]
    fn test_workspace_state_remove_root() {
        let mut state = create_test_workspace();
        let root = WorkspaceRoot::new("ws-1".into(), "project".into(), PathBuf::from("/project"));
        state.add_root(root);
        let removed = state.remove_root("ws-1");
        assert!(removed.is_some());
        assert_eq!(state.root_count(), 0);
    }

    #[test]
    fn test_workspace_state_recent_paths() {
        let mut state = create_test_workspace();
        state.add_recent(PathBuf::from("/path1"));
        state.add_recent(PathBuf::from("/path2"));
        assert_eq!(state.recently_opened.len(), 2);
        assert_eq!(state.recently_opened[0], PathBuf::from("/path2"));
    }

    #[test]
    fn test_workspace_state_settings() {
        let mut state = create_test_workspace();
        state.set_setting("editor.fontSize".into(), serde_json::json!(14));
        let value = state.get_setting("editor.fontSize");
        assert!(value.is_some());
        assert_eq!(value.unwrap(), 14);
    }

    #[test]
    fn test_workspace_is_multi_root() {
        let mut state = create_test_workspace();
        assert!(!state.is_multi_root());
        state.add_root(WorkspaceRoot::new(
            "1".into(),
            "a".into(),
            PathBuf::from("/a"),
        ));
        state.add_root(WorkspaceRoot::new(
            "2".into(),
            "b".into(),
            PathBuf::from("/b"),
        ));
        assert!(state.is_multi_root());
    }
}
