use iced::widget::{column, container, row, text};
use iced::{Element, Length};

use crate::theme::tokens::{
    BG_PRIMARY, BG_SURFACE, BORDER_ALT, FONT_SIZE_CAPTION, FONT_SIZE_CODE, RADIUS_16, SPACE_12,
    SPACE_16, TERMINAL_PANEL_HEIGHT, TERMINAL_PANEL_WIDTH, TEXT_SECONDARY,
};

#[derive(Debug, Clone)]
pub enum TerminalMessage {
    Input(String),
    Execute,
    Clear,
}

pub struct InlineTerminal {
    output: Vec<TerminalLine>,
    current_directory: String,
}

impl InlineTerminal {
    pub fn new() -> Self {
        Self {
            output: vec![
                TerminalLine::output("$ npm run dev"),
                TerminalLine::output("> cortex-ide@1.0.0 dev"),
                TerminalLine::output("> vite"),
                TerminalLine::success("✓ Ready in 342ms"),
                TerminalLine::output("  Local:   http://localhost:1420/"),
            ],
            current_directory: "~/cortex-ide".to_string(),
        }
    }

    pub fn width() -> u16 {
        TERMINAL_PANEL_WIDTH
    }

    pub fn height() -> u16 {
        TERMINAL_PANEL_HEIGHT
    }

    pub fn view(&self) -> Element<'_, TerminalMessage> {
        let tab_bar = container(
            row![
                text("Terminal").size(FONT_SIZE_CAPTION).color(
                    iced::Color::parse(TEXT_SECONDARY)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F))
                ),
                text(&self.current_directory).size(FONT_SIZE_CAPTION).color(
                    iced::Color::parse(TEXT_SECONDARY)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F))
                ),
            ]
            .spacing(SPACE_12),
        )
        .padding(SPACE_12)
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(iced::Background::Color(
                iced::Color::parse(BG_SURFACE)
                    .unwrap_or_else(|| iced::Color::from_rgb8(0x1C, 0x1C, 0x1D)),
            )),
            border: iced::Border {
                radius: RADIUS_16.into(),
                width: 0.0,
                color: iced::Color::TRANSPARENT,
            },
            ..Default::default()
        });

        let output_lines: Element<'_, TerminalMessage> = column(self.output.iter().map(|line| {
            text(&line.content)
                .size(FONT_SIZE_CODE)
                .color(line.color())
                .into()
        }))
        .spacing(2)
        .into();

        let content = column![tab_bar, output_lines].spacing(0);

        container(content)
            .padding(SPACE_16)
            .width(Length::Fixed(TERMINAL_PANEL_WIDTH as f32))
            .height(Length::Fixed(TERMINAL_PANEL_HEIGHT as f32))
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(
                    iced::Color::parse(BG_PRIMARY)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x14, 0x14, 0x15)),
                )),
                border: iced::Border {
                    radius: RADIUS_16.into(),
                    width: 1.0,
                    color: iced::Color::parse(BORDER_ALT)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x4E, 0x4F, 0x54)),
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for InlineTerminal {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct TerminalLine {
    content: String,
    line_type: LineType,
}

#[derive(Debug, Clone, Copy)]
pub enum LineType {
    Output,
    Error,
    Success,
    Command,
}

impl TerminalLine {
    pub fn output(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            line_type: LineType::Output,
        }
    }

    pub fn error(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            line_type: LineType::Error,
        }
    }

    pub fn success(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            line_type: LineType::Success,
        }
    }

    pub fn command(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            line_type: LineType::Command,
        }
    }

    fn color(&self) -> iced::Color {
        match self.line_type {
            LineType::Output => iced::Color::parse(TEXT_SECONDARY)
                .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F)),
            LineType::Error => iced::Color::from_rgb8(0xEF, 0x44, 0x44),
            LineType::Success => iced::Color::from_rgb8(0x10, 0xB9, 0x81),
            LineType::Command => iced::Color::from_rgb8(0xB2, 0xFF, 0x22),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_terminal_new() {
        let terminal = InlineTerminal::new();
        assert!(!terminal.output.is_empty());
    }

    #[test]
    fn test_inline_terminal_width_matches_figma() {
        assert_eq!(InlineTerminal::width(), 419, "Terminal width must be 419px");
    }

    #[test]
    fn test_inline_terminal_height_matches_figma() {
        assert_eq!(
            InlineTerminal::height(),
            186,
            "Terminal height must be 186px"
        );
    }

    #[test]
    fn test_terminal_line_output() {
        let line = TerminalLine::output("test output");
        assert_eq!(line.content, "test output");
        assert!(matches!(line.line_type, LineType::Output));
    }

    #[test]
    fn test_terminal_line_error() {
        let line = TerminalLine::error("error message");
        assert_eq!(line.content, "error message");
        assert!(matches!(line.line_type, LineType::Error));
    }

    #[test]
    fn test_terminal_line_success() {
        let line = TerminalLine::success("success!");
        assert_eq!(line.content, "success!");
        assert!(matches!(line.line_type, LineType::Success));
    }

    #[test]
    fn test_inline_terminal_view() {
        let terminal = InlineTerminal::new();
        let _view = terminal.view();
    }

    #[test]
    fn test_terminal_dimensions_from_tokens() {
        assert_eq!(TERMINAL_PANEL_WIDTH, 419);
        assert_eq!(TERMINAL_PANEL_HEIGHT, 186);
    }
}
