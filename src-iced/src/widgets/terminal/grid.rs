//! Terminal grid rendering widget

use crate::theme::{CortexTheme, ThemeColors};
use iced::mouse;
use iced::widget::canvas;
use iced::widget::canvas::{Cache, Geometry};
use iced::widget::text::{Alignment, Shaping};
use iced::{Color, Element, Font, Length, Point, Rectangle, Renderer, Size, Theme};

const CELL_WIDTH: f32 = 9.0;
const CELL_HEIGHT: f32 = 18.0;
const FONT_SIZE: f32 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    Default,
}

impl TerminalColor {
    pub fn to_color(&self, colors: &ThemeColors, is_background: bool) -> Color {
        match self {
            TerminalColor::Black => Color::from_rgb8(0x00, 0x00, 0x00),
            TerminalColor::Red => Color::from_rgb8(0xCD, 0x00, 0x00),
            TerminalColor::Green => Color::from_rgb8(0x00, 0xCD, 0x00),
            TerminalColor::Yellow => Color::from_rgb8(0xCD, 0xCD, 0x00),
            TerminalColor::Blue => Color::from_rgb8(0x00, 0x00, 0xEE),
            TerminalColor::Magenta => Color::from_rgb8(0xCD, 0x00, 0xCD),
            TerminalColor::Cyan => Color::from_rgb8(0x00, 0xCD, 0xCD),
            TerminalColor::White => Color::from_rgb8(0xE5, 0xE5, 0xE5),
            TerminalColor::BrightBlack => Color::from_rgb8(0x7F, 0x7F, 0x7F),
            TerminalColor::BrightRed => Color::from_rgb8(0xFF, 0x00, 0x00),
            TerminalColor::BrightGreen => Color::from_rgb8(0x00, 0xFF, 0x00),
            TerminalColor::BrightYellow => Color::from_rgb8(0xFF, 0xFF, 0x00),
            TerminalColor::BrightBlue => Color::from_rgb8(0x5C, 0x5C, 0xFF),
            TerminalColor::BrightMagenta => Color::from_rgb8(0xFF, 0x00, 0xFF),
            TerminalColor::BrightCyan => Color::from_rgb8(0x00, 0xFF, 0xFF),
            TerminalColor::BrightWhite => Color::from_rgb8(0xFF, 0xFF, 0xFF),
            TerminalColor::Default => {
                if is_background {
                    colors.background
                } else {
                    colors.text
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct TerminalCell {
    pub char: char,
    pub fg: TerminalColor,
    pub bg: TerminalColor,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl Default for TerminalCell {
    fn default() -> Self {
        Self {
            char: ' ',
            fg: TerminalColor::Default,
            bg: TerminalColor::Default,
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

impl TerminalCell {
    pub fn new(char: char) -> Self {
        Self {
            char,
            ..Default::default()
        }
    }

    pub fn with_fg(mut self, fg: TerminalColor) -> Self {
        self.fg = fg;
        self
    }

    pub fn with_bg(mut self, bg: TerminalColor) -> Self {
        self.bg = bg;
        self
    }
}

#[derive(Debug, Clone)]
pub struct TerminalLine {
    pub cells: Vec<TerminalCell>,
}

impl TerminalLine {
    pub fn new() -> Self {
        Self { cells: Vec::new() }
    }

    pub fn from_text(text: &str) -> Self {
        Self {
            cells: text.chars().map(TerminalCell::new).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn text(&self) -> String {
        self.cells.iter().map(|c| c.char).collect()
    }
}

impl Default for TerminalLine {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct TerminalGridState {
    pub lines: Vec<TerminalLine>,
    pub cursor_col: usize,
    pub cursor_row: usize,
    pub scroll_offset: usize,
    pub cols: usize,
    pub rows: usize,
}

impl Default for TerminalGridState {
    fn default() -> Self {
        Self {
            lines: vec![TerminalLine::new()],
            cursor_col: 0,
            cursor_row: 0,
            scroll_offset: 0,
            cols: 80,
            rows: 24,
        }
    }
}

impl TerminalGridState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_size(mut self, cols: usize, rows: usize) -> Self {
        self.cols = cols;
        self.rows = rows;
        self
    }

    pub fn write(&mut self, text: &str) {
        for c in text.chars() {
            match c {
                '\n' => {
                    self.cursor_row += 1;
                    self.cursor_col = 0;
                    if self.cursor_row >= self.lines.len() {
                        self.lines.push(TerminalLine::new());
                    }
                }
                '\r' => {
                    self.cursor_col = 0;
                }
                '\t' => {
                    let tab_size = 4;
                    let next_tab = (self.cursor_col / tab_size + 1) * tab_size;
                    self.cursor_col = next_tab.min(self.cols - 1);
                }
                _ => {
                    while self.cursor_row >= self.lines.len() {
                        self.lines.push(TerminalLine::new());
                    }
                    while self.lines[self.cursor_row].cells.len() <= self.cursor_col {
                        self.lines[self.cursor_row]
                            .cells
                            .push(TerminalCell::default());
                    }
                    self.lines[self.cursor_row].cells[self.cursor_col] = TerminalCell::new(c);
                    self.cursor_col += 1;
                    if self.cursor_col >= self.cols {
                        self.cursor_col = 0;
                        self.cursor_row += 1;
                        if self.cursor_row >= self.lines.len() {
                            self.lines.push(TerminalLine::new());
                        }
                    }
                }
            }
        }
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.lines.push(TerminalLine::new());
        self.cursor_col = 0;
        self.cursor_row = 0;
    }

    pub fn scroll_up(&mut self, lines: usize) {
        self.scroll_offset = self.scroll_offset.saturating_add(lines);
    }

    pub fn scroll_down(&mut self, lines: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(lines);
    }

    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = 0;
    }

    pub fn visible_lines(&self) -> usize {
        let total = self.lines.len();
        if self.scroll_offset >= total {
            0
        } else {
            (total - self.scroll_offset).min(self.rows)
        }
    }
}

#[derive(Debug, Clone)]
pub enum TerminalGridMessage {
    ScrollUp(usize),
    ScrollDown(usize),
    ScrollToBottom,
    Clear,
    Resize { cols: usize, rows: usize },
}

pub struct TerminalGrid {
    state: TerminalGridState,
    theme: CortexTheme,
    cache: Cache,
}

impl TerminalGrid {
    pub fn new(state: TerminalGridState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
            cache: Cache::new(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &TerminalGridState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut TerminalGridState {
        &mut self.state
    }

    pub fn update(&mut self, message: TerminalGridMessage) {
        match message {
            TerminalGridMessage::ScrollUp(lines) => {
                self.state.scroll_up(lines);
                self.invalidate();
            }
            TerminalGridMessage::ScrollDown(lines) => {
                self.state.scroll_down(lines);
                self.invalidate();
            }
            TerminalGridMessage::ScrollToBottom => {
                self.state.scroll_to_bottom();
                self.invalidate();
            }
            TerminalGridMessage::Clear => {
                self.state.clear();
                self.invalidate();
            }
            TerminalGridMessage::Resize { cols, rows } => {
                self.state.cols = cols;
                self.state.rows = rows;
                self.invalidate();
            }
        }
    }

    fn invalidate(&mut self) {
        self.cache.clear();
    }

    pub fn view(&self) -> Element<'_, TerminalGridMessage> {
        canvas::Canvas::new(TerminalGridRenderer {
            state: self.state.clone(),
            theme: self.theme,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

impl Default for TerminalGrid {
    fn default() -> Self {
        Self::new(TerminalGridState::new())
    }
}

#[derive(Clone)]
struct TerminalGridRenderer {
    state: TerminalGridState,
    theme: CortexTheme,
}

impl<Message> canvas::Program<Message> for TerminalGridRenderer {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let colors = ThemeColors::from_theme(self.theme);
        let cache = Cache::new();

        let geometry = cache.draw(renderer, bounds.size(), |frame| {
            frame.fill_rectangle(Point { x: 0.0, y: 0.0 }, bounds.size(), colors.background);

            let visible_rows = (bounds.height / CELL_HEIGHT).floor() as usize;
            let start_row = self.state.scroll_offset;
            let end_row = (start_row + visible_rows).min(self.state.lines.len());

            for (row_idx, line) in self
                .state
                .lines
                .iter()
                .enumerate()
                .skip(start_row)
                .take(end_row - start_row)
            {
                let y = (row_idx - start_row) as f32 * CELL_HEIGHT;

                for (col_idx, cell) in line.cells.iter().enumerate() {
                    let x = col_idx as f32 * CELL_WIDTH;

                    let bg_color = cell.bg.to_color(&colors, true);
                    if bg_color != colors.background {
                        frame.fill_rectangle(
                            Point::new(x, y),
                            Size::new(CELL_WIDTH, CELL_HEIGHT),
                            bg_color,
                        );
                    }

                    if cell.char != ' ' {
                        frame.fill_text(canvas::Text {
                            content: cell.char.to_string(),
                            position: Point::new(x, y + FONT_SIZE),
                            color: cell.fg.to_color(&colors, false),
                            size: FONT_SIZE.into(),
                            font: Font::MONOSPACE,
                            align_x: Alignment::Left,
                            align_y: iced::alignment::Vertical::Top,
                            shaping: Shaping::Basic,
                            line_height: Default::default(),
                            max_width: f32::MAX,
                        });
                    }
                }
            }

            if self.state.cursor_row >= start_row && self.state.cursor_row < end_row {
                let cursor_y = (self.state.cursor_row - start_row) as f32 * CELL_HEIGHT;
                let cursor_x = self.state.cursor_col as f32 * CELL_WIDTH;
                frame.fill_rectangle(
                    Point::new(cursor_x, cursor_y),
                    Size::new(CELL_WIDTH, CELL_HEIGHT),
                    Color::from_rgba(colors.accent.r, colors.accent.g, colors.accent.b, 0.5),
                );
            }
        });

        vec![geometry]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_cell_default() {
        let cell = TerminalCell::default();
        assert_eq!(cell.char, ' ');
        assert_eq!(cell.fg, TerminalColor::Default);
    }

    #[test]
    fn test_terminal_cell_with_colors() {
        let cell = TerminalCell::new('A')
            .with_fg(TerminalColor::Green)
            .with_bg(TerminalColor::Black);
        assert_eq!(cell.char, 'A');
        assert_eq!(cell.fg, TerminalColor::Green);
    }

    #[test]
    fn test_terminal_line_from_text() {
        let line = TerminalLine::from_text("hello");
        assert_eq!(line.len(), 5);
        assert_eq!(line.text(), "hello");
    }

    #[test]
    fn test_terminal_grid_state_default() {
        let state = TerminalGridState::default();
        assert_eq!(state.cols, 80);
        assert_eq!(state.rows, 24);
        assert_eq!(state.cursor_col, 0);
    }

    #[test]
    fn test_terminal_grid_state_write() {
        let mut state = TerminalGridState::new();
        state.write("Hello\nWorld");
        assert_eq!(state.lines.len(), 2);
        assert_eq!(state.lines[0].text(), "Hello");
        assert_eq!(state.lines[1].text(), "World");
    }

    #[test]
    fn test_terminal_grid_state_clear() {
        let mut state = TerminalGridState::new();
        state.write("test");
        state.clear();
        assert_eq!(state.lines.len(), 1);
        assert!(state.lines[0].is_empty());
    }

    #[test]
    fn test_terminal_color_to_color() {
        let colors = ThemeColors::dark();
        let red = TerminalColor::Red.to_color(&colors, false);
        assert_eq!(red, Color::from_rgb8(0xCD, 0x00, 0x00));
    }

    #[test]
    fn test_terminal_grid_creation() {
        let grid = TerminalGrid::new(TerminalGridState::new());
        assert_eq!(grid.state().cols, 80);
    }

    #[test]
    fn test_terminal_grid_update_clear() {
        let mut grid = TerminalGrid::new(TerminalGridState::new());
        grid.state_mut().write("test");
        grid.update(TerminalGridMessage::Clear);
        assert!(grid.state().lines[0].is_empty());
    }

    #[test]
    fn test_terminal_grid_update_resize() {
        let mut grid = TerminalGrid::new(TerminalGridState::new());
        grid.update(TerminalGridMessage::Resize {
            cols: 120,
            rows: 40,
        });
        assert_eq!(grid.state().cols, 120);
        assert_eq!(grid.state().rows, 40);
    }

    #[test]
    fn test_terminal_grid_view() {
        let grid = TerminalGrid::new(TerminalGridState::new());
        let _view = grid.view();
    }
}
