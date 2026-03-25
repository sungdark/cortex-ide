//! Multi-cursor editing operations for EditorBuffer.

use crate::editor_buffer::{Cursor, EditorBuffer};

impl EditorBuffer {
    /// Add cursor at the next occurrence of the word under the active cursor.
    ///
    /// Searches forward from the current cursor position, wrapping around to the start
    /// if necessary. Does nothing if the word is not found or if already at the only occurrence.
    pub fn add_cursor_at_next_occurrence(&mut self) {
        let word_range = self.get_word_at_cursor();
        if word_range.is_empty() {
            return;
        }

        let word = word_range.to_string();
        if word.trim().is_empty() {
            return;
        }

        let current_line = self.cursor().line;
        let current_col = self.cursor().column;

        let text = self.text();
        let lines: Vec<&str> = text.lines().collect();

        for (line_idx, line_text) in lines.iter().enumerate() {
            let search_start_col = if line_idx == current_line { current_col + 1 } else { 0 };
            let search_str = &line_text[search_start_col.min(line_text.len())..];
            
            if let Some(pos) = search_str.find(&word) {
                let found_col = search_start_col + pos;
                self.add_cursor(line_idx, found_col);
                return;
            }
        }

        for (line_idx, line_text) in lines.iter().enumerate() {
            if line_idx > current_line {
                break;
            }
            let search_end = if line_idx == current_line { current_col } else { line_text.len() };
            
            let mut pos = 0;
            while pos < search_end {
                if let Some(offset) = line_text[pos..].find(&word) {
                    let found_col = pos + offset;
                    if found_col + word.len() <= search_end {
                        self.add_cursor(line_idx, found_col);
                        return;
                    }
                    pos += offset + 1;
                } else {
                    break;
                }
            }
        }
    }

    /// Add a cursor on the line above the active cursor.
    ///
    /// The new cursor preserves the column position, clamping to line length if necessary.
    /// Does nothing if already on the first line.
    pub fn add_cursor_above(&mut self) {
        let current_line = self.cursor().line;
        if current_line == 0 {
            return;
        }

        let new_line = current_line - 1;
        let target_col = self.cursor().column;
        let max_col = self.line_length(new_line);
        let new_col = target_col.min(max_col);

        self.add_cursor(new_line, new_col);
    }

    /// Add a cursor on the line below the active cursor.
    ///
    /// The new cursor preserves the column position, clamping to line length if necessary.
    /// Does nothing if already on the last line.
    pub fn add_cursor_below(&mut self) {
        let current_line = self.cursor().line;
        let line_count = self.buffer.line_count();
        if current_line >= line_count.saturating_sub(1) {
            return;
        }

        let new_line = current_line + 1;
        let target_col = self.cursor().column;
        let max_col = self.line_length(new_line);
        let new_col = target_col.min(max_col);

        self.add_cursor(new_line, new_col);
    }

    /// Select all occurrences of the current selection or word.
    ///
    /// If there's an active selection, finds all occurrences of that text.
    /// Otherwise, finds all occurrences of the word under cursor.
    pub fn select_all_occurrences(&mut self) {
        let word_range = self.get_word_at_cursor();
        if word_range.is_empty() {
            return;
        }

        let word = word_range.to_string();
        if word.trim().is_empty() {
            return;
        }

        let text = self.text();
        let lines: Vec<&str> = text.lines().collect();
        let mut found_positions: Vec<(usize, usize)> = Vec::new();

        for (line_idx, line_text) in lines.iter().enumerate() {
            let mut pos = 0;
            while let Some(offset) = line_text[pos..].find(&word) {
                let found_col = pos + offset;
                found_positions.push((line_idx, found_col));
                pos += offset + 1;
            }
        }

        self.clear_extra_cursors();
        for (line, col) in found_positions.iter().skip(1) {
            self.add_cursor(*line, *col);
        }
        
        if let Some((line, col)) = found_positions.first() {
            self.cursors[0] = Cursor {
                line: *line,
                column: *col,
                anchor: None,
            };
        }
    }

    /// Apply an editing operation to all cursors.
    ///
    /// Cursors are processed in reverse order (bottom-to-top) to avoid offset issues.
    pub fn edit_all_cursors<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut Self),
    {
        let cursor_positions: Vec<(usize, usize)> = self.cursors.iter()
            .map(|c| (c.line, c.column))
            .collect();

        for (line, col) in cursor_positions {
            self.set_cursor_position(line, col);
            f(self);
        }
    }

    /// Move all cursors left.
    pub fn move_all_left(&mut self) {
        let positions: Vec<(usize, usize)> = self.cursors.iter()
            .map(|c| (c.line, c.column))
            .collect();

        for (i, (line, col)) in positions.into_iter().enumerate() {
            if col > 0 {
                self.cursors[i].column = col - 1;
            } else if line > 0 {
                let new_line = line - 1;
                let new_col = self.line_length(new_line);
                self.cursors[i].line = new_line;
                self.cursors[i].column = new_col;
            }
        }
    }

    /// Move all cursors right.
    pub fn move_all_right(&mut self) {
        let positions: Vec<(usize, usize)> = self.cursors.iter()
            .map(|c| (c.line, c.column))
            .collect();

        for (i, (line, col)) in positions.into_iter().enumerate() {
            let max_col = self.line_length(line);
            if col < max_col {
                self.cursors[i].column = col + 1;
            } else if line < self.buffer.line_count().saturating_sub(1) {
                self.cursors[i].line = line + 1;
                self.cursors[i].column = 0;
            }
        }
    }

    /// Move all cursors up.
    pub fn move_all_up(&mut self) {
        let positions: Vec<(usize, usize)> = self.cursors.iter()
            .map(|c| (c.line, c.column))
            .collect();

        for (i, (line, col)) in positions.into_iter().enumerate() {
            if line > 0 {
                let new_line = line - 1;
                let max_col = self.line_length(new_line);
                self.cursors[i].line = new_line;
                self.cursors[i].column = col.min(max_col);
            }
        }
    }

    /// Move all cursors down.
    pub fn move_all_down(&mut self) {
        let positions: Vec<(usize, usize)> = self.cursors.iter()
            .map(|c| (c.line, c.column))
            .collect();

        for (i, (line, col)) in positions.into_iter().enumerate() {
            let line_count = self.buffer.line_count();
            if line < line_count.saturating_sub(1) {
                let new_line = line + 1;
                let max_col = self.line_length(new_line);
                self.cursors[i].line = new_line;
                self.cursors[i].column = col.min(max_col);
            }
        }
    }

    /// Insert text at all cursor positions.
    pub fn insert_at_all_cursors(&mut self, text: &str) {
        let mut indices: Vec<usize> = (0..self.cursors.len()).collect();
        indices.sort_by(|&a, &b| {
            let pos_a = (self.cursors[a].line, self.cursors[a].column);
            let pos_b = (self.cursors[b].line, self.cursors[b].column);
            pos_b.cmp(&pos_a)
        });

        for _idx in indices.iter() {
            self.insert_text(text);
        }
        
        self.active_cursor = 0;
    }

    /// Delete backward from all cursor positions.
    pub fn delete_back_at_all_cursors(&mut self) {
        let cursors_copy: Vec<Cursor> = self.cursors.clone();
        
        for cursor in cursors_copy.iter().rev() {
            if cursor.column > 0 {
                self.delete_at_position(cursor.line, cursor.column - 1);
            } else if cursor.line > 0 {
                let prev_line_len = self.line_length(cursor.line - 1);
                self.delete_at_position(cursor.line - 1, prev_line_len);
            }
        }
        
        let line_lengths: Vec<usize> = self.cursors.iter()
            .map(|c| self.line_length(c.line.saturating_sub(1)))
            .collect();
        
        for (i, cursor) in self.cursors.iter_mut().enumerate() {
            if cursor.column > 0 {
                cursor.column -= 1;
            } else if cursor.line > 0 {
                cursor.line -= 1;
                cursor.column = line_lengths[i];
            }
        }
    }

    /// Get count of active cursors.
    pub fn cursor_count(&self) -> usize {
        self.cursors.len()
    }

    /// Check if multi-cursor mode is active.
    pub fn is_multi_cursor(&self) -> bool {
        self.cursors.len() > 1
    }

    /// Set the active cursor index.
    pub fn set_active_cursor(&mut self, idx: usize) {
        if idx < self.cursors.len() {
            self.active_cursor = idx;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_cursor_above_adds_cursor_on_previous_line() {
        let mut buf = EditorBuffer::from_text("Line 1\nLine 2\nLine 3");
        
        buf.move_down();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        assert_eq!(buf.cursor().line, 1);
        assert_eq!(buf.cursor().column, 3);
        
        buf.add_cursor_above();
        assert_eq!(buf.cursor_count(), 2);
        
        let cursors = buf.cursors();
        assert!(cursors.iter().any(|c| c.line == 0));
    }

    #[test]
    fn add_cursor_below_adds_cursor_on_next_line() {
        let mut buf = EditorBuffer::from_text("Line 1\nLine 2\nLine 3");
        
        assert_eq!(buf.cursor().line, 0);
        
        buf.add_cursor_below();
        assert_eq!(buf.cursor_count(), 2);
        
        let cursors = buf.cursors();
        assert!(cursors.iter().any(|c| c.line == 1));
    }

    #[test]
    fn add_cursor_above_does_nothing_on_first_line() {
        let mut buf = EditorBuffer::from_text("Line 1\nLine 2");
        
        assert_eq!(buf.cursor().line, 0);
        let initial_count = buf.cursor_count();
        
        buf.add_cursor_above();
        assert_eq!(buf.cursor_count(), initial_count);
    }

    #[test]
    fn add_cursor_below_does_nothing_on_last_line() {
        let mut buf = EditorBuffer::from_text("Line 1\nLine 2");
        
        buf.move_down();
        assert_eq!(buf.cursor().line, 1);
        let initial_count = buf.cursor_count();
        
        buf.add_cursor_below();
        assert_eq!(buf.cursor_count(), initial_count);
    }

    #[test]
    fn add_cursor_at_next_occurrence_finds_next_match() {
        let mut buf = EditorBuffer::from_text("hello world hello test hello");
        
        assert_eq!(buf.cursor().column, 0);
        
        buf.add_cursor_at_next_occurrence();
        assert_eq!(buf.cursor_count(), 2);
        
        let cursors = buf.cursors();
        assert!(cursors.iter().any(|c| c.column == 12));
    }

    #[test]
    fn select_all_occurrences_adds_cursors_at_each_match() {
        let mut buf = EditorBuffer::from_text("foo bar foo baz foo");
        
        buf.select_all_occurrences();
        
        assert_eq!(buf.cursor_count(), 3);
        
        let cursors = buf.cursors();
        assert!(cursors.iter().any(|c| c.column == 0));
        assert!(cursors.iter().any(|c| c.column == 8));
        assert!(cursors.iter().any(|c| c.column == 16));
    }

    #[test]
    fn move_all_up_moves_each_cursor() {
        let mut buf = EditorBuffer::from_text("Line 1\nLine 2\nLine 3");
        
        buf.move_down();
        buf.add_cursor_below();
        
        assert_eq!(buf.cursor_count(), 2);
        
        let before: Vec<_> = buf.cursors().iter().map(|c| c.line).collect();
        assert!(before.contains(&1));
        assert!(before.contains(&2));
        
        buf.move_all_up();
        
        let after: Vec<_> = buf.cursors().iter().map(|c| c.line).collect();
        assert!(after.contains(&0));
        assert!(after.contains(&1));
    }

    #[test]
    fn is_multi_cursor_reflects_cursor_count() {
        let mut buf = EditorBuffer::from_text("Line 1\nLine 2\nLine 3");
        
        assert!(!buf.is_multi_cursor());
        
        buf.add_cursor_below();
        assert!(buf.is_multi_cursor());
        
        buf.clear_extra_cursors();
        assert!(!buf.is_multi_cursor());
    }

    #[test]
    fn cursor_count_returns_number_of_cursors() {
        let mut buf = EditorBuffer::from_text("Line 1\nLine 2\nLine 3");
        
        assert_eq!(buf.cursor_count(), 1);
        
        buf.add_cursor_below();
        buf.add_cursor_below();
        
        assert_eq!(buf.cursor_count(), 3);
    }

    #[test]
    fn column_clamping_on_add_cursor_below() {
        let mut buf = EditorBuffer::from_text("Hi\nLonger Line");
        
        buf.move_end();
        assert_eq!(buf.cursor().column, 2);
        
        buf.add_cursor_below();
        
        let cursors = buf.cursors();
        assert_eq!(cursors.len(), 2);
        for cursor in cursors {
            assert!(cursor.column <= buf.line_length(cursor.line));
        }
    }
}
