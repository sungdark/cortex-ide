//! Focus Management Module
//!
//! This module provides focus management for accessible UI components.
//! It handles focus contexts, focus scopes, and focus trapping.
//!
//! # Focus Management
//!
//! Focus management is critical for keyboard accessibility. This module provides:
//!
//! - **Focus Context**: Tracks the active element and focus history
//! - **Focus Scopes**: Isolated focus regions (modals, dialogs)
//! - **Focus Traps**: Constrain focus within a region
//! - **Focus Indicators**: Visual feedback for focused elements

use super::accesskit::{AccessibilityRole, AccessibilityStateFlags, NodeId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Focus context tracking the current focus state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusContext {
    pub active_element: Option<NodeId>,
    pub focus_trap_regions: Vec<FocusScope>,
    pub focus_history: Vec<FocusHistoryEntry>,
    pub max_history: usize,
    pub pending_restore: Option<NodeId>,
}

impl Default for FocusContext {
    fn default() -> Self {
        Self {
            active_element: None,
            focus_trap_regions: Vec::new(),
            focus_history: Vec::new(),
            max_history: 100,
            pending_restore: None,
        }
    }
}

impl FocusContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_focus(&mut self, id: NodeId) {
        if let Some(current) = self.active_element {
            if current != id {
                self.push_history(current);
            }
        }
        self.active_element = Some(id);
    }

    pub fn clear_focus(&mut self) {
        if let Some(current) = self.active_element {
            self.push_history(current);
        }
        self.active_element = None;
    }

    pub fn get_focus(&self) -> Option<NodeId> {
        self.active_element
    }

    fn push_history(&mut self, id: NodeId) {
        self.focus_history.push(FocusHistoryEntry {
            node_id: id,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
        });
        while self.focus_history.len() > self.max_history {
            self.focus_history.remove(0);
        }
    }

    pub fn restore_focus(&mut self) -> Option<NodeId> {
        if let Some(entry) = self.focus_history.pop() {
            self.active_element = Some(entry.node_id);
            Some(entry.node_id)
        } else {
            None
        }
    }

    pub fn push_focus_scope(&mut self, scope: FocusScope) {
        self.focus_trap_regions.push(scope);
    }

    pub fn pop_focus_scope(&mut self) -> Option<FocusScope> {
        self.focus_trap_regions.pop()
    }

    pub fn current_scope(&self) -> Option<&FocusScope> {
        self.focus_trap_regions.last()
    }

    pub fn current_scope_mut(&mut self) -> Option<&mut FocusScope> {
        self.focus_trap_regions.last_mut()
    }

    pub fn in_focus_scope(&self) -> bool {
        !self.focus_trap_regions.is_empty()
    }

    pub fn set_pending_restore(&mut self, id: NodeId) {
        self.pending_restore = Some(id);
    }

    pub fn take_pending_restore(&mut self) -> Option<NodeId> {
        self.pending_restore.take()
    }

    pub fn get_history(&self) -> &[FocusHistoryEntry] {
        &self.focus_history
    }

    pub fn clear_history(&mut self) {
        self.focus_history.clear();
    }
}

/// Entry in the focus history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusHistoryEntry {
    pub node_id: NodeId,
    pub timestamp: u64,
}

/// Focus scope for isolating focus regions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusScope {
    pub scope_id: NodeId,
    pub elements: Vec<NodeId>,
    pub is_modal: bool,
    pub initial_focus: Option<NodeId>,
    pub restore_focus_on_exit: bool,
    pub previous_focus: Option<NodeId>,
}

impl FocusScope {
    pub fn new(scope_id: NodeId) -> Self {
        Self {
            scope_id,
            elements: Vec::new(),
            is_modal: false,
            initial_focus: None,
            restore_focus_on_exit: true,
            previous_focus: None,
        }
    }

    pub fn modal(scope_id: NodeId) -> Self {
        Self {
            scope_id,
            elements: Vec::new(),
            is_modal: true,
            initial_focus: None,
            restore_focus_on_exit: true,
            previous_focus: None,
        }
    }

    pub fn add_element(&mut self, id: NodeId) {
        if !self.elements.contains(&id) {
            self.elements.push(id);
        }
    }

    pub fn remove_element(&mut self, id: NodeId) {
        self.elements.retain(|&e| e != id);
    }

    pub fn contains(&self, id: NodeId) -> bool {
        self.elements.contains(&id)
    }

    pub fn first(&self) -> Option<NodeId> {
        self.elements.first().copied()
    }

    pub fn last(&self) -> Option<NodeId> {
        self.elements.last().copied()
    }

    pub fn next(&self, current: NodeId) -> Option<NodeId> {
        let pos = self.elements.iter().position(|&id| id == current)?;
        if pos + 1 < self.elements.len() {
            Some(self.elements[pos + 1])
        } else {
            Some(self.elements[0])
        }
    }

    pub fn previous(&self, current: NodeId) -> Option<NodeId> {
        if self.elements.is_empty() {
            return None;
        }
        let pos = self.elements.iter().position(|&id| id == current)?;
        if pos == 0 {
            Some(*self.elements.last().unwrap())
        } else {
            Some(self.elements[pos - 1])
        }
    }

    pub fn set_initial_focus(&mut self, id: NodeId) {
        self.initial_focus = Some(id);
    }

    pub fn get_initial_focus(&self) -> Option<NodeId> {
        self.initial_focus.or_else(|| self.first())
    }
}

/// Focus manager for application-wide focus control.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusManager {
    pub context: FocusContext,
    pub scopes: HashMap<NodeId, FocusScope>,
    pub active_scope: Option<NodeId>,
    pub focusable_elements: HashMap<NodeId, FocusableInfo>,
}

impl Default for FocusManager {
    fn default() -> Self {
        Self {
            context: FocusContext::new(),
            scopes: HashMap::new(),
            active_scope: None,
            focusable_elements: HashMap::new(),
        }
    }
}

impl FocusManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, id: NodeId, info: FocusableInfo) {
        self.focusable_elements.insert(id, info);
    }

    pub fn unregister(&mut self, id: NodeId) {
        self.focusable_elements.remove(&id);
        for scope in self.scopes.values_mut() {
            scope.remove_element(id);
        }
    }

    pub fn set_focus(&mut self, id: NodeId) -> bool {
        if !self.focusable_elements.contains_key(&id) {
            return false;
        }
        self.context.set_focus(id);
        true
    }

    pub fn get_focus(&self) -> Option<NodeId> {
        self.context.get_focus()
    }

    pub fn clear_focus(&mut self) {
        self.context.clear_focus();
    }

    pub fn restore_focus(&mut self) -> Option<NodeId> {
        self.context.restore_focus()
    }

    pub fn create_scope(&mut self, scope: FocusScope) {
        let scope_id = scope.scope_id;
        self.scopes.insert(scope_id, scope);
    }

    pub fn create_modal_scope(&mut self, scope_id: NodeId) {
        let scope = FocusScope::modal(scope_id);
        self.scopes.insert(scope_id, scope);
    }

    pub fn push_scope(&mut self, scope_id: NodeId) -> bool {
        if let Some(scope) = self.scopes.get(&scope_id).cloned() {
            if let Some(current) = self.context.get_focus() {
                if let Some(scope_ref) = self.scopes.get_mut(&scope_id) {
                    scope_ref.previous_focus = Some(current);
                }
            }
            self.context.push_focus_scope(scope);
            self.active_scope = Some(scope_id);

            if let Some(scope_ref) = self.scopes.get(&scope_id) {
                if let Some(initial) = scope_ref.get_initial_focus() {
                    self.context.set_focus(initial);
                }
            }
            return true;
        }
        false
    }

    pub fn pop_scope(&mut self) -> Option<NodeId> {
        let scope = self.context.pop_focus_scope();
        if let Some(ref scope) = scope {
            self.active_scope = self.context.current_scope().map(|s| s.scope_id);
            if scope.restore_focus_on_exit {
                if let Some(prev) = scope.previous_focus {
                    self.context.set_focus(prev);
                    return Some(prev);
                }
            }
        } else {
            self.active_scope = None;
        }
        None
    }

    pub fn add_to_scope(&mut self, scope_id: NodeId, element_id: NodeId) {
        if let Some(scope) = self.scopes.get_mut(&scope_id) {
            scope.add_element(element_id);
        }
    }

    pub fn remove_scope(&mut self, scope_id: NodeId) {
        if self.active_scope == Some(scope_id) {
            self.pop_scope();
        }
        self.scopes.remove(&scope_id);
    }

    pub fn focus_next(&mut self) -> Option<NodeId> {
        if let Some(scope_id) = self.active_scope {
            if let Some(current) = self.context.get_focus() {
                if let Some(scope) = self.scopes.get(&scope_id) {
                    if let Some(next) = scope.next(current) {
                        self.context.set_focus(next);
                        return Some(next);
                    }
                }
            }
        }
        self.focus_next_global()
    }

    pub fn focus_previous(&mut self) -> Option<NodeId> {
        if let Some(scope_id) = self.active_scope {
            if let Some(current) = self.context.get_focus() {
                if let Some(scope) = self.scopes.get(&scope_id) {
                    if let Some(prev) = scope.previous(current) {
                        self.context.set_focus(prev);
                        return Some(prev);
                    }
                }
            }
        }
        self.focus_previous_global()
    }

    fn focus_next_global(&mut self) -> Option<NodeId> {
        let current = self.context.get_focus()?;
        let elements: Vec<_> = self.focusable_elements.keys().copied().collect();
        let pos = elements.iter().position(|&id| id == current)?;

        let next = if pos + 1 < elements.len() {
            elements[pos + 1]
        } else {
            elements[0]
        };

        self.context.set_focus(next);
        Some(next)
    }

    fn focus_previous_global(&mut self) -> Option<NodeId> {
        let current = self.context.get_focus()?;
        let elements: Vec<_> = self.focusable_elements.keys().copied().collect();
        let pos = elements.iter().position(|&id| id == current)?;

        let prev = if pos == 0 {
            *elements.last().unwrap()
        } else {
            elements[pos - 1]
        };

        self.context.set_focus(prev);
        Some(prev)
    }

    pub fn focus_first(&mut self) -> Option<NodeId> {
        if let Some(scope_id) = self.active_scope {
            if let Some(scope) = self.scopes.get(&scope_id) {
                if let Some(first) = scope.first() {
                    self.context.set_focus(first);
                    return Some(first);
                }
            }
        }
        let first = self.focusable_elements.keys().next().copied()?;
        self.context.set_focus(first);
        Some(first)
    }

    pub fn focus_last(&mut self) -> Option<NodeId> {
        if let Some(scope_id) = self.active_scope {
            if let Some(scope) = self.scopes.get(&scope_id) {
                if let Some(last) = scope.last() {
                    self.context.set_focus(last);
                    return Some(last);
                }
            }
        }
        let last = self.focusable_elements.keys().last().copied()?;
        self.context.set_focus(last);
        Some(last)
    }

    pub fn is_focusable(&self, id: NodeId) -> bool {
        self.focusable_elements.contains_key(&id)
    }

    pub fn get_info(&self, id: NodeId) -> Option<&FocusableInfo> {
        self.focusable_elements.get(&id)
    }

    pub fn get_focusable_count(&self) -> usize {
        self.focusable_elements.len()
    }

    pub fn in_modal_scope(&self) -> bool {
        self.context
            .current_scope()
            .map(|s| s.is_modal)
            .unwrap_or(false)
    }
}

/// Information about a focusable element.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusableInfo {
    pub role: AccessibilityRole,
    pub tab_index: i32,
    pub focusable: bool,
    pub visible: bool,
    pub enabled: bool,
}

impl Default for FocusableInfo {
    fn default() -> Self {
        Self {
            role: AccessibilityRole::Unknown,
            tab_index: 0,
            focusable: true,
            visible: true,
            enabled: true,
        }
    }
}

impl FocusableInfo {
    pub fn new(role: AccessibilityRole) -> Self {
        Self {
            role,
            ..Self::default()
        }
    }

    pub fn with_tab_index(mut self, index: i32) -> Self {
        self.tab_index = index;
        self
    }

    pub fn with_focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn can_focus(&self) -> bool {
        self.focusable && self.visible && self.enabled && self.tab_index >= 0
    }
}

/// Focus indicator configuration for visual focus rings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusIndicator {
    pub enabled: bool,
    pub color: String,
    pub width: f64,
    pub offset: f64,
    pub style: FocusStyle,
}

impl Default for FocusIndicator {
    fn default() -> Self {
        Self {
            enabled: true,
            color: "#007acc".to_string(),
            width: 2.0,
            offset: 2.0,
            style: FocusStyle::Solid,
        }
    }
}

impl FocusIndicator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }

    pub fn set_color(&mut self, color: impl Into<String>) {
        self.color = color.into();
    }

    pub fn set_width(&mut self, width: f64) {
        self.width = width;
    }

    pub fn set_style(&mut self, style: FocusStyle) {
        self.style = style;
    }
}

/// Focus ring style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FocusStyle {
    Solid,
    Dotted,
    Dashed,
    Double,
    None,
}

impl Default for FocusStyle {
    fn default() -> Self {
        Self::Solid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_focus_context_default() {
        let ctx = FocusContext::default();
        assert!(ctx.active_element.is_none());
        assert!(ctx.focus_trap_regions.is_empty());
        assert!(ctx.focus_history.is_empty());
    }

    #[test]
    fn test_focus_context_set_focus() {
        let mut ctx = FocusContext::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);

        ctx.set_focus(id1);
        assert_eq!(ctx.active_element, Some(id1));

        ctx.set_focus(id2);
        assert_eq!(ctx.active_element, Some(id2));
        assert_eq!(ctx.focus_history.len(), 1);
        assert_eq!(ctx.focus_history[0].node_id, id1);
    }

    #[test]
    fn test_focus_context_restore() {
        let mut ctx = FocusContext::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);

        ctx.set_focus(id1);
        ctx.set_focus(id2);

        let restored = ctx.restore_focus();
        assert_eq!(restored, Some(id1));
        assert_eq!(ctx.active_element, Some(id1));
    }

    #[test]
    fn test_focus_context_clear() {
        let mut ctx = FocusContext::new();
        let id = NodeId(1);

        ctx.set_focus(id);
        ctx.clear_focus();

        assert!(ctx.active_element.is_none());
        assert_eq!(ctx.focus_history.len(), 1);
    }

    #[test]
    fn test_focus_scope() {
        let mut scope = FocusScope::new(NodeId(100));
        let id1 = NodeId(1);
        let id2 = NodeId(2);

        scope.add_element(id1);
        scope.add_element(id2);

        assert_eq!(scope.elements.len(), 2);
        assert!(scope.contains(id1));
        assert_eq!(scope.first(), Some(id1));
        assert_eq!(scope.last(), Some(id2));
    }

    #[test]
    fn test_focus_scope_navigation() {
        let mut scope = FocusScope::new(NodeId(100));
        let id1 = NodeId(1);
        let id2 = NodeId(2);
        let id3 = NodeId(3);

        scope.add_element(id1);
        scope.add_element(id2);
        scope.add_element(id3);

        assert_eq!(scope.next(id1), Some(id2));
        assert_eq!(scope.next(id2), Some(id3));
        assert_eq!(scope.next(id3), Some(id1));

        assert_eq!(scope.previous(id1), Some(id3));
        assert_eq!(scope.previous(id2), Some(id1));
        assert_eq!(scope.previous(id3), Some(id2));
    }

    #[test]
    fn test_focus_scope_modal() {
        let scope = FocusScope::modal(NodeId(100));
        assert!(scope.is_modal);
        assert!(scope.restore_focus_on_exit);
    }

    #[test]
    fn test_focus_manager_register() {
        let mut manager = FocusManager::new();
        let id = NodeId(1);
        let info = FocusableInfo::new(AccessibilityRole::Button);

        manager.register(id, info.clone());

        assert!(manager.is_focusable(id));
        assert!(manager.get_info(id).is_some());
        assert_eq!(manager.get_focusable_count(), 1);
    }

    #[test]
    fn test_focus_manager_unregister() {
        let mut manager = FocusManager::new();
        let id = NodeId(1);

        manager.register(id, FocusableInfo::new(AccessibilityRole::Button));
        manager.unregister(id);

        assert!(!manager.is_focusable(id));
        assert_eq!(manager.get_focusable_count(), 0);
    }

    #[test]
    fn test_focus_manager_set_focus() {
        let mut manager = FocusManager::new();
        let id = NodeId(1);

        manager.register(id, FocusableInfo::new(AccessibilityRole::Button));
        assert!(manager.set_focus(id));
        assert_eq!(manager.get_focus(), Some(id));
    }

    #[test]
    fn test_focus_manager_invalid_focus() {
        let mut manager = FocusManager::new();
        let id = NodeId(1);

        assert!(!manager.set_focus(id));
        assert!(manager.get_focus().is_none());
    }

    #[test]
    fn test_focus_manager_scope() {
        let mut manager = FocusManager::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);
        let scope_id = NodeId(100);

        manager.register(id1, FocusableInfo::new(AccessibilityRole::Button));
        manager.register(id2, FocusableInfo::new(AccessibilityRole::Button));

        manager.create_scope(FocusScope::new(scope_id));
        manager.add_to_scope(scope_id, id1);
        manager.add_to_scope(scope_id, id2);

        manager.push_scope(scope_id);

        assert_eq!(manager.active_scope, Some(scope_id));
    }

    #[test]
    fn test_focus_manager_pop_scope() {
        let mut manager = FocusManager::new();
        let id = NodeId(1);
        let scope_id = NodeId(100);

        manager.register(id, FocusableInfo::new(AccessibilityRole::Button));
        manager.set_focus(id);

        let mut scope = FocusScope::new(scope_id);
        scope.add_element(NodeId(2));
        manager.create_scope(scope);

        manager.push_scope(scope_id);
        assert_eq!(manager.active_scope, Some(scope_id));

        manager.pop_scope();
        assert_eq!(manager.active_scope, None);
    }

    #[test]
    fn test_focusable_info_can_focus() {
        let info = FocusableInfo::new(AccessibilityRole::Button);
        assert!(info.can_focus());

        let disabled = FocusableInfo::new(AccessibilityRole::Button).with_enabled(false);
        assert!(!disabled.can_focus());

        let hidden = FocusableInfo::new(AccessibilityRole::Button).with_visible(false);
        assert!(!hidden.can_focus());

        let negative_tab = FocusableInfo::new(AccessibilityRole::Button).with_tab_index(-1);
        assert!(!negative_tab.can_focus());
    }

    #[test]
    fn test_focus_indicator() {
        let mut indicator = FocusIndicator::new();

        assert!(indicator.enabled);

        indicator.disable();
        assert!(!indicator.enabled);

        indicator.set_color("#ff0000");
        assert_eq!(indicator.color, "#ff0000");

        indicator.set_width(4.0);
        assert_eq!(indicator.width, 4.0);

        indicator.set_style(FocusStyle::Dotted);
        assert_eq!(indicator.style, FocusStyle::Dotted);
    }

    #[test]
    fn test_focus_style_default() {
        assert_eq!(FocusStyle::default(), FocusStyle::Solid);
    }

    #[test]
    fn test_focus_history_limit() {
        let mut ctx = FocusContext::new();
        ctx.max_history = 5;

        for i in 0..10 {
            ctx.set_focus(NodeId(i));
        }

        assert_eq!(ctx.focus_history.len(), 5);
    }

    #[test]
    fn test_pending_restore() {
        let mut ctx = FocusContext::new();
        let id = NodeId(1);

        ctx.set_pending_restore(id);
        assert_eq!(ctx.pending_restore, Some(id));

        let restored = ctx.take_pending_restore();
        assert_eq!(restored, Some(id));
        assert!(ctx.pending_restore.is_none());
    }
}
