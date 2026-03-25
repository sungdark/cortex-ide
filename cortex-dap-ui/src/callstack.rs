//! Call stack frame management for debugger UI

use serde::{Deserialize, Serialize};

/// A single frame in the call stack
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallStackFrame {
    /// Unique frame identifier
    pub id: u64,
    /// Function/method name
    pub name: String,
    /// Source file path
    pub source_path: Option<String>,
    /// Line number in source
    pub line: Option<u32>,
    /// Column in line
    pub column: Option<u32>,
}

impl CallStackFrame {
    /// Create a new call stack frame
    pub fn new(id: u64, name: String) -> Self {
        Self {
            id,
            name,
            source_path: None,
            line: None,
            column: None,
        }
    }

    /// Set source location
    pub fn with_location(mut self, path: String, line: u32, column: u32) -> Self {
        self.source_path = Some(path);
        self.line = Some(line);
        self.column = Some(column);
        self
    }
}

/// State of the call stack panel
#[derive(Debug, Clone, Default)]
pub struct CallStackState {
    /// Frames in the stack (index 0 = top of stack)
    frames: Vec<CallStackFrame>,
    /// Currently selected frame ID
    selected_frame_id: Option<u64>,
}

impl CallStackState {
    /// Create a new empty call stack state
    pub fn new() -> Self {
        Self::default()
    }

    /// Set frames from debugger
    pub fn set_frames(&mut self, frames: Vec<CallStackFrame>) {
        self.frames = frames;
        // Auto-select top frame if no selection
        if self.selected_frame_id.is_none() && !self.frames.is_empty() {
            self.selected_frame_id = Some(self.frames[0].id);
        }
    }

    /// Get the top frame (most recent call)
    pub fn top_frame(&self) -> Option<&CallStackFrame> {
        self.frames.first()
    }

    /// Select a frame by ID
    pub fn select(&mut self, id: u64) -> bool {
        if self.frames.iter().any(|f| f.id == id) {
            self.selected_frame_id = Some(id);
            true
        } else {
            false
        }
    }

    /// Get the currently selected frame
    pub fn selected(&self) -> Option<&CallStackFrame> {
        self.selected_frame_id.and_then(|id| {
            self.frames.iter().find(|f| f.id == id)
        })
    }

    /// Get all frames
    pub fn frames(&self) -> &[CallStackFrame] {
        &self.frames
    }

    /// Clear the call stack
    pub fn clear(&mut self) {
        self.frames.clear();
        self.selected_frame_id = None;
    }

    /// Check if stack is empty
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Get frame count
    pub fn len(&self) -> usize {
        self.frames.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_frame() {
        let frame = CallStackFrame::new(1, "main".to_string())
            .with_location("main.rs".to_string(), 10, 5);
        assert_eq!(frame.id, 1);
        assert_eq!(frame.name, "main");
        assert_eq!(frame.source_path, Some("main.rs".to_string()));
        assert_eq!(frame.line, Some(10));
    }

    #[test]
    fn test_callstack_top_frame() {
        let mut state = CallStackState::new();
        let f1 = CallStackFrame::new(1, "foo".to_string());
        let f2 = CallStackFrame::new(2, "bar".to_string());
        state.set_frames(vec![f1.clone(), f2]);
        
        let top = state.top_frame().unwrap();
        assert_eq!(top.name, "foo");
    }

    #[test]
    fn test_callstack_select() {
        let mut state = CallStackState::new();
        let f1 = CallStackFrame::new(1, "a".to_string());
        let f2 = CallStackFrame::new(2, "b".to_string());
        state.set_frames(vec![f1, f2]);
        
        assert!(state.select(2));
        assert_eq!(state.selected().unwrap().id, 2);
    }

    #[test]
    fn test_callstack_select_invalid() {
        let mut state = CallStackState::new();
        state.set_frames(vec![CallStackFrame::new(1, "a".to_string())]);
        assert!(!state.select(999));
    }

    #[test]
    fn test_callstack_clear() {
        let mut state = CallStackState::new();
        state.set_frames(vec![CallStackFrame::new(1, "a".to_string())]);
        state.clear();
        assert!(state.is_empty());
        assert!(state.selected().is_none());
    }

    #[test]
    fn test_auto_select_top_frame() {
        let mut state = CallStackState::new();
        state.set_frames(vec![
            CallStackFrame::new(5, "top".to_string()),
            CallStackFrame::new(6, "bottom".to_string()),
        ]);
        assert_eq!(state.selected_frame_id, Some(5));
    }
}
