//! Interactable trait for hover/focus/press states.
//!
//! This module provides a standardized interaction state machine that widgets
//! can implement to get consistent hover, focus, press, and disabled states.

/// Interaction state for widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InteractionState {
    /// Widget is idle (no interaction)
    #[default]
    Idle,
    /// Mouse is hovering over the widget
    Hovered,
    /// Widget is being pressed/clicked
    Pressed,
    /// Widget has keyboard focus
    Focused,
    /// Widget is disabled and cannot be interacted with
    Disabled,
}

impl InteractionState {
    /// Check if in idle state
    pub fn is_idle(self) -> bool {
        self == InteractionState::Idle
    }

    /// Check if in hovered state
    pub fn is_hovered(self) -> bool {
        self == InteractionState::Hovered
    }

    /// Check if in pressed state
    pub fn is_pressed(self) -> bool {
        self == InteractionState::Pressed
    }

    /// Check if in focused state
    pub fn is_focused(self) -> bool {
        self == InteractionState::Focused
    }

    /// Check if in disabled state
    pub fn is_disabled(self) -> bool {
        self == InteractionState::Disabled
    }

    /// Check if the widget is interactive (not disabled)
    pub fn is_interactive(self) -> bool {
        !self.is_disabled()
    }
}

/// Trait for widgets that support interaction states.
pub trait Interactable {
    /// Get the current interaction state.
    fn interaction_state(&self) -> InteractionState;

    /// Check if in idle state.
    fn is_idle(&self) -> bool {
        self.interaction_state().is_idle()
    }

    /// Check if in hovered state.
    fn is_hovered(&self) -> bool {
        self.interaction_state().is_hovered()
    }

    /// Check if in pressed state.
    fn is_pressed(&self) -> bool {
        self.interaction_state().is_pressed()
    }

    /// Check if in focused state.
    fn is_focused(&self) -> bool {
        self.interaction_state().is_focused()
    }

    /// Check if in disabled state.
    fn is_disabled(&self) -> bool {
        self.interaction_state().is_disabled()
    }

    /// Check if the widget is interactive (not disabled).
    fn is_interactive(&self) -> bool {
        self.interaction_state().is_interactive()
    }
}

// Implement Interactable for InteractionState itself
impl Interactable for InteractionState {
    fn interaction_state(&self) -> InteractionState {
        *self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interaction_state_default() {
        let state = InteractionState::default();
        assert_eq!(state, InteractionState::Idle);
    }

    #[test]
    fn test_is_idle() {
        assert!(InteractionState::Idle.is_idle());
        assert!(!InteractionState::Hovered.is_idle());
        assert!(!InteractionState::Pressed.is_idle());
        assert!(!InteractionState::Focused.is_idle());
        assert!(!InteractionState::Disabled.is_idle());
    }

    #[test]
    fn test_is_hovered() {
        assert!(InteractionState::Hovered.is_hovered());
        assert!(!InteractionState::Idle.is_hovered());
        assert!(!InteractionState::Pressed.is_hovered());
    }

    #[test]
    fn test_is_pressed() {
        assert!(InteractionState::Pressed.is_pressed());
        assert!(!InteractionState::Idle.is_pressed());
        assert!(!InteractionState::Hovered.is_pressed());
    }

    #[test]
    fn test_is_focused() {
        assert!(InteractionState::Focused.is_focused());
        assert!(!InteractionState::Idle.is_focused());
        assert!(!InteractionState::Hovered.is_focused());
    }

    #[test]
    fn test_is_disabled() {
        assert!(InteractionState::Disabled.is_disabled());
        assert!(!InteractionState::Idle.is_disabled());
        assert!(!InteractionState::Hovered.is_disabled());
    }

    #[test]
    fn test_is_interactive() {
        assert!(InteractionState::Idle.is_interactive());
        assert!(InteractionState::Hovered.is_interactive());
        assert!(InteractionState::Pressed.is_interactive());
        assert!(InteractionState::Focused.is_interactive());
        assert!(!InteractionState::Disabled.is_interactive());
    }
}

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_interaction_state_matches_button_pattern() {
        // Idle -> Hovered -> Pressed -> back to Idle
        let mut state = InteractionState::Idle;
        assert!(state.is_idle());

        state = InteractionState::Hovered;
        assert!(state.is_hovered());
        assert!(!state.is_idle());

        state = InteractionState::Pressed;
        assert!(state.is_pressed());

        state = InteractionState::Idle;
        assert!(state.is_idle());
    }

    #[test]
    fn test_disabled_blocks_interactions() {
        // Disabled state should not be interactive
        let state = InteractionState::Disabled;
        assert!(state.is_disabled());
        assert!(!state.is_interactive());
    }

    #[test]
    fn test_focused_is_interactive() {
        // Focused should still be interactive
        assert!(InteractionState::Focused.is_interactive());
    }
}
