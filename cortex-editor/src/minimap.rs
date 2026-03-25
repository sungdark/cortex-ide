//! Minimap rendering structure for the editor.
//!
//! This module provides the `Minimap` struct for calculating minimap geometry
//! and position mappings without actual pixel rendering.

/// Minimap configuration.
#[derive(Debug, Clone, Copy)]
pub struct MinimapConfig {
    /// Minimap width in pixels.
    pub width: f32,
    /// Height of each minimap line in pixels.
    pub line_height: f32,
    /// Height of the visible region indicator in pixels (minimum).
    pub visible_region_min_height: f32,
}

impl Default for MinimapConfig {
    fn default() -> Self {
        Self {
            width: 100.0,
            line_height: 3.0,
            visible_region_min_height: 30.0,
        }
    }
}

/// Minimap state for tracking viewport position and scale.
///
/// Provides calculations for:
/// - Visible region position and size in the minimap
/// - Click-to-scroll position mapping
/// - Scale ratios between editor and minimap
#[derive(Debug, Clone)]
pub struct Minimap {
    config: MinimapConfig,
}

impl Minimap {
    /// Create a new minimap with the given configuration.
    pub fn new(config: MinimapConfig) -> Self {
        Self { config }
    }

    /// Create a minimap with default configuration.
    pub fn with_defaults() -> Self {
        Self::new(MinimapConfig::default())
    }

    /// Get the minimap width in pixels.
    pub fn width(&self) -> f32 {
        self.config.width
    }

    /// Get the minimap line height in pixels.
    pub fn line_height(&self) -> f32 {
        self.config.line_height
    }

    /// Calculate the total minimap height given total lines.
    ///
    /// # Arguments
    /// * `total_lines` - Total number of lines in the document
    pub fn total_height(&self, total_lines: usize) -> f32 {
        total_lines as f32 * self.config.line_height
    }

    /// Calculate the scale ratio (minimap pixels per editor pixel).
    ///
    /// This is the ratio of minimap height to total content height.
    ///
    /// # Arguments
    /// * `total_content_height` - Total content height in editor pixels
    /// * `minimap_height` - Available height for minimap in pixels
    pub fn scale_ratio(&self, total_content_height: f32, minimap_height: f32) -> f32 {
        if total_content_height <= 0.0 {
            return 1.0;
        }
        minimap_height / total_content_height
    }

    /// Calculate the visible region Y position in minimap coordinates.
    ///
    /// This determines where the viewport indicator should be positioned
    /// within the minimap.
    ///
    /// # Arguments
    /// * `scroll_y` - Current vertical scroll offset in editor pixels
    /// * `total_content_height` - Total content height in editor pixels
    /// * `minimap_height` - Available height for minimap in pixels
    ///
    /// # Returns
    /// Y position in minimap pixels from the top
    pub fn viewport_y(&self, scroll_y: f32, total_content_height: f32, minimap_height: f32) -> f32 {
        if total_content_height <= 0.0 {
            return 0.0;
        }
        let ratio = scroll_y / total_content_height;
        ratio * minimap_height
    }

    /// Calculate the visible region height in minimap pixels.
    ///
    /// This determines how tall the viewport indicator should be.
    /// Has a minimum height to ensure the indicator is always visible.
    ///
    /// # Arguments
    /// * `viewport_height` - Editor viewport height in pixels
    /// * `total_content_height` - Total content height in editor pixels
    /// * `minimap_height` - Available height for minimap in pixels
    ///
    /// # Returns
    /// Height of visible region indicator in minimap pixels
    pub fn viewport_height(
        &self,
        viewport_height: f32,
        total_content_height: f32,
        minimap_height: f32,
    ) -> f32 {
        if total_content_height <= 0.0 {
            return minimap_height;
        }
        let ratio = viewport_height / total_content_height;
        let calculated_height = ratio * minimap_height;
        calculated_height.max(self.config.visible_region_min_height).min(minimap_height)
    }

    /// Convert a minimap click Y position to a scroll position.
    ///
    /// Calculates the target scroll position so that the clicked location
    /// becomes centered in the viewport.
    ///
    /// # Arguments
    /// * `click_y` - Y position clicked in minimap pixels
    /// * `total_content_height` - Total content height in editor pixels
    /// * `viewport_height` - Editor viewport height in pixels
    /// * `minimap_height` - Available height for minimap in pixels
    ///
    /// # Returns
    /// Target scroll Y position in editor pixels (clamped to valid range)
    pub fn click_to_scroll(
        &self,
        click_y: f32,
        total_content_height: f32,
        viewport_height: f32,
        minimap_height: f32,
    ) -> f32 {
        if total_content_height <= 0.0 || minimap_height <= 0.0 {
            return 0.0;
        }

        // Calculate the ratio of click position to minimap height
        let click_ratio = click_y / minimap_height;

        // Calculate target position in content (centered)
        let target_y = click_ratio * total_content_height;

        // Center the viewport on this position
        let centered_scroll = target_y - viewport_height / 2.0;

        // Clamp to valid range
        let max_scroll = (total_content_height - viewport_height).max(0.0);
        centered_scroll.clamp(0.0, max_scroll)
    }

    /// Convert a line number to minimap Y position.
    ///
    /// # Arguments
    /// * `line` - Line number (0-based)
    /// * `total_lines` - Total lines in document
    /// * `minimap_height` - Available height for minimap in pixels
    pub fn line_to_y(&self, line: usize, total_lines: usize, minimap_height: f32) -> f32 {
        if total_lines == 0 {
            return 0.0;
        }
        let ratio = line as f32 / total_lines as f32;
        ratio * minimap_height
    }

    /// Convert a minimap Y position to line number.
    ///
    /// # Arguments
    /// * `y` - Y position in minimap pixels
    /// * `total_lines` - Total lines in document
    /// * `minimap_height` - Available height for minimap in pixels
    ///
    /// # Returns
    /// Line number (0-based) closest to the Y position
    pub fn y_to_line(&self, y: f32, total_lines: usize, minimap_height: f32) -> usize {
        if minimap_height <= 0.0 {
            return 0;
        }
        let ratio = y / minimap_height;
        let line = (ratio * total_lines as f32).floor() as usize;
        line.min(total_lines.saturating_sub(1))
    }

    /// Check if a given line should have a visible marker in the minimap.
    ///
    /// This accounts for minimap line density - if the minimap is smaller
    /// than total lines, multiple lines may share the same minimap row.
    ///
    /// # Arguments
    /// * `line` - Line number (0-based)
    /// * `total_lines` - Total lines in document
    /// * `minimap_height` - Available height for minimap in pixels
    pub fn is_line_visible_in_minimap(
        &self,
        line: usize,
        total_lines: usize,
        minimap_height: f32,
    ) -> bool {
        if total_lines == 0 {
            return false;
        }

        // Calculate the Y range this line occupies in the minimap
        let line_start_y = line as f32 * self.config.line_height;
        let _line_end_y = line_start_y + self.config.line_height;

        // Check if this range fits within minimap height
        line_start_y < minimap_height
    }

    /// Calculate the visible line range in the minimap for a given viewport.
    ///
    /// # Arguments
    /// * `scroll_y` - Current scroll Y in editor pixels
    /// * `viewport_height` - Editor viewport height in pixels
    /// * `line_height` - Editor line height in pixels
    /// * `total_lines` - Total lines in document
    ///
    /// # Returns
    /// Range of line numbers visible in the editor viewport
    pub fn visible_line_range(
        &self,
        scroll_y: f32,
        viewport_height: f32,
        line_height: f32,
        total_lines: usize,
    ) -> std::ops::Range<usize> {
        if line_height <= 0.0 {
            return 0..0;
        }
        let first = (scroll_y / line_height).floor() as usize;
        let count = (viewport_height / line_height).ceil() as usize;
        let last = (first + count).min(total_lines);
        first..last
    }

    /// Update the minimap configuration.
    pub fn set_config(&mut self, config: MinimapConfig) {
        self.config = config;
    }

    /// Get a reference to the current configuration.
    pub fn config(&self) -> &MinimapConfig {
        &self.config
    }
}

impl Default for Minimap {
    fn default() -> Self {
        Self::with_defaults()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = MinimapConfig::default();
        assert_eq!(config.width, 100.0);
        assert_eq!(config.line_height, 3.0);
        assert_eq!(config.visible_region_min_height, 30.0);
    }

    #[test]
    fn test_minimap_default() {
        let minimap = Minimap::default();
        assert_eq!(minimap.width(), 100.0);
        assert_eq!(minimap.line_height(), 3.0);
    }

    #[test]
    fn test_total_height() {
        let minimap = Minimap::default();
        // 100 lines * 3px per line = 300px
        assert_eq!(minimap.total_height(100), 300.0);
    }

    #[test]
    fn test_viewport_y_at_top() {
        let minimap = Minimap::default();
        // At scroll 0, viewport Y should be 0
        let y = minimap.viewport_y(0.0, 2000.0, 300.0);
        assert!((y - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_viewport_y_at_middle() {
        let minimap = Minimap::default();
        // At scroll 1000 (halfway through 2000 content), with 300px minimap
        let y = minimap.viewport_y(1000.0, 2000.0, 300.0);
        assert!((y - 150.0).abs() < 0.001);
    }

    #[test]
    fn test_viewport_y_at_bottom() {
        let minimap = Minimap::default();
        // At scroll equal to content height (minus viewport), should be at bottom
        let y = minimap.viewport_y(1800.0, 2000.0, 300.0);
        // 1800/2000 * 300 = 270
        assert!((y - 270.0).abs() < 0.001);
    }

    #[test]
    fn test_viewport_height_small_document() {
        let minimap = Minimap::default();
        // When content fits in viewport, indicator should be full height
        let height = minimap.viewport_height(600.0, 400.0, 300.0);
        // 600/400 > 1, so ratio capped at 1
        assert!((height - 300.0).abs() < 0.001);
    }

    #[test]
    fn test_viewport_height_large_document() {
        let minimap = Minimap::default();
        // When content is larger than viewport
        let height = minimap.viewport_height(200.0, 2000.0, 300.0);
        // 200/2000 * 300 = 30, which equals minimum
        assert!((height - 30.0).abs() < 0.001);
    }

    #[test]
    fn test_viewport_height_minimum() {
        let minimap = Minimap::default();
        // Very small viewport ratio should still return minimum
        let height = minimap.viewport_height(100.0, 10000.0, 300.0);
        // 100/10000 * 300 = 3, but minimum is 30
        assert!((height - 30.0).abs() < 0.001);
    }

    #[test]
    fn test_click_to_scroll_at_top() {
        let minimap = Minimap::default();
        // Click at top of minimap (y=0)
        let scroll = minimap.click_to_scroll(0.0, 2000.0, 400.0, 300.0);
        // Should scroll to near 0 (centered, so viewport center at 0)
        // Actually: target_y = 0, centered = 0 - 200 = -200, clamped to 0
        assert!((scroll - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_click_to_scroll_at_middle() {
        let minimap = Minimap::default();
        // Click at middle of minimap (y=150 for 300px height)
        let scroll = minimap.click_to_scroll(150.0, 2000.0, 400.0, 300.0);
        // Click ratio: 150/300 = 0.5
        // Target Y: 0.5 * 2000 = 1000
        // Centered: 1000 - 200 = 800
        assert!((scroll - 800.0).abs() < 0.001);
    }

    #[test]
    fn test_click_to_scroll_at_bottom() {
        let minimap = Minimap::default();
        // Click at bottom of minimap (y=300)
        let scroll = minimap.click_to_scroll(300.0, 2000.0, 400.0, 300.0);
        // Click ratio: 300/300 = 1.0
        // Target Y: 1.0 * 2000 = 2000
        // Centered: 2000 - 200 = 1800
        // Max scroll: 2000 - 400 = 1600
        // Result: min(1800, 1600) = 1600
        assert!((scroll - 1600.0).abs() < 0.001);
    }

    #[test]
    fn test_click_to_scroll_clamped() {
        let minimap = Minimap::default();
        // Click beyond minimap bounds (negative)
        let scroll = minimap.click_to_scroll(-50.0, 2000.0, 400.0, 300.0);
        assert!((scroll - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_scale_ratio() {
        let minimap = Minimap::default();
        // 300px minimap for 2000px content
        let ratio = minimap.scale_ratio(2000.0, 300.0);
        assert!((ratio - 0.15).abs() < 0.001);
    }

    #[test]
    fn test_line_to_y() {
        let minimap = Minimap::default();
        // Line 50 of 100 lines in 300px minimap
        let y = minimap.line_to_y(50, 100, 300.0);
        // 50/100 * 300 = 150
        assert!((y - 150.0).abs() < 0.001);
    }

    #[test]
    fn test_y_to_line() {
        let minimap = Minimap::default();
        // Y 150 in 300px minimap for 100 lines
        let line = minimap.y_to_line(150.0, 100, 300.0);
        assert_eq!(line, 50);
    }

    #[test]
    fn test_y_to_line_round_trip() {
        let minimap = Minimap::default();
        let total_lines = 100;
        let minimap_height = 300.0;

        for line in 0..total_lines {
            let y = minimap.line_to_y(line, total_lines, minimap_height);
            let back = minimap.y_to_line(y, total_lines, minimap_height);
            // Should be close to original line
            assert!(
                (back as i32 - line as i32).abs() <= 1,
                "Line {} -> y {} -> line {}",
                line,
                y,
                back
            );
        }
    }

    #[test]
    fn test_visible_line_range() {
        let minimap = Minimap::default();
        // At scroll 0, with viewport 400px and line_height 20px
        let range = minimap.visible_line_range(0.0, 400.0, 20.0, 100);
        assert_eq!(range.start, 0);
        assert!(range.end >= 20);

        // At scroll 400px (20 lines)
        let range = minimap.visible_line_range(400.0, 400.0, 20.0, 100);
        assert_eq!(range.start, 20);
        assert!(range.end >= 40);
    }

    #[test]
    fn test_visible_line_range_at_end() {
        let minimap = Minimap::default();
        // Near the end of a short document
        let range = minimap.visible_line_range(150.0, 400.0, 20.0, 50);
        // Start at line 7 (150/20 = 7.5)
        assert!(range.start >= 7);
        // Should not exceed total lines
        assert!(range.end <= 50);
    }

    #[test]
    fn test_edge_case_zero_content() {
        let minimap = Minimap::default();
        
        // Zero total content
        let y = minimap.viewport_y(0.0, 0.0, 300.0);
        assert_eq!(y, 0.0);
        
        let h = minimap.viewport_height(400.0, 0.0, 300.0);
        assert_eq!(h, 300.0);
        
        let scroll = minimap.click_to_scroll(150.0, 0.0, 400.0, 300.0);
        assert_eq!(scroll, 0.0);
    }

    #[test]
    fn test_edge_case_zero_minimap_height() {
        let minimap = Minimap::default();
        
        let scroll = minimap.click_to_scroll(150.0, 2000.0, 400.0, 0.0);
        assert_eq!(scroll, 0.0);
        
        let line = minimap.y_to_line(150.0, 100, 0.0);
        assert_eq!(line, 0);
    }

    #[test]
    fn test_custom_config() {
        let config = MinimapConfig {
            width: 150.0,
            line_height: 4.0,
            visible_region_min_height: 40.0,
        };
        let minimap = Minimap::new(config);
        assert_eq!(minimap.width(), 150.0);
        assert_eq!(minimap.line_height(), 4.0);
        
        // Test minimum height is respected
        let height = minimap.viewport_height(100.0, 10000.0, 400.0);
        assert!((height - 40.0).abs() < 0.001);
    }

    #[test]
    fn test_set_config() {
        let mut minimap = Minimap::default();
        let new_config = MinimapConfig {
            width: 200.0,
            line_height: 5.0,
            visible_region_min_height: 50.0,
        };
        minimap.set_config(new_config);
        assert_eq!(minimap.width(), 200.0);
    }
}
