//! Keyboard navigation handlers for accessibility

use iced::keyboard::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NavigationAction {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    MoveToStart,
    MoveToEnd,
    Activate,
    Escape,
    Tab,
    ShiftTab,
    PageUp,
    PageDown,
    Search,
    Toggle,
    SelectAll,
    Copy,
    Paste,
    Cut,
    Undo,
    Redo,
    Delete,
    Backspace,
    Enter,
    Space,
}

impl NavigationAction {
    pub fn description(&self) -> &'static str {
        match self {
            NavigationAction::MoveUp => "Move up",
            NavigationAction::MoveDown => "Move down",
            NavigationAction::MoveLeft => "Move left",
            NavigationAction::MoveRight => "Move right",
            NavigationAction::MoveToStart => "Move to start",
            NavigationAction::MoveToEnd => "Move to end",
            NavigationAction::Activate => "Activate",
            NavigationAction::Escape => "Escape",
            NavigationAction::Tab => "Tab forward",
            NavigationAction::ShiftTab => "Tab backward",
            NavigationAction::PageUp => "Page up",
            NavigationAction::PageDown => "Page down",
            NavigationAction::Search => "Search",
            NavigationAction::Toggle => "Toggle",
            NavigationAction::SelectAll => "Select all",
            NavigationAction::Copy => "Copy",
            NavigationAction::Paste => "Paste",
            NavigationAction::Cut => "Cut",
            NavigationAction::Undo => "Undo",
            NavigationAction::Redo => "Redo",
            NavigationAction::Delete => "Delete",
            NavigationAction::Backspace => "Backspace",
            NavigationAction::Enter => "Enter",
            NavigationAction::Space => "Space",
        }
    }
}

#[derive(Debug, Clone)]
pub struct KeyBindingConfig {
    pub action: NavigationAction,
    pub key: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

impl KeyBindingConfig {
    pub fn new(action: NavigationAction, key: impl Into<String>) -> Self {
        Self {
            action,
            key: key.into(),
            ctrl: false,
            alt: false,
            shift: false,
        }
    }

    pub fn ctrl(mut self) -> Self {
        self.ctrl = true;
        self
    }

    pub fn alt(mut self) -> Self {
        self.alt = true;
        self
    }

    pub fn shift(mut self) -> Self {
        self.shift = true;
        self
    }

    pub fn matches(&self, key: &str, ctrl: bool, alt: bool, shift: bool) -> bool {
        self.key == key && self.ctrl == ctrl && self.alt == alt && self.shift == shift
    }
}

#[derive(Debug, Clone, Default)]
pub struct KeyboardNavState {
    pub bindings: Vec<KeyBindingConfig>,
    pub context: String,
    pub enabled: bool,
    pub sticky_keys: bool,
    pub repeat_delay_ms: u32,
    pub repeat_rate_ms: u32,
}

impl KeyboardNavState {
    pub fn new() -> Self {
        let mut state = Self::default();
        state.setup_defaults();
        state
    }

    fn setup_defaults(&mut self) {
        self.enabled = true;
        self.repeat_delay_ms = 300;
        self.repeat_rate_ms = 50;
        self.bindings = vec![
            KeyBindingConfig::new(NavigationAction::MoveUp, "ArrowUp"),
            KeyBindingConfig::new(NavigationAction::MoveDown, "ArrowDown"),
            KeyBindingConfig::new(NavigationAction::MoveLeft, "ArrowLeft"),
            KeyBindingConfig::new(NavigationAction::MoveRight, "ArrowRight"),
            KeyBindingConfig::new(NavigationAction::MoveToStart, "Home"),
            KeyBindingConfig::new(NavigationAction::MoveToEnd, "End"),
            KeyBindingConfig::new(NavigationAction::Activate, "Enter"),
            KeyBindingConfig::new(NavigationAction::Escape, "Escape"),
            KeyBindingConfig::new(NavigationAction::Tab, "Tab"),
            KeyBindingConfig::new(NavigationAction::ShiftTab, "Tab").shift(),
            KeyBindingConfig::new(NavigationAction::PageUp, "PageUp"),
            KeyBindingConfig::new(NavigationAction::PageDown, "PageDown"),
            KeyBindingConfig::new(NavigationAction::Search, "f").ctrl(),
            KeyBindingConfig::new(NavigationAction::SelectAll, "a").ctrl(),
            KeyBindingConfig::new(NavigationAction::Copy, "c").ctrl(),
            KeyBindingConfig::new(NavigationAction::Paste, "v").ctrl(),
            KeyBindingConfig::new(NavigationAction::Cut, "x").ctrl(),
            KeyBindingConfig::new(NavigationAction::Undo, "z").ctrl(),
            KeyBindingConfig::new(NavigationAction::Redo, "z")
                .ctrl()
                .shift(),
            KeyBindingConfig::new(NavigationAction::Delete, "Delete"),
            KeyBindingConfig::new(NavigationAction::Backspace, "Backspace"),
            KeyBindingConfig::new(NavigationAction::Space, "Space"),
        ];
    }

    pub fn set_context(&mut self, context: impl Into<String>) {
        self.context = context.into();
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    pub fn set_sticky_keys(&mut self, enabled: bool) {
        self.sticky_keys = enabled;
    }

    pub fn lookup_action(
        &self,
        key: &str,
        ctrl: bool,
        alt: bool,
        shift: bool,
    ) -> Option<NavigationAction> {
        self.bindings
            .iter()
            .find(|b| b.matches(key, ctrl, alt, shift))
            .map(|b| b.action)
    }

    pub fn add_binding(&mut self, binding: KeyBindingConfig) {
        self.bindings.push(binding);
    }

    pub fn remove_binding(&mut self, action: NavigationAction) {
        self.bindings.retain(|b| b.action != action);
    }

    pub fn clear_bindings(&mut self) {
        self.bindings.clear();
    }

    pub fn binding_count(&self) -> usize {
        self.bindings.len()
    }
}

#[derive(Debug, Clone)]
pub enum KeyboardNavMessage {
    Action(NavigationAction),
    KeyPressed(String, bool, bool, bool),
    SetContext(String),
    Enable,
    Disable,
    Toggle,
    SetStickyKeys(bool),
    AddBinding(KeyBindingConfig),
    RemoveBinding(NavigationAction),
}

pub struct KeyboardNav {
    state: KeyboardNavState,
}

impl KeyboardNav {
    pub fn new(state: KeyboardNavState) -> Self {
        Self { state }
    }

    pub fn state(&self) -> &KeyboardNavState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut KeyboardNavState {
        &mut self.state
    }

    pub fn update(&mut self, message: KeyboardNavMessage) -> Option<NavigationAction> {
        match message {
            KeyboardNavMessage::Action(action) => Some(action),
            KeyboardNavMessage::KeyPressed(key, ctrl, alt, shift) => {
                if self.state.enabled {
                    self.state.lookup_action(&key, ctrl, alt, shift)
                } else {
                    None
                }
            }
            KeyboardNavMessage::SetContext(ctx) => {
                self.state.set_context(ctx);
                None
            }
            KeyboardNavMessage::Enable => {
                self.state.enable();
                None
            }
            KeyboardNavMessage::Disable => {
                self.state.disable();
                None
            }
            KeyboardNavMessage::Toggle => {
                self.state.toggle();
                None
            }
            KeyboardNavMessage::SetStickyKeys(enabled) => {
                self.state.set_sticky_keys(enabled);
                None
            }
            KeyboardNavMessage::AddBinding(binding) => {
                self.state.add_binding(binding);
                None
            }
            KeyboardNavMessage::RemoveBinding(action) => {
                self.state.remove_binding(action);
                None
            }
        }
    }

    pub fn handle_key(
        &self,
        key: &str,
        ctrl: bool,
        alt: bool,
        shift: bool,
    ) -> Option<NavigationAction> {
        if self.state.enabled {
            self.state.lookup_action(key, ctrl, alt, shift)
        } else {
            None
        }
    }
}

impl Default for KeyboardNav {
    fn default() -> Self {
        Self::new(KeyboardNavState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_navigation_action_description() {
        assert_eq!(NavigationAction::MoveUp.description(), "Move up");
        assert_eq!(NavigationAction::Escape.description(), "Escape");
    }

    #[test]
    fn test_key_binding_config_creation() {
        let binding = KeyBindingConfig::new(NavigationAction::MoveUp, "ArrowUp");
        assert_eq!(binding.action, NavigationAction::MoveUp);
        assert!(!binding.ctrl);
        assert!(!binding.alt);
        assert!(!binding.shift);
    }

    #[test]
    fn test_key_binding_config_modifiers() {
        let binding = KeyBindingConfig::new(NavigationAction::Copy, "c")
            .ctrl()
            .alt();
        assert!(binding.ctrl);
        assert!(binding.alt);
        assert!(!binding.shift);
    }

    #[test]
    fn test_key_binding_config_matches() {
        let binding = KeyBindingConfig::new(NavigationAction::Copy, "c").ctrl();
        assert!(binding.matches("c", true, false, false));
        assert!(!binding.matches("c", false, false, false));
        assert!(!binding.matches("d", true, false, false));
    }

    #[test]
    fn test_keyboard_nav_state_new() {
        let state = KeyboardNavState::new();
        assert!(state.enabled);
        assert!(state.binding_count() > 0);
    }

    #[test]
    fn test_keyboard_nav_state_lookup() {
        let state = KeyboardNavState::new();
        let action = state.lookup_action("ArrowUp", false, false, false);
        assert_eq!(action, Some(NavigationAction::MoveUp));

        let action = state.lookup_action("c", true, false, false);
        assert_eq!(action, Some(NavigationAction::Copy));
    }

    #[test]
    fn test_keyboard_nav_state_enable_disable() {
        let mut state = KeyboardNavState::new();
        state.disable();
        assert!(!state.enabled);
        state.enable();
        assert!(state.enabled);
        state.toggle();
        assert!(!state.enabled);
    }

    #[test]
    fn test_keyboard_nav_state_add_remove_binding() {
        let mut state = KeyboardNavState::new();
        let initial_count = state.binding_count();
        state.add_binding(KeyBindingConfig::new(NavigationAction::Toggle, "t"));
        assert_eq!(state.binding_count(), initial_count + 1);
        state.remove_binding(NavigationAction::Toggle);
        assert_eq!(state.binding_count(), initial_count);
    }

    #[test]
    fn test_keyboard_nav_state_clear_bindings() {
        let mut state = KeyboardNavState::new();
        state.clear_bindings();
        assert_eq!(state.binding_count(), 0);
    }

    #[test]
    fn test_keyboard_nav_state_set_context() {
        let mut state = KeyboardNavState::new();
        state.set_context("editor");
        assert_eq!(state.context, "editor");
    }

    #[test]
    fn test_keyboard_nav_state_sticky_keys() {
        let mut state = KeyboardNavState::new();
        assert!(!state.sticky_keys);
        state.set_sticky_keys(true);
        assert!(state.sticky_keys);
    }

    #[test]
    fn test_keyboard_nav_new() {
        let nav = KeyboardNav::default();
        assert!(nav.state.enabled);
    }

    #[test]
    fn test_keyboard_nav_update_action() {
        let mut nav = KeyboardNav::default();
        let result = nav.update(KeyboardNavMessage::Action(NavigationAction::MoveUp));
        assert_eq!(result, Some(NavigationAction::MoveUp));
    }

    #[test]
    fn test_keyboard_nav_update_key_pressed() {
        let mut nav = KeyboardNav::default();
        let result = nav.update(KeyboardNavMessage::KeyPressed(
            "ArrowDown".to_string(),
            false,
            false,
            false,
        ));
        assert_eq!(result, Some(NavigationAction::MoveDown));
    }

    #[test]
    fn test_keyboard_nav_handle_key() {
        let nav = KeyboardNav::default();
        let action = nav.handle_key("Escape", false, false, false);
        assert_eq!(action, Some(NavigationAction::Escape));
    }

    #[test]
    fn test_keyboard_nav_message_variants() {
        let _msg = KeyboardNavMessage::Action(NavigationAction::MoveUp);
        let _msg = KeyboardNavMessage::KeyPressed("a".to_string(), false, false, false);
        let _msg = KeyboardNavMessage::SetContext("test".to_string());
        let _msg = KeyboardNavMessage::Enable;
        let _msg = KeyboardNavMessage::Disable;
        let _msg = KeyboardNavMessage::Toggle;
        let _msg = KeyboardNavMessage::SetStickyKeys(true);
        let _msg =
            KeyboardNavMessage::AddBinding(KeyBindingConfig::new(NavigationAction::Toggle, "t"));
        let _msg = KeyboardNavMessage::RemoveBinding(NavigationAction::Toggle);
    }

    #[test]
    fn test_shift_tab_binding() {
        let state = KeyboardNavState::new();
        let action = state.lookup_action("Tab", false, false, true);
        assert_eq!(action, Some(NavigationAction::ShiftTab));
    }

    #[test]
    fn test_key_binding_default_repeat_settings() {
        let state = KeyboardNavState::new();
        assert!(state.repeat_delay_ms > 0);
        assert!(state.repeat_rate_ms > 0);
    }
}
