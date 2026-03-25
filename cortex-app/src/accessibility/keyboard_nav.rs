//! Keyboard Navigation Module
//!
//! This module provides keyboard navigation support for the accessibility system.
//! It handles focus traversal, directional navigation, and keyboard shortcuts.
//!
//! # Navigation Patterns
//!
//! The module supports several navigation patterns:
//!
//! ## Tab Navigation
//! Linear tab order through focusable elements (Tab/Shift+Tab)
//!
//! ## Directional Navigation
//! 2D grid navigation (Arrow keys) used in menus, trees, and tables
//!
//! ## Group Navigation
//! Navigation within logical groups (radio groups, tab lists)

use super::accesskit::{AccessibilityRole, AccessibilityStateFlags, NodeId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Direction for navigation operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NavigationDirection {
    /// Next element in tab order
    Next,
    /// Previous element in tab order
    Previous,
    /// Next element upward (visual)
    Up,
    /// Next element downward (visual)
    Down,
    /// Next element to the left
    Left,
    /// Next element to the right
    Right,
    /// First element in group
    First,
    /// Last element in group
    Last,
    /// Next item in a list/grid (context-dependent)
    Forward,
    /// Previous item in a list/grid (context-dependent)
    Backward,
}

impl NavigationDirection {
    pub fn is_horizontal(&self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    pub fn is_vertical(&self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }

    pub fn is_linear(&self) -> bool {
        matches!(self, Self::Next | Self::Previous | Self::First | Self::Last)
    }

    pub fn reverse(&self) -> Self {
        match self {
            Self::Next => Self::Previous,
            Self::Previous => Self::Next,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::First => Self::Last,
            Self::Last => Self::First,
            Self::Forward => Self::Backward,
            Self::Backward => Self::Forward,
        }
    }
}

/// Focus ring configuration for keyboard navigation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusRing {
    pub current_focus: Option<NodeId>,
    pub focus_order: Vec<NodeId>,
    pub tab_index: HashMap<NodeId, i32>,
    pub visible: bool,
    pub color: String,
    pub width: f64,
    pub offset: f64,
}

impl Default for FocusRing {
    fn default() -> Self {
        Self {
            current_focus: None,
            focus_order: Vec::new(),
            tab_index: HashMap::new(),
            visible: true,
            color: "#007acc".to_string(),
            width: 2.0,
            offset: 2.0,
        }
    }
}

impl FocusRing {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub fn set_color(&mut self, color: impl Into<String>) {
        self.color = color.into();
    }

    pub fn set_width(&mut self, width: f64) {
        self.width = width;
    }

    pub fn set_offset(&mut self, offset: f64) {
        self.offset = offset;
    }

    pub fn add_to_order(&mut self, id: NodeId, index: Option<i32>) {
        if let Some(ix) = index {
            self.tab_index.insert(id, ix);
        } else {
            self.tab_index.insert(id, 0);
        }
        self.rebuild_order();
    }

    pub fn remove_from_order(&mut self, id: NodeId) {
        self.tab_index.remove(&id);
        self.focus_order.retain(|&i| i != id);
    }

    fn rebuild_order(&mut self) {
        let mut entries: Vec<_> = self
            .tab_index
            .iter()
            .filter(|(_, &ix)| ix >= 0)
            .collect();
        entries.sort_by_key(|(_, &ix)| ix);
        self.focus_order = entries.iter().map(|(&id, _)| id).collect();
    }

    pub fn get_focus(&self) -> Option<NodeId> {
        self.current_focus
    }

    pub fn set_focus(&mut self, id: NodeId) {
        self.current_focus = Some(id);
    }

    pub fn clear_focus(&mut self) {
        self.current_focus = None;
    }

    pub fn is_focusable(&self, id: NodeId) -> bool {
        self.tab_index.contains_key(&id)
    }
}

/// Navigation mode for different contexts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NavigationMode {
    /// Standard tab navigation
    Tab,
    /// Arrow key navigation (menus, trees)
    Arrow,
    /// Grid navigation (tables, spreadsheets)
    Grid,
    /// Virtual navigation (screen reader cursor)
    Virtual,
}

impl Default for NavigationMode {
    fn default() -> Self {
        Self::Tab
    }
}

/// Focus trap configuration for modal dialogs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusTrap {
    pub scope_id: NodeId,
    pub elements: Vec<NodeId>,
    pub is_modal: bool,
    pub restore_focus_on_exit: bool,
    pub previous_focus: Option<NodeId>,
}

impl FocusTrap {
    pub fn new(scope_id: NodeId, is_modal: bool) -> Self {
        Self {
            scope_id,
            elements: Vec::new(),
            is_modal,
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
}

/// Keyboard navigation state manager.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyboardNavigationState {
    pub focusable_widgets: Vec<NodeId>,
    pub current_focus: Option<NodeId>,
    pub history: Vec<NodeId>,
    pub max_history: usize,
    pub mode: NavigationMode,
    pub active_trap: Option<FocusTrap>,
    pub focus_traps: HashMap<NodeId, FocusTrap>,
    pub role_focus_order: HashMap<AccessibilityRole, Vec<NodeId>>,
}

impl Default for KeyboardNavigationState {
    fn default() -> Self {
        Self {
            focusable_widgets: Vec::new(),
            current_focus: None,
            history: Vec::new(),
            max_history: 50,
            mode: NavigationMode::default(),
            active_trap: None,
            focus_traps: HashMap::new(),
            role_focus_order: HashMap::new(),
        }
    }
}

impl KeyboardNavigationState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_focusable(&mut self, id: NodeId, role: AccessibilityRole) {
        if !self.focusable_widgets.contains(&id) {
            self.focusable_widgets.push(id);
        }
        self.role_focus_order
            .entry(role)
            .or_insert_with(Vec::new)
            .push(id);
    }

    pub fn unregister_focusable(&mut self, id: NodeId) {
        self.focusable_widgets.retain(|&i| i != id);
        for order in self.role_focus_order.values_mut() {
            order.retain(|&i| i != id);
        }
    }

    pub fn move_focus(&mut self, direction: NavigationDirection) -> Option<NodeId> {
        match direction {
            NavigationDirection::Next => self.focus_next(),
            NavigationDirection::Previous => self.focus_previous(),
            NavigationDirection::First => self.focus_first(),
            NavigationDirection::Last => self.focus_last(),
            NavigationDirection::Forward => self.focus_forward(),
            NavigationDirection::Backward => self.focus_backward(),
            _ => None,
        }
    }

    pub fn focus_next(&mut self) -> Option<NodeId> {
        if self.focusable_widgets.is_empty() {
            return None;
        }

        if let Some(trap) = &self.active_trap {
            return self.focus_next_in_trap(trap);
        }

        let current_pos = self
            .current_focus
            .and_then(|id| self.focusable_widgets.iter().position(|&i| i == id));

        let next_id = match current_pos {
            Some(pos) if pos + 1 < self.focusable_widgets.len() => {
                self.focusable_widgets[pos + 1]
            }
            Some(_) => self.focusable_widgets[0],
            None => self.focusable_widgets[0],
        };

        self.set_focus_internal(next_id);
        Some(next_id)
    }

    pub fn focus_previous(&mut self) -> Option<NodeId> {
        if self.focusable_widgets.is_empty() {
            return None;
        }

        if let Some(trap) = &self.active_trap {
            return self.focus_previous_in_trap(trap);
        }

        let current_pos = self
            .current_focus
            .and_then(|id| self.focusable_widgets.iter().position(|&i| i == id));

        let prev_id = match current_pos {
            Some(0) => *self.focusable_widgets.last().unwrap(),
            Some(pos) => self.focusable_widgets[pos - 1],
            None => *self.focusable_widgets.last().unwrap(),
        };

        self.set_focus_internal(prev_id);
        Some(prev_id)
    }

    pub fn focus_first(&mut self) -> Option<NodeId> {
        if self.focusable_widgets.is_empty() {
            return None;
        }

        let first = if let Some(trap) = &self.active_trap {
            trap.first()?
        } else {
            self.focusable_widgets[0]
        };

        self.set_focus_internal(first);
        Some(first)
    }

    pub fn focus_last(&mut self) -> Option<NodeId> {
        if self.focusable_widgets.is_empty() {
            return None;
        }

        let last = if let Some(trap) = &self.active_trap {
            trap.last()?
        } else {
            *self.focusable_widgets.last().unwrap()
        };

        self.set_focus_internal(last);
        Some(last)
    }

    pub fn focus_forward(&mut self) -> Option<NodeId> {
        self.focus_next()
    }

    pub fn focus_backward(&mut self) -> Option<NodeId> {
        self.focus_previous()
    }

    pub fn focus_up(&mut self) -> Option<NodeId> {
        self.focus_directional_vertical(true)
    }

    pub fn focus_down(&mut self) -> Option<NodeId> {
        self.focus_directional_vertical(false)
    }

    pub fn focus_left(&mut self) -> Option<NodeId> {
        self.focus_directional_horizontal(true)
    }

    pub fn focus_right(&mut self) -> Option<NodeId> {
        self.focus_directional_horizontal(false)
    }

    fn focus_directional_vertical(&mut self, _up: bool) -> Option<NodeId> {
        if self.mode != NavigationMode::Arrow && self.mode != NavigationMode::Grid {
            return None;
        }
        self.focus_next()
    }

    fn focus_directional_horizontal(&mut self, _left: bool) -> Option<NodeId> {
        if self.mode != NavigationMode::Arrow && self.mode != NavigationMode::Grid {
            return None;
        }
        self.focus_next()
    }

    fn focus_next_in_trap(&mut self, trap: &FocusTrap) -> Option<NodeId> {
        let current_pos = self
            .current_focus
            .and_then(|id| trap.elements.iter().position(|&i| i == id));

        let next_id = match current_pos {
            Some(pos) if pos + 1 < trap.elements.len() => trap.elements[pos + 1],
            Some(_) => trap.elements[0],
            None => trap.elements[0],
        };

        self.set_focus_internal(next_id);
        Some(next_id)
    }

    fn focus_previous_in_trap(&mut self, trap: &FocusTrap) -> Option<NodeId> {
        let current_pos = self
            .current_focus
            .and_then(|id| trap.elements.iter().position(|&i| i == id));

        let prev_id = match current_pos {
            Some(0) => *trap.elements.last().unwrap(),
            Some(pos) => trap.elements[pos - 1],
            None => *trap.elements.last().unwrap(),
        };

        self.set_focus_internal(prev_id);
        Some(prev_id)
    }

    fn set_focus_internal(&mut self, id: NodeId) {
        if let Some(current) = self.current_focus {
            if current != id {
                self.push_history(current);
            }
        }
        self.current_focus = Some(id);
    }

    pub fn set_focus(&mut self, id: NodeId) {
        self.set_focus_internal(id);
    }

    pub fn clear_focus(&mut self) {
        if let Some(current) = self.current_focus {
            self.push_history(current);
        }
        self.current_focus = None;
    }

    fn push_history(&mut self, id: NodeId) {
        self.history.push(id);
        if self.history.len() > self.max_history {
            self.history.remove(0);
        }
    }

    pub fn pop_history(&mut self) -> Option<NodeId> {
        self.history.pop()
    }

    pub fn restore_previous_focus(&mut self) -> Option<NodeId> {
        if let Some(prev) = self.pop_history() {
            self.current_focus = Some(prev);
            Some(prev)
        } else {
            None
        }
    }

    pub fn enter_focus_trap(&mut self, scope_id: NodeId) {
        if let Some(mut trap) = self.focus_traps.get(&scope_id).cloned() {
            trap.previous_focus = self.current_focus;
            self.active_trap = Some(trap);
            if let Some(first) = self.active_trap.as_ref().and_then(|t| t.first()) {
                self.set_focus_internal(first);
            }
        }
    }

    pub fn exit_focus_trap(&mut self) -> Option<NodeId> {
        if let Some(trap) = self.active_trap.take() {
            if trap.restore_focus_on_exit {
                if let Some(prev) = trap.previous_focus {
                    self.set_focus_internal(prev);
                    return Some(prev);
                }
            }
        }
        self.focus_first()
    }

    pub fn create_focus_trap(&mut self, scope_id: NodeId, is_modal: bool) {
        let trap = FocusTrap::new(scope_id, is_modal);
        self.focus_traps.insert(scope_id, trap);
    }

    pub fn add_to_trap(&mut self, scope_id: NodeId, element_id: NodeId) {
        if let Some(trap) = self.focus_traps.get_mut(&scope_id) {
            trap.add_element(element_id);
        }
    }

    pub fn remove_focus_trap(&mut self, scope_id: NodeId) {
        if self.active_trap.as_ref().map(|t| t.scope_id) == Some(scope_id) {
            self.exit_focus_trap();
        }
        self.focus_traps.remove(&scope_id);
    }

    pub fn set_mode(&mut self, mode: NavigationMode) {
        self.mode = mode;
    }

    pub fn get_mode(&self) -> NavigationMode {
        self.mode
    }

    pub fn is_focusable(&self, id: NodeId) -> bool {
        self.focusable_widgets.contains(&id)
    }

    pub fn get_focusable_count(&self) -> usize {
        self.focusable_widgets.len()
    }

    pub fn get_by_role(&self, role: AccessibilityRole) -> Option<&Vec<NodeId>> {
        self.role_focus_order.get(&role)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_navigation_direction_reverse() {
        assert_eq!(NavigationDirection::Next.reverse(), NavigationDirection::Previous);
        assert_eq!(NavigationDirection::Up.reverse(), NavigationDirection::Down);
        assert_eq!(NavigationDirection::Left.reverse(), NavigationDirection::Right);
        assert_eq!(NavigationDirection::First.reverse(), NavigationDirection::Last);
    }

    #[test]
    fn test_navigation_direction_checks() {
        assert!(NavigationDirection::Left.is_horizontal());
        assert!(NavigationDirection::Up.is_vertical());
        assert!(NavigationDirection::Next.is_linear());
        assert!(!NavigationDirection::Up.is_horizontal());
        assert!(!NavigationDirection::Left.is_vertical());
    }

    #[test]
    fn test_focus_ring_default() {
        let ring = FocusRing::default();
        assert!(ring.visible);
        assert_eq!(ring.color, "#007acc");
        assert_eq!(ring.width, 2.0);
        assert_eq!(ring.offset, 2.0);
        assert!(ring.current_focus.is_none());
    }

    #[test]
    fn test_focus_ring_order() {
        let mut ring = FocusRing::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);
        let id3 = NodeId(3);

        ring.add_to_order(id1, Some(2));
        ring.add_to_order(id2, Some(1));
        ring.add_to_order(id3, Some(3));

        assert_eq!(ring.focus_order, vec![id2, id1, id3]);

        ring.remove_from_order(id2);
        assert_eq!(ring.focus_order, vec![id1, id3]);
    }

    #[test]
    fn test_focus_ring_visibility() {
        let mut ring = FocusRing::new();
        ring.set_visible(false);
        assert!(!ring.visible);

        ring.set_color("#ff0000");
        assert_eq!(ring.color, "#ff0000");

        ring.set_width(4.0);
        assert_eq!(ring.width, 4.0);
    }

    #[test]
    fn test_keyboard_navigation_state_default() {
        let state = KeyboardNavigationState::default();
        assert!(state.focusable_widgets.is_empty());
        assert!(state.current_focus.is_none());
        assert!(state.history.is_empty());
        assert_eq!(state.mode, NavigationMode::Tab);
    }

    #[test]
    fn test_register_focusable() {
        let mut state = KeyboardNavigationState::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);

        state.register_focusable(id1, AccessibilityRole::Button);
        state.register_focusable(id2, AccessibilityRole::Button);

        assert_eq!(state.focusable_widgets.len(), 2);
        assert!(state.is_focusable(id1));
        assert!(state.is_focusable(id2));
    }

    #[test]
    fn test_unregister_focusable() {
        let mut state = KeyboardNavigationState::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);

        state.register_focusable(id1, AccessibilityRole::Button);
        state.register_focusable(id2, AccessibilityRole::TextField);
        state.unregister_focusable(id1);

        assert!(!state.is_focusable(id1));
        assert!(state.is_focusable(id2));
    }

    #[test]
    fn test_focus_next() {
        let mut state = KeyboardNavigationState::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);
        let id3 = NodeId(3);

        state.register_focusable(id1, AccessibilityRole::Button);
        state.register_focusable(id2, AccessibilityRole::Button);
        state.register_focusable(id3, AccessibilityRole::Button);

        let next = state.focus_next();
        assert_eq!(next, Some(id1));
        assert_eq!(state.current_focus, Some(id1));

        let next = state.focus_next();
        assert_eq!(next, Some(id2));
        assert_eq!(state.current_focus, Some(id2));

        let next = state.focus_next();
        assert_eq!(next, Some(id3));
        assert_eq!(state.current_focus, Some(id3));

        let next = state.focus_next();
        assert_eq!(next, Some(id1));
    }

    #[test]
    fn test_focus_previous() {
        let mut state = KeyboardNavigationState::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);
        let id3 = NodeId(3);

        state.register_focusable(id1, AccessibilityRole::Button);
        state.register_focusable(id2, AccessibilityRole::Button);
        state.register_focusable(id3, AccessibilityRole::Button);

        state.set_focus(id1);
        let prev = state.focus_previous();
        assert_eq!(prev, Some(id3));
        assert_eq!(state.current_focus, Some(id3));
    }

    #[test]
    fn test_focus_first_last() {
        let mut state = KeyboardNavigationState::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);
        let id3 = NodeId(3);

        state.register_focusable(id1, AccessibilityRole::Button);
        state.register_focusable(id2, AccessibilityRole::Button);
        state.register_focusable(id3, AccessibilityRole::Button);

        let first = state.focus_first();
        assert_eq!(first, Some(id1));
        assert_eq!(state.current_focus, Some(id1));

        let last = state.focus_last();
        assert_eq!(last, Some(id3));
        assert_eq!(state.current_focus, Some(id3));
    }

    #[test]
    fn test_focus_history() {
        let mut state = KeyboardNavigationState::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);

        state.register_focusable(id1, AccessibilityRole::Button);
        state.register_focusable(id2, AccessibilityRole::Button);

        state.set_focus(id1);
        state.set_focus(id2);

        assert_eq!(state.history.len(), 1);
        assert_eq!(state.history[0], id1);

        let restored = state.restore_previous_focus();
        assert_eq!(restored, Some(id1));
        assert_eq!(state.current_focus, Some(id1));
    }

    #[test]
    fn test_focus_trap() {
        let mut state = KeyboardNavigationState::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);
        let id3 = NodeId(3);
        let trap_id = NodeId(100);

        state.register_focusable(id1, AccessibilityRole::Button);
        state.register_focusable(id2, AccessibilityRole::Button);
        state.register_focusable(id3, AccessibilityRole::Button);

        state.create_focus_trap(trap_id, true);
        state.add_to_trap(trap_id, id1);
        state.add_to_trap(trap_id, id2);

        state.set_focus(id3);
        state.enter_focus_trap(trap_id);

        assert_eq!(state.current_focus, Some(id1));

        state.focus_next();
        assert_eq!(state.current_focus, Some(id2));

        state.focus_next();
        assert_eq!(state.current_focus, Some(id1));

        let exited = state.exit_focus_trap();
        assert_eq!(exited, Some(id3));
    }

    #[test]
    fn test_move_focus() {
        let mut state = KeyboardNavigationState::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);

        state.register_focusable(id1, AccessibilityRole::Button);
        state.register_focusable(id2, AccessibilityRole::Button);

        let next = state.move_focus(NavigationDirection::Next);
        assert_eq!(next, Some(id1));

        let next = state.move_focus(NavigationDirection::Next);
        assert_eq!(next, Some(id2));

        let prev = state.move_focus(NavigationDirection::Previous);
        assert_eq!(prev, Some(id1));

        let last = state.move_focus(NavigationDirection::Last);
        assert_eq!(last, Some(id2));
    }

    #[test]
    fn test_navigation_mode() {
        let mut state = KeyboardNavigationState::new();

        state.set_mode(NavigationMode::Arrow);
        assert_eq!(state.get_mode(), NavigationMode::Arrow);

        state.set_mode(NavigationMode::Grid);
        assert_eq!(state.get_mode(), NavigationMode::Grid);
    }

    #[test]
    fn test_get_by_role() {
        let mut state = KeyboardNavigationState::new();
        let id1 = NodeId(1);
        let id2 = NodeId(2);

        state.register_focusable(id1, AccessibilityRole::Button);
        state.register_focusable(id2, AccessibilityRole::TextField);

        let buttons = state.get_by_role(AccessibilityRole::Button);
        assert!(buttons.is_some());
        assert_eq!(buttons.unwrap().len(), 1);

        let textfields = state.get_by_role(AccessibilityRole::TextField);
        assert!(textfields.is_some());
        assert_eq!(textfields.unwrap().len(), 1);
    }

    #[test]
    fn test_empty_navigation() {
        let mut state = KeyboardNavigationState::new();

        assert!(state.focus_next().is_none());
        assert!(state.focus_previous().is_none());
        assert!(state.focus_first().is_none());
        assert!(state.focus_last().is_none());
    }

    #[test]
    fn test_focus_trap_modal() {
        let trap = FocusTrap::new(NodeId(100), true);
        assert!(trap.is_modal);
        assert!(trap.restore_focus_on_exit);
        assert!(trap.elements.is_empty());
    }

    #[test]
    fn test_focus_trap_elements() {
        let mut trap = FocusTrap::new(NodeId(100), false);
        let id1 = NodeId(1);
        let id2 = NodeId(2);

        trap.add_element(id1);
        trap.add_element(id2);
        assert_eq!(trap.elements.len(), 2);
        assert!(trap.contains(id1));
        assert!(trap.contains(id2));

        trap.add_element(id1);
        assert_eq!(trap.elements.len(), 2);

        trap.remove_element(id1);
        assert!(!trap.contains(id1));
        assert_eq!(trap.elements.len(), 1);

        assert_eq!(trap.first(), Some(id2));
        assert_eq!(trap.last(), Some(id2));
    }
}
