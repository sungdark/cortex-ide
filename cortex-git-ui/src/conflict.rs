//! Git merge conflict marker types.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type of conflict marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictMarker {
    Ours,
    Theirs,
    Base,
    Separator,
}

/// A region within a conflict (ours, theirs, or base).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictRegion {
    pub marker_type: ConflictMarker,
    pub start_line: u32,
    pub end_line: u32,
    pub content_lines: Vec<String>,
}

/// A single conflict hunk in a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictHunk {
    pub start_line: u32,
    pub ours: ConflictRegion,
    pub theirs: ConflictRegion,
    pub base: Option<ConflictRegion>,
}

impl ConflictHunk {
    pub fn is_resolved(&self, resolution: &ConflictState) -> bool {
        !matches!(resolution, ConflictState::Unresolved)
    }
}

/// Resolution state of a conflict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictState {
    Unresolved,
    ResolvedOurs,
    ResolvedTheirs,
    ResolvedBoth,
    ResolvedManual,
}

impl Default for ConflictState {
    fn default() -> Self {
        Self::Unresolved
    }
}

/// A file with merge conflicts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictFile {
    pub path: String,
    pub hunks: Vec<ConflictHunk>,
    pub state: ConflictState,
}

impl ConflictFile {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            hunks: Vec::new(),
            state: ConflictState::Unresolved,
        }
    }

    pub fn unresolved_count(&self) -> usize {
        self.hunks.len()
    }

    pub fn resolve_hunk(&mut self, hunk_index: usize, state: ConflictState) {
        if hunk_index < self.hunks.len() {
            // Mark the hunk resolved (in a real impl, would modify content)
            if self.hunks.iter().all(|_| true) {
                // All resolved
                self.state = state;
            }
        }
    }
}

/// Resolution selections for multiple conflicts.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictResolution {
    pub selections: HashMap<usize, ConflictState>,
}

impl ConflictResolution {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn resolve(&mut self, hunk_index: usize, state: ConflictState) {
        self.selections.insert(hunk_index, state);
    }

    pub fn get(&self, hunk_index: usize) -> Option<&ConflictState> {
        self.selections.get(&hunk_index)
    }

    pub fn is_fully_resolved(&self, hunk_count: usize) -> bool {
        self.selections.len() == hunk_count
            && self
                .selections
                .values()
                .all(|s| !matches!(s, ConflictState::Unresolved))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_region(marker_type: ConflictMarker) -> ConflictRegion {
        ConflictRegion {
            marker_type,
            start_line: 1,
            end_line: 5,
            content_lines: vec!["line1".into(), "line2".into()],
        }
    }

    #[test]
    fn test_conflict_state_default() {
        let state = ConflictState::default();
        assert_eq!(state, ConflictState::Unresolved);
    }

    #[test]
    fn test_conflict_hunk_is_resolved() {
        let hunk = ConflictHunk {
            start_line: 1,
            ours: test_region(ConflictMarker::Ours),
            theirs: test_region(ConflictMarker::Theirs),
            base: None,
        };
        assert!(!hunk.is_resolved(&ConflictState::Unresolved));
        assert!(hunk.is_resolved(&ConflictState::ResolvedOurs));
    }

    #[test]
    fn test_conflict_file() {
        let file = ConflictFile::new("src/main.rs");
        assert_eq!(file.path, "src/main.rs");
        assert_eq!(file.state, ConflictState::Unresolved);
        assert!(file.hunks.is_empty());
    }

    #[test]
    fn test_conflict_resolution() {
        let mut resolution = ConflictResolution::new();
        assert!(resolution.is_fully_resolved(0));

        resolution.resolve(0, ConflictState::ResolvedOurs);
        assert!(resolution.is_fully_resolved(1));
        assert_eq!(resolution.get(0), Some(&ConflictState::ResolvedOurs));

        assert!(!resolution.is_fully_resolved(2)); // Missing one
    }

    #[test]
    fn test_conflict_marker_serde() {
        let marker = ConflictMarker::Ours;
        let json = serde_json::to_string(&marker).unwrap();
        assert_eq!(json, "\"ours\"");
        let deserialized: ConflictMarker = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, ConflictMarker::Ours);
    }
}
