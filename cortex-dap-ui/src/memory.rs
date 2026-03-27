//! Memory viewer types for debugger UI

use serde::{Deserialize, Serialize};

/// Format for displaying bytes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MemoryFormat {
    /// Hexadecimal (default)
    #[default]
    Hex,
    /// Decimal
    Decimal,
    /// Octal
    Octal,
    /// Binary
    Binary,
}

impl MemoryFormat {
    /// Format a single byte
    pub fn format_byte(&self, byte: u8) -> String {
        match self {
            MemoryFormat::Hex => format!("{:02x}", byte),
            MemoryFormat::Decimal => format!("{:3}", byte),
            MemoryFormat::Octal => format!("{:03o}", byte),
            MemoryFormat::Binary => format!("{:08b}", byte),
        }
    }

    /// Format an address
    pub fn format_address(&self, addr: u64) -> String {
        match self {
            MemoryFormat::Hex => format!("{:016x}", addr),
            MemoryFormat::Decimal => format!("{:20}", addr),
            MemoryFormat::Octal => format!("{:022o}", addr),
            MemoryFormat::Binary => format!("{:064b}", addr),
        }
    }
}

/// A row in the memory viewer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryRow {
    /// Memory address
    pub address: u64,
    /// Raw bytes
    pub bytes: Vec<u8>,
    /// ASCII representation
    pub ascii: String,
}

impl MemoryRow {
    /// Create a new memory row
    pub fn new(address: u64, bytes: Vec<u8>) -> Self {
        let ascii = bytes
            .iter()
            .map(|b| {
                if *b >= 32 && *b < 127 {
                    *b as char
                } else {
                    '.'
                }
            })
            .collect();
        Self {
            address,
            bytes,
            ascii,
        }
    }
}

/// State of the memory viewer
#[derive(Debug, Clone, Default)]
pub struct MemoryViewerState {
    /// Displayed rows
    rows: Vec<MemoryRow>,
    /// Current base address
    base_address: u64,
    /// Number of bytes per row (typically 16)
    bytes_per_row: usize,
    /// Current display format
    format: MemoryFormat,
}

impl MemoryViewerState {
    /// Create a new memory viewer state
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            base_address: 0,
            bytes_per_row: 16,
            format: MemoryFormat::default(),
        }
    }

    /// Set the base address and load memory
    pub fn set_base_address(&mut self, address: u64) {
        self.base_address = address;
    }

    /// Set the memory data
    pub fn set_data(&mut self, data: &[u8]) {
        self.rows = data
            .chunks(self.bytes_per_row)
            .enumerate()
            .map(|(i, chunk)| {
                MemoryRow::new(
                    self.base_address + (i * self.bytes_per_row) as u64,
                    chunk.to_vec(),
                )
            })
            .collect();
    }

    /// Scroll up by n rows
    pub fn scroll_up(&mut self, n: usize) {
        self.base_address = self
            .base_address
            .saturating_sub((n * self.bytes_per_row) as u64);
    }

    /// Scroll down by n rows
    pub fn scroll_down(&mut self, n: usize) {
        self.base_address = self
            .base_address
            .saturating_add((n * self.bytes_per_row) as u64);
    }

    /// Set display format
    pub fn set_format(&mut self, format: MemoryFormat) {
        self.format = format;
    }

    /// Get current format
    pub fn format(&self) -> MemoryFormat {
        self.format
    }

    /// Get all rows
    pub fn rows(&self) -> &[MemoryRow] {
        &self.rows
    }

    /// Get base address
    pub fn base_address(&self) -> u64 {
        self.base_address
    }

    /// Set bytes per row
    pub fn set_bytes_per_row(&mut self, count: usize) {
        self.bytes_per_row = count.max(1).min(64);
    }

    /// Clear memory
    pub fn clear(&mut self) {
        self.rows.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_format_hex() {
        let f = MemoryFormat::Hex;
        assert_eq!(f.format_byte(0xff), "ff");
        assert_eq!(f.format_byte(0x0a), "0a");
    }

    #[test]
    fn test_memory_format_decimal() {
        let f = MemoryFormat::Decimal;
        assert_eq!(f.format_byte(255), "255");
        assert_eq!(f.format_byte(10), " 10");
    }

    #[test]
    fn test_memory_format_binary() {
        let f = MemoryFormat::Binary;
        assert_eq!(f.format_byte(0b10101010), "10101010");
    }

    #[test]
    fn test_memory_row_ascii() {
        let row = MemoryRow::new(0x1000, vec![72, 105, 33, 0, 10]);
        assert_eq!(row.ascii, "Hi!..");
        assert_eq!(row.address, 0x1000);
    }

    #[test]
    fn test_memory_viewer_scroll() {
        let mut viewer = MemoryViewerState::new();
        viewer.set_base_address(0x1000);
        viewer.scroll_down(4);
        assert_eq!(viewer.base_address(), 0x1000 + 64);

        viewer.scroll_up(2);
        assert_eq!(viewer.base_address(), 0x1000 + 32);
    }

    #[test]
    fn test_memory_viewer_set_data() {
        let mut viewer = MemoryViewerState::new();
        viewer.set_base_address(0x8000);
        viewer.set_data(&[
            0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
            0x0f, 0x10, 0x11, 0x12,
        ]);

        assert_eq!(viewer.rows().len(), 2); // 16 bytes per row
        assert_eq!(viewer.rows()[0].address, 0x8000);
        assert_eq!(viewer.rows()[1].address, 0x8010);
    }

    #[test]
    fn test_memory_viewer_set_format() {
        let mut viewer = MemoryViewerState::new();
        viewer.set_format(MemoryFormat::Binary);
        assert_eq!(viewer.format(), MemoryFormat::Binary);
    }

    #[test]
    fn test_memory_viewer_bytes_per_row_bounds() {
        let mut viewer = MemoryViewerState::new();
        viewer.set_bytes_per_row(0); // should clamp to 1
        assert_eq!(viewer.bytes_per_row, 1);

        viewer.set_bytes_per_row(100); // should clamp to 64
        assert_eq!(viewer.bytes_per_row, 64);
    }
}
