//! Undo/redo stack implementation with edit grouping support
//!
//! Provides a linear undo/redo history with support for grouping
//! consecutive edits (e.g., typing multiple characters) into single
//! undoable actions.

const DEFAULT_MAX_HISTORY: usize = 1000;

/// An undoable edit action
#[derive(Debug, Clone)]
pub enum EditType {
    Insert {
        pos: usize,
        text: String,
    },
    Delete {
        pos: usize,
        text: String,
    },
    Group(Vec<EditAction>),
}

#[derive(Debug, Clone)]
pub struct EditAction {
    pub cursor_before: usize,
    pub cursor_after: usize,
    pub edit_type: EditType,
}

impl EditAction {
    pub fn insert(pos: usize, text: String, cursor_before: usize) -> Self {
        Self {
            cursor_before,
            cursor_after: pos + text.len(),
            edit_type: EditType::Insert { pos, text },
        }
    }

    pub fn delete(pos: usize, text: String, cursor_before: usize) -> Self {
        Self {
            cursor_before,
            cursor_after: pos,
            edit_type: EditType::Delete { pos, text },
        }
    }

    pub fn group(actions: Vec<EditAction>) -> Self {
        let cursor_before = actions.first().map_or(0, |a| a.cursor_before);
        let cursor_after = actions.last().map_or(0, |a| a.cursor_after);
        Self {
            cursor_before,
            cursor_after,
            edit_type: EditType::Group(actions),
        }
    }

    pub fn inverse(&self) -> EditAction {
        let (edit_type, new_cursor_after) = match &self.edit_type {
            EditType::Insert { pos, text } => (
                EditType::Delete {
                    pos: *pos,
                    text: text.clone(),
                },
                *pos,
            ),
            EditType::Delete { pos, text } => (
                EditType::Insert {
                    pos: *pos,
                    text: text.clone(),
                },
                pos + text.len(),
            ),
            EditType::Group(actions) => {
                let inverted: Vec<EditAction> = actions
                    .iter()
                    .rev()
                    .map(|a| a.inverse())
                    .collect();
                let new_cursor = inverted.last().map_or(self.cursor_before, |a| a.cursor_after);
                (EditType::Group(inverted), new_cursor)
            }
        };

        EditAction {
            cursor_before: self.cursor_after,
            cursor_after: new_cursor_after,
            edit_type,
        }
    }
}

#[derive(Debug, Clone)]
pub struct UndoStack {
    undo_stack: Vec<EditAction>,
    redo_stack: Vec<EditAction>,
    group_start: Option<usize>,
    max_history: usize,
    checkpoint: Option<usize>,
}

impl Default for UndoStack {
    fn default() -> Self {
        Self::new()
    }
}

impl UndoStack {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            group_start: None,
            max_history: DEFAULT_MAX_HISTORY,
            checkpoint: None,
        }
    }

    pub fn with_max_history(max_history: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            group_start: None,
            max_history,
            checkpoint: None,
        }
    }

    pub fn push(&mut self, action: EditAction) {
        self.redo_stack.clear();

        if self.group_start.is_some() {
            self.undo_stack.push(action);
            self.trim_history();
        } else {
            self.push_internal(action);
        }
    }

    fn push_internal(&mut self, action: EditAction) {
        self.undo_stack.push(action);
        self.trim_history();
    }

    fn trim_history(&mut self) {
        if self.undo_stack.len() > self.max_history {
            let removed = self.undo_stack.len() - self.max_history;
            self.undo_stack.drain(0..removed);

            if let Some(checkpoint) = self.checkpoint {
                if checkpoint < removed {
                    self.checkpoint = None;
                } else {
                    self.checkpoint = Some(checkpoint - removed);
                }
            }
        }
    }

    pub fn begin_group(&mut self) {
        self.group_start = Some(self.undo_stack.len());
    }

    pub fn end_group(&mut self) {
        if let Some(start) = self.group_start.take() {
            let count = self.undo_stack.len().saturating_sub(start);
            if count > 1 {
                let group_items: Vec<EditAction> = self.undo_stack.drain(start..).collect();
                self.undo_stack.push(EditAction::group(group_items));
                self.trim_history();
            }
        }
    }

    pub fn cancel_group(&mut self) {
        self.group_start = None;
    }

    pub fn is_grouping(&self) -> bool {
        self.group_start.is_some()
    }

    pub fn undo(&mut self) -> Option<EditAction> {
        if let Some(action) = self.undo_stack.pop() {
            let inverse = action.inverse();
            self.redo_stack.push(inverse.clone());

            if let Some(checkpoint) = self.checkpoint {
                if self.undo_stack.len() < checkpoint {
                    self.checkpoint = None;
                }
            }

            Some(action)
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<EditAction> {
        if let Some(action) = self.redo_stack.pop() {
            let inverse = action.inverse();
            self.undo_stack.push(inverse.clone());
            Some(inverse)
        } else {
            None
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo_count(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_count(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn checkpoint(&mut self) -> bool {
        self.checkpoint = Some(self.undo_stack.len());
        self.undo_stack.is_empty()
    }

    pub fn is_clean(&self) -> bool {
        match self.checkpoint {
            Some(checkpoint) => self.undo_stack.len() == checkpoint,
            None => self.undo_stack.is_empty(),
        }
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.checkpoint = None;
        self.group_start = None;
    }

    pub fn clear_redo(&mut self) {
        self.redo_stack.clear();
    }

    pub fn peek_undo(&self) -> Option<&EditAction> {
        self.undo_stack.last()
    }

    pub fn peek_redo(&self) -> Option<&EditAction> {
        self.redo_stack.last()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn new_stack_is_empty() {
        let stack = UndoStack::new();
        assert!(!stack.can_undo());
        assert!(!stack.can_redo());
        assert_eq!(stack.undo_count(), 0);
        assert_eq!(stack.redo_count(), 0);
    }

    #[test]
    fn push_and_undo() {
        let mut stack = UndoStack::new();
        stack.push(EditAction::insert(0, "hello".to_string(), 0));

        assert!(stack.can_undo());
        assert!(!stack.can_redo());

        let action = stack.undo().expect("should have undo action");

        match action.edit_type {
            EditType::Insert { pos, text } => {
                assert_eq!(pos, 0);
                assert_eq!(text, "hello");
            }
            _ => panic!("expected insert action"),
        }

        assert!(!stack.can_undo());
        assert!(stack.can_redo());
    }

    #[test]
    fn push_clears_redo_stack() {
        let mut stack = UndoStack::new();
        stack.push(EditAction::insert(0, "a".to_string(), 0));
        stack.push(EditAction::insert(1, "b".to_string(), 1));

        let _ = stack.undo();
        assert!(stack.can_redo());

        stack.push(EditAction::insert(1, "c".to_string(), 1));
        assert!(!stack.can_redo());
    }

    #[test]
    fn redo_after_undo() {
        let mut stack = UndoStack::new();
        stack.push(EditAction::insert(0, "hello".to_string(), 0));

        let undo_action = stack.undo().expect("should undo");
        assert!(matches!(undo_action.edit_type, EditType::Insert { .. }));

        let redo_action = stack.redo().expect("should redo");
        assert!(matches!(redo_action.edit_type, EditType::Insert { .. }));
    }

    #[test]
    fn grouped_edits_undo_as_one() {
        let mut stack = UndoStack::new();

        stack.begin_group();
        stack.push(EditAction::insert(0, "h".to_string(), 0));
        stack.push(EditAction::insert(1, "e".to_string(), 1));
        stack.push(EditAction::insert(2, "l".to_string(), 2));
        stack.push(EditAction::insert(3, "l".to_string(), 3));
        stack.push(EditAction::insert(4, "o".to_string(), 4));
        stack.end_group();

        assert!(stack.can_undo());
        assert_eq!(stack.undo_count(), 1);

        let action = stack.undo().expect("should undo group");
        match action.edit_type {
            EditType::Group(actions) => {
                assert_eq!(actions.len(), 5);
            }
            _ => panic!("expected group action"),
        }
    }

    #[test]
    fn single_action_in_group_not_grouped() {
        let mut stack = UndoStack::new();

        stack.begin_group();
        stack.push(EditAction::insert(0, "a".to_string(), 0));
        stack.end_group();

        assert_eq!(stack.undo_count(), 1);

        let action = stack.peek_undo().expect("should have action");
        match &action.edit_type {
            EditType::Insert { text, .. } => {
                assert_eq!(text, "a");
            }
            _ => panic!("expected single insert, not group"),
        }
    }

    #[test]
    fn clear_removes_all_history() {
        let mut stack = UndoStack::new();
        stack.push(EditAction::insert(0, "test".to_string(), 0));
        stack.push(EditAction::insert(4, "ing".to_string(), 4));

        let _ = stack.undo();

        stack.clear();

        assert!(!stack.can_undo());
        assert!(!stack.can_redo());
        assert_eq!(stack.undo_count(), 0);
        assert_eq!(stack.redo_count(), 0);
    }

    #[test]
    fn max_history_limit() {
        let mut stack = UndoStack::with_max_history(3);

        stack.push(EditAction::insert(0, "a".to_string(), 0));
        stack.push(EditAction::insert(1, "b".to_string(), 1));
        stack.push(EditAction::insert(2, "c".to_string(), 2));
        stack.push(EditAction::insert(3, "d".to_string(), 3));
        stack.push(EditAction::insert(4, "e".to_string(), 4));

        assert_eq!(stack.undo_count(), 3);

        let action = stack.undo().expect("should undo");
        match action.edit_type {
            EditType::Insert { text, .. } => {
                assert_eq!(text, "e");
            }
            _ => panic!("expected insert"),
        }
    }

    #[test]
    fn checkpoint_tracking() {
        let mut stack = UndoStack::new();

        assert!(stack.is_clean());

        stack.checkpoint();
        assert!(stack.is_clean());

        stack.push(EditAction::insert(0, "test".to_string(), 0));
        assert!(!stack.is_clean());

        stack.checkpoint();
        assert!(stack.is_clean());

        stack.push(EditAction::insert(4, "ing".to_string(), 4));
        assert!(!stack.is_clean());

        let _ = stack.undo();
        assert!(stack.is_clean());
    }

    #[test]
    fn cancel_group_aborts_grouping() {
        let mut stack = UndoStack::new();

        stack.begin_group();
        stack.push(EditAction::insert(0, "a".to_string(), 0));
        stack.push(EditAction::insert(1, "b".to_string(), 1));
        stack.cancel_group();

        assert_eq!(stack.undo_count(), 2);
    }

    #[test]
    fn undo_multiple_times() {
        let mut stack = UndoStack::new();

        stack.push(EditAction::insert(0, "a".to_string(), 0));
        stack.push(EditAction::insert(1, "b".to_string(), 1));
        stack.push(EditAction::insert(2, "c".to_string(), 3));

        let action1 = stack.undo().expect("undo 1");
        let action2 = stack.undo().expect("undo 2");
        let action3 = stack.undo().expect("undo 3");

        match action1.edit_type {
            EditType::Insert { text, .. } => assert_eq!(text, "c"),
            _ => panic!("expected insert"),
        }
        match action2.edit_type {
            EditType::Insert { text, .. } => assert_eq!(text, "b"),
            _ => panic!("expected insert"),
        }
        match action3.edit_type {
            EditType::Insert { text, .. } => assert_eq!(text, "a"),
            _ => panic!("expected insert"),
        }

        assert!(!stack.can_undo());
    }

    #[test]
    fn redo_after_multiple_undo() {
        let mut stack = UndoStack::new();

        stack.push(EditAction::insert(0, "a".to_string(), 0));
        stack.push(EditAction::insert(1, "b".to_string(), 1));
        stack.push(EditAction::insert(2, "c".to_string(), 2));

        let _ = stack.undo();
        let _ = stack.undo();
        let _ = stack.undo();

        assert!(!stack.can_undo());
        assert_eq!(stack.redo_count(), 3);

        for expected in ["a", "b", "c"] {
            let action = stack.redo().expect("should redo");
            match action.edit_type {
                EditType::Insert { text, .. } => assert_eq!(text, expected),
                _ => panic!("expected insert"),
            }
        }

        assert!(!stack.can_redo());
        assert!(stack.can_undo());
    }

    #[test]
    fn delete_action() {
        let mut stack = UndoStack::new();
        stack.push(EditAction::delete(5, "deleted".to_string(), 5));

        let action = stack.undo().expect("should undo");
        match action.edit_type {
            EditType::Delete { pos, text } => {
                assert_eq!(pos, 5);
                assert_eq!(text, "deleted");
            }
            _ => panic!("expected delete"),
        }
    }

    #[test]
    fn action_inverse() {
        let insert = EditAction::insert(10, "hello".to_string(), 5);
        let inverse = insert.inverse();

        match inverse.edit_type {
            EditType::Delete { pos, text } => {
                assert_eq!(pos, 10);
                assert_eq!(text, "hello");
            }
            _ => panic!("expected delete inverse"),
        }
        assert_eq!(inverse.cursor_before, 15);
        assert_eq!(inverse.cursor_after, 10);

        let delete = EditAction::delete(10, "world".to_string(), 15);
        let inverse = delete.inverse();

        match inverse.edit_type {
            EditType::Insert { pos, text } => {
                assert_eq!(pos, 10);
                assert_eq!(text, "world");
            }
            _ => panic!("expected insert inverse"),
        }
    }

    #[test]
    fn group_inverse() {
        let group = EditAction::group(vec![
            EditAction::insert(0, "a".to_string(), 0),
            EditAction::insert(1, "b".to_string(), 1),
        ]);

        let inverse = group.inverse();
        match inverse.edit_type {
            EditType::Group(actions) => {
                assert_eq!(actions.len(), 2);
                match &actions[0].edit_type {
                    EditType::Delete { text, .. } => assert_eq!(text, "b"),
                    _ => panic!("expected delete"),
                }
                match &actions[1].edit_type {
                    EditType::Delete { text, .. } => assert_eq!(text, "a"),
                    _ => panic!("expected delete"),
                }
            }
            _ => panic!("expected group"),
        }
    }
}
