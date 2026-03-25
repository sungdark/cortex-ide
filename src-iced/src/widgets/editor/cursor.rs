//! Cursor state management with blink animation

use std::time::{Duration, Instant};

/// Cursor blink state for animation
#[derive(Debug, Clone)]
pub struct CursorState {
    /// Whether cursor is currently visible (for blink effect)
    pub visible: bool,
    /// Time of last blink toggle
    last_toggle: Instant,
    /// Blink interval in milliseconds
    blink_interval_ms: u64,
}

impl Default for CursorState {
    fn default() -> Self {
        Self {
            visible: true,
            last_toggle: Instant::now(),
            blink_interval_ms: 530, // VS Code default
        }
    }
}

impl CursorState {
    /// Create a new cursor state
    pub fn new() -> Self {
        Self::default()
    }

    /// Create cursor state with custom blink interval
    pub fn with_interval(interval_ms: u64) -> Self {
        Self {
            visible: true,
            last_toggle: Instant::now(),
            blink_interval_ms: interval_ms,
        }
    }

    /// Update blink state - call this on each frame
    pub fn update(&mut self) {
        let elapsed = self.last_toggle.elapsed();
        if elapsed >= Duration::from_millis(self.blink_interval_ms) {
            self.visible = !self.visible;
            self.last_toggle = Instant::now();
        }
    }

    /// Reset blink to visible state (call on user input)
    pub fn reset(&mut self) {
        self.visible = true;
        self.last_toggle = Instant::now();
    }

    /// Force cursor visible
    pub fn show(&mut self) {
        self.visible = true;
    }

    /// Force cursor hidden
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Get blink interval
    pub fn blink_interval(&self) -> Duration {
        Duration::from_millis(self.blink_interval_ms)
    }

    /// Set blink interval
    pub fn set_blink_interval(&mut self, interval_ms: u64) {
        self.blink_interval_ms = interval_ms;
    }

    /// Disable blinking (always visible)
    pub fn disable_blink(&mut self) {
        self.blink_interval_ms = u64::MAX;
    }
}

/// Selection range for rendering
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    /// Start line
    pub start_line: usize,
    /// Start column
    pub start_column: usize,
    /// End line
    pub end_line: usize,
    /// End column
    pub end_column: usize,
}

impl Selection {
    /// Create a new selection range
    pub fn new(start_line: usize, start_column: usize, end_line: usize, end_column: usize) -> Self {
        Self {
            start_line,
            start_column,
            end_line,
            end_column,
        }
    }

    /// Check if a position is within the selection
    pub fn contains(&self, line: usize, column: usize) -> bool {
        if line < self.start_line || line > self.end_line {
            return false;
        }
        if line == self.start_line && column < self.start_column {
            return false;
        }
        if line == self.end_line && column >= self.end_column {
            return false;
        }
        true
    }

    /// Check if selection spans multiple lines
    pub fn is_multiline(&self) -> bool {
        self.start_line != self.end_line
    }

    /// Get selection as a normalized range (start <= end)
    pub fn normalized(&self) -> Self {
        if self.start_line < self.end_line
            || (self.start_line == self.end_line && self.start_column <= self.end_column)
        {
            *self
        } else {
            Self {
                start_line: self.end_line,
                start_column: self.end_column,
                end_line: self.start_line,
                end_column: self.start_column,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor_state_default() {
        let cursor = CursorState::default();
        assert!(cursor.visible);
        assert_eq!(cursor.blink_interval_ms, 530);
    }

    #[test]
    fn test_cursor_state_with_interval() {
        let cursor = CursorState::with_interval(1000);
        assert_eq!(cursor.blink_interval_ms, 1000);
    }

    #[test]
    fn test_cursor_reset() {
        let mut cursor = CursorState::new();
        cursor.visible = false;
        cursor.reset();
        assert!(cursor.visible);
    }

    #[test]
    fn test_selection_contains() {
        let sel = Selection::new(0, 0, 0, 5);
        assert!(sel.contains(0, 0));
        assert!(sel.contains(0, 3));
        assert!(!sel.contains(0, 5)); // end is exclusive
        assert!(!sel.contains(1, 0));
    }

    #[test]
    fn test_selection_multiline() {
        let sel = Selection::new(0, 0, 2, 5);
        assert!(sel.is_multiline());

        let sel_single = Selection::new(0, 0, 0, 5);
        assert!(!sel_single.is_multiline());
    }

    #[test]
    fn test_selection_normalized() {
        let sel = Selection::new(2, 5, 0, 0);
        let norm = sel.normalized();
        assert_eq!(norm.start_line, 0);
        assert_eq!(norm.start_column, 0);
        assert_eq!(norm.end_line, 2);
        assert_eq!(norm.end_column, 5);
    }
}
