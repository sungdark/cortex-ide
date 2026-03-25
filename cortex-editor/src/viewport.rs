//! Viewport state for tracking visible area and scrolling behavior.
//!
//! This module provides the `Viewport` struct for managing scroll state,
//! visible line/column ranges, and cursor visibility calculations.

/// Viewport state for the editor.
///
/// Tracks scroll offsets, visible dimensions, and provides methods
/// for calculating visible ranges and ensuring cursor visibility.
#[derive(Debug, Clone)]
pub struct Viewport {
    /// Horizontal scroll offset in pixels
    pub scroll_x: f32,
    /// Vertical scroll offset in pixels
    pub scroll_y: f32,
    /// Visible width in pixels
    pub width: f32,
    /// Visible height in pixels
    pub height: f32,
    /// Line height in pixels
    pub line_height: f32,
    /// Character width in pixels (monospace assumption)
    pub char_width: f32,
    /// Right margin in pixels
    pub margin_right: f32,
    /// Bottom margin in pixels
    pub margin_bottom: f32,
}

impl Viewport {
    /// Create a new viewport with the given dimensions.
    ///
    /// # Arguments
    /// * `width` - Visible width in pixels
    /// * `height` - Visible height in pixels
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            scroll_x: 0.0,
            scroll_y: 0.0,
            width,
            height,
            line_height: 20.0,
            char_width: 9.0, // Approximate for 14px monospace
            margin_right: 50.0,
            margin_bottom: 20.0,
        }
    }

    /// Get first visible line (0-based).
    ///
    /// Returns the line index of the topmost visible line.
    pub fn first_visible_line(&self) -> usize {
        (self.scroll_y / self.line_height).floor() as usize
    }

    /// Get last visible line (inclusive, 0-based).
    ///
    /// Returns the line index of the bottommost visible line.
    pub fn last_visible_line(&self) -> usize {
        let lines_visible = (self.height / self.line_height).ceil() as usize;
        self.first_visible_line() + lines_visible
    }

    /// Get first visible column (0-based).
    ///
    /// Returns the column index of the leftmost visible column.
    pub fn first_visible_column(&self) -> usize {
        (self.scroll_x / self.char_width).floor() as usize
    }

    /// Get last visible column (inclusive).
    ///
    /// Returns the column index of the rightmost visible column.
    pub fn last_visible_column(&self) -> usize {
        let cols_visible = (self.width / self.char_width).ceil() as usize;
        self.first_visible_column() + cols_visible
    }

    /// Ensure cursor is visible by adjusting scroll.
    ///
    /// Scrolls the viewport to make the given cursor position visible.
    ///
    /// # Arguments
    /// * `line` - Cursor line (0-based)
    /// * `column` - Cursor column (0-based)
    pub fn scroll_to_cursor(&mut self, line: usize, column: usize) {
        let cursor_y = line as f32 * self.line_height;
        let cursor_x = column as f32 * self.char_width;

        // Vertical scrolling
        if cursor_y < self.scroll_y {
            self.scroll_y = cursor_y;
        } else if cursor_y + self.line_height > self.scroll_y + self.height - self.margin_bottom {
            self.scroll_y = cursor_y + self.line_height - self.height + self.margin_bottom;
        }

        // Horizontal scrolling
        if cursor_x < self.scroll_x {
            self.scroll_x = cursor_x;
        } else if cursor_x > self.scroll_x + self.width - self.margin_right {
            self.scroll_x = cursor_x - self.width + self.margin_right;
        }

        // Clamp to non-negative
        self.scroll_x = self.scroll_x.max(0.0);
        self.scroll_y = self.scroll_y.max(0.0);
    }

    /// Calculate maximum vertical scroll based on content.
    ///
    /// # Arguments
    /// * `total_lines` - Total number of lines in the document
    pub fn max_scroll_y(&self, total_lines: usize) -> f32 {
        let content_height = total_lines as f32 * self.line_height;
        (content_height - self.height).max(0.0)
    }

    /// Set scroll with clamping to valid range.
    ///
    /// # Arguments
    /// * `x` - Horizontal scroll offset
    /// * `y` - Vertical scroll offset
    /// * `total_lines` - Total lines in document (for clamping)
    pub fn set_scroll(&mut self, x: f32, y: f32, total_lines: usize) {
        self.scroll_x = x.max(0.0);
        self.scroll_y = y.clamp(0.0, self.max_scroll_y(total_lines));
    }

    /// Update viewport dimensions.
    ///
    /// # Arguments
    /// * `width` - New visible width
    /// * `height` - New visible height
    pub fn resize(&mut self, width: f32, height: f32) {
        self.width = width.max(100.0);
        self.height = height.max(100.0);
    }

    /// Calculate pixel position for a cursor relative to viewport.
    ///
    /// Returns (x, y) in viewport-relative coordinates.
    ///
    /// # Arguments
    /// * `line` - Cursor line (0-based)
    /// * `column` - Cursor column (0-based)
    pub fn cursor_position(&self, line: usize, column: usize) -> (f32, f32) {
        let x = column as f32 * self.char_width;
        let y = line as f32 * self.line_height;
        (x - self.scroll_x, y - self.scroll_y)
    }

    /// Check if a given line is visible in the viewport.
    ///
    /// # Arguments
    /// * `line` - Line to check (0-based)
    pub fn is_line_visible(&self, line: usize) -> bool {
        line >= self.first_visible_line() && line <= self.last_visible_line()
    }

    /// Check if a given column is visible in the viewport.
    ///
    /// # Arguments
    /// * `column` - Column to check (0-based)
    pub fn is_column_visible(&self, column: usize) -> bool {
        column >= self.first_visible_column() && column <= self.last_visible_column()
    }

    /// Get the number of fully visible lines.
    pub fn fully_visible_lines(&self) -> usize {
        (self.height / self.line_height).floor() as usize
    }

    /// Get the number of fully visible columns.
    pub fn fully_visible_columns(&self) -> usize {
        (self.width / self.char_width).floor() as usize
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self::new(800.0, 600.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let viewport = Viewport::new(800.0, 600.0);
        assert_eq!(viewport.width, 800.0);
        assert_eq!(viewport.height, 600.0);
        assert_eq!(viewport.scroll_x, 0.0);
        assert_eq!(viewport.scroll_y, 0.0);
    }

    #[test]
    fn test_visible_lines() {
        let viewport = Viewport::new(800.0, 400.0);
        // Default should start at line 0
        assert_eq!(viewport.first_visible_line(), 0);
        // With height 400 and line_height 20, we can see 20 lines
        assert!(viewport.last_visible_line() >= 20);
    }

    #[test]
    fn test_visible_columns() {
        let viewport = Viewport::new(800.0, 600.0);
        // Default should start at column 0
        assert_eq!(viewport.first_visible_column(), 0);
        // With width 800 and char_width 9, we can see ~89 columns
        assert!(viewport.last_visible_column() >= 88);
    }

    #[test]
    fn test_scroll_to_cursor_down() {
        let mut viewport = Viewport::new(800.0, 200.0);
        // Scroll to line 50 (should scroll down)
        viewport.scroll_to_cursor(50, 0);
        assert!(viewport.scroll_y > 0.0);
        // Should scroll to show the line
        let cursor_y = 50.0 * viewport.line_height;
        assert!(viewport.scroll_y <= cursor_y);
    }

    #[test]
    fn test_scroll_to_cursor_up() {
        let mut viewport = Viewport::new(800.0, 200.0);
        // Start scrolled down
        viewport.scroll_y = 400.0;
        // Scroll to line 0 (should scroll up)
        viewport.scroll_to_cursor(0, 0);
        assert_eq!(viewport.scroll_y, 0.0);
    }

    #[test]
    fn test_max_scroll() {
        let viewport = Viewport::new(800.0, 200.0);
        let max = viewport.max_scroll_y(100);
        // 100 lines * 20px = 2000px content, minus viewport 200px = 1800px max scroll
        assert!((max - 1800.0).abs() < 0.1);
    }

    #[test]
    fn test_max_scroll_small_content() {
        let viewport = Viewport::new(800.0, 600.0);
        let max = viewport.max_scroll_y(10);
        // 10 lines * 20px = 200px content, smaller than viewport, so max scroll is 0
        assert_eq!(max, 0.0);
    }

    #[test]
    fn test_set_scroll_clamped() {
        let mut viewport = Viewport::new(800.0, 200.0);
        viewport.set_scroll(0.0, 5000.0, 100);
        // Should clamp to max_scroll_y (1800.0)
        assert!((viewport.scroll_y - 1800.0).abs() < 0.1);
    }

    #[test]
    fn test_set_scroll_negative() {
        let mut viewport = Viewport::new(800.0, 200.0);
        viewport.set_scroll(-100.0, -50.0, 100);
        assert_eq!(viewport.scroll_x, 0.0);
        assert_eq!(viewport.scroll_y, 0.0);
    }

    #[test]
    fn test_resize() {
        let mut viewport = Viewport::new(800.0, 600.0);
        viewport.resize(1024.0, 768.0);
        assert_eq!(viewport.width, 1024.0);
        assert_eq!(viewport.height, 768.0);
    }

    #[test]
    fn test_resize_minimum() {
        let mut viewport = Viewport::new(800.0, 600.0);
        viewport.resize(50.0, 50.0);
        assert_eq!(viewport.width, 100.0); // Minimum 100
        assert_eq!(viewport.height, 100.0); // Minimum 100
    }

    #[test]
    fn test_cursor_position() {
        let viewport = Viewport::new(800.0, 600.0);
        let (x, y) = viewport.cursor_position(10, 20);
        // At origin scroll, position should be absolute
        assert!((x - 180.0).abs() < 0.1); // 20 * 9
        assert!((y - 200.0).abs() < 0.1); // 10 * 20
    }

    #[test]
    fn test_cursor_position_with_scroll() {
        let mut viewport = Viewport::new(800.0, 600.0);
        viewport.scroll_x = 90.0; // Scroll 10 columns
        viewport.scroll_y = 200.0; // Scroll 10 lines
        let (x, y) = viewport.cursor_position(15, 25);
        // Should be relative to scroll
        assert!((x - 135.0).abs() < 0.1); // 25*9 - 90
        assert!((y - 100.0).abs() < 0.1); // 15*20 - 200
    }

    #[test]
    fn test_is_line_visible() {
        let viewport = Viewport::new(800.0, 400.0);
        assert!(viewport.is_line_visible(0));
        assert!(viewport.is_line_visible(10));
        assert!(!viewport.is_line_visible(100));
    }

    #[test]
    fn test_is_column_visible() {
        let viewport = Viewport::new(800.0, 600.0);
        assert!(viewport.is_column_visible(0));
        assert!(viewport.is_column_visible(50));
        assert!(!viewport.is_column_visible(200));
    }

    #[test]
    fn test_fully_visible_lines() {
        let viewport = Viewport::new(800.0, 400.0);
        // 400px / 20px per line = 20 lines fully visible
        assert_eq!(viewport.fully_visible_lines(), 20);
    }

    #[test]
    fn test_default() {
        let viewport = Viewport::default();
        assert_eq!(viewport.width, 800.0);
        assert_eq!(viewport.height, 600.0);
    }
}
