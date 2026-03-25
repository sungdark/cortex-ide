//! Git worktree management types.

use serde::{Deserialize, Serialize};

/// Information about a git worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeInfo {
    pub path: String,
    pub head: String,
    pub branch: Option<String>,
    pub is_main: bool,
    pub is_bare: bool,
    pub is_locked: bool,
    pub prunable: bool,
}

impl WorktreeInfo {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            head: String::new(),
            branch: None,
            is_main: false,
            is_bare: false,
            is_locked: false,
            prunable: false,
        }
    }

    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
}

/// State for the worktree manager.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeState {
    pub worktrees: Vec<WorktreeInfo>,
    pub selected_index: Option<usize>,
}

impl WorktreeState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn main_worktree(&self) -> Option<&WorktreeInfo> {
        self.worktrees.iter().find(|w| w.is_main)
    }

    pub fn linked_worktrees(&self) -> impl Iterator<Item = &WorktreeInfo> {
        self.worktrees.iter().filter(|w| !w.is_main)
    }

    pub fn find_by_path(&self, path: &str) -> Option<&WorktreeInfo> {
        self.worktrees.iter().find(|w| w.path == path)
    }

    pub fn add(&mut self, worktree: WorktreeInfo) {
        self.worktrees.push(worktree);
    }

    pub fn remove(&mut self, path: &str) -> Option<WorktreeInfo> {
        if let Some(pos) = self.worktrees.iter().position(|w| w.path == path) {
            Some(self.worktrees.remove(pos))
        } else {
            None
        }
    }

    pub fn count(&self) -> usize {
        self.worktrees.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_worktree_info_new() {
        let wt = WorktreeInfo::new("/path/to/repo");
        assert_eq!(wt.path, "/path/to/repo");
        assert!(!wt.is_main);
    }

    #[test]
    fn test_worktree_info_name() {
        let wt = WorktreeInfo::new("/home/user/project-feature");
        assert_eq!(wt.name(), "project-feature");
    }

    #[test]
    fn test_worktree_state_main() {
        let mut state = WorktreeState::new();
        let mut main = WorktreeInfo::new("/main");
        main.is_main = true;
        let linked = WorktreeInfo::new("/linked");
        state.worktrees.push(main);
        state.worktrees.push(linked);

        let main = state.main_worktree();
        assert!(main.is_some());
        assert!(state.linked_worktrees().count() == 1);
    }

    #[test]
    fn test_worktree_state_add_remove() {
        let mut state = WorktreeState::new();
        state.add(WorktreeInfo::new("/path1"));
        state.add(WorktreeInfo::new("/path2"));
        assert_eq!(state.count(), 2);

        let removed = state.remove("/path1");
        assert!(removed.is_some());
        assert_eq!(state.count(), 1);
    }
}
