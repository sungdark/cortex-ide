use iced::widget::{column, container, scrollable, text};
use iced::{Color, Element, Length};

use super::input::{ChatInput, ChatInputMessage};
use super::message::MessageList;
use crate::theme::tokens::{BG_PRIMARY, FONT_SIZE_BODY, SPACE_12, SPACE_16};

fn parse_color(hex: &str) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0x14);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0x14);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0x15);
        Color::from_rgb8(r, g, b)
    } else {
        Color::from_rgb8(0x14, 0x14, 0x15)
    }
}

#[derive(Debug, Clone)]
pub enum ChatPanelMessage {
    InputChanged(String),
    Send,
    ToggleSidebar,
    ToggleTerminal,
    MessageAction(usize),
}

pub struct ChatPanel {
    messages: MessageList,
    input: ChatInput,
    sidebar_visible: bool,
    terminal_visible: bool,
}

impl ChatPanel {
    pub fn new() -> Self {
        Self {
            messages: MessageList::new(),
            input: ChatInput::new(),
            sidebar_visible: true,
            terminal_visible: false,
        }
    }

    pub fn sidebar_visible(&self) -> bool {
        self.sidebar_visible
    }

    pub fn terminal_visible(&self) -> bool {
        self.terminal_visible
    }

    pub fn toggle_sidebar(&mut self) {
        self.sidebar_visible = !self.sidebar_visible;
    }

    pub fn toggle_terminal(&mut self) {
        self.terminal_visible = !self.terminal_visible;
    }

    pub fn update(&mut self, message: ChatPanelMessage) {
        match message {
            ChatPanelMessage::InputChanged(text) => {
                self.input.set_text(text);
            }
            ChatPanelMessage::Send => {
                let text = self.input.text().to_string();
                if !text.is_empty() {
                    self.messages.add_user_message(text);
                    self.input.clear();
                }
            }
            ChatPanelMessage::ToggleSidebar => self.toggle_sidebar(),
            ChatPanelMessage::ToggleTerminal => self.toggle_terminal(),
            ChatPanelMessage::MessageAction(_) => {}
        }
    }

    pub fn view(&self) -> Element<'_, ChatPanelMessage> {
        let messages_view: Element<'_, ChatPanelMessage> = if self.messages.is_empty() {
            text("Start a conversation...").size(FONT_SIZE_BODY).into()
        } else {
            scrollable(
                column(
                    self.messages
                        .bubbles()
                        .into_iter()
                        .map(|b| b.into_view::<ChatPanelMessage>()),
                )
                .spacing(SPACE_12 as f32)
                .padding(SPACE_12),
            )
            .into()
        };

        let input_view = self.input.view().map(|msg| match msg {
            ChatInputMessage::InputChanged(text) => ChatPanelMessage::InputChanged(text),
            ChatInputMessage::Send => ChatPanelMessage::Send,
        });

        let content = column![messages_view, input_view].spacing(SPACE_16 as f32);

        container(content)
            .padding(SPACE_16)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(parse_color(BG_PRIMARY))),
                snap: true,
                ..Default::default()
            })
            .into()
    }
}

impl Default for ChatPanel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chat_panel_new() {
        let panel = ChatPanel::new();
        assert!(panel.messages.is_empty());
        assert!(panel.sidebar_visible());
        assert!(!panel.terminal_visible());
    }

    #[test]
    fn test_chat_panel_toggle_sidebar() {
        let mut panel = ChatPanel::new();
        assert!(panel.sidebar_visible());
        panel.toggle_sidebar();
        assert!(!panel.sidebar_visible());
    }

    #[test]
    fn test_chat_panel_toggle_terminal() {
        let mut panel = ChatPanel::new();
        assert!(!panel.terminal_visible());
        panel.toggle_terminal();
        assert!(panel.terminal_visible());
    }

    #[test]
    fn test_chat_panel_send_message() {
        let mut panel = ChatPanel::new();
        panel.input.set_text("Hello".to_string());
        panel.update(ChatPanelMessage::Send);
        assert_eq!(panel.messages.count(), 1);
        assert!(panel.input.text().is_empty());
    }

    #[test]
    fn test_chat_panel_view() {
        let panel = ChatPanel::new();
        let _view = panel.view();
    }
}
