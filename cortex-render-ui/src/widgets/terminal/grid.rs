use iced::widget::{column, container, row, text};
use iced::{Element, Length};

use crate::theme::tokens::{
    FONT_SIZE_CODE, TERMINAL_BG, TERMINAL_CURSOR, TERMINAL_GREEN, TERMINAL_LINE_HEIGHT,
    TERMINAL_TEXT, TERMINAL_TEXT_MUTED,
};

#[derive(Debug, Clone)]
pub struct TerminalCell {
    char: char,
    color: TerminalColor,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TerminalColor {
    Default,
    Green,
    Muted,
    Red,
    Yellow,
    Blue,
    Magenta,
    Cyan,
}

impl TerminalCell {
    pub fn new(char: char) -> Self {
        Self {
            char,
            color: TerminalColor::Default,
        }
    }

    pub fn with_color(char: char, color: TerminalColor) -> Self {
        Self { char, color }
    }
}

#[derive(Debug, Clone)]
pub struct TerminalLine {
    cells: Vec<TerminalCell>,
}

impl TerminalLine {
    pub fn new(cells: Vec<TerminalCell>) -> Self {
        Self { cells }
    }

    pub fn from_str(s: &str) -> Self {
        Self {
            cells: s.chars().map(TerminalCell::new).collect(),
        }
    }

    pub fn view(&self) -> Element<'_, ()> {
        let content: String = self.cells.iter().map(|c| c.char).collect();

        let is_prompt = content.starts_with('$')
            || content.starts_with("│ $")
            || content.starts_with("╭")
            || content.starts_with("╰");

        let color = if is_prompt {
            TERMINAL_GREEN
        } else if content.contains("Finished") || content.contains("Successfully") {
            TERMINAL_GREEN
        } else if content.contains("Error") || content.contains("error") {
            crate::theme::tokens::TERMINAL_RED
        } else if content.contains("Warning") || content.contains("warning") {
            crate::theme::tokens::TERMINAL_YELLOW
        } else {
            TERMINAL_TEXT
        };

        text(content)
            .size(FONT_SIZE_CODE)
            .style(move |_theme| text::Style {
                color: Some(
                    iced::Color::parse(color)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0xE9, 0xE9, 0xEA)),
                ),
            })
    }
}

pub struct TerminalGrid<'a> {
    lines: &'a [String],
}

impl<'a> TerminalGrid<'a> {
    pub fn new(lines: &'a [String]) -> Self {
        Self { lines }
    }

    pub fn view(&self) -> Element<'a, ()> {
        let line_views: Vec<Element<'_, ()>> = self
            .lines
            .iter()
            .map(|line| TerminalLine::from_str(line).view())
            .collect();

        let content = column(line_views).spacing(2).padding(iced::Padding::from([
            TERMINAL_LINE_HEIGHT as f32 * 0.5,
            12.0,
        ]));

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(
                    iced::Color::parse(TERMINAL_BG)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x0D, 0x0D, 0x0D)),
                )),
                ..Default::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_cell_new() {
        let cell = TerminalCell::new('a');
        assert_eq!(cell.char, 'a');
        assert_eq!(cell.color, TerminalColor::Default);
    }

    #[test]
    fn test_terminal_cell_with_color() {
        let cell = TerminalCell::with_color('x', TerminalColor::Green);
        assert_eq!(cell.char, 'x');
        assert_eq!(cell.color, TerminalColor::Green);
    }

    #[test]
    fn test_terminal_line_from_str() {
        let line = TerminalLine::from_str("hello");
        assert_eq!(line.cells.len(), 5);
    }

    #[test]
    fn test_terminal_line_view() {
        let line = TerminalLine::from_str("$ cargo build");
        let _view = line.view();
    }

    #[test]
    fn test_terminal_grid_new() {
        let lines = vec!["line 1".to_string(), "line 2".to_string()];
        let grid = TerminalGrid::new(&lines);
        let _view = grid.view();
    }
}
