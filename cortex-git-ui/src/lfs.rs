//! Git LFS integration UI types.

use serde::{Deserialize, Serialize};

/// LFS tracking pattern entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LfsTrack {
    pub pattern: String,
    pub locked: bool,
}

impl LfsTrack {
    pub fn new(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
            locked: false,
        }
    }
}

/// LFS file lock entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LfsLock {
    pub path: String,
    pub locked_at: i64,
    pub locked_by: String,
    pub lock_id: String,
}

impl LfsLock {
    pub fn new(path: impl Into<String>, locked_by: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            locked_at: 0,
            locked_by: locked_by.into(),
            lock_id: String::new(),
        }
    }
}

/// LFS file info.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LfsFile {
    pub path: String,
    pub size: u64,
    pub stored_size: u64,
    pub oid: String,
    pub is_pointer: bool,
}

/// State for LFS management UI.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LfsState {
    pub tracks: Vec<LfsTrack>,
    pub locks: Vec<LfsLock>,
    pub files: Vec<LfsFile>,
    pub total_size: u64,
    pub selected_tab: LfsTab,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LfsTab {
    #[default]
    Files,
    Locks,
    Tracks,
}

impl LfsState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_track(&mut self, pattern: impl Into<String>) {
        self.tracks.push(LfsTrack::new(pattern));
    }

    pub fn remove_track(&mut self, pattern: &str) -> Option<LfsTrack> {
        if let Some(pos) = self.tracks.iter().position(|t| t.pattern == pattern) {
            Some(self.tracks.remove(pos))
        } else {
            None
        }
    }

    pub fn is_tracked(&self, path: &str) -> bool {
        self.tracks.iter().any(|t| {
            let pattern = t.pattern.trim_start_matches('*');
            path.ends_with(pattern) || path.contains(pattern)
        })
    }

    pub fn locked_files(&self) -> impl Iterator<Item = &LfsLock> {
        self.locks.iter()
    }

    pub fn is_locked(&self, path: &str) -> bool {
        self.locks.iter().any(|l| l.path == path)
    }

    pub fn lock_file(&mut self, path: impl Into<String>, by: impl Into<String>) {
        let lock = LfsLock::new(path, by);
        self.locks.push(lock);
    }

    pub fn unlock_file(&mut self, path: &str) -> Option<LfsLock> {
        if let Some(pos) = self.locks.iter().position(|l| l.path == path) {
            Some(self.locks.remove(pos))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lfs_track_new() {
        let track = LfsTrack::new("*.psd");
        assert_eq!(track.pattern, "*.psd");
        assert!(!track.locked);
    }

    #[test]
    fn test_lfs_state_tracks() {
        let mut state = LfsState::new();
        state.add_track("*.bin");
        state.add_track("*.zip");
        assert_eq!(state.tracks.len(), 2);

        state.remove_track("*.bin");
        assert_eq!(state.tracks.len(), 1);
    }

    #[test]
    fn test_lfs_state_is_tracked() {
        let mut state = LfsState::new();
        state.add_track("*.png");
        assert!(state.is_tracked("image.png"));
        assert!(!state.is_tracked("image.jpg"));
    }

    #[test]
    fn test_lfs_state_locks() {
        let mut state = LfsState::new();
        state.lock_file("big.bin", "user");
        assert!(state.is_locked("big.bin"));

        state.unlock_file("big.bin");
        assert!(!state.is_locked("big.bin"));
    }
}
