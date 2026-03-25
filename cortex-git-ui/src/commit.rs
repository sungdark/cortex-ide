//! Git commit panel types.

use serde::{Deserialize, Serialize};

/// Author information for a commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitAuthor {
    pub name: String,
    pub email: String,
    pub timestamp: i64,
}

impl CommitAuthor {
    pub fn new(name: impl Into<String>, email: impl Into<String>, timestamp: i64) -> Self {
        Self {
            name: name.into(),
            email: email.into(),
            timestamp,
        }
    }
}

/// Full commit information.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitInfo {
    pub id: String,
    pub short_id: String,
    pub message: String,
    pub author: CommitAuthor,
    pub committer: CommitAuthor,
    pub parent_ids: Vec<String>,
}

impl CommitInfo {
    pub fn is_merge(&self) -> bool {
        self.parent_ids.len() > 1
    }
}

/// State for the commit message input panel.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitPanelState {
    pub message: String,
    pub staged_files_count: u32,
    pub amend_mode: bool,
}

impl Default for CommitPanelState {
    fn default() -> Self {
        Self {
            message: String::new(),
            staged_files_count: 0,
            amend_mode: false,
        }
    }
}

impl CommitPanelState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn can_commit(&self) -> bool {
        !self.message.trim().is_empty() && self.staged_files_count > 0
    }

    pub fn clear(&mut self) {
        self.message.clear();
        self.amend_mode = false;
    }
}

/// Paginated commit history.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitHistory {
    pub commits: Vec<CommitInfo>,
    pub total_count: u32,
    pub has_more: bool,
}

impl CommitHistory {
    pub fn new() -> Self {
        Self {
            commits: Vec::new(),
            total_count: 0,
            has_more: false,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.commits.is_empty()
    }

    pub fn len(&self) -> usize {
        self.commits.len()
    }

    pub fn append(&mut self, more: Vec<CommitInfo>) {
        self.commits.extend(more);
    }

    pub fn find_by_id(&self, id: &str) -> Option<&CommitInfo> {
        self.commits.iter().find(|c| c.id == id || c.short_id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_author() -> CommitAuthor {
        CommitAuthor::new("Test User", "test@example.com", 1_700_000_000)
    }

    #[test]
    fn test_commit_author() {
        let author = test_author();
        assert_eq!(author.name, "Test User");
        assert_eq!(author.email, "test@example.com");
    }

    #[test]
    fn test_commit_info() {
        let commit = CommitInfo {
            id: "abc123".into(),
            short_id: "abc123".into(),
            message: "Initial commit".into(),
            author: test_author(),
            committer: test_author(),
            parent_ids: vec![],
        };
        assert!(!commit.is_merge());
    }

    #[test]
    fn test_commit_info_merge() {
        let commit = CommitInfo {
            id: "merge".into(),
            short_id: "merge".into(),
            message: "Merge".into(),
            author: test_author(),
            committer: test_author(),
            parent_ids: vec!["parent1".into(), "parent2".into()],
        };
        assert!(commit.is_merge());
    }

    #[test]
    fn test_commit_panel_state_default() {
        let state = CommitPanelState::default();
        assert!(state.message.is_empty());
        assert_eq!(state.staged_files_count, 0);
        assert!(!state.amend_mode);
    }

    #[test]
    fn test_commit_panel_can_commit() {
        let mut state = CommitPanelState::new();
        assert!(!state.can_commit());
        state.message = "Test".into();
        assert!(!state.can_commit());
        state.staged_files_count = 1;
        assert!(state.can_commit());
    }

    #[test]
    fn test_commit_history() {
        let history = CommitHistory::new();
        assert!(history.is_empty());
        assert_eq!(history.len(), 0);
    }
}
