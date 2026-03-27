//! Git stash management types.

use serde::{Deserialize, Serialize};

/// A single stash entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StashEntry {
    pub index: usize,
    pub message: String,
    pub commit_sha: String,
    pub branch_name: Option<String>,
    pub timestamp: String,
}

impl StashEntry {
    pub fn new(index: usize, message: impl Into<String>, commit_sha: impl Into<String>) -> Self {
        Self {
            index,
            message: message.into(),
            commit_sha: commit_sha.into(),
            branch_name: None,
            timestamp: String::new(),
        }
    }

    pub fn ref_name(&self) -> String {
        format!("stash@{{{}}}", self.index)
    }
}

/// UI state for stash management.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StashState {
    pub stashes: Vec<StashEntry>,
    pub selected_index: Option<usize>,
}

impl StashState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.stashes.is_empty()
    }

    pub fn len(&self) -> usize {
        self.stashes.len()
    }

    pub fn selected(&self) -> Option<&StashEntry> {
        self.selected_index.and_then(|i| self.stashes.get(i))
    }

    pub fn select(&mut self, index: Option<usize>) {
        self.selected_index = index.filter(|&i| i < self.stashes.len());
    }

    pub fn select_first(&mut self) {
        if self.selected_index.is_none() && !self.stashes.is_empty() {
            self.selected_index = Some(0);
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected_index = None;
    }

    pub fn update_stashes(&mut self, stashes: Vec<StashEntry>) {
        self.stashes = stashes;
        if let Some(idx) = self.selected_index {
            if idx >= self.stashes.len() {
                self.selected_index = if self.stashes.is_empty() {
                    None
                } else {
                    Some(0)
                };
            }
        } else if !self.stashes.is_empty() {
            self.selected_index = Some(0);
        }
    }

    pub fn remove(&mut self, index: usize) -> Option<StashEntry> {
        if index < self.stashes.len() {
            let entry = self.stashes.remove(index);
            // Adjust indices for remaining entries
            for entry in &mut self.stashes[index..] {
                entry.index -= 1;
            }
            // Adjust selection
            if self.selected_index.is_some() {
                self.selected_index = self
                    .selected_index
                    .map(|s| if s > index { s - 1 } else { s })
                    .filter(|&s| s < self.stashes.len());
            }
            Some(entry)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_stash(index: usize) -> StashEntry {
        StashEntry::new(
            index,
            format!("WIP on main: {}", index),
            format!("sha{}", index),
        )
    }

    #[test]
    fn test_stash_entry_ref_name() {
        let entry = test_stash(0);
        assert_eq!(entry.ref_name(), "stash@{0}");
    }

    #[test]
    fn test_stash_state_new() {
        let state = StashState::new();
        assert!(state.is_empty());
        assert_eq!(state.len(), 0);
        assert!(state.selected().is_none());
    }

    #[test]
    fn test_stash_state_select() {
        let mut state = StashState::new();
        state.stashes.push(test_stash(0));
        state.stashes.push(test_stash(1));

        state.select(Some(1));
        assert_eq!(state.selected_index, Some(1));
        assert!(state.selected().is_some());

        state.select(Some(5)); // Out of bounds
        assert!(state.selected_index.is_none());
    }

    #[test]
    fn test_stash_state_remove() {
        let mut state = StashState::new();
        state.stashes.push(test_stash(0));
        state.stashes.push(test_stash(1));
        state.stashes.push(test_stash(2));
        state.select(Some(2));

        let removed = state.remove(1);
        assert!(removed.is_some());
        assert_eq!(state.stashes.len(), 2);
        assert_eq!(state.stashes[0].index, 0);
        assert_eq!(state.stashes[1].index, 1); // Re-indexed from 2 to 1
        assert_eq!(state.selected_index, Some(1)); // Adjusted from 2 to 1
    }

    #[test]
    fn test_stash_state_update_stashes() {
        let mut state = StashState::new();
        state.update_stashes(vec![test_stash(0), test_stash(1)]);
        assert_eq!(state.len(), 2);

        state.select(Some(5)); // Would be invalid
        state.update_stashes(vec![test_stash(0)]); // Only one entry now
        assert_eq!(state.selected_index, Some(0)); // Reset to valid

        state.update_stashes(vec![]);
        assert!(state.selected_index.is_none()); // No selection when empty
    }
}
