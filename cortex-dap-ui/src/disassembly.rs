//! Disassembly view types for debugger UI

use serde::{Deserialize, Serialize};

/// A single line in the disassembly view
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisassemblyLine {
    /// Instruction address
    pub address: u64,
    /// Disassembled instruction text
    pub instruction: String,
    /// Raw bytes of instruction
    pub bytes: Vec<u8>,
    /// Symbol name at this address (if any)
    pub symbol: Option<String>,
    /// Whether this is the current instruction pointer
    pub is_current: bool,
}

impl DisassemblyLine {
    /// Create a new disassembly line
    pub fn new(address: u64, instruction: String, bytes: Vec<u8>) -> Self {
        Self {
            address,
            instruction,
            bytes,
            symbol: None,
            is_current: false,
        }
    }

    /// Set symbol name
    pub fn with_symbol(mut self, symbol: String) -> Self {
        self.symbol = Some(symbol);
        self
    }

    /// Mark as current instruction
    pub fn as_current(mut self) -> Self {
        self.is_current = true;
        self
    }
}

/// State of the disassembly view
#[derive(Debug, Clone, Default)]
pub struct DisassemblyState {
    /// All disassembly lines
    lines: Vec<DisassemblyLine>,
    /// Current instruction pointer address
    current_address: Option<u64>,
}

impl DisassemblyState {
    /// Create new empty state
    pub fn new() -> Self {
        Self::default()
    }

    /// Set disassembly lines from debugger
    pub fn set_lines(&mut self, lines: Vec<DisassemblyLine>) {
        self.lines = lines;
        self.mark_current();
    }

    /// Jump to a specific address
    pub fn goto_address(&mut self, address: u64) -> bool {
        // Find the line closest to this address
        let idx = self.lines.iter().position(|l| l.address == address);
        idx.is_some()
    }

    /// Set the current instruction pointer address
    pub fn set_current_address(&mut self, address: u64) {
        self.current_address = Some(address);
        self.mark_current();
    }

    /// Mark the current line based on current_address
    fn mark_current(&mut self) {
        if let Some(addr) = self.current_address {
            for line in &mut self.lines {
                line.is_current = line.address == addr;
            }
        }
    }

    /// Get all lines
    pub fn lines(&self) -> &[DisassemblyLine] {
        &self.lines
    }

    /// Get the current line
    pub fn current_line(&self) -> Option<&DisassemblyLine> {
        self.lines.iter().find(|l| l.is_current)
    }

    /// Clear disassembly
    pub fn clear(&mut self) {
        self.lines.clear();
        self.current_address = None;
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Get line count
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Find line at address
    pub fn find_at_address(&self, address: u64) -> Option<&DisassemblyLine> {
        self.lines.iter().find(|l| l.address == address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disassembly_line() {
        let line = DisassemblyLine::new(0x1000, "mov eax, 1".to_string(), vec![0xB8, 0x01]);
        assert_eq!(line.address, 0x1000);
        assert_eq!(line.instruction, "mov eax, 1");
        assert_eq!(line.bytes, vec![0xB8, 0x01]);
        assert!(!line.is_current);
    }

    #[test]
    fn test_disassembly_line_with_symbol() {
        let line = DisassemblyLine::new(0x1000, "nop".to_string(), vec![0x90])
            .with_symbol("main".to_string());
        assert_eq!(line.symbol, Some("main".to_string()));
    }

    #[test]
    fn test_disassembly_line_as_current() {
        let line = DisassemblyLine::new(0x1000, "ret".to_string(), vec![0xC3])
            .as_current();
        assert!(line.is_current);
    }

    #[test]
    fn test_disassembly_state_set_lines() {
        let mut state = DisassemblyState::new();
        state.set_lines(vec![
            DisassemblyLine::new(0x1000, "push ebp".to_string(), vec![0x55]),
            DisassemblyLine::new(0x1001, "mov ebp, esp".to_string(), vec![0x89, 0xE5]),
        ]);
        
        assert_eq!(state.len(), 2);
        assert!(!state.is_empty());
    }

    #[test]
    fn test_disassembly_state_current() {
        let mut state = DisassemblyState::new();
        state.set_lines(vec![
            DisassemblyLine::new(0x1000, "a".to_string(), vec![]),
            DisassemblyLine::new(0x1001, "b".to_string(), vec![]),
        ]);
        
        state.set_current_address(0x1001);
        
        assert!(!state.lines()[0].is_current);
        assert!(state.lines()[1].is_current);
        assert_eq!(state.current_line().unwrap().address, 0x1001);
    }

    #[test]
    fn test_disassembly_state_goto() {
        let mut state = DisassemblyState::new();
        state.set_lines(vec![
            DisassemblyLine::new(0x1000, "x".to_string(), vec![]),
        ]);
        
        assert!(state.goto_address(0x1000));
        assert!(!state.goto_address(0x9999));
    }

    #[test]
    fn test_disassembly_state_find() {
        let mut state = DisassemblyState::new();
        state.set_lines(vec![
            DisassemblyLine::new(0x1000, "inst1".to_string(), vec![]),
            DisassemblyLine::new(0x1005, "inst2".to_string(), vec![]),
        ]);
        
        let found = state.find_at_address(0x1005);
        assert!(found.is_some());
        assert_eq!(found.unwrap().instruction, "inst2");
        
        assert!(state.find_at_address(0x9999).is_none());
    }

    #[test]
    fn test_disassembly_state_clear() {
        let mut state = DisassemblyState::new();
        state.set_lines(vec![DisassemblyLine::new(0x1000, "x".to_string(), vec![])]);
        state.set_current_address(0x1000);
        state.clear();
        
        assert!(state.is_empty());
        assert!(state.current_address.is_none());
    }
}
