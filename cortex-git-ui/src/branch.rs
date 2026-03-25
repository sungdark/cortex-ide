//! Git branch picker types.

use serde::{Deserialize, Serialize};

/// Type of Git branch reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BranchType {
    Local,
    Remote,
    HeadDetached,
}

/// Information about a Git branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchInfo {
    pub name: String,
    pub full_name: String,
    pub branch_type: BranchType,
    pub is_head: bool,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
}

impl BranchInfo {
    pub fn local(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            full_name: format!("refs/heads/{}", name),
            name,
            branch_type: BranchType::Local,
            is_head: false,
            upstream: None,
            ahead: 0,
            behind: 0,
        }
    }

    pub fn remote(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            full_name: format!("refs/remotes/{}", name),
            name,
            branch_type: BranchType::Remote,
            is_head: false,
            upstream: None,
            ahead: 0,
            behind: 0,
        }
    }

    pub fn needs_sync(&self) -> bool {
        self.ahead > 0 || self.behind > 0
    }
}

/// State for the branch picker component.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchPickerState {
    pub branches: Vec<BranchInfo>,
    pub filter: String,
    pub selected_index: usize,
}

impl Default for BranchPickerState {
    fn default() -> Self {
        Self {
            branches: Vec::new(),
            filter: String::new(),
            selected_index: 0,
        }
    }
}

impl BranchPickerState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn filtered_branches(&self) -> Vec<&BranchInfo> {
        if self.filter.is_empty() {
            self.branches.iter().collect()
        } else {
            let filter_lower = self.filter.to_lowercase();
            self.branches
                .iter()
                .filter(|b| b.name.to_lowercase().contains(&filter_lower))
                .collect()
        }
    }

    pub fn selected(&self) -> Option<&BranchInfo> {
        self.branches.get(self.selected_index)
    }

    pub fn select_next(&mut self) {
        if self.selected_index < self.branches.len().saturating_sub(1) {
            self.selected_index += 1;
        }
    }

    pub fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn current_head(&self) -> Option<&BranchInfo> {
        self.branches.iter().find(|b| b.is_head)
    }
}

/// Information about a Git remote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteInfo {
    pub name: String,
    pub url: Option<String>,
    pub fetch_url: Option<String>,
    pub push_url: Option<String>,
}

impl RemoteInfo {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            url: None,
            fetch_url: None,
            push_url: None,
        }
    }

    pub fn primary_url(&self) -> Option<&String> {
        self.fetch_url.as_ref().or(self.url.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_branch_type_serde() {
        let local = BranchType::Local;
        let json = serde_json::to_string(&local).unwrap();
        assert_eq!(json, "\"local\"");
        let deserialized: BranchType = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, BranchType::Local);
    }

    #[test]
    fn test_branch_info_local() {
        let branch = BranchInfo::local("main");
        assert_eq!(branch.name, "main");
        assert_eq!(branch.branch_type, BranchType::Local);
        assert_eq!(branch.full_name, "refs/heads/main");
    }

    #[test]
    fn test_branch_needs_sync() {
        let mut branch = BranchInfo::local("main");
        assert!(!branch.needs_sync());
        branch.ahead = 2;
        assert!(branch.needs_sync());
    }

    #[test]
    fn test_branch_picker_state_default() {
        let state = BranchPickerState::default();
        assert!(state.branches.is_empty());
        assert!(state.filter.is_empty());
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn test_branch_picker_navigation() {
        let mut state = BranchPickerState::new();
        state.branches.push(BranchInfo::local("main"));
        state.branches.push(BranchInfo::local("develop"));

        assert_eq!(state.selected_index, 0);
        state.select_next();
        assert_eq!(state.selected_index, 1);
        state.select_next(); // Already at end, should stay
        assert_eq!(state.selected_index, 1);
        state.select_prev();
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn test_remote_info() {
        let remote = RemoteInfo::new("origin");
        assert_eq!(remote.name, "origin");
        assert!(remote.primary_url().is_none());
    }
}
