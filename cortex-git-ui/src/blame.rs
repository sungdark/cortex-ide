//! Git blame annotations types.

use serde::{Deserialize, Serialize};

/// Blame information for a single line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlameLine {
    pub line_number: u32,
    pub commit_sha: String,
    pub short_sha: String,
    pub author: String,
    pub author_time: i64,
    pub author_tz: String,
    pub committer: String,
    pub commit_time: i64,
    pub summary: String,
    pub filename: Option<String>,
    pub original_line_number: Option<u32>,
}

impl BlameLine {
    pub fn new(line: u32) -> Self {
        Self {
            line_number: line,
            commit_sha: String::new(),
            short_sha: String::new(),
            author: String::new(),
            author_time: 0,
            author_tz: String::new(),
            committer: String::new(),
            commit_time: 0,
            summary: String::new(),
            filename: None,
            original_line_number: None,
        }
    }
}

/// State for the blame annotation overlay.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlameState {
    pub lines: Vec<BlameLine>,
    pub file_path: String,
    pub scroll_offset: u32,
    pub hover_line: Option<u32>,
    pub selected_commit: Option<String>,
}

impl BlameState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn for_file(path: impl Into<String>) -> Self {
        Self {
            file_path: path.into(),
            ..Self::default()
        }
    }

    pub fn get_line(&self, line_number: u32) -> Option<&BlameLine> {
        self.lines.iter().find(|l| l.line_number == line_number)
    }

    pub fn unique_commits(&self) -> Vec<&str> {
        let mut seen = std::collections::HashSet::new();
        let mut result = Vec::new();
        for line in &self.lines {
            if seen.insert(&line.commit_sha) {
                result.push(&*line.commit_sha);
            }
        }
        result
    }

    pub fn commit_count(&self) -> usize {
        self.unique_commits().len()
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.scroll_offset = 0;
        self.hover_line = None;
        self.selected_commit = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blame_line_new() {
        let line = BlameLine::new(1);
        assert_eq!(line.line_number, 1);
        assert!(line.commit_sha.is_empty());
    }

    #[test]
    fn test_blame_state_for_file() {
        let state = BlameState::for_file("src/main.rs");
        assert_eq!(state.file_path, "src/main.rs");
    }

    #[test]
    fn test_blame_state_get_line() {
        let mut state = BlameState::new();
        let mut line1 = BlameLine::new(1);
        line1.commit_sha = "abc".into();
        let mut line2 = BlameLine::new(2);
        line2.commit_sha = "def".into();
        state.lines.push(line1);
        state.lines.push(line2);

        let found = state.get_line(2);
        assert!(found.is_some());
        assert_eq!(found.unwrap().commit_sha, "def");
    }

    #[test]
    fn test_blame_state_unique_commits() {
        let mut state = BlameState::new();
        let mut line1 = BlameLine::new(1);
        line1.commit_sha = "abc".into();
        let mut line2 = BlameLine::new(2);
        line2.commit_sha = "abc".into();
        let mut line3 = BlameLine::new(3);
        line3.commit_sha = "def".into();
        state.lines.push(line1);
        state.lines.push(line2);
        state.lines.push(line3);

        assert_eq!(state.commit_count(), 2);
    }
}
