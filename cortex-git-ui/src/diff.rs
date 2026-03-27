//! Git file diff view types.

use serde::{Deserialize, Serialize};

/// Type of line in a diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiffLineType {
    Context,
    Added,
    Removed,
    Header,
    HunkHeader,
}

/// A single line in a diff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    pub line_type: DiffLineType,
    pub old_line_num: Option<u32>,
    pub new_line_num: Option<u32>,
    pub content: String,
}

impl DiffLine {
    pub fn context(old: u32, new: u32, content: impl Into<String>) -> Self {
        Self {
            line_type: DiffLineType::Context,
            old_line_num: Some(old),
            new_line_num: Some(new),
            content: content.into(),
        }
    }

    pub fn added(new: u32, content: impl Into<String>) -> Self {
        Self {
            line_type: DiffLineType::Added,
            old_line_num: None,
            new_line_num: Some(new),
            content: content.into(),
        }
    }

    pub fn removed(old: u32, content: impl Into<String>) -> Self {
        Self {
            line_type: DiffLineType::Removed,
            old_line_num: Some(old),
            new_line_num: None,
            content: content.into(),
        }
    }

    pub fn header(content: impl Into<String>) -> Self {
        Self {
            line_type: DiffLineType::Header,
            old_line_num: None,
            new_line_num: None,
            content: content.into(),
        }
    }

    pub fn hunk_header(content: impl Into<String>) -> Self {
        Self {
            line_type: DiffLineType::HunkHeader,
            old_line_num: None,
            new_line_num: None,
            content: content.into(),
        }
    }
}

/// A hunk (contiguous section) in a diff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffHunk {
    pub old_start: u32,
    pub old_count: u32,
    pub new_start: u32,
    pub new_count: u32,
    pub lines: Vec<DiffLine>,
}

impl DiffHunk {
    pub fn new(old_start: u32, old_count: u32, new_start: u32, new_count: u32) -> Self {
        Self {
            old_start,
            old_count,
            new_start,
            new_count,
            lines: Vec::new(),
        }
    }

    pub fn add_line(&mut self, line: DiffLine) {
        self.lines.push(line);
    }

    pub fn added_lines(&self) -> impl Iterator<Item = &DiffLine> {
        self.lines
            .iter()
            .filter(|l| l.line_type == DiffLineType::Added)
    }

    pub fn removed_lines(&self) -> impl Iterator<Item = &DiffLine> {
        self.lines
            .iter()
            .filter(|l| l.line_type == DiffLineType::Removed)
    }
}

/// Complete diff for a single file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDiff {
    pub old_path: String,
    pub new_path: String,
    pub hunks: Vec<DiffHunk>,
}

impl FileDiff {
    pub fn new(old_path: impl Into<String>, new_path: impl Into<String>) -> Self {
        Self {
            old_path: old_path.into(),
            new_path: new_path.into(),
            hunks: Vec::new(),
        }
    }

    pub fn add_hunk(&mut self, hunk: DiffHunk) {
        self.hunks.push(hunk);
    }

    pub fn total_added(&self) -> usize {
        self.hunks.iter().map(|h| h.added_lines().count()).sum()
    }

    pub fn total_removed(&self) -> usize {
        self.hunks.iter().map(|h| h.removed_lines().count()).sum()
    }
}

/// State for the diff viewer component.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffViewerState {
    pub current_file: Option<FileDiff>,
    pub scroll_offset: u32,
    pub selection_start: Option<u32>,
    pub selection_end: Option<u32>,
}

impl DiffViewerState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_file(&mut self, diff: FileDiff) {
        self.current_file = Some(diff);
        self.scroll_offset = 0;
        self.selection_start = None;
        self.selection_end = None;
    }

    pub fn clear(&mut self) {
        self.current_file = None;
        self.scroll_offset = 0;
        self.selection_start = None;
        self.selection_end = None;
    }

    pub fn selected_line_count(&self) -> u32 {
        match (self.selection_start, self.selection_end) {
            (Some(start), Some(end)) => end.abs_diff(start) + 1,
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diff_line_factory_methods() {
        let ctx = DiffLine::context(1, 1, "unchanged");
        assert_eq!(ctx.line_type, DiffLineType::Context);
        assert_eq!(ctx.old_line_num, Some(1));
        assert_eq!(ctx.new_line_num, Some(1));

        let added = DiffLine::added(2, "new line");
        assert_eq!(added.line_type, DiffLineType::Added);
        assert_eq!(added.new_line_num, Some(2));
        assert!(added.old_line_num.is_none());

        let removed = DiffLine::removed(3, "old line");
        assert_eq!(removed.line_type, DiffLineType::Removed);
        assert_eq!(removed.old_line_num, Some(3));
        assert!(removed.new_line_num.is_none());
    }

    #[test]
    fn test_diff_hunk() {
        let mut hunk = DiffHunk::new(1, 5, 1, 7);
        hunk.add_line(DiffLine::added(2, "new"));
        hunk.add_line(DiffLine::added(3, "newer"));
        assert_eq!(hunk.lines.len(), 2);
        assert_eq!(hunk.added_lines().count(), 2);
    }

    #[test]
    fn test_file_diff() {
        let mut diff = FileDiff::new("old.txt", "new.txt");
        diff.add_hunk(DiffHunk::new(1, 1, 1, 2));
        assert_eq!(diff.old_path, "old.txt");
        assert_eq!(diff.hunks.len(), 1);
    }

    #[test]
    fn test_diff_viewer_state() {
        let mut state = DiffViewerState::new();
        assert!(state.current_file.is_none());
        state.set_file(FileDiff::new("a.txt", "a.txt"));
        assert!(state.current_file.is_some());
        state.clear();
        assert!(state.current_file.is_none());
    }
}
