//! Message rendering for AI chat

use crate::theme::ThemeColors;
use iced::widget::{column, container, text};
use iced::{Element, Length};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChatRole {
    User,
    Assistant,
    System,
    Tool,
}

impl ChatRole {
    pub fn label(&self) -> &'static str {
        match self {
            ChatRole::User => "You",
            ChatRole::Assistant => "Assistant",
            ChatRole::System => "System",
            ChatRole::Tool => "Tool",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            ChatRole::User => "👤",
            ChatRole::Assistant => "🤖",
            ChatRole::System => "⚙️",
            ChatRole::Tool => "🔧",
        }
    }

    pub fn is_user(&self) -> bool {
        matches!(self, ChatRole::User)
    }

    pub fn is_assistant(&self) -> bool {
        matches!(self, ChatRole::Assistant)
    }
}

#[derive(Debug, Clone)]
pub struct MessageSegment {
    pub content: String,
    pub segment_type: MessageSegmentType,
}

impl MessageSegment {
    pub fn text(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            segment_type: MessageSegmentType::Text,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MessageSegmentType {
    Text,
    CodeBlock { language: String },
    InlineCode,
    Link { url: String },
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
    pub segments: Vec<MessageSegment>,
    pub timestamp: u64,
    pub is_streaming: bool,
    pub tokens_used: Option<u32>,
}

impl ChatMessage {
    pub fn new(role: ChatRole, content: impl Into<String>) -> Self {
        let content_str = content.into();
        Self {
            role,
            content: content_str.clone(),
            segments: vec![MessageSegment::text(content_str)],
            timestamp: 0,
            is_streaming: false,
            tokens_used: None,
        }
    }

    pub fn with_timestamp(mut self, ts: u64) -> Self {
        self.timestamp = ts;
        self
    }

    pub fn streaming(mut self) -> Self {
        self.is_streaming = true;
        self
    }

    pub fn with_tokens(mut self, tokens: u32) -> Self {
        self.tokens_used = Some(tokens);
        self
    }

    pub fn append_content(&mut self, content: &str) {
        self.content.push_str(content);
        self.segments = vec![MessageSegment::text(self.content.clone())];
    }

    pub fn finish_streaming(&mut self) {
        self.is_streaming = false;
    }

    pub fn word_count(&self) -> usize {
        self.content.split_whitespace().count()
    }

    pub fn char_count(&self) -> usize {
        self.content.len()
    }

    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }

    pub fn truncate(&self, max_len: usize) -> String {
        if self.content.len() > max_len {
            format!("{}...", &self.content[..max_len])
        } else {
            self.content.clone()
        }
    }

    pub fn view(&self, colors: &ThemeColors) -> Element<'_, ()> {
        let role_color = match self.role {
            ChatRole::User => colors.accent,
            ChatRole::Assistant => colors.info,
            ChatRole::System => colors.warning,
            ChatRole::Tool => colors.text_muted,
        };

        let is_user = self.role.is_user();
        let user_bg = colors.elevated;
        let other_bg = colors.surface;

        container(
            column![
                text(format!("{}: {}", self.role.icon(), self.role.label()))
                    .size(11)
                    .color(role_color),
                text(&self.content).size(12),
            ]
            .spacing(4),
        )
        .padding(12)
        .width(Length::Fill)
        .style(move |_theme| container::Style {
            background: Some(iced::Background::Color(if is_user {
                user_bg
            } else {
                other_bg
            })),
            ..Default::default()
        })
        .into()
    }
}

#[derive(Debug, Clone, Default)]
pub struct MessageList {
    pub messages: Vec<ChatMessage>,
}

impl MessageList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, message: ChatMessage) {
        self.messages.push(message);
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }

    pub fn last(&self) -> Option<&ChatMessage> {
        self.messages.last()
    }

    pub fn count(&self) -> usize {
        self.messages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    pub fn user_messages(&self) -> Vec<&ChatMessage> {
        self.messages.iter().filter(|m| m.role.is_user()).collect()
    }

    pub fn assistant_messages(&self) -> Vec<&ChatMessage> {
        self.messages
            .iter()
            .filter(|m| m.role.is_assistant())
            .collect()
    }

    pub fn total_tokens(&self) -> u32 {
        self.messages.iter().filter_map(|m| m.tokens_used).sum()
    }

    pub fn total_words(&self) -> usize {
        self.messages.iter().map(|m| m.word_count()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chat_role_labels() {
        assert_eq!(ChatRole::User.label(), "You");
        assert_eq!(ChatRole::Assistant.label(), "Assistant");
    }

    #[test]
    fn test_chat_role_icons() {
        assert_eq!(ChatRole::User.icon(), "👤");
        assert_eq!(ChatRole::Assistant.icon(), "🤖");
    }

    #[test]
    fn test_chat_role_checks() {
        assert!(ChatRole::User.is_user());
        assert!(!ChatRole::Assistant.is_user());
        assert!(ChatRole::Assistant.is_assistant());
    }

    #[test]
    fn test_message_segment_text() {
        let seg = MessageSegment::text("Hello");
        assert_eq!(seg.content, "Hello");
        assert_eq!(seg.segment_type, MessageSegmentType::Text);
    }

    #[test]
    fn test_chat_message_new() {
        let msg = ChatMessage::new(ChatRole::User, "Hello");
        assert_eq!(msg.role, ChatRole::User);
        assert_eq!(msg.content, "Hello");
        assert!(!msg.is_streaming);
    }

    #[test]
    fn test_chat_message_with_timestamp() {
        let msg = ChatMessage::new(ChatRole::User, "Test").with_timestamp(12345);
        assert_eq!(msg.timestamp, 12345);
    }

    #[test]
    fn test_chat_message_streaming() {
        let msg = ChatMessage::new(ChatRole::Assistant, "").streaming();
        assert!(msg.is_streaming);
    }

    #[test]
    fn test_chat_message_with_tokens() {
        let msg = ChatMessage::new(ChatRole::Assistant, "Test").with_tokens(100);
        assert_eq!(msg.tokens_used, Some(100));
    }

    #[test]
    fn test_chat_message_append_content() {
        let mut msg = ChatMessage::new(ChatRole::Assistant, "Hello");
        msg.append_content(" World");
        assert_eq!(msg.content, "Hello World");
    }

    #[test]
    fn test_chat_message_finish_streaming() {
        let mut msg = ChatMessage::new(ChatRole::Assistant, "Test").streaming();
        msg.finish_streaming();
        assert!(!msg.is_streaming);
    }

    #[test]
    fn test_chat_message_word_count() {
        let msg = ChatMessage::new(ChatRole::User, "Hello World Test");
        assert_eq!(msg.word_count(), 3);
    }

    #[test]
    fn test_chat_message_char_count() {
        let msg = ChatMessage::new(ChatRole::User, "Hello");
        assert_eq!(msg.char_count(), 5);
    }

    #[test]
    fn test_chat_message_truncate() {
        let msg = ChatMessage::new(ChatRole::User, "Hello World");
        assert_eq!(msg.truncate(5), "Hello...");
        assert_eq!(msg.truncate(20), "Hello World");
    }

    #[test]
    fn test_message_list_new() {
        let list = MessageList::new();
        assert!(list.is_empty());
    }

    #[test]
    fn test_message_list_add() {
        let mut list = MessageList::new();
        list.add(ChatMessage::new(ChatRole::User, "Test"));
        assert_eq!(list.count(), 1);
    }

    #[test]
    fn test_message_list_clear() {
        let mut list = MessageList::new();
        list.add(ChatMessage::new(ChatRole::User, "Test"));
        list.clear();
        assert!(list.is_empty());
    }

    #[test]
    fn test_message_list_last() {
        let mut list = MessageList::new();
        list.add(ChatMessage::new(ChatRole::User, "First"));
        list.add(ChatMessage::new(ChatRole::Assistant, "Second"));
        let last = list.last().unwrap();
        assert_eq!(last.content, "Second");
    }

    #[test]
    fn test_message_list_user_messages() {
        let mut list = MessageList::new();
        list.add(ChatMessage::new(ChatRole::User, "Q1"));
        list.add(ChatMessage::new(ChatRole::Assistant, "A1"));
        list.add(ChatMessage::new(ChatRole::User, "Q2"));
        assert_eq!(list.user_messages().len(), 2);
    }

    #[test]
    fn test_message_list_total_tokens() {
        let mut list = MessageList::new();
        list.add(ChatMessage::new(ChatRole::User, "Test").with_tokens(10));
        list.add(ChatMessage::new(ChatRole::Assistant, "Test").with_tokens(20));
        assert_eq!(list.total_tokens(), 30);
    }

    #[test]
    fn test_message_list_total_words() {
        let mut list = MessageList::new();
        list.add(ChatMessage::new(ChatRole::User, "Hello World"));
        list.add(ChatMessage::new(ChatRole::Assistant, "Hi"));
        assert_eq!(list.total_words(), 3);
    }

    #[test]
    fn test_chat_message_view() {
        let colors = ThemeColors::dark();
        let msg = ChatMessage::new(ChatRole::User, "Hello");
        let _view = msg.view(&colors);
    }

    #[test]
    fn test_chat_message_is_empty() {
        let msg = ChatMessage::new(ChatRole::User, "");
        assert!(msg.is_empty());
        let msg = ChatMessage::new(ChatRole::User, "content");
        assert!(!msg.is_empty());
    }
}
