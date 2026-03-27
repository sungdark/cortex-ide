//! Git status view types for UI components.

use serde::{Deserialize, Serialize};

/// File status in the Git working tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FileStatus {
    Unmodified,
    Modified,
    Added,
    Deleted,
    Renamed,
    Copied,
    Ignored,
    Untracked,
    Conflicted,
}

impl Default for FileStatus {
    fn default() -> Self {
        Self::Unmodified
    }
}

impl FileStatus {
    pub fn is_changed(&self) -> bool {
        !matches!(self, Self::Unmodified | Self::Ignored)
    }

    pub fn is_tracked(&self) -> bool {
        !matches!(self, Self::Untracked | Self::Ignored)
    }
}

/// Status of a file in the worktree with three-level status tracking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeStatus {
    pub path: String,
    pub head_status: FileStatus,
    pub index_status: FileStatus,
    pub worktree_status: FileStatus,
}

impl WorktreeStatus {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            head_status: FileStatus::Unmodified,
            index_status: FileStatus::Unmodified,
            worktree_status: FileStatus::Unmodified,
        }
    }

    pub fn has_staged_changes(&self) -> bool {
        self.index_status != FileStatus::Unmodified
    }

    pub fn has_unstaged_changes(&self) -> bool {
        self.worktree_status != FileStatus::Unmodified
    }

    pub fn has_any_changes(&self) -> bool {
        self.has_staged_changes()
            || self.has_unstaged_changes()
            || self.head_status != FileStatus::Unmodified
    }
}

/// Branch information for status display.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchInfo {
    pub name: String,
    pub upstream: Option<String>,
    pub head_sha: Option<String>,
    pub is_detached: bool,
}

/// Complete git status state for UI rendering.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitStatusState {
    pub files: Vec<WorktreeStatus>,
    pub branch: BranchInfo,
    pub ahead: u32,
    pub behind: u32,
    pub is_merging: bool,
    pub is_rebasing: bool,
}

impl GitStatusState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn staged_files(&self) -> impl Iterator<Item = &WorktreeStatus> {
        self.files.iter().filter(|f| f.has_staged_changes())
    }

    pub fn unstaged_files(&self) -> impl Iterator<Item = &WorktreeStatus> {
        self.files.iter().filter(|f| f.has_unstaged_changes())
    }

    pub fn conflicted_files(&self) -> impl Iterator<Item = &WorktreeStatus> {
        self.files
            .iter()
            .filter(|f| f.worktree_status == FileStatus::Conflicted)
    }

    pub fn staged_count(&self) -> usize {
        self.staged_files().count()
    }

    pub fn unstaged_count(&self) -> usize {
        self.unstaged_files().count()
    }

    pub fn conflict_count(&self) -> usize {
        self.conflicted_files().count()
    }

    pub fn has_changes(&self) -> bool {
        self.files.iter().any(|f| f.has_any_changes())
    }

    pub fn clear(&mut self) {
        self.files.clear();
        self.branch = BranchInfo::default();
        self.ahead = 0;
        self.behind = 0;
        self.is_merging = false;
        self.is_rebasing = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_status_default() {
        let status = FileStatus::default();
        assert_eq!(status, FileStatus::Unmodified);
        assert!(!status.is_changed());
    }

    #[test]
    fn test_file_status_is_tracked() {
        assert!(FileStatus::Modified.is_tracked());
        assert!(FileStatus::Added.is_tracked());
        assert!(!FileStatus::Untracked.is_tracked());
        assert!(!FileStatus::Ignored.is_tracked());
    }

    #[test]
    fn test_file_status_serde() {
        let status = FileStatus::Modified;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"modified\"");
        let deserialized: FileStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, FileStatus::Modified);
    }

    #[test]
    fn test_worktree_status_new() {
        let status = WorktreeStatus::new("src/main.rs");
        assert_eq!(status.path, "src/main.rs");
        assert_eq!(status.head_status, FileStatus::Unmodified);
        assert!(!status.has_staged_changes());
        assert!(!status.has_unstaged_changes());
    }

    #[test]
    fn test_worktree_status_serde() {
        let status = WorktreeStatus {
            path: "lib/test.rs".into(),
            head_status: FileStatus::Unmodified,
            index_status: FileStatus::Added,
            worktree_status: FileStatus::Modified,
        };
        let json = serde_json::to_string(&status).unwrap();
        assert!(json.contains("\"path\":\"lib/test.rs\""));
        let deserialized: WorktreeStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.path, "lib/test.rs");
        assert_eq!(deserialized.index_status, FileStatus::Added);
    }

    #[test]
    fn test_git_status_state_counts() {
        let mut state = GitStatusState::new();
        state.files.push(WorktreeStatus {
            path: "staged.rs".into(),
            index_status: FileStatus::Added,
            ..WorktreeStatus::new("staged.rs")
        });
        state.files.push(WorktreeStatus {
            path: "unstaged.rs".into(),
            worktree_status: FileStatus::Modified,
            ..WorktreeStatus::new("unstaged.rs")
        });
        state.files.push(WorktreeStatus {
            path: "conflict.rs".into(),
            worktree_status: FileStatus::Conflicted,
            ..WorktreeStatus::new("conflict.rs")
        });

        assert_eq!(state.staged_count(), 1);
        assert_eq!(state.unstaged_count(), 2);
        assert_eq!(state.conflict_count(), 1);
        assert!(state.has_changes());
    }

    #[test]
    fn test_git_status_state_clear() {
        let mut state = GitStatusState::new();
        state.files.push(WorktreeStatus::new("test.rs"));
        state.ahead = 5;
        state.branch.name = "main".into();
        state.clear();
        assert!(state.files.is_empty());
        assert_eq!(state.ahead, 0);
        assert!(state.branch.name.is_empty());
    }
}
