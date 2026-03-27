//! Variable inspection types for debugger UI

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Type of a variable
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VariableType {
    /// Primitive type (null, undefined)
    Primitive,
    /// Object type
    Object,
    /// Array type
    Array,
    /// String type
    String,
    /// Number type
    Number,
    /// Boolean type
    Boolean,
}

/// A single variable node in the tree
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableNode {
    /// Variable name
    pub name: String,
    /// String representation of value
    pub value: String,
    /// Type classification
    pub var_type: VariableType,
    /// Whether this node has children
    pub expandable: bool,
    /// Child variables (lazy-loaded)
    pub children: Vec<VariableNode>,
}

impl VariableNode {
    /// Create a new variable node
    pub fn new(name: String, value: String, var_type: VariableType) -> Self {
        Self {
            name,
            value,
            var_type,
            expandable: false,
            children: Vec::new(),
        }
    }

    /// Mark as expandable with children
    pub fn with_children(mut self, children: Vec<VariableNode>) -> Self {
        self.expandable = !children.is_empty();
        self.children = children;
        self
    }
}

/// Type of variable scope
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScopeType {
    /// Local variables in current frame
    Local,
    /// Closure variables
    Closure,
    /// Global variables
    Global,
    /// Arguments to function
    Arguments,
    /// Register variables
    Registers,
}

/// A scope containing variables
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableScope {
    /// Scope name
    pub name: String,
    /// Scope type
    pub scope_type: ScopeType,
    /// Variables in this scope
    pub variables: Vec<VariableNode>,
}

impl VariableScope {
    /// Create a new scope
    pub fn new(name: String, scope_type: ScopeType) -> Self {
        Self {
            name,
            scope_type,
            variables: Vec::new(),
        }
    }

    /// Add a variable to this scope
    pub fn add(&mut self, var: VariableNode) {
        self.variables.push(var);
    }
}

/// State of the variables panel
#[derive(Debug, Clone, Default)]
pub struct VariablesState {
    /// All scopes
    scopes: Vec<VariableScope>,
    /// Expanded node paths (for tree expansion)
    expanded_nodes: HashSet<String>,
}

impl VariablesState {
    /// Create a new empty state
    pub fn new() -> Self {
        Self::default()
    }

    /// Set scopes from debugger
    pub fn set_scopes(&mut self, scopes: Vec<VariableScope>) {
        self.scopes = scopes;
    }

    /// Get all scopes
    pub fn scopes(&self) -> &[VariableScope] {
        &self.scopes
    }

    /// Toggle expansion of a node
    pub fn toggle_expand(&mut self, path: &str) -> bool {
        if self.expanded_nodes.contains(path) {
            self.expanded_nodes.remove(path);
            false
        } else {
            self.expanded_nodes.insert(path.to_string());
            true
        }
    }

    /// Check if a node is expanded
    pub fn is_expanded(&self, path: &str) -> bool {
        self.expanded_nodes.contains(path)
    }

    /// Get scopes of a specific type
    pub fn filtered_scopes(&self, scope_type: ScopeType) -> Vec<&VariableScope> {
        self.scopes
            .iter()
            .filter(|s| s.scope_type == scope_type)
            .collect()
    }

    /// Clear all state
    pub fn clear(&mut self) {
        self.scopes.clear();
        self.expanded_nodes.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variable_node() {
        let var = VariableNode::new("x".to_string(), "42".to_string(), VariableType::Number);
        assert_eq!(var.name, "x");
        assert_eq!(var.value, "42");
        assert_eq!(var.var_type, VariableType::Number);
        assert!(!var.expandable);
    }

    #[test]
    fn test_variable_node_with_children() {
        let child = VariableNode::new("a".to_string(), "1".to_string(), VariableType::Number);
        let parent =
            VariableNode::new("obj".to_string(), "{...}".to_string(), VariableType::Object)
                .with_children(vec![child]);
        assert!(parent.expandable);
        assert_eq!(parent.children.len(), 1);
    }

    #[test]
    fn test_scope() {
        let mut scope = VariableScope::new("Local".to_string(), ScopeType::Local);
        scope.add(VariableNode::new(
            "x".to_string(),
            "1".to_string(),
            VariableType::Number,
        ));
        assert_eq!(scope.variables.len(), 1);
    }

    #[test]
    fn test_variables_state_expansion() {
        let mut state = VariablesState::new();

        // Toggle on
        assert!(state.toggle_expand("root.x"));
        assert!(state.is_expanded("root.x"));

        // Toggle off
        assert!(!state.toggle_expand("root.x"));
        assert!(!state.is_expanded("root.x"));
    }

    #[test]
    fn test_filtered_scopes() {
        let mut state = VariablesState::new();
        state.set_scopes(vec![
            VariableScope::new("Local".to_string(), ScopeType::Local),
            VariableScope::new("Global".to_string(), ScopeType::Global),
            VariableScope::new("Args".to_string(), ScopeType::Arguments),
        ]);

        let local = state.filtered_scopes(ScopeType::Local);
        assert_eq!(local.len(), 1);
        assert_eq!(local[0].name, "Local");
    }

    #[test]
    fn test_clear() {
        let mut state = VariablesState::new();
        state.toggle_expand("test");
        state.set_scopes(vec![VariableScope::new("L".to_string(), ScopeType::Local)]);
        state.clear();
        assert!(state.scopes().is_empty());
        assert!(!state.is_expanded("test"));
    }
}
