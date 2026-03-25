//! Watch expression panel types for debugger UI

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// State of a watch expression evaluation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WatchState {
    /// Expression not yet evaluated
    Pending,
    /// Currently evaluating
    Evaluating,
    /// Evaluation succeeded
    Success,
    /// Evaluation failed
    Error,
}

/// A single watch expression and its result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchExpression {
    /// Unique identifier
    pub id: u64,
    /// The expression to evaluate
    pub expression: String,
    /// Result of evaluation
    pub result: Option<String>,
    /// Current state
    pub state: WatchState,
    /// Error message if failed
    pub error: Option<String>,
}

impl WatchExpression {
    /// Create a new watch expression
    pub fn new(id: u64, expression: String) -> Self {
        Self {
            id,
            expression,
            result: None,
            state: WatchState::Pending,
            error: None,
        }
    }

    /// Set successful result
    pub fn with_result(mut self, result: String) -> Self {
        self.result = Some(result);
        self.state = WatchState::Success;
        self
    }

    /// Set error
    pub fn with_error(mut self, error: String) -> Self {
        self.error = Some(error);
        self.state = WatchState::Error;
        self
    }
}

/// State of the watch panel
#[derive(Debug, Clone, Default)]
pub struct WatchPanelState {
    /// All watch expressions
    watches: HashMap<u64, WatchExpression>,
    /// Next available ID
    next_id: u64,
}

impl WatchPanelState {
    /// Create new empty panel state
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a watch expression, returns its ID
    pub fn add(&mut self, expression: String) -> u64 {
        let id = self.next_id;
        self.watches.insert(id, WatchExpression::new(id, expression));
        self.next_id += 1;
        id
    }

    /// Remove a watch by ID
    pub fn remove(&mut self, id: u64) -> Option<WatchExpression> {
        self.watches.remove(&id)
    }

    /// Clear all watches
    pub fn clear(&mut self) {
        self.watches.clear();
    }

    /// Update a watch's result
    pub fn update_result(&mut self, id: u64, result: Result<String, String>) -> bool {
        if let Some(watch) = self.watches.get_mut(&id) {
            match result {
                Ok(value) => {
                    watch.result = Some(value);
                    watch.state = WatchState::Success;
                    watch.error = None;
                }
                Err(err) => {
                    watch.result = None;
                    watch.state = WatchState::Error;
                    watch.error = Some(err);
                }
            }
            true
        } else {
            false
        }
    }

    /// Set state to evaluating
    pub fn set_evaluating(&mut self, id: u64) -> bool {
        if let Some(watch) = self.watches.get_mut(&id) {
            watch.state = WatchState::Evaluating;
            true
        } else {
            false
        }
    }

    /// Get a watch by ID
    pub fn get(&self, id: u64) -> Option<&WatchExpression> {
        self.watches.get(&id)
    }

    /// Get all watches
    pub fn all(&self) -> impl Iterator<Item = &WatchExpression> {
        self.watches.values()
    }

    /// Count watches
    pub fn len(&self) -> usize {
        self.watches.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.watches.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_watch_expression() {
        let w = WatchExpression::new(1, "x + y".to_string());
        assert_eq!(w.id, 1);
        assert_eq!(w.expression, "x + y");
        assert_eq!(w.state, WatchState::Pending);
    }

    #[test]
    fn test_watch_expression_result() {
        let w = WatchExpression::new(1, "x".to_string())
            .with_result("42".to_string());
        assert_eq!(w.result, Some("42".to_string()));
        assert_eq!(w.state, WatchState::Success);
    }

    #[test]
    fn test_watch_expression_error() {
        let w = WatchExpression::new(1, "undefined_var".to_string())
            .with_error("not defined".to_string());
        assert_eq!(w.error, Some("not defined".to_string()));
        assert_eq!(w.state, WatchState::Error);
    }

    #[test]
    fn test_watch_panel_add_remove() {
        let mut panel = WatchPanelState::new();
        let id = panel.add("x".to_string());
        assert_eq!(panel.len(), 1);
        
        let removed = panel.remove(id);
        assert!(removed.is_some());
        assert!(panel.is_empty());
    }

    #[test]
    fn test_watch_panel_update_result() {
        let mut panel = WatchPanelState::new();
        let id = panel.add("x".to_string());
        
        panel.update_result(id, Ok("42".to_string()));
        assert_eq!(panel.get(id).unwrap().result, Some("42".to_string()));
        assert_eq!(panel.get(id).unwrap().state, WatchState::Success);
    }

    #[test]
    fn test_watch_panel_update_error() {
        let mut panel = WatchPanelState::new();
        let id = panel.add("bad".to_string());
        
        panel.update_result(id, Err("error".to_string()));
        assert_eq!(panel.get(id).unwrap().error, Some("error".to_string()));
        assert_eq!(panel.get(id).unwrap().state, WatchState::Error);
    }

    #[test]
    fn test_watch_panel_clear() {
        let mut panel = WatchPanelState::new();
        panel.add("a".to_string());
        panel.add("b".to_string());
        panel.clear();
        assert!(panel.is_empty());
    }

    #[test]
    fn test_watch_panel_set_evaluating() {
        let mut panel = WatchPanelState::new();
        let id = panel.add("x".to_string());
        panel.set_evaluating(id);
        assert_eq!(panel.get(id).unwrap().state, WatchState::Evaluating);
    }
}
