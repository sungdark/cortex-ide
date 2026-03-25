//! Breakpoint management types for debugger UI

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type of breakpoint
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BreakpointType {
    /// Source breakpoint (line in file)
    Source,
    /// Function breakpoint
    Function,
    /// Data breakpoint (watch variable)
    Data,
    /// Exception breakpoint
    Exception,
    /// Instruction breakpoint
    Instruction,
}

/// State of a breakpoint
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BreakpointState {
    /// Breakpoint is enabled
    Enabled,
    /// Breakpoint is disabled
    Disabled,
    /// Breakpoint is pending verification
    Pending,
    /// Breakpoint failed to bind
    Failed,
}

/// Information about a single breakpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreakpointInfo {
    /// Unique identifier for this breakpoint
    pub id: u64,
    /// Type of breakpoint
    pub bp_type: BreakpointType,
    /// Source file path (for Source/Instruction types)
    pub path: Option<String>,
    /// Line number (for Source type)
    pub line: Option<u32>,
    /// Condition expression (if conditional)
    pub condition: Option<String>,
    /// Current state
    pub state: BreakpointState,
}

impl BreakpointInfo {
    /// Create a new source breakpoint
    pub fn new_source(id: u64, path: String, line: u32) -> Self {
        Self {
            id,
            bp_type: BreakpointType::Source,
            path: Some(path),
            line: Some(line),
            condition: None,
            state: BreakpointState::Pending,
        }
    }

    /// Set condition on this breakpoint
    pub fn with_condition(mut self, condition: String) -> Self {
        self.condition = Some(condition);
        self
    }
}

/// Manages all breakpoints in a debug session
#[derive(Debug, Clone, Default)]
pub struct BreakpointManager {
    /// All breakpoints indexed by ID
    breakpoints: HashMap<u64, BreakpointInfo>,
    /// Next available ID
    next_id: u64,
}

impl BreakpointManager {
    /// Create a new empty breakpoint manager
    pub fn new() -> Self {
        Self {
            breakpoints: HashMap::new(),
            next_id: 0,
        }
    }

    /// Add a source breakpoint and return its ID
    pub fn add_source(&mut self, path: String, line: u32) -> u64 {
        self.add(BreakpointInfo::new_source(self.next_id, path, line))
    }

    /// Add a breakpoint and return its ID
    pub fn add(&mut self, bp: BreakpointInfo) -> u64 {
        let id = bp.id;
        self.breakpoints.insert(id, bp);
        self.next_id = self.next_id.max(id + 1);
        id
    }

    /// Remove a breakpoint by ID
    pub fn remove(&mut self, id: u64) -> Option<BreakpointInfo> {
        self.breakpoints.remove(&id)
    }

    /// Toggle a breakpoint between enabled/disabled
    pub fn toggle(&mut self, id: u64) -> bool {
        if let Some(bp) = self.breakpoints.get_mut(&id) {
            bp.state = match bp.state {
                BreakpointState::Enabled => BreakpointState::Disabled,
                BreakpointState::Disabled => BreakpointState::Enabled,
                BreakpointState::Pending | BreakpointState::Failed => BreakpointState::Disabled,
            };
            true
        } else {
            false
        }
    }

    /// Get a breakpoint by ID
    pub fn get(&self, id: u64) -> Option<&BreakpointInfo> {
        self.breakpoints.get(&id)
    }

    /// Get a mutable reference to a breakpoint by ID
    pub fn get_mut(&mut self, id: u64) -> Option<&mut BreakpointInfo> {
        self.breakpoints.get_mut(&id)
    }

    /// Get all breakpoints
    pub fn all(&self) -> impl Iterator<Item = &BreakpointInfo> {
        self.breakpoints.values()
    }

    /// Count breakpoints
    pub fn len(&self) -> usize {
        self.breakpoints.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.breakpoints.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_source_breakpoint() {
        let bp = BreakpointInfo::new_source(1, "main.rs".to_string(), 42);
        assert_eq!(bp.id, 1);
        assert_eq!(bp.bp_type, BreakpointType::Source);
        assert_eq!(bp.path, Some("main.rs".to_string()));
        assert_eq!(bp.line, Some(42));
        assert_eq!(bp.state, BreakpointState::Pending);
    }

    #[test]
    fn test_breakpoint_with_condition() {
        let bp = BreakpointInfo::new_source(1, "test.rs".to_string(), 10)
            .with_condition("x > 5".to_string());
        assert_eq!(bp.condition, Some("x > 5".to_string()));
    }

    #[test]
    fn test_breakpoint_manager_add() {
        let mut mgr = BreakpointManager::new();
        let id = mgr.add_source("app.rs".to_string(), 15);
        assert!(mgr.get(id).is_some());
        assert_eq!(mgr.len(), 1);
    }

    #[test]
    fn test_breakpoint_manager_remove() {
        let mut mgr = BreakpointManager::new();
        let id = mgr.add_source("app.rs".to_string(), 15);
        let removed = mgr.remove(id);
        assert!(removed.is_some());
        assert!(mgr.is_empty());
    }

    #[test]
    fn test_breakpoint_manager_toggle() {
        let mut mgr = BreakpointManager::new();
        let id = mgr.add_source("app.rs".to_string(), 15);
        
        // Set to enabled first
        if let Some(bp) = mgr.get_mut(id) {
            bp.state = BreakpointState::Enabled;
        }
        
        mgr.toggle(id);
        assert_eq!(mgr.get(id).unwrap().state, BreakpointState::Disabled);
        
        mgr.toggle(id);
        assert_eq!(mgr.get(id).unwrap().state, BreakpointState::Enabled);
    }

    #[test]
    fn test_toggle_nonexistent() {
        let mut mgr = BreakpointManager::new();
        assert!(!mgr.toggle(999));
    }
}
