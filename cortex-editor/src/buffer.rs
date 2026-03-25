use xi_rope::Rope;

/// Text buffer using xi-rope for O(log n) edits
pub struct RopeBuffer {
    rope: Rope,
    /// Cursor position (byte offset)
    cursor: usize,
}

impl RopeBuffer {
    pub fn new() -> Self {
        Self {
            rope: Rope::from(""),
            cursor: 0,
        }
    }

    pub fn from_text(text: &str) -> Self {
        Self {
            rope: Rope::from(text),
            cursor: 0,
        }
    }

    /// Insert text at cursor position
    pub fn insert(&mut self, text: &str) {
        self.rope.edit(self.cursor..self.cursor, text);
        self.cursor += text.len();
    }

    /// Delete n characters before cursor
    pub fn delete_back(&mut self, n: usize) {
        let start = self.cursor.saturating_sub(n);
        self.rope.edit(start..self.cursor, "");
        self.cursor = start;
    }

    /// Delete n characters after cursor
    pub fn delete_forward(&mut self, n: usize) {
        let end = (self.cursor + n).min(self.rope.len());
        self.rope.edit(self.cursor..end, "");
    }

    /// Get text content
    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    /// Get cursor position
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Set cursor position
    pub fn set_cursor(&mut self, pos: usize) {
        self.cursor = pos.min(self.rope.len());
    }

    /// Get line at index
    pub fn line(&self, line_idx: usize) -> Option<String> {
        let binding = self.rope.to_string();
        let lines: Vec<&str> = binding.lines().collect();
        lines.get(line_idx).map(|s| s.to_string())
    }

    /// Total lines
    pub fn line_count(&self) -> usize {
        if self.rope.is_empty() {
            return 0;
        }
        let text = self.rope.to_string();
        let newline_count = text.chars().filter(|&c| c == '\n').count();
        if text.ends_with('\n') {
            newline_count
        } else {
            newline_count + 1
        }
    }
}

impl Default for RopeBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert() {
        let mut buf = RopeBuffer::new();
        buf.insert("Hello");
        assert_eq!(buf.text(), "Hello");
        assert_eq!(buf.cursor(), 5);
    }

    #[test]
    fn test_delete_back() {
        let mut buf = RopeBuffer::from_text("Hello World");
        buf.set_cursor(5);
        buf.delete_back(5);
        assert_eq!(buf.text(), " World");
    }

    #[test]
    fn test_line_count() {
        let buf = RopeBuffer::from_text("Line 1\nLine 2\nLine 3");
        assert_eq!(buf.line_count(), 3);
    }
}
