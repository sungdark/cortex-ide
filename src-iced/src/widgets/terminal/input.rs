//! Keyboard input handling for terminal

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Tab,
    Escape,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    PageUp,
    PageDown,
    Delete,
    Insert,
    F(u8),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct KeyModifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

impl KeyModifiers {
    pub fn new() -> Self {
        Self::default()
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

    pub fn meta(mut self) -> Self {
        self.meta = true;
        self
    }

    pub fn is_empty(&self) -> bool {
        !self.ctrl && !self.alt && !self.shift && !self.meta
    }
}

#[derive(Debug, Clone)]
pub struct TerminalInputState {
    pub pending_sequence: String,
    pub mode: TerminalMode,
    pub key_bindings: HashMap<(Key, KeyModifiers), String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TerminalMode {
    #[default]
    Normal,
    ApplicationCursorKeys,
    ApplicationKeypad,
}

impl TerminalInputState {
    pub fn new() -> Self {
        Self {
            pending_sequence: String::new(),
            mode: TerminalMode::default(),
            key_bindings: Self::default_key_bindings(),
        }
    }

    fn default_key_bindings() -> HashMap<(Key, KeyModifiers), String> {
        let mut bindings = HashMap::new();

        bindings.insert((Key::ArrowUp, KeyModifiers::new()), "\x1b[A".to_string());
        bindings.insert((Key::ArrowDown, KeyModifiers::new()), "\x1b[B".to_string());
        bindings.insert((Key::ArrowRight, KeyModifiers::new()), "\x1b[C".to_string());
        bindings.insert((Key::ArrowLeft, KeyModifiers::new()), "\x1b[D".to_string());

        bindings.insert(
            (Key::ArrowUp, KeyModifiers::new().ctrl()),
            "\x1b[1;5A".to_string(),
        );
        bindings.insert(
            (Key::ArrowDown, KeyModifiers::new().ctrl()),
            "\x1b[1;5B".to_string(),
        );
        bindings.insert(
            (Key::ArrowRight, KeyModifiers::new().ctrl()),
            "\x1b[1;5C".to_string(),
        );
        bindings.insert(
            (Key::ArrowLeft, KeyModifiers::new().ctrl()),
            "\x1b[1;5D".to_string(),
        );

        bindings.insert((Key::Home, KeyModifiers::new()), "\x1b[H".to_string());
        bindings.insert((Key::End, KeyModifiers::new()), "\x1b[F".to_string());

        bindings.insert((Key::F(1), KeyModifiers::new()), "\x1bOP".to_string());
        bindings.insert((Key::F(2), KeyModifiers::new()), "\x1bOQ".to_string());
        bindings.insert((Key::F(3), KeyModifiers::new()), "\x1bOR".to_string());
        bindings.insert((Key::F(4), KeyModifiers::new()), "\x1bOS".to_string());

        bindings.insert((Key::Delete, KeyModifiers::new()), "\x1b[3~".to_string());
        bindings.insert((Key::PageUp, KeyModifiers::new()), "\x1b[5~".to_string());
        bindings.insert((Key::PageDown, KeyModifiers::new()), "\x1b[6~".to_string());

        bindings.insert(
            (Key::Char('c'), KeyModifiers::new().ctrl()),
            "\x03".to_string(),
        );
        bindings.insert(
            (Key::Char('d'), KeyModifiers::new().ctrl()),
            "\x04".to_string(),
        );
        bindings.insert(
            (Key::Char('z'), KeyModifiers::new().ctrl()),
            "\x1a".to_string(),
        );
        bindings.insert(
            (Key::Char('l'), KeyModifiers::new().ctrl()),
            "\x0c".to_string(),
        );
        bindings.insert(
            (Key::Char('a'), KeyModifiers::new().ctrl()),
            "\x01".to_string(),
        );
        bindings.insert(
            (Key::Char('e'), KeyModifiers::new().ctrl()),
            "\x05".to_string(),
        );
        bindings.insert(
            (Key::Char('k'), KeyModifiers::new().ctrl()),
            "\x0b".to_string(),
        );
        bindings.insert(
            (Key::Char('u'), KeyModifiers::new().ctrl()),
            "\x15".to_string(),
        );
        bindings.insert(
            (Key::Char('w'), KeyModifiers::new().ctrl()),
            "\x17".to_string(),
        );
        bindings.insert(
            (Key::Char('r'), KeyModifiers::new().ctrl()),
            "\x12".to_string(),
        );
        bindings.insert(
            (Key::Char('p'), KeyModifiers::new().ctrl()),
            "\x10".to_string(),
        );
        bindings.insert(
            (Key::Char('n'), KeyModifiers::new().ctrl()),
            "\x0e".to_string(),
        );
        bindings.insert(
            (Key::Char('b'), KeyModifiers::new().ctrl()),
            "\x02".to_string(),
        );
        bindings.insert(
            (Key::Char('f'), KeyModifiers::new().ctrl()),
            "\x06".to_string(),
        );

        bindings
    }

    pub fn set_mode(&mut self, mode: TerminalMode) {
        self.mode = mode;
    }

    pub fn encode_key(&self, key: Key, modifiers: KeyModifiers) -> Vec<u8> {
        if let Some(sequence) = self.key_bindings.get(&(key.clone(), modifiers.clone())) {
            return sequence.as_bytes().to_vec();
        }

        match key {
            Key::Char(c) => {
                if modifiers.ctrl {
                    if let Some(ctrl_char) = Self::char_to_ctrl(c) {
                        vec![ctrl_char]
                    } else {
                        vec![c as u8]
                    }
                } else if modifiers.alt {
                    vec![0x1b, c as u8]
                } else {
                    vec![c as u8]
                }
            }
            Key::Enter => vec![b'\r'],
            Key::Backspace => vec![0x7f],
            Key::Tab => vec![b'\t'],
            Key::Escape => vec![0x1b],
            _ => Vec::new(),
        }
    }

    fn char_to_ctrl(c: char) -> Option<u8> {
        let code = c.to_ascii_lowercase() as u8;
        if (b'a'..=b'z').contains(&code) {
            Some(code - b'a' + 1)
        } else {
            None
        }
    }

    pub fn decode_escape_sequence(&mut self, byte: u8) -> Option<Vec<u8>> {
        self.pending_sequence.push(byte as char);

        if self.pending_sequence.ends_with('R') {
            let result = self.pending_sequence.clone();
            self.pending_sequence.clear();
            return Some(result.into_bytes());
        }

        if self.pending_sequence.len() > 10 {
            self.pending_sequence.clear();
        }

        None
    }
}

impl Default for TerminalInputState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum TerminalInputMessage {
    KeyPress { key: Key, modifiers: KeyModifiers },
    RawByte(u8),
    SetMode(TerminalMode),
}

pub struct TerminalInput {
    state: TerminalInputState,
}

impl TerminalInput {
    pub fn new(state: TerminalInputState) -> Self {
        Self { state }
    }

    pub fn state(&self) -> &TerminalInputState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut TerminalInputState {
        &mut self.state
    }

    pub fn update(&mut self, message: TerminalInputMessage) -> Option<Vec<u8>> {
        match message {
            TerminalInputMessage::KeyPress { key, modifiers } => {
                Some(self.state.encode_key(key, modifiers))
            }
            TerminalInputMessage::RawByte(byte) => self.state.decode_escape_sequence(byte),
            TerminalInputMessage::SetMode(mode) => {
                self.state.set_mode(mode);
                None
            }
        }
    }

    pub fn process_char(&self, c: char, modifiers: KeyModifiers) -> Vec<u8> {
        self.state.encode_key(Key::Char(c), modifiers)
    }
}

impl Default for TerminalInput {
    fn default() -> Self {
        Self::new(TerminalInputState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_modifiers_new() {
        let mods = KeyModifiers::new();
        assert!(mods.is_empty());
    }

    #[test]
    fn test_key_modifiers_chained() {
        let mods = KeyModifiers::new().ctrl().shift();
        assert!(mods.ctrl);
        assert!(mods.shift);
        assert!(!mods.alt);
    }

    #[test]
    fn test_terminal_input_state_default() {
        let state = TerminalInputState::default();
        assert!(state.pending_sequence.is_empty());
        assert!(!state.key_bindings.is_empty());
    }

    #[test]
    fn test_terminal_input_encode_char() {
        let state = TerminalInputState::new();
        let result = state.encode_key(Key::Char('a'), KeyModifiers::new());
        assert_eq!(result, vec![b'a']);
    }

    #[test]
    fn test_terminal_input_encode_ctrl_c() {
        let state = TerminalInputState::new();
        let result = state.encode_key(Key::Char('c'), KeyModifiers::new().ctrl());
        assert_eq!(result, vec![0x03]);
    }

    #[test]
    fn test_terminal_input_encode_enter() {
        let state = TerminalInputState::new();
        let result = state.encode_key(Key::Enter, KeyModifiers::new());
        assert_eq!(result, vec![b'\r']);
    }

    #[test]
    fn test_terminal_input_encode_arrow() {
        let state = TerminalInputState::new();
        let result = state.encode_key(Key::ArrowUp, KeyModifiers::new());
        assert_eq!(result, b"\x1b[A".to_vec());
    }

    #[test]
    fn test_terminal_input_encode_alt() {
        let state = TerminalInputState::new();
        let result = state.encode_key(Key::Char('a'), KeyModifiers::new().alt());
        assert_eq!(result, vec![0x1b, b'a']);
    }

    #[test]
    fn test_terminal_input_creation() {
        let input = TerminalInput::new(TerminalInputState::new());
        assert!(input.state().pending_sequence.is_empty());
    }

    #[test]
    fn test_terminal_input_update_keypress() {
        let mut input = TerminalInput::new(TerminalInputState::new());
        let result = input.update(TerminalInputMessage::KeyPress {
            key: Key::Char('a'),
            modifiers: KeyModifiers::new(),
        });
        assert_eq!(result, Some(vec![b'a']));
    }

    #[test]
    fn test_terminal_input_update_mode() {
        let mut input = TerminalInput::new(TerminalInputState::new());
        input.update(TerminalInputMessage::SetMode(
            TerminalMode::ApplicationCursorKeys,
        ));
        assert_eq!(input.state().mode, TerminalMode::ApplicationCursorKeys);
    }

    #[test]
    fn test_char_to_ctrl() {
        assert_eq!(TerminalInputState::char_to_ctrl('c'), Some(3));
        assert_eq!(TerminalInputState::char_to_ctrl('a'), Some(1));
        assert_eq!(TerminalInputState::char_to_ctrl('z'), Some(26));
        assert_eq!(TerminalInputState::char_to_ctrl('A'), Some(1));
    }
}
