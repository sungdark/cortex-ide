//! cortex-terminal crate - Terminal widget with PTY support

pub mod layout;
pub mod pty;
pub mod search;
pub mod shell_integration;
pub mod theme;

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Terminal cell (character + style)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cell {
    pub char: char,
    pub fg: Color,
    pub bg: Color,
    pub style: CellStyle,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct CellStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub dim: bool,
    pub blink: bool,
    pub reverse: bool,
    pub hidden: bool,
    pub strikethrough: bool,
}

/// RGB color
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const BLACK: Color = Color::new(0, 0, 0);
    pub const WHITE: Color = Color::new(255, 255, 255);
    pub const RED: Color = Color::new(255, 0, 0);
    pub const GREEN: Color = Color::new(0, 255, 0);
    pub const BLUE: Color = Color::new(0, 0, 255);
    pub const YELLOW: Color = Color::new(255, 255, 0);
    pub const CYAN: Color = Color::new(0, 255, 255);
    pub const MAGENTA: Color = Color::new(255, 0, 255);
    pub const DEFAULT: Color = Color::new(255, 255, 255);
}

/// Terminal cursor
#[derive(Debug, Clone)]
pub struct Cursor {
    pub x: usize,
    pub y: usize,
    pub visible: bool,
    pub style: CursorStyle,
}

#[derive(Debug, Clone, Copy, Default)]
pub enum CursorStyle {
    #[default]
    Block,
    Underline,
    Bar,
}

/// Terminal content buffer
#[derive(Debug, Clone)]
pub struct TerminalBuffer {
    pub width: usize,
    pub height: usize,
    pub lines: Vec<Vec<Cell>>,
    pub scrollback: VecDeque<Vec<Cell>>,
    pub max_scrollback: usize,
}

impl TerminalBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            lines: vec![vec![Self::default_cell(); width]; height],
            scrollback: VecDeque::new(),
            max_scrollback: 10000,
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;

        while self.lines.len() < height {
            self.lines.push(vec![Self::default_cell(); width]);
        }

        self.lines.truncate(height);

        for line in &mut self.lines {
            while line.len() < width {
                line.push(Self::default_cell());
            }
            line.truncate(width);
        }
    }

    fn default_cell() -> Cell {
        Cell {
            char: ' ',
            fg: Color::DEFAULT,
            bg: Color::BLACK,
            style: CellStyle::default(),
        }
    }

    pub fn scroll_up(&mut self, lines: usize) {
        for _ in 0..lines {
            if let Some(line) = self.lines.first() {
                self.scrollback.push_back(line.clone());
                if self.scrollback.len() > self.max_scrollback {
                    self.scrollback.pop_front();
                }
            }
            self.lines.remove(0);
            self.lines.push(vec![Self::default_cell(); self.width]);
        }
    }

    pub fn get_line(&self, row: usize) -> Option<&[Cell]> {
        self.lines.get(row).map(|l| l.as_slice())
    }
}

/// Terminal state
pub struct TerminalState {
    pub buffer: TerminalBuffer,
    pub cursor: Cursor,
    pub title: String,
    pub exited: bool,
    pub exit_code: Option<i32>,
}

impl TerminalState {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            buffer: TerminalBuffer::new(width, height),
            cursor: Cursor {
                x: 0,
                y: 0,
                visible: true,
                style: CursorStyle::default(),
            },
            title: String::new(),
            exited: false,
            exit_code: None,
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.buffer.resize(width, height);
        self.cursor.x = self.cursor.x.min(width.saturating_sub(1));
        self.cursor.y = self.cursor.y.min(height.saturating_sub(1));
    }

    pub fn set_title(&mut self, title: &str) {
        self.title = title.to_string();
    }

    pub fn set_exited(&mut self, code: i32) {
        self.exited = true;
        self.exit_code = Some(code);
        self.cursor.visible = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_buffer_new() {
        let buf = TerminalBuffer::new(80, 24);
        assert_eq!(buf.width, 80);
        assert_eq!(buf.height, 24);
    }

    #[test]
    fn test_terminal_state_new() {
        let state = TerminalState::new(80, 24);
        assert_eq!(state.cursor.x, 0);
        assert_eq!(state.cursor.y, 0);
        assert!(!state.exited);
    }

    #[test]
    fn test_resize_clamps_cursor() {
        let mut state = TerminalState::new(80, 24);
        state.cursor.x = 70;
        state.cursor.y = 20;
        state.resize(40, 10);

        assert_eq!(state.cursor.x, 39);
        assert_eq!(state.cursor.y, 9);
    }
}
