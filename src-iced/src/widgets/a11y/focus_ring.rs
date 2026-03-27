//! Focus indicator widget for accessibility

use crate::theme::tokens::{parse_color, ACCENT_LIME};
use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::container;
use iced::{Border, Color, Element, Length};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FocusRingStyle {
    Solid,
    Dashed,
    Dotted,
    Glow,
}

impl FocusRingStyle {
    pub fn border_style(&self, color: Color) -> Border {
        match self {
            FocusRingStyle::Solid => Border {
                radius: 4.0.into(),
                width: 2.0,
                color,
            },
            FocusRingStyle::Dashed => Border {
                radius: 4.0.into(),
                width: 2.0,
                color,
            },
            FocusRingStyle::Dotted => Border {
                radius: 4.0.into(),
                width: 2.0,
                color,
            },
            FocusRingStyle::Glow => Border {
                radius: 6.0.into(),
                width: 4.0,
                color,
            },
        }
    }

    pub fn offset(&self) -> f32 {
        match self {
            FocusRingStyle::Solid => 2.0,
            FocusRingStyle::Dashed => 2.0,
            FocusRingStyle::Dotted => 2.0,
            FocusRingStyle::Glow => 3.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FocusPriority {
    Low,
    Normal,
    High,
    Modal,
}

impl FocusPriority {
    pub fn order(&self) -> u8 {
        match self {
            FocusPriority::Low => 0,
            FocusPriority::Normal => 1,
            FocusPriority::High => 2,
            FocusPriority::Modal => 3,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FocusRing {
    pub style: FocusRingStyle,
    pub color: Color,
    pub visible: bool,
    pub offset: f32,
    pub priority: FocusPriority,
}

impl FocusRing {
    pub fn new() -> Self {
        Self {
            style: FocusRingStyle::Solid,
            color: parse_color(ACCENT_LIME),
            visible: false,
            offset: 2.0,
            priority: FocusPriority::Normal,
        }
    }

    pub fn with_style(mut self, style: FocusRingStyle) -> Self {
        self.style = style;
        self.offset = style.offset();
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn with_priority(mut self, priority: FocusPriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn show(&mut self) {
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn border(&self) -> Border {
        self.style.border_style(self.color)
    }
}

impl Default for FocusRing {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Default)]
pub struct FocusState {
    pub focused_widget_id: Option<String>,
    pub focus_ring: FocusRing,
    pub focus_order: Vec<String>,
    pub current_index: usize,
    pub high_contrast: bool,
}

impl FocusState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_focus(&mut self, id: &str) {
        self.focused_widget_id = Some(id.to_string());
        self.focus_ring.show();
        if let Some(pos) = self.focus_order.iter().position(|x| x == id) {
            self.current_index = pos;
        }
    }

    pub fn clear_focus(&mut self) {
        self.focused_widget_id = None;
        self.focus_ring.hide();
    }

    pub fn is_focused(&self, id: &str) -> bool {
        self.focused_widget_id.as_deref() == Some(id)
    }

    pub fn register_widget(&mut self, id: &str) {
        if !self.focus_order.contains(&id.to_string()) {
            self.focus_order.push(id.to_string());
        }
    }

    pub fn unregister_widget(&mut self, id: &str) {
        self.focus_order.retain(|x| x != id);
        if self.current_index >= self.focus_order.len() {
            self.current_index = self.focus_order.len().saturating_sub(1);
        }
    }

    pub fn focus_next(&mut self) -> Option<String> {
        if self.focus_order.is_empty() {
            return None;
        }
        self.current_index = (self.current_index + 1) % self.focus_order.len();
        let id = self.focus_order[self.current_index].clone();
        self.set_focus(&id);
        Some(id)
    }

    pub fn focus_previous(&mut self) -> Option<String> {
        if self.focus_order.is_empty() {
            return None;
        }
        self.current_index = if self.current_index == 0 {
            self.focus_order.len() - 1
        } else {
            self.current_index - 1
        };
        let id = self.focus_order[self.current_index].clone();
        self.set_focus(&id);
        Some(id)
    }

    pub fn focus_first(&mut self) -> Option<String> {
        if self.focus_order.is_empty() {
            return None;
        }
        self.current_index = 0;
        let id = self.focus_order[0].clone();
        self.set_focus(&id);
        Some(id)
    }

    pub fn focus_last(&mut self) -> Option<String> {
        if self.focus_order.is_empty() {
            return None;
        }
        self.current_index = self.focus_order.len() - 1;
        let id = self.focus_order[self.current_index].clone();
        self.set_focus(&id);
        Some(id)
    }

    pub fn toggle_high_contrast(&mut self) {
        self.high_contrast = !self.high_contrast;
    }

    pub fn set_high_contrast(&mut self, enabled: bool) {
        self.high_contrast = enabled;
    }

    pub fn widget_count(&self) -> usize {
        self.focus_order.len()
    }
}

#[derive(Debug, Clone)]
pub enum FocusRingMessage {
    Focus(String),
    ClearFocus,
    FocusNext,
    FocusPrevious,
    FocusFirst,
    FocusLast,
    ToggleHighContrast,
    SetHighContrast(bool),
    RegisterWidget(String),
    UnregisterWidget(String),
}

pub struct FocusManager {
    state: FocusState,
    theme: CortexTheme,
}

impl FocusManager {
    pub fn new(state: FocusState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &FocusState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut FocusState {
        &mut self.state
    }

    pub fn update(&mut self, message: FocusRingMessage) -> Option<String> {
        match message {
            FocusRingMessage::Focus(id) => {
                self.state.set_focus(&id);
                Some(id)
            }
            FocusRingMessage::ClearFocus => {
                self.state.clear_focus();
                None
            }
            FocusRingMessage::FocusNext => self.state.focus_next(),
            FocusRingMessage::FocusPrevious => self.state.focus_previous(),
            FocusRingMessage::FocusFirst => self.state.focus_first(),
            FocusRingMessage::FocusLast => self.state.focus_last(),
            FocusRingMessage::ToggleHighContrast => {
                self.state.toggle_high_contrast();
                None
            }
            FocusRingMessage::SetHighContrast(enabled) => {
                self.state.set_high_contrast(enabled);
                None
            }
            FocusRingMessage::RegisterWidget(id) => {
                self.state.register_widget(&id);
                Some(id)
            }
            FocusRingMessage::UnregisterWidget(id) => {
                self.state.unregister_widget(&id);
                None
            }
        }
    }
}

impl Default for FocusManager {
    fn default() -> Self {
        Self::new(FocusState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_focus_ring_style_border() {
        let style = FocusRingStyle::Solid;
        let border = style.border_style(Color::from_rgb8(255, 0, 0));
        assert_eq!(border.width, 2.0);
    }

    #[test]
    fn test_focus_ring_style_offset() {
        assert_eq!(FocusRingStyle::Solid.offset(), 2.0);
        assert_eq!(FocusRingStyle::Glow.offset(), 3.0);
    }

    #[test]
    fn test_focus_priority_order() {
        assert!(FocusPriority::Modal.order() > FocusPriority::High.order());
        assert!(FocusPriority::High.order() > FocusPriority::Normal.order());
        assert!(FocusPriority::Normal.order() > FocusPriority::Low.order());
    }

    #[test]
    fn test_focus_ring_creation() {
        let ring = FocusRing::new();
        assert!(!ring.visible);
        assert_eq!(ring.style, FocusRingStyle::Solid);
    }

    #[test]
    fn test_focus_ring_visible() {
        let mut ring = FocusRing::new();
        ring.show();
        assert!(ring.is_visible());
        ring.hide();
        assert!(!ring.is_visible());
        ring.toggle();
        assert!(ring.is_visible());
    }

    #[test]
    fn test_focus_ring_with_style() {
        let ring = FocusRing::new().with_style(FocusRingStyle::Glow);
        assert_eq!(ring.style, FocusRingStyle::Glow);
    }

    #[test]
    fn test_focus_state_new() {
        let state = FocusState::new();
        assert!(state.focused_widget_id.is_none());
        assert!(!state.high_contrast);
    }

    #[test]
    fn test_focus_state_set_clear() {
        let mut state = FocusState::new();
        state.register_widget("button1");
        state.set_focus("button1");
        assert_eq!(state.focused_widget_id, Some("button1".to_string()));
        assert!(state.is_focused("button1"));
        state.clear_focus();
        assert!(state.focused_widget_id.is_none());
        assert!(!state.is_focused("button1"));
    }

    #[test]
    fn test_focus_state_navigation() {
        let mut state = FocusState::new();
        state.register_widget("a");
        state.register_widget("b");
        state.register_widget("c");

        state.focus_first();
        assert_eq!(state.focused_widget_id, Some("a".to_string()));

        state.focus_next();
        assert_eq!(state.focused_widget_id, Some("b".to_string()));

        state.focus_next();
        assert_eq!(state.focused_widget_id, Some("c".to_string()));

        state.focus_next();
        assert_eq!(state.focused_widget_id, Some("a".to_string()));

        state.focus_previous();
        assert_eq!(state.focused_widget_id, Some("c".to_string()));
    }

    #[test]
    fn test_focus_state_high_contrast() {
        let mut state = FocusState::new();
        state.toggle_high_contrast();
        assert!(state.high_contrast);
        state.set_high_contrast(false);
        assert!(!state.high_contrast);
    }

    #[test]
    fn test_focus_manager_update_focus() {
        let mut mgr = FocusManager::default();
        mgr.state_mut().register_widget("test");
        let result = mgr.update(FocusRingMessage::Focus("test".to_string()));
        assert_eq!(result, Some("test".to_string()));
        assert!(mgr.state().is_focused("test"));
    }

    #[test]
    fn test_focus_manager_update_navigation() {
        let mut mgr = FocusManager::default();
        mgr.state_mut().register_widget("a");
        mgr.state_mut().register_widget("b");
        mgr.update(FocusRingMessage::FocusFirst);
        mgr.update(FocusRingMessage::FocusNext);
        assert_eq!(mgr.state().focused_widget_id, Some("b".to_string()));
    }

    #[test]
    fn test_focus_manager_register_unregister() {
        let mut mgr = FocusManager::default();
        mgr.update(FocusRingMessage::RegisterWidget("test".to_string()));
        assert_eq!(mgr.state().widget_count(), 1);
        mgr.update(FocusRingMessage::UnregisterWidget("test".to_string()));
        assert_eq!(mgr.state().widget_count(), 0);
    }

    #[test]
    fn test_focus_ring_message_variants() {
        let _msg = FocusRingMessage::Focus("test".to_string());
        let _msg = FocusRingMessage::ClearFocus;
        let _msg = FocusRingMessage::FocusNext;
        let _msg = FocusRingMessage::FocusPrevious;
        let _msg = FocusRingMessage::FocusFirst;
        let _msg = FocusRingMessage::FocusLast;
        let _msg = FocusRingMessage::ToggleHighContrast;
        let _msg = FocusRingMessage::SetHighContrast(true);
        let _msg = FocusRingMessage::RegisterWidget("test".to_string());
        let _msg = FocusRingMessage::UnregisterWidget("test".to_string());
    }

    #[test]
    fn test_focus_ring_border() {
        let ring = FocusRing::new().with_color(Color::from_rgb8(0, 0, 255));
        let border = ring.border();
        assert_eq!(border.color, Color::from_rgb8(0, 0, 255));
    }
}
