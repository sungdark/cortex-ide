use iced::widget::{column, container, text};
use iced::{Color, Element, Length};

use crate::theme::tokens::{
    CHAT_BUBBLE_BG, FONT_SIZE_BODY, FONT_SIZE_CAPTION, RADIUS_16, SPACE_4, SPACE_12, TEXT_SECONDARY,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChatRole {
    User,
    Assistant,
    System,
}

impl ChatRole {
    pub fn label(&self) -> &'static str {
        match self {
            ChatRole::User => "You",
            ChatRole::Assistant => "Assistant",
            ChatRole::System => "System",
        }
    }

    pub fn is_user(&self) -> bool {
        matches!(self, ChatRole::User)
    }
}

fn parse_color(hex: &str) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0x00);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0x00);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0x00);
        Color::from_rgb8(r, g, b)
    } else {
        Color::BLACK
    }
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    role: ChatRole,
    content: String,
    timestamp: u64,
}

impl ChatMessage {
    pub fn new(role: ChatRole, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            timestamp: 0,
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self::new(ChatRole::User, content)
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self::new(ChatRole::Assistant, content)
    }

    pub fn role(&self) -> ChatRole {
        self.role
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn word_count(&self) -> usize {
        self.content.split_whitespace().count()
    }
}

#[derive(Debug, Clone)]
pub struct MessageBubble {
    message: ChatMessage,
}

impl MessageBubble {
    pub fn new(message: ChatMessage) -> Self {
        Self { message }
    }

    pub fn view<Message: 'static>(&self) -> Element<'_, Message> {
        let role_text_color = parse_color(TEXT_SECONDARY);
        let bg_color = parse_color(CHAT_BUBBLE_BG);

        let role = self.message.role.label().to_string();
        let content = self.message.content.clone();

        let inner = column![
            text(role).size(FONT_SIZE_CAPTION).color(role_text_color),
            text(content).size(FONT_SIZE_BODY),
        ]
        .spacing(SPACE_4 as f32);

        container(inner)
            .padding(SPACE_12)
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(iced::Background::Color(bg_color)),
                border: iced::Border {
                    radius: RADIUS_16.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                snap: true,
                ..Default::default()
            })
            .into()
    }

    pub fn into_view<Message: 'static>(self) -> Element<'static, Message> {
        let role_text_color = parse_color(TEXT_SECONDARY);
        let bg_color = parse_color(CHAT_BUBBLE_BG);

        let role = self.message.role.label().to_string();
        let content = self.message.content;

        let inner = column![
            text(role).size(FONT_SIZE_CAPTION).color(role_text_color),
            text(content).size(FONT_SIZE_BODY),
        ]
        .spacing(SPACE_4 as f32);

        container(inner)
            .padding(SPACE_12)
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(iced::Background::Color(bg_color)),
                border: iced::Border {
                    radius: RADIUS_16.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                snap: true,
                ..Default::default()
            })
            .into()
    }
}

#[derive(Debug, Clone, Default)]
pub struct MessageList {
    messages: Vec<ChatMessage>,
}

impl MessageList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, message: ChatMessage) {
        self.messages.push(message);
    }

    pub fn add_user_message(&mut self, content: String) {
        self.messages.push(ChatMessage::user(content));
    }

    pub fn add_assistant_message(&mut self, content: String) {
        self.messages.push(ChatMessage::assistant(content));
    }

    pub fn bubbles(&self) -> Vec<MessageBubble> {
        self.messages
            .iter()
            .map(|m| MessageBubble::new(m.clone()))
            .collect()
    }

    pub fn count(&self) -> usize {
        self.messages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    pub fn last(&self) -> Option<&ChatMessage> {
        self.messages.last()
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chat_role_labels() {
        assert_eq!(ChatRole::User.label(), "You");
        assert_eq!(ChatRole::Assistant.label(), "Assistant");
        assert_eq!(ChatRole::System.label(), "System");
    }

    #[test]
    fn test_chat_role_is_user() {
        assert!(ChatRole::User.is_user());
        assert!(!ChatRole::Assistant.is_user());
        assert!(!ChatRole::System.is_user());
    }

    #[test]
    fn test_chat_message_new() {
        let msg = ChatMessage::new(ChatRole::User, "Hello");
        assert_eq!(msg.role(), ChatRole::User);
        assert_eq!(msg.content(), "Hello");
    }

    #[test]
    fn test_chat_message_user() {
        let msg = ChatMessage::user("Test");
        assert!(msg.role.is_user());
    }

    #[test]
    fn test_chat_message_assistant() {
        let msg = ChatMessage::assistant("Response");
        assert!(!msg.role.is_user());
    }

    #[test]
    fn test_chat_message_word_count() {
        let msg = ChatMessage::user("Hello World Test");
        assert_eq!(msg.word_count(), 3);
    }

    #[test]
    fn test_message_bubble_new() {
        let msg = ChatMessage::user("Test");
        let bubble = MessageBubble::new(msg);
        let _view = bubble.view::<()>();
    }

    #[test]
    fn test_message_list_new() {
        let list = MessageList::new();
        assert!(list.is_empty());
    }

    #[test]
    fn test_message_list_add() {
        let mut list = MessageList::new();
        list.add(ChatMessage::user("Hello"));
        assert_eq!(list.count(), 1);
        assert!(!list.is_empty());
    }

    #[test]
    fn test_message_list_add_user_message() {
        let mut list = MessageList::new();
        list.add_user_message("Hello".to_string());
        assert_eq!(list.count(), 1);
    }

    #[test]
    fn test_message_list_add_assistant_message() {
        let mut list = MessageList::new();
        list.add_assistant_message("Response".to_string());
        assert_eq!(list.count(), 1);
    }

    #[test]
    fn test_message_list_last() {
        let mut list = MessageList::new();
        list.add(ChatMessage::user("First"));
        list.add(ChatMessage::assistant("Second"));
        let last = list.last().unwrap();
        assert_eq!(last.content(), "Second");
    }

    #[test]
    fn test_message_list_clear() {
        let mut list = MessageList::new();
        list.add(ChatMessage::user("Test"));
        list.clear();
        assert!(list.is_empty());
    }

    #[test]
    fn test_message_list_bubbles() {
        let mut list = MessageList::new();
        list.add(ChatMessage::user("Test"));
        let bubbles = list.bubbles();
        assert_eq!(bubbles.len(), 1);
    }

    #[test]
    fn test_chat_bubble_bg_color() {
        assert_eq!(
            CHAT_BUBBLE_BG, "#2E2F31",
            "Chat bubble background must be #2E2F31"
        );
    }
}
