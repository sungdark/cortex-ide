//! Gutter (line numbers area) configuration and calculations.
//!
//! This module provides geometry and formatting logic for the editor gutter,
//! including line number display and marker positions. Rendering is handled
//! by the UI layer (Iced widget).

/// Gutter configuration
#[derive(Debug, Clone)]
pub struct GutterConfig {
    /// Gutter width in pixels
    pub width: f32,
    /// Padding around line numbers
    pub line_number_padding: f32,
    /// Width of separator line between gutter and content
    pub separator_width: f32,
}

impl Default for GutterConfig {
    fn default() -> Self {
        Self {
            width: 50.0,
            line_number_padding: 10.0,
            separator_width: 1.0,
        }
    }
}

impl GutterConfig {
    /// Create a new gutter config with a specific width
    pub fn new(width: f32) -> Self {
        Self {
            width,
            ..Default::default()
        }
    }

    /// Get the content area width (excluding separator)
    pub fn content_width(&self) -> f32 {
        self.width - self.separator_width
    }

    /// Get the x position where content starts (after gutter)
    pub fn content_start_x(&self) -> f32 {
        self.width
    }
}

/// Line number utilities
pub struct LineNumbers;

impl LineNumbers {
    /// Calculate line number width needed for a number of lines.
    ///
    /// Returns the minimum gutter width required to display all line numbers
    /// from 1 to `total_lines`.
    ///
    /// # Arguments
    /// * `total_lines` - Total number of lines in the document
    /// * `char_width` - Width of a single digit character in pixels
    ///
    /// # Example
    /// ```
    /// use cortex_editor::gutter::LineNumbers;
    ///
    /// // 100 lines needs 3 digits
    /// let width = LineNumbers::width_for_lines(100, 8.0);
    /// assert_eq!(width, 24.0); // 3 digits * 8px
    /// ```
    pub fn width_for_lines(total_lines: usize, char_width: f32) -> f32 {
        if total_lines == 0 {
            return char_width; // At least show "1"
        }

        let digit_count = Self::digit_count(total_lines);
        digit_count as f32 * char_width
    }

    /// Get line number string for a line (1-indexed for display).
    ///
    /// # Arguments
    /// * `line` - 0-indexed line number
    ///
    /// # Example
    /// ```
    /// use cortex_editor::gutter::LineNumbers;
    ///
    /// assert_eq!(LineNumbers::display_number(0), "1");
    /// assert_eq!(LineNumbers::display_number(9), "10");
    /// ```
    pub fn display_number(line: usize) -> String {
        (line + 1).to_string()
    }

    /// Get line number rectangle for rendering.
    ///
    /// Returns (x, y, width, height) tuple for the clickable/drawable area
    /// of a line number in the gutter.
    ///
    /// # Arguments
    /// * `line` - 0-indexed line number
    /// * `y` - Y position of the line in the viewport
    /// * `height` - Height of the line
    /// * `config` - Gutter configuration
    pub fn number_rect(
        _line: usize,
        y: f32,
        height: f32,
        config: &GutterConfig,
    ) -> (f32, f32, f32, f32) {
        (
            config.separator_width, // x: start after separator
            y,                      // y: line position
            config.content_width(), // width: available gutter content width
            height,                 // height: line height
        )
    }

    /// Calculate the number of digits needed to display a number.
    fn digit_count(n: usize) -> usize {
        if n == 0 {
            return 1;
        }
        (n as f64).log10().floor() as usize + 1
    }
}

/// Gutter markers (breakpoints, diagnostics, etc.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GutterMarker {
    /// No marker
    None,
    /// Breakpoint indicator
    Breakpoint,
    /// Error diagnostic indicator
    DiagnosticError,
    /// Warning diagnostic indicator
    DiagnosticWarning,
    /// Fold indicator (true = folded, false = expanded)
    FoldIndicator(bool),
}

impl Default for GutterMarker {
    fn default() -> Self {
        Self::None
    }
}

impl GutterMarker {
    /// Check if this marker is visible (non-none)
    pub fn is_visible(&self) -> bool {
        !matches!(self, Self::None)
    }

    /// Check if this marker is clickable
    pub fn is_clickable(&self) -> bool {
        matches!(self, Self::Breakpoint | Self::FoldIndicator(_) | Self::None)
    }
}

/// Gutter state for a line
#[derive(Debug, Clone)]
pub struct GutterLine {
    /// 0-indexed line number
    pub line_number: usize,
    /// Current marker on this line
    pub marker: GutterMarker,
}

impl Default for GutterLine {
    fn default() -> Self {
        Self {
            line_number: 0,
            marker: GutterMarker::None,
        }
    }
}

impl GutterLine {
    /// Create a new gutter line
    pub fn new(line_number: usize) -> Self {
        Self {
            line_number,
            marker: GutterMarker::None,
        }
    }

    /// Create a gutter line with a marker
    pub fn with_marker(line_number: usize, marker: GutterMarker) -> Self {
        Self {
            line_number,
            marker,
        }
    }

    /// Get the display string for this line number
    pub fn display_number(&self) -> String {
        LineNumbers::display_number(self.line_number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gutter_config_default() {
        let config = GutterConfig::default();
        assert_eq!(config.width, 50.0);
        assert_eq!(config.line_number_padding, 10.0);
        assert_eq!(config.separator_width, 1.0);
    }

    #[test]
    fn test_gutter_config_content_width() {
        let config = GutterConfig::default();
        assert_eq!(config.content_width(), 49.0);
    }

    #[test]
    fn test_line_numbers_width_for_lines() {
        // Single digit (1-9)
        assert_eq!(LineNumbers::width_for_lines(5, 8.0), 8.0);

        // Two digits (10-99)
        assert_eq!(LineNumbers::width_for_lines(50, 8.0), 16.0);

        // Three digits (100-999)
        assert_eq!(LineNumbers::width_for_lines(100, 8.0), 24.0);
        assert_eq!(LineNumbers::width_for_lines(999, 8.0), 24.0);

        // Four digits (1000-9999)
        assert_eq!(LineNumbers::width_for_lines(1000, 8.0), 32.0);

        // Zero lines - still show room for line "1"
        assert_eq!(LineNumbers::width_for_lines(0, 8.0), 8.0);
    }

    #[test]
    fn test_line_numbers_display_number() {
        assert_eq!(LineNumbers::display_number(0), "1");
        assert_eq!(LineNumbers::display_number(9), "10");
        assert_eq!(LineNumbers::display_number(99), "100");
        assert_eq!(LineNumbers::display_number(999), "1000");
    }

    #[test]
    fn test_line_numbers_number_rect() {
        let config = GutterConfig::default();
        let (x, y, width, height) = LineNumbers::number_rect(0, 100.0, 20.0, &config);

        assert_eq!(x, 1.0); // separator width
        assert_eq!(y, 100.0);
        assert_eq!(width, 49.0); // content width
        assert_eq!(height, 20.0);
    }

    #[test]
    fn test_gutter_marker_visibility() {
        assert!(!GutterMarker::None.is_visible());
        assert!(GutterMarker::Breakpoint.is_visible());
        assert!(GutterMarker::DiagnosticError.is_visible());
        assert!(GutterMarker::DiagnosticWarning.is_visible());
        assert!(GutterMarker::FoldIndicator(true).is_visible());
    }

    #[test]
    fn test_gutter_marker_clickable() {
        assert!(GutterMarker::None.is_clickable());
        assert!(GutterMarker::Breakpoint.is_clickable());
        assert!(!GutterMarker::DiagnosticError.is_clickable());
        assert!(!GutterMarker::DiagnosticWarning.is_clickable());
        assert!(GutterMarker::FoldIndicator(true).is_clickable());
    }

    #[test]
    fn test_gutter_line_default() {
        let line = GutterLine::default();
        assert_eq!(line.line_number, 0);
        assert_eq!(line.marker, GutterMarker::None);
    }

    #[test]
    fn test_gutter_line_new() {
        let line = GutterLine::new(42);
        assert_eq!(line.line_number, 42);
        assert_eq!(line.marker, GutterMarker::None);
    }

    #[test]
    fn test_gutter_line_with_marker() {
        let line = GutterLine::with_marker(10, GutterMarker::Breakpoint);
        assert_eq!(line.line_number, 10);
        assert_eq!(line.marker, GutterMarker::Breakpoint);
    }

    #[test]
    fn test_gutter_line_display_number() {
        let line = GutterLine::new(9);
        assert_eq!(line.display_number(), "10");
    }
}
