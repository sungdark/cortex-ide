/// Configuration for line rendering
#[derive(Debug, Clone)]
pub struct LineRenderConfig {
    /// Font size in pixels
    pub font_size: f32,
    /// Line height in pixels
    pub line_height: f32,
    /// Visible viewport height in pixels
    pub viewport_height: f32,
    /// Scroll offset in pixels
    pub scroll_offset: f32,
}

impl Default for LineRenderConfig {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            line_height: 20.0,
            viewport_height: 600.0,
            scroll_offset: 0.0,
        }
    }
}

/// Calculates which lines should be rendered
pub struct LineRenderer {
    config: LineRenderConfig,
}

impl LineRenderer {
    pub fn new(config: LineRenderConfig) -> Self {
        Self { config }
    }

    /// Calculate first visible line index (0-based)
    pub fn first_visible_line(&self) -> usize {
        (self.config.scroll_offset / self.config.line_height) as usize
    }

    /// Calculate last visible line index (inclusive)
    pub fn last_visible_line(&self, total_lines: usize) -> usize {
        let visible_count = (self.config.viewport_height / self.config.line_height).ceil() as usize;
        (self.first_visible_line() + visible_count).min(total_lines.saturating_sub(1))
    }

    /// Get visible line range
    pub fn visible_range(&self, total_lines: usize) -> std::ops::Range<usize> {
        let first = self.first_visible_line();
        let last = self.last_visible_line(total_lines);
        first..(last + 1)
    }

    /// Calculate Y position for a line
    pub fn line_y(&self, line_index: usize) -> f32 {
        line_index as f32 * self.config.line_height - self.config.scroll_offset
    }

    /// Check if a line is visible
    pub fn is_line_visible(&self, line_index: usize, total_lines: usize) -> bool {
        self.visible_range(total_lines).contains(&line_index)
    }

    /// Update scroll offset
    pub fn set_scroll_offset(&mut self, offset: f32) {
        self.config.scroll_offset = offset.max(0.0);
    }

    /// Update viewport height
    pub fn set_viewport_height(&mut self, height: f32) {
        self.config.viewport_height = height.max(100.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_visible_range() {
        let renderer = LineRenderer::new(LineRenderConfig {
            viewport_height: 200.0,
            line_height: 20.0,
            scroll_offset: 0.0,
            font_size: 14.0,
        });
        let range = renderer.visible_range(100);
        assert_eq!(range.start, 0);
        assert!(range.end >= 10);
    }

    #[test]
    fn test_scroll() {
        let renderer = LineRenderer::new(LineRenderConfig {
            viewport_height: 200.0,
            line_height: 20.0,
            scroll_offset: 40.0, // scrolled 2 lines
            font_size: 14.0,
        });
        let range = renderer.visible_range(100);
        assert!(range.start >= 2); // first visible should be >= 2
    }
}
