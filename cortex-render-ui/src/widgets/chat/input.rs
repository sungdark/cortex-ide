use iced::widget::{button, container, row, text, text_input};
use iced::{Color, Element, Length};

use crate::theme::tokens::{
    BG_SURFACE, BORDER_DEFAULT, CHAT_INPUT_WIDTH, FONT_SIZE_BODY, RADIUS_12, RADIUS_16,
    SEND_BUTTON_BG, SEND_BUTTON_SIZE, SPACE_12,
};

#[derive(Debug, Clone)]
pub enum ChatInputMessage {
    InputChanged(String),
    Send,
}

fn parse_color(hex: &str) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0xFC);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0xFC);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0xFC);
        Color::from_rgb8(r, g, b)
    } else {
        Color::from_rgb8(0xFC, 0xFC, 0xFC)
    }
}

pub struct ChatInput {
    text: String,
}

impl ChatInput {
    pub fn new() -> Self {
        Self {
            text: String::new(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: String) {
        self.text = text;
    }

    pub fn clear(&mut self) {
        self.text.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn view(&self) -> Element<'_, ChatInputMessage> {
        let input_field = text_input("Ask anything...", &self.text)
            .on_input(ChatInputMessage::InputChanged)
            .padding(SPACE_12)
            .size(FONT_SIZE_BODY)
            .width(Length::Fill);

        let send_button = container(
            button(
                container(text("→").size(16))
                    .width(Length::Fixed(SEND_BUTTON_SIZE as f32))
                    .height(Length::Fixed(SEND_BUTTON_SIZE as f32))
                    .style(|_theme| container::Style {
                        background: Some(iced::Background::Color(parse_color(SEND_BUTTON_BG))),
                        border: iced::Border {
                            radius: RADIUS_16.into(),
                            width: 1.0,
                            color: Color::from_rgba8(255, 255, 255, 0.16),
                        },
                        snap: true,
                        ..Default::default()
                    }),
            )
            .on_press(ChatInputMessage::Send)
            .padding(0)
            .style(|_theme, _status| button::Style {
                background: Some(iced::Background::Color(Color::TRANSPARENT)),
                ..Default::default()
            }),
        )
        .width(Length::Fixed(SEND_BUTTON_SIZE as f32))
        .height(Length::Fixed(SEND_BUTTON_SIZE as f32));

        let content = row![input_field, send_button].spacing(SPACE_12 as f32);

        container(content)
            .padding(SPACE_12)
            .width(Length::Fixed(CHAT_INPUT_WIDTH as f32))
            .height(Length::Shrink)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(parse_color(BG_SURFACE))),
                border: iced::Border {
                    radius: RADIUS_12.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                snap: true,
                ..Default::default()
            })
            .into()
    }
}

impl Default for ChatInput {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chat_input_new() {
        let input = ChatInput::new();
        assert!(input.is_empty());
    }

    #[test]
    fn test_chat_input_set_text() {
        let mut input = ChatInput::new();
        input.set_text("Hello".to_string());
        assert_eq!(input.text(), "Hello");
        assert!(!input.is_empty());
    }

    #[test]
    fn test_chat_input_clear() {
        let mut input = ChatInput::new();
        input.set_text("Hello".to_string());
        input.clear();
        assert!(input.is_empty());
    }

    #[test]
    fn test_chat_input_width_is_359px() {
        assert_eq!(CHAT_INPUT_WIDTH, 359, "Chat input must be exactly 359px");
    }

    #[test]
    fn test_send_button_size_is_24px() {
        assert_eq!(SEND_BUTTON_SIZE, 24, "Send button must be 24x24px");
    }

    #[test]
    fn test_chat_input_view() {
        let input = ChatInput::new();
        let _view = input.view();
    }
}
