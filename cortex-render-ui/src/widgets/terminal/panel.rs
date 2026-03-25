use iced::widget::{column, container, scrollable, text};
use iced::{Element, Length};

use super::grid::TerminalGrid;
use crate::theme::tokens::{
    BG_SURFACE, BORDER_DEFAULT, FONT_SIZE_CODE, RADIUS_8, SPACE_12, TERMINAL_BG, TERMINAL_BORDER,
    TERMINAL_PADDING, TERMINAL_PANEL_HEIGHT, TERMINAL_PANEL_WIDTH, TERMINAL_TEXT,
    TERMINAL_TITLEBAR_BG, TERMINAL_TITLEBAR_HEIGHT,
};

#[derive(Debug, Clone)]
pub enum TerminalPanelMessage {
    Input(String),
    Scroll(f32),
    Clear,
    ToggleVisibility,
}

pub struct TerminalPanel {
    lines: Vec<String>,
    scroll_offset: f32,
    visible: bool,
}

impl TerminalPanel {
    pub fn new() -> Self {
        Self {
            lines: vec![
                "╭─ cortex@ide ~".to_string(),
                "│ $ cargo build --release".to_string(),
                "│   Compiling cortex-render-ui v0.1.0".to_string(),
                "│    Finished release [optimized] target(s) in 2.3s".to_string(),
                "│ $ _".to_string(),
                "╰─".to_string(),
            ],
            scroll_offset: 0.0,
            visible: true,
        }
    }

    pub fn with_lines(lines: Vec<String>) -> Self {
        Self {
            lines,
            scroll_offset: 0.0,
            visible: true,
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
    }

    pub fn clear(&mut self) {
        self.lines.clear();
    }

    pub fn add_line(&mut self, line: String) {
        self.lines.push(line);
    }

    pub fn view(&self) -> Element<'_, TerminalPanelMessage> {
        let title_bar = container(text("Terminal").size(FONT_SIZE_CODE).style(|_theme| {
            text::Style {
                color: Some(
                    iced::Color::parse(TERMINAL_TEXT)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0xE9, 0xE9, 0xEA)),
                ),
            }
        }))
        .padding(SPACE_12)
        .width(Length::Fill)
        .height(Length::Fixed(TERMINAL_TITLEBAR_HEIGHT as f32))
        .style(|_theme| container::Style {
            background: Some(iced::Background::Color(
                iced::Color::parse(TERMINAL_TITLEBAR_BG)
                    .unwrap_or_else(|| iced::Color::from_rgb8(0x1C, 0x1C, 0x1D)),
            )),
            ..Default::default()
        });

        let grid = TerminalGrid::new(&self.lines);
        let grid_view = grid.view();

        let content = column![title_bar, grid_view].spacing(0);

        container(content)
            .width(Length::Fixed(TERMINAL_PANEL_WIDTH as f32))
            .height(Length::Fixed(TERMINAL_PANEL_HEIGHT as f32))
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(
                    iced::Color::parse(TERMINAL_BG)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x0D, 0x0D, 0x0D)),
                )),
                border: iced::Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: iced::Color::parse(TERMINAL_BORDER)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x2E, 0x2F, 0x31)),
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for TerminalPanel {
    fn default() -> Self {
        Self::new()
    }
}

pub struct InlineTerminal {
    panel: TerminalPanel,
}

impl InlineTerminal {
    pub fn new() -> Self {
        Self {
            panel: TerminalPanel::new(),
        }
    }

    pub fn view(&self) -> Element<'_, TerminalPanelMessage> {
        self.panel.view()
    }
}

impl Default for InlineTerminal {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_panel_new() {
        let panel = TerminalPanel::new();
        assert!(!panel.lines.is_empty());
        assert!(panel.visible);
    }

    #[test]
    fn test_terminal_panel_visibility() {
        let mut panel = TerminalPanel::new();
        assert!(panel.is_visible());
        panel.toggle_visibility();
        assert!(!panel.is_visible());
    }

    #[test]
    fn test_terminal_panel_clear() {
        let mut panel = TerminalPanel::new();
        panel.clear();
        assert!(panel.lines.is_empty());
    }

    #[test]
    fn test_terminal_panel_add_line() {
        let mut panel = TerminalPanel::new();
        let initial_count = panel.lines.len();
        panel.add_line("test line".to_string());
        assert_eq!(panel.lines.len(), initial_count + 1);
    }

    #[test]
    fn test_terminal_panel_dimensions() {
        assert_eq!(TERMINAL_PANEL_WIDTH, 419, "Terminal width must be 419px");
        assert_eq!(TERMINAL_PANEL_HEIGHT, 186, "Terminal height must be 186px");
    }

    #[test]
    fn test_inline_terminal_new() {
        let terminal = InlineTerminal::new();
        let _view = terminal.view();
    }

    #[test]
    fn test_terminal_panel_view() {
        let panel = TerminalPanel::new();
        let _view = panel.view();
    }
}
