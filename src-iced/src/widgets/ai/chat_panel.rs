//! AI Chat interface widget

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Element, Length};

use super::message::{ChatMessage, ChatRole};

#[derive(Debug, Clone)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub messages: Vec<ChatMessage>,
}

impl Conversation {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: "New Chat".to_string(),
            messages: Vec::new(),
        }
    }

    pub fn add_message(&mut self, message: ChatMessage) {
        self.messages.push(message);
    }

    pub fn message_count(&self) -> usize {
        self.messages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }
}

#[derive(Debug, Clone, Default)]
pub struct ChatPanelState {
    pub conversations: Vec<Conversation>,
    pub active_conversation: Option<String>,
    pub input_text: String,
    pub is_streaming: bool,
    pub current_model: String,
}

impl ChatPanelState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_conversation(&mut self) -> String {
        let id = format!("conv_{}", self.conversations.len());
        self.conversations.push(Conversation::new(&id));
        self.active_conversation = Some(id.clone());
        id
    }

    pub fn send_message(&mut self, content: String) {
        if content.is_empty() {
            return;
        }
        if self.active_conversation.is_none() {
            self.create_conversation();
        }
        if let Some(conv) = self
            .conversations
            .iter_mut()
            .find(|c| Some(&c.id) == self.active_conversation.as_ref())
        {
            conv.add_message(ChatMessage::new(ChatRole::User, content));
        }
    }

    pub fn set_input(&mut self, text: String) {
        self.input_text = text;
    }

    pub fn conversation_count(&self) -> usize {
        self.conversations.len()
    }
}

#[derive(Debug, Clone)]
pub enum ChatPanelMessage {
    Send,
    InputChanged(String),
    NewConversation,
}

pub struct ChatPanel {
    state: ChatPanelState,
    theme: CortexTheme,
}

impl ChatPanel {
    pub fn new(state: ChatPanelState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn state(&self) -> &ChatPanelState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut ChatPanelState {
        &mut self.state
    }

    pub fn update(&mut self, message: ChatPanelMessage) -> Option<String> {
        match message {
            ChatPanelMessage::Send => {
                let content = self.state.input_text.clone();
                if !content.is_empty() {
                    self.state.send_message(content.clone());
                    self.state.input_text.clear();
                    return Some(content);
                }
                None
            }
            ChatPanelMessage::InputChanged(text) => {
                self.state.set_input(text);
                None
            }
            ChatPanelMessage::NewConversation => Some(self.state.create_conversation()),
        }
    }

    pub fn view(&self) -> Element<'_, ChatPanelMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        let input_area = row![
            text_input("Type a message...", &self.state.input_text)
                .on_input(ChatPanelMessage::InputChanged)
                .padding(8)
                .width(Length::Fill),
            button("Send").on_press(ChatPanelMessage::Send).padding(8),
        ]
        .spacing(8);

        let content = column![text("Chat").size(14), input_area,].spacing(8);

        container(content)
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for ChatPanel {
    fn default() -> Self {
        Self::new(ChatPanelState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chat_panel_state_new() {
        let state = ChatPanelState::new();
        assert!(state.conversations.is_empty());
    }

    #[test]
    fn test_chat_panel_create_conversation() {
        let mut state = ChatPanelState::new();
        let id = state.create_conversation();
        assert_eq!(state.conversation_count(), 1);
        assert_eq!(state.active_conversation, Some(id));
    }

    #[test]
    fn test_chat_panel_send_message() {
        let mut state = ChatPanelState::new();
        state.send_message("Hello".to_string());
        assert!(state.active_conversation.is_some());
    }

    #[test]
    fn test_chat_role_is_user() {
        assert!(ChatRole::User.is_user());
        assert!(!ChatRole::Assistant.is_user());
    }

    #[test]
    fn test_conversation_new() {
        let conv = Conversation::new("test");
        assert_eq!(conv.id, "test");
        assert!(conv.is_empty());
    }

    #[test]
    fn test_conversation_add_message() {
        let mut conv = Conversation::new("test");
        conv.add_message(ChatMessage::new(ChatRole::User, "Hello"));
        assert_eq!(conv.message_count(), 1);
    }

    #[test]
    fn test_chat_panel_update_send() {
        let mut panel = ChatPanel::default();
        panel.state_mut().input_text = "Hello".to_string();
        let result = panel.update(ChatPanelMessage::Send);
        assert!(result.is_some());
    }

    #[test]
    fn test_chat_panel_update_new_conversation() {
        let mut panel = ChatPanel::default();
        let result = panel.update(ChatPanelMessage::NewConversation);
        assert!(result.is_some());
        assert_eq!(panel.state.conversation_count(), 1);
    }

    #[test]
    fn test_chat_panel_view() {
        let panel = ChatPanel::default();
        let _view = panel.view();
    }
}
