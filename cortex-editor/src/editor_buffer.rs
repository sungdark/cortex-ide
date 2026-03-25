use crate::buffer::RopeBuffer;
use crate::history::{EditAction, UndoStack};

/// Cursor position (line, column)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cursor {
    pub line: usize,
    pub column: usize,
    /// Anchor stores the byte offset where selection started
    pub anchor: Option<usize>,
}

/// Main editor buffer with cursor management
pub struct EditorBuffer {
    pub(crate) buffer: RopeBuffer,
    pub(crate) cursors: Vec<Cursor>,
    pub(crate) active_cursor: usize,
    /// Undo/redo stack with grouping support
    history: UndoStack,
    /// Flag to track if we're in a group
    grouping: bool,
}

impl EditorBuffer {
    pub fn new() -> Self {
        Self {
            buffer: RopeBuffer::new(),
            cursors: vec![Cursor::default()],
            active_cursor: 0,
            history: UndoStack::new(),
            grouping: false,
        }
    }

    pub fn from_text(text: &str) -> Self {
        Self {
            buffer: RopeBuffer::from_text(text),
            cursors: vec![Cursor::default()],
            active_cursor: 0,
            history: UndoStack::new(),
            grouping: false,
        }
    }

    /// Get active cursor
    pub fn cursor(&self) -> &Cursor {
        &self.cursors[self.active_cursor]
    }

    /// Get mutable active cursor
    pub fn cursor_mut(&mut self) -> &mut Cursor {
        &mut self.cursors[self.active_cursor]
    }

    /// Move cursor left
    pub fn move_left(&mut self) {
        let (line, column) = {
            let cur = self.cursor();
            if cur.column > 0 {
                (cur.line, cur.column - 1)
            } else if cur.line > 0 {
                let new_line = cur.line - 1;
                let new_col = self.line_length(new_line);
                (new_line, new_col)
            } else {
                return;
            }
        };
        let active = self.active_cursor;
        self.cursors[active].line = line;
        self.cursors[active].column = column;
    }

    /// Move cursor right
    pub fn move_right(&mut self) {
        let (line, column) = {
            let cur = self.cursor();
            let max_col = self.line_length(cur.line);
            if cur.column < max_col {
                (cur.line, cur.column + 1)
            } else if cur.line < self.buffer.line_count().saturating_sub(1) {
                (cur.line + 1, 0)
            } else {
                return;
            }
        };
        let active = self.active_cursor;
        self.cursors[active].line = line;
        self.cursors[active].column = column;
    }

    /// Move cursor up
    pub fn move_up(&mut self) {
        let (line, column) = {
            let cur = self.cursor();
            if cur.line == 0 {
                return;
            }
            let new_line = cur.line - 1;
            let max_col = self.line_length(new_line);
            (new_line, cur.column.min(max_col))
        };
        let active = self.active_cursor;
        self.cursors[active].line = line;
        self.cursors[active].column = column;
    }

    /// Move cursor down
    pub fn move_down(&mut self) {
        let (line, column) = {
            let cur = self.cursor();
            let line_count = self.buffer.line_count();
            if cur.line >= line_count.saturating_sub(1) {
                return;
            }
            let new_line = cur.line + 1;
            let max_col = self.line_length(new_line);
            (new_line, cur.column.min(max_col))
        };
        let active = self.active_cursor;
        self.cursors[active].line = line;
        self.cursors[active].column = column;
    }

    /// Move to line start
    pub fn move_home(&mut self) {
        self.cursors[self.active_cursor].column = 0;
    }

    /// Move to line end
    pub fn move_end(&mut self) {
        let active = self.active_cursor;
        let line = self.cursors[active].line;
        let len = self.line_length(line);
        self.cursors[active].column = len;
    }

    pub fn line_length(&self, line: usize) -> usize {
        self.buffer.line(line).map(|l| l.len()).unwrap_or(0)
    }

    /// Get all cursors (for multi-cursor rendering)
    pub fn cursors(&self) -> &[Cursor] {
        &self.cursors
    }

    /// Add new cursor at position
    pub fn add_cursor(&mut self, line: usize, column: usize) {
        self.cursors.push(Cursor {
            line,
            column,
            anchor: None,
        });
    }

    /// Clear extra cursors (keep only primary)
    pub fn clear_extra_cursors(&mut self) {
        self.cursors.truncate(1);
        self.active_cursor = 0;
    }

    /// Get text content
    pub fn text(&self) -> String {
        self.buffer.text()
    }

    /// Set cursor position directly
    pub fn set_cursor_position(&mut self, line: usize, column: usize) {
        self.cursors[self.active_cursor].line = line;
        self.cursors[self.active_cursor].column = column;
    }

    /// Replace text content (used by search/replace)
    pub fn set_text(&mut self, text: &str) {
        self.buffer = RopeBuffer::from_text(text);
    }

    /// Get a specific line
    pub fn line(&self, line_idx: usize) -> Option<String> {
        self.buffer.line(line_idx)
    }

    /// Get line count
    pub fn line_count(&self) -> usize {
        self.buffer.line_count()
    }

    // === Byte Offset Conversions ===

    fn pos_to_offset(&self, line: usize, column: usize) -> usize {
        let text = self.buffer.text();
        let mut offset = 0;
        let mut current_line = 0;
        let chars: Vec<char> = text.chars().collect();
        
        for ch in chars {
            if current_line == line {
                break;
            }
            offset += ch.len_utf8();
            if ch == '\n' {
                current_line += 1;
            }
        }
        
        offset + column.min(self.line_length(line))
    }

    fn offset_to_pos(&self, offset: usize) -> (usize, usize) {
        let text = self.buffer.text();
        let mut line = 0;
        let mut col = 0;
        let mut current_offset = 0;
        
        for ch in text.chars() {
            if current_offset >= offset {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
            current_offset += ch.len_utf8();
        }
        
        (line, col)
    }

    // === Selection Operations ===

    pub fn set_selection_anchor(&mut self) {
        let cur = self.cursor();
        let offset = self.pos_to_offset(cur.line, cur.column);
        self.cursors[self.active_cursor].anchor = Some(offset);
    }

    pub fn extend_selection(&mut self) {
        if self.cursor().anchor.is_none() {
            self.set_selection_anchor();
        }
    }

    pub fn collapse_selection(&mut self) {
        self.cursors[self.active_cursor].anchor = None;
    }

    pub fn select_all(&mut self) {
        let total_len = self.buffer.text().len();
        self.cursors[self.active_cursor].anchor = Some(0);
        let last_pos = self.offset_to_pos(total_len);
        self.cursors[self.active_cursor].line = last_pos.0;
        self.cursors[self.active_cursor].column = last_pos.1;
    }

    pub fn select_line(&mut self) {
        let (line, start_offset) = {
            let cur = self.cursor();
            let start_offset = self.pos_to_offset(cur.line, 0);
            (cur.line, start_offset)
        };
        self.cursors[self.active_cursor].anchor = Some(start_offset);
        self.cursors[self.active_cursor].column = self.line_length(line);
    }

    pub fn select_word(&mut self) {
        let cur = self.cursor();
        let line_text = self.buffer.line(cur.line).unwrap_or_default();
        let chars: Vec<char> = line_text.chars().collect();
        
        if chars.is_empty() {
            return;
        }
        
        let is_word_char = |c: char| c.is_alphanumeric() || c == '_';
        
        let mut start = cur.column;
        while start > 0 && chars.get(start - 1).map(|c| is_word_char(*c)).unwrap_or(false) {
            start -= 1;
        }
        
        let mut end = cur.column;
        while end < chars.len() && chars.get(end).map(|c| is_word_char(*c)).unwrap_or(false) {
            end += 1;
        }
        
        let start_offset = self.pos_to_offset(cur.line, start);
        self.cursors[self.active_cursor].anchor = Some(start_offset);
        self.cursors[self.active_cursor].column = end;
    }

    pub fn selection_text(&self) -> Option<String> {
        let cur = self.cursor();
        let anchor = cur.anchor?;
        
        let cursor_offset = self.pos_to_offset(cur.line, cur.column);
        let (start, end) = if anchor <= cursor_offset {
            (anchor, cursor_offset)
        } else {
            (cursor_offset, anchor)
        };
        
        let text = self.buffer.text();
        if start >= text.len() {
            return Some(String::new());
        }
        Some(text[start..end.min(text.len())].to_string())
    }

    pub fn has_selection(&self) -> bool {
        self.cursor().anchor.is_some()
    }

    pub fn get_word_at_cursor(&self) -> String {
        let cur = self.cursor();
        let line_text = self.buffer.line(cur.line).unwrap_or_default();
        let chars: Vec<char> = line_text.chars().collect();
        
        if chars.is_empty() {
            return String::new();
        }
        
        let is_word_char = |c: char| c.is_alphanumeric() || c == '_';
        
        let column = cur.column.min(chars.len().saturating_sub(1));
        
        if !chars.get(column).map(|c| is_word_char(*c)).unwrap_or(false) {
            return String::new();
        }
        
        let mut start = column;
        while start > 0 && chars.get(start - 1).map(|c| is_word_char(*c)).unwrap_or(false) {
            start -= 1;
        }
        
        let mut end = column;
        while end < chars.len() && chars.get(end).map(|c| is_word_char(*c)).unwrap_or(false) {
            end += 1;
        }
        
        chars[start..end].iter().collect()
    }

    pub fn delete_at_position(&mut self, line: usize, column: usize) {
        let offset = self.pos_to_offset(line, column);
        self.delete_at_offset(offset, 1);
    }

    // === Editing Operations ===

    pub fn insert_char(&mut self, c: char) {
        if self.has_selection() {
            self.delete_selection();
        }
        
        let (offset, cur_column) = {
            let cur = self.cursor();
            (self.pos_to_offset(cur.line, cur.column), cur.column)
        };
        
        let text = if c == '\n' { "\n" } else { &c.to_string() };
        self.track_insert(offset, text);
        self.insert_at_offset(offset, text);
        
        if c == '\n' {
            self.cursors[self.active_cursor].line += 1;
            self.cursors[self.active_cursor].column = 0;
        } else {
            self.cursors[self.active_cursor].column = cur_column + 1;
        }
        
        self.cursors[self.active_cursor].anchor = None;
    }

    pub fn insert_text(&mut self, text: &str) {
        if self.has_selection() {
            self.delete_selection();
        }
        
        let offset = self.pos_to_offset(self.cursor().line, self.cursor().column);
        self.track_insert(offset, text);
        self.insert_at_offset(offset, text);
        
        let lines: Vec<&str> = text.split('\n').collect();
        
        if lines.len() == 1 {
            self.cursors[self.active_cursor].column += text.chars().count();
        } else {
            self.cursors[self.active_cursor].line += lines.len() - 1;
            self.cursors[self.active_cursor].column = lines.last().map(|l| l.chars().count()).unwrap_or(0);
        }
        
        self.cursors[self.active_cursor].anchor = None;
    }

    pub fn delete_char(&mut self) {
        if self.has_selection() {
            self.delete_selection();
            return;
        }
        
        let cur = self.cursor();
        let line_len = self.line_length(cur.line);
        let is_last_line = cur.line >= self.buffer.line_count().saturating_sub(1);
        
        if cur.column < line_len || !is_last_line {
            let offset = self.pos_to_offset(cur.line, cur.column);
            let deleted = self.buffer.text().chars().nth(offset).unwrap().to_string();
            self.track_delete(offset, &deleted);
            self.delete_at_offset(offset, 1);
        }
        
        self.cursors[self.active_cursor].anchor = None;
    }

    pub fn backspace(&mut self) {
        if self.has_selection() {
            self.delete_selection();
            return;
        }
        
        let cur = self.cursor();
        
        if cur.column > 0 {
            let offset = self.pos_to_offset(cur.line, cur.column - 1);
            let content = self.buffer.text();
            let deleted: String = content.chars().nth(offset).unwrap().to_string();
            self.track_delete(offset, &deleted);
            self.delete_at_offset(offset, 1);
            self.cursors[self.active_cursor].column -= 1;
        } else if cur.line > 0 {
            let prev_line_len = self.line_length(cur.line - 1);
            let offset = self.pos_to_offset(cur.line - 1, prev_line_len);
            let content = self.buffer.text();
            let deleted: String = content.chars().nth(offset).unwrap().to_string();
            self.track_delete(offset, &deleted);
            self.delete_at_offset(offset, 1);
            self.cursors[self.active_cursor].line -= 1;
            self.cursors[self.active_cursor].column = prev_line_len;
        }
        
        self.cursors[self.active_cursor].anchor = None;
    }

    pub fn insert_newline(&mut self) {
        self.insert_char('\n');
    }

    pub fn copy(&self) -> Option<String> {
        self.selection_text()
    }

    pub fn cut(&mut self) -> Option<String> {
        let text = self.selection_text();
        if text.is_some() {
            self.delete_selection();
        }
        text
    }

    pub fn paste(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        
        if self.has_selection() {
            self.delete_selection();
        }
        
        self.insert_text(text);
        self.history.clear_redo();
    }

    fn delete_selection(&mut self) {
        if self.selection_text().is_some() {
            let (anchor, cursor_offset) = {
                let cur = self.cursor();
                (cur.anchor.unwrap(), self.pos_to_offset(cur.line, cur.column))
            };
            
            let (start, end) = if anchor <= cursor_offset {
                (anchor, cursor_offset)
            } else {
                (cursor_offset, anchor)
            };
            
            let deleted = self.buffer.text()[start..end].to_string();
            self.track_delete(start, &deleted);
            self.delete_at_offset(start, end - start);
            
            let pos = self.offset_to_pos(start);
            self.cursors[self.active_cursor].line = pos.0;
            self.cursors[self.active_cursor].column = pos.1;
            self.cursors[self.active_cursor].anchor = None;
        }
    }

    fn insert_at_offset(&mut self, offset: usize, text: &str) {
        let mut rope_text = self.buffer.text();
        rope_text.insert_str(offset, text);
        self.buffer = RopeBuffer::from_text(&rope_text);
    }

    fn delete_at_offset(&mut self, offset: usize, len: usize) {
        let mut rope_text = self.buffer.text();
        let end = (offset + len).min(rope_text.len());
        rope_text.replace_range(offset..end, "");
        self.buffer = RopeBuffer::from_text(&rope_text);
    }

    // === Undo/Redo Operations ===

    /// Begin a group of edits that should be undone together
    pub fn begin_edit_group(&mut self) {
        if !self.grouping {
            self.history.begin_group();
            self.grouping = true;
        }
    }

    /// End the current edit group
    pub fn end_edit_group(&mut self) {
        if self.grouping {
            self.history.end_group();
            self.grouping = false;
        }
    }

    /// Check if undo is available
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Check if redo is available
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn undo(&mut self) -> bool {
        if let Some(action) = self.history.undo() {
            self.apply_undo_action(&action);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(action) = self.history.redo() {
            self.apply_redo_action(&action);
            true
        } else {
            false
        }
    }

    fn apply_undo_action(&mut self, action: &EditAction) {
        match &action.edit_type {
            crate::history::EditType::Insert { pos, text } => {
                let mut content = self.buffer.text();
                content.replace_range(*pos..*pos + text.len(), "");
                self.buffer = RopeBuffer::from_text(&content);
                let new_pos = self.offset_to_pos(*pos);
                self.cursors[self.active_cursor].line = new_pos.0;
                self.cursors[self.active_cursor].column = new_pos.1;
            }
            crate::history::EditType::Delete { pos, text } => {
                let mut content = self.buffer.text();
                content.insert_str(*pos, text);
                self.buffer = RopeBuffer::from_text(&content);
                let new_pos = self.offset_to_pos(*pos + text.len());
                self.cursors[self.active_cursor].line = new_pos.0;
                self.cursors[self.active_cursor].column = new_pos.1;
            }
            crate::history::EditType::Group(actions) => {
                for action in actions.iter().rev() {
                    self.apply_undo_action(action);
                }
            }
        }
        self.cursors[self.active_cursor].anchor = None;
    }

    fn apply_redo_action(&mut self, action: &EditAction) {
        match &action.edit_type {
            crate::history::EditType::Insert { pos, text } => {
                let mut content = self.buffer.text();
                content.insert_str(*pos, text);
                self.buffer = RopeBuffer::from_text(&content);
                let new_pos = self.offset_to_pos(*pos + text.len());
                self.cursors[self.active_cursor].line = new_pos.0;
                self.cursors[self.active_cursor].column = new_pos.1;
            }
            crate::history::EditType::Delete { pos, text } => {
                let mut content = self.buffer.text();
                content.replace_range(*pos..*pos + text.len(), "");
                self.buffer = RopeBuffer::from_text(&content);
                let new_pos = self.offset_to_pos(*pos);
                self.cursors[self.active_cursor].line = new_pos.0;
                self.cursors[self.active_cursor].column = new_pos.1;
            }
            crate::history::EditType::Group(actions) => {
                for action in actions {
                    self.apply_redo_action(action);
                }
            }
        }
        self.cursors[self.active_cursor].anchor = None;
    }

    /// Track an insert edit for undo
    fn track_insert(&mut self, pos: usize, text: &str) {
        let cursor_before = self.pos_to_offset(self.cursor().line, self.cursor().column);
        self.history.push(EditAction::insert(pos, text.to_string(), cursor_before));
    }

    /// Track a delete edit for undo
    fn track_delete(&mut self, pos: usize, text: &str) {
        let cursor_before = self.pos_to_offset(self.cursor().line, self.cursor().column);
        self.history.push(EditAction::delete(pos, text.to_string(), cursor_before));
    }
}

impl Default for EditorBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor_movement() {
        let mut buf = EditorBuffer::from_text("Hello\nWorld\nTest");
        assert_eq!(buf.cursor().line, 0);
        assert_eq!(buf.cursor().column, 0);

        buf.move_right();
        buf.move_right();
        assert_eq!(buf.cursor().column, 2);

        buf.move_down();
        assert_eq!(buf.cursor().line, 1);
        assert_eq!(buf.cursor().column, 2);
    }

    #[test]
    fn test_home_end() {
        let mut buf = EditorBuffer::from_text("Hello World");
        buf.move_right();
        buf.move_right();
        buf.move_home();
        assert_eq!(buf.cursor().column, 0);

        buf.move_end();
        assert_eq!(buf.cursor().column, 11);
    }

    // Selection tests
    #[test]
    fn test_set_selection_anchor() {
        let mut buf = EditorBuffer::from_text("Hello World");
        buf.move_right();
        buf.move_right();
        buf.set_selection_anchor();
        assert!(buf.cursor().anchor.is_some());
    }

    #[test]
    fn test_collapse_selection() {
        let mut buf = EditorBuffer::from_text("Hello World");
        buf.set_selection_anchor();
        assert!(buf.has_selection());
        buf.collapse_selection();
        assert!(!buf.has_selection());
    }

    #[test]
    fn test_select_all() {
        let mut buf = EditorBuffer::from_text("Hello\nWorld");
        buf.select_all();
        assert!(buf.has_selection());
        let sel = buf.selection_text().unwrap();
        assert_eq!(sel, "Hello\nWorld");
    }

    #[test]
    fn test_select_line() {
        let mut buf = EditorBuffer::from_text("Hello\nWorld");
        buf.move_down();
        buf.select_line();
        assert!(buf.has_selection());
        let sel = buf.selection_text().unwrap();
        assert_eq!(sel, "World");
    }

    #[test]
    fn test_select_word() {
        let mut buf = EditorBuffer::from_text("Hello World Test");
        buf.move_right();
        buf.move_right();
        buf.select_word();
        assert!(buf.has_selection());
        let sel = buf.selection_text().unwrap();
        assert_eq!(sel, "Hello");
    }

    #[test]
    fn test_selection_text() {
        let mut buf = EditorBuffer::from_text("Hello World");
        buf.set_selection_anchor();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        let text = buf.selection_text().unwrap();
        assert_eq!(text, "Hello");
    }

    // Editing tests
    #[test]
    fn test_insert_char() {
        let mut buf = EditorBuffer::new();
        buf.insert_char('H');
        buf.insert_char('i');
        assert_eq!(buf.text(), "Hi");
        assert_eq!(buf.cursor().column, 2);
    }

    #[test]
    fn test_insert_text() {
        let mut buf = EditorBuffer::new();
        buf.insert_text("Hello World");
        assert_eq!(buf.text(), "Hello World");
    }

    #[test]
    fn test_insert_newline() {
        let mut buf = EditorBuffer::from_text("Hello World");
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.insert_newline();
        assert_eq!(buf.text(), "Hello\n World");
        assert_eq!(buf.cursor().line, 1);
        assert_eq!(buf.cursor().column, 0);
    }

    #[test]
    fn test_delete_char() {
        let mut buf = EditorBuffer::from_text("Hello");
        buf.move_right();
        buf.move_right();
        buf.delete_char();
        assert_eq!(buf.text(), "Helo");
    }

    #[test]
    fn test_backspace() {
        let mut buf = EditorBuffer::from_text("Hello");
        buf.move_end();
        buf.backspace();
        assert_eq!(buf.text(), "Hell");
    }

    #[test]
    fn test_backspace_join_lines() {
        let mut buf = EditorBuffer::from_text("Hello\nWorld");
        buf.move_home();
        buf.move_down();
        buf.move_home();
        buf.backspace();
        assert_eq!(buf.text(), "HelloWorld");
        assert_eq!(buf.cursor().line, 0);
    }

    #[test]
    fn test_delete_selection() {
        let mut buf = EditorBuffer::from_text("Hello World");
        buf.set_selection_anchor();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.delete_char();
        assert_eq!(buf.text(), " World");
        assert!(!buf.has_selection());
    }

    #[test]
    fn test_copy_cut_paste() {
        let mut buf = EditorBuffer::from_text("Hello World");
        buf.set_selection_anchor();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        
        let copied = buf.copy().unwrap();
        assert_eq!(copied, "Hello");
        
        let cut = buf.cut().unwrap();
        assert_eq!(cut, "Hello");
        assert_eq!(buf.text(), " World");
        
        buf.paste(&copied);
        assert_eq!(buf.text(), "Hello World");  // Paste at cursor pos 0
    }

    // Undo/Redo tests
    #[test]
    fn test_undo_insert() {
        let mut buf = EditorBuffer::new();
        buf.insert_char('H');
        buf.insert_char('i');
        assert_eq!(buf.text(), "Hi");
        
        buf.undo();
        assert_eq!(buf.text(), "H");  // Undo reverts to state before last edit
        
        buf.undo();
        assert_eq!(buf.text(), "");  // Second undo goes back to empty
    }

    #[test]
    fn test_redo_insert() {
        let mut buf = EditorBuffer::new();
        buf.insert_char('H');
        buf.undo();
        assert_eq!(buf.text(), "");
        
        buf.redo();
        assert_eq!(buf.text(), "H");
    }

    #[test]
    fn test_undo_stack_limit() {
        let mut buf = EditorBuffer::new();
        for i in 0..150 {
            buf.insert_char(char::from_digit(i % 10, 10).unwrap());
        }
        // Verify undo works even after many edits (limited by max_history in UndoStack)
        assert!(buf.can_undo());
    }

    #[test]
    fn test_insert_replaces_selection() {
        let mut buf = EditorBuffer::from_text("Hello World");
        buf.set_selection_anchor();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        buf.move_right();
        
        buf.insert_char('X');
        assert_eq!(buf.text(), "X World");
        assert!(!buf.has_selection());
    }
}
