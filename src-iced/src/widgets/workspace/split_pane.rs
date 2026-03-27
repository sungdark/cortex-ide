//! Split pane layout manager

use iced::widget::container;
use iced::{Element, Length};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

impl SplitDirection {
    pub fn is_horizontal(&self) -> bool {
        matches!(self, SplitDirection::Horizontal)
    }

    pub fn is_vertical(&self) -> bool {
        matches!(self, SplitDirection::Vertical)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SplitConstraints {
    pub min_size: f32,
    pub max_size: f32,
    pub default_ratio: f32,
}

impl Default for SplitConstraints {
    fn default() -> Self {
        Self {
            min_size: 100.0,
            max_size: 10000.0,
            default_ratio: 0.5,
        }
    }
}

impl SplitConstraints {
    pub fn new(min: f32, max: f32, ratio: f32) -> Self {
        Self {
            min_size: min,
            max_size: max,
            default_ratio: ratio.clamp(0.1, 0.9),
        }
    }

    pub fn constrained_size(&self, size: f32, total: f32) -> f32 {
        size.clamp(self.min_size, self.max_size.min(total - self.min_size))
    }
}

#[derive(Debug, Clone)]
pub struct SplitPaneState {
    pub direction: SplitDirection,
    pub split_position: f32,
    pub constraints: SplitConstraints,
    pub first_visible: bool,
    pub second_visible: bool,
    pub total_size: f32,
}

impl SplitPaneState {
    pub fn new(direction: SplitDirection) -> Self {
        Self {
            direction,
            split_position: 0.5,
            constraints: SplitConstraints::default(),
            first_visible: true,
            second_visible: true,
            total_size: 800.0,
        }
    }

    pub fn with_constraints(mut self, constraints: SplitConstraints) -> Self {
        self.constraints = constraints;
        self
    }

    pub fn with_position(mut self, position: f32) -> Self {
        self.split_position = position.clamp(0.1, 0.9);
        self
    }

    pub fn first_size(&self) -> f32 {
        if !self.first_visible {
            return 0.0;
        }
        if !self.second_visible {
            return self.total_size;
        }
        self.total_size * self.split_position
    }

    pub fn second_size(&self) -> f32 {
        if !self.second_visible {
            return 0.0;
        }
        if !self.first_visible {
            return self.total_size;
        }
        self.total_size * (1.0 - self.split_position)
    }

    pub fn toggle_first(&mut self) {
        self.first_visible = !self.first_visible;
    }

    pub fn toggle_second(&mut self) {
        self.second_visible = !self.second_visible;
    }

    pub fn swap(&mut self) {
        std::mem::swap(&mut self.first_visible, &mut self.second_visible);
        self.split_position = 1.0 - self.split_position;
    }

    pub fn reset(&mut self) {
        self.split_position = self.constraints.default_ratio;
    }

    pub fn is_split(&self) -> bool {
        self.first_visible && self.second_visible
    }

    pub fn set_total_size(&mut self, size: f32) {
        self.total_size = size.max(self.constraints.min_size * 2.0);
    }
}

#[derive(Debug, Clone)]
pub enum SplitPaneMessage {
    Drag(f32),
    ToggleFirst,
    ToggleSecond,
    Swap,
    Reset,
    SetTotalSize(f32),
}

pub fn split_pane_view<Message: Clone + 'static>(
    _state: &SplitPaneState,
) -> Element<'static, Message> {
    container(container(""))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_direction() {
        assert!(SplitDirection::Horizontal.is_horizontal());
        assert!(!SplitDirection::Horizontal.is_vertical());
    }

    #[test]
    fn test_split_constraints_default() {
        let constraints = SplitConstraints::default();
        assert_eq!(constraints.min_size, 100.0);
        assert_eq!(constraints.max_size, 10000.0);
        assert_eq!(constraints.default_ratio, 0.5);
    }

    #[test]
    fn test_split_constraints_new() {
        let constraints = SplitConstraints::new(50.0, 500.0, 0.3);
        assert_eq!(constraints.min_size, 50.0);
        assert_eq!(constraints.default_ratio, 0.3);
    }

    #[test]
    fn test_split_pane_state_new() {
        let state = SplitPaneState::new(SplitDirection::Horizontal);
        assert_eq!(state.direction, SplitDirection::Horizontal);
        assert_eq!(state.split_position, 0.5);
        assert!(state.first_visible);
        assert!(state.second_visible);
    }

    #[test]
    fn test_split_pane_state_with_position() {
        let state = SplitPaneState::new(SplitDirection::Vertical).with_position(0.7);
        assert_eq!(state.split_position, 0.7);
    }

    #[test]
    fn test_split_pane_first_size() {
        let mut state = SplitPaneState::new(SplitDirection::Horizontal);
        state.total_size = 1000.0;
        state.split_position = 0.3;
        assert_eq!(state.first_size(), 300.0);
    }

    #[test]
    fn test_split_pane_second_size() {
        let mut state = SplitPaneState::new(SplitDirection::Horizontal);
        state.total_size = 1000.0;
        state.split_position = 0.3;
        assert_eq!(state.second_size(), 700.0);
    }

    #[test]
    fn test_split_pane_first_hidden_size() {
        let mut state = SplitPaneState::new(SplitDirection::Horizontal);
        state.total_size = 1000.0;
        state.first_visible = false;
        assert_eq!(state.first_size(), 0.0);
        assert_eq!(state.second_size(), 1000.0);
    }

    #[test]
    fn test_split_pane_toggle_visibility() {
        let mut state = SplitPaneState::new(SplitDirection::Horizontal);
        assert!(state.first_visible);
        state.toggle_first();
        assert!(!state.first_visible);
        state.toggle_first();
        assert!(state.first_visible);
    }

    #[test]
    fn test_split_pane_swap() {
        let mut state = SplitPaneState::new(SplitDirection::Horizontal);
        state.split_position = 0.3;
        state.first_visible = false;
        state.swap();
        assert!(state.first_visible);
        assert!(!state.second_visible);
        assert_eq!(state.split_position, 0.7);
    }

    #[test]
    fn test_split_pane_reset() {
        let mut state = SplitPaneState::new(SplitDirection::Horizontal)
            .with_constraints(SplitConstraints::new(100.0, 500.0, 0.25));
        state.split_position = 0.8;
        state.reset();
        assert_eq!(state.split_position, 0.25);
    }

    #[test]
    fn test_split_pane_is_split() {
        let mut state = SplitPaneState::new(SplitDirection::Horizontal);
        assert!(state.is_split());
        state.toggle_first();
        assert!(!state.is_split());
    }

    #[test]
    fn test_split_pane_message_variants() {
        let _msg = SplitPaneMessage::Drag(0.5);
        let _msg = SplitPaneMessage::ToggleFirst;
        let _msg = SplitPaneMessage::ToggleSecond;
        let _msg = SplitPaneMessage::Swap;
        let _msg = SplitPaneMessage::Reset;
        let _msg = SplitPaneMessage::SetTotalSize(800.0);
    }

    #[test]
    fn test_set_total_size() {
        let mut state = SplitPaneState::new(SplitDirection::Horizontal);
        state.set_total_size(500.0);
        assert_eq!(state.total_size, 500.0);
    }

    #[test]
    fn test_constraints_constrained_size() {
        let constraints = SplitConstraints::new(100.0, 500.0, 0.5);
        assert_eq!(constraints.constrained_size(50.0, 800.0), 100.0);
        assert_eq!(constraints.constrained_size(600.0, 800.0), 500.0);
        assert_eq!(constraints.constrained_size(300.0, 800.0), 300.0);
    }
}
