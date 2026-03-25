//! Diff indicator tracking for unsaved changes
//!
//! Tracks which lines have been modified, added, or deleted
//! compared to the last saved state.

/// Line change type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineChange {
    /// Line unchanged from original
    Unchanged,
    /// New line added (not in original)
    Added,
    /// Line modified from original
    Modified,
    /// Virtual marker for deleted line (line was in original)
    Deleted,
}

/// Diff state tracking changes since last save
#[derive(Debug, Clone, Default)]
pub struct DiffIndicator {
    /// Maps line number (0-indexed) to change type
    changes: Vec<LineChange>,
    /// Original content (saved state)
    original: Option<String>,
}

impl DiffIndicator {
    /// Create a new empty diff indicator
    pub fn new() -> Self {
        Self::default()
    }

    /// Set original content (called on save or initial load)
    pub fn set_original(&mut self, content: &str) {
        self.original = Some(content.to_string());
        self.changes.clear();
    }

    /// Update diff state with current content
    /// Computes line-by-line changes compared to original
    pub fn update(&mut self, current: &str) {
        let Some(original) = &self.original else {
            // No original set, nothing to compare
            return;
        };

        let original_lines: Vec<&str> = original.lines().collect();
        let current_lines: Vec<&str> = current.lines().collect();

        // Simple line-by-line comparison
        // For now, use a basic algorithm that compares line by line
        self.changes.clear();

        let max_lines = original_lines.len().max(current_lines.len());

        for i in 0..max_lines {
            let change = match (original_lines.get(i), current_lines.get(i)) {
                (Some(orig), Some(curr)) => {
                    if orig == curr {
                        LineChange::Unchanged
                    } else {
                        LineChange::Modified
                    }
                }
                (Some(_), None) => LineChange::Deleted,
                (None, Some(_)) => LineChange::Added,
                (None, None) => LineChange::Unchanged,
            };
            self.changes.push(change);
        }
    }

    /// Get change type for a line (0-indexed)
    pub fn get_change(&self, line: usize) -> LineChange {
        self.changes
            .get(line)
            .copied()
            .unwrap_or(LineChange::Unchanged)
    }

    /// Get all changed lines with their change types
    pub fn changed_lines(&self) -> Vec<(usize, LineChange)> {
        self.changes
            .iter()
            .enumerate()
            .filter(|&(_, &change)| change != LineChange::Unchanged)
            .map(|(i, &change)| (i, change))
            .collect()
    }

    /// Check if there are any unsaved changes
    pub fn has_changes(&self) -> bool {
        self.changes.iter().any(|&c| c != LineChange::Unchanged)
    }

    /// Clear diff state (after save)
    pub fn clear(&mut self) {
        self.changes.clear();
    }

    /// Get the number of tracked lines
    pub fn line_count(&self) -> usize {
        self.changes.len()
    }

    /// Check if an original is set
    pub fn has_original(&self) -> bool {
        self.original.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        let indicator = DiffIndicator::new();
        assert!(!indicator.has_original());
        assert!(!indicator.has_changes());
        assert_eq!(indicator.line_count(), 0);
    }

    #[test]
    fn test_set_original_clears_changes() {
        let mut indicator = DiffIndicator::new();
        indicator.set_original("line1\nline2\nline3");
        assert!(indicator.has_original());
        assert!(!indicator.has_changes());
    }

    #[test]
    fn test_no_changes_detected() {
        let mut indicator = DiffIndicator::new();
        let content = "line1\nline2\nline3";
        indicator.set_original(content);
        indicator.update(content);

        assert!(!indicator.has_changes());
        assert_eq!(indicator.changed_lines().len(), 0);
    }

    #[test]
    fn test_modification_detected() {
        let mut indicator = DiffIndicator::new();
        indicator.set_original("line1\nline2\nline3");
        indicator.update("line1\nmodified\nline3");

        assert!(indicator.has_changes());
        let changes = indicator.changed_lines();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0], (1, LineChange::Modified));
    }

    #[test]
    fn test_line_added() {
        let mut indicator = DiffIndicator::new();
        indicator.set_original("line1\nline2");
        indicator.update("line1\nline2\nline3");

        assert!(indicator.has_changes());
        let changes = indicator.changed_lines();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0], (2, LineChange::Added));
    }

    #[test]
    fn test_line_deleted() {
        let mut indicator = DiffIndicator::new();
        indicator.set_original("line1\nline2\nline3");
        indicator.update("line1\nline3");

        // Simple algorithm: line2 -> line3 is Modified, line3 is Deleted
        assert!(indicator.has_changes());
        let changes = indicator.changed_lines();
        // With simple line-by-line diff: line1 unchanged, line2 modified (shows as line3 now), line3 deleted
        assert_eq!(changes.len(), 2);
        assert_eq!(indicator.get_change(0), LineChange::Unchanged);
        assert_eq!(indicator.get_change(1), LineChange::Modified); // line2 -> line3
        assert_eq!(indicator.get_change(2), LineChange::Deleted);   // line3 removed from end
    }

    #[test]
    fn test_clear_after_save() {
        let mut indicator = DiffIndicator::new();
        indicator.set_original("line1\nline2");
        indicator.update("line1\nmodified");

        assert!(indicator.has_changes());

        // Simulate save - reset original and clear
        indicator.set_original("line1\nmodified");
        indicator.update("line1\nmodified");

        assert!(!indicator.has_changes());
    }

    #[test]
    fn test_get_change_out_of_bounds() {
        let indicator = DiffIndicator::new();
        assert_eq!(indicator.get_change(100), LineChange::Unchanged);
    }

    #[test]
    fn test_multiple_changes() {
        let mut indicator = DiffIndicator::new();
        indicator.set_original("line1\nline2\nline3\nline4");
        indicator.update("new\nline2\nmodified\nline4\nadded");

        let changes = indicator.changed_lines();
        assert_eq!(changes.len(), 3);

        // Line 0: modified (line1 -> new)
        assert_eq!(indicator.get_change(0), LineChange::Modified);
        // Line 1: unchanged
        assert_eq!(indicator.get_change(1), LineChange::Unchanged);
        // Line 2: modified
        assert_eq!(indicator.get_change(2), LineChange::Modified);
        // Line 4: added
        assert_eq!(indicator.get_change(4), LineChange::Added);
    }

    #[test]
    fn test_empty_content() {
        let mut indicator = DiffIndicator::new();
        indicator.set_original("");
        indicator.update("");

        assert!(!indicator.has_changes());
    }

    #[test]
    fn test_empty_to_content() {
        let mut indicator = DiffIndicator::new();
        indicator.set_original("");
        indicator.update("new line");

        assert!(indicator.has_changes());
        assert_eq!(indicator.get_change(0), LineChange::Added);
    }
}
