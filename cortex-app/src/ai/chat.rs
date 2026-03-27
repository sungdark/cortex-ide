//! AI Chat module
//!
//! Provides chat message, thread, and state management for AI conversations.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static THREAD_COUNTER: AtomicU64 = AtomicU64::new(0);
static MESSAGE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Role of a chat message
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

impl Default for MessageRole {
    fn default() -> Self {
        Self::User
    }
}

/// A single chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub role: MessageRole,
    pub content: String,
    pub timestamp: u64,
    pub tokens_used: Option<u32>,
    pub model_id: Option<String>,
    pub metadata: HashMap<String, String>,
}

impl Default for ChatMessage {
    fn default() -> Self {
        Self::new(MessageRole::User, String::new())
    }
}

impl ChatMessage {
    pub fn new(role: MessageRole, content: impl Into<String>) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Self {
            id: Self::generate_id(),
            role,
            content: content.into(),
            timestamp,
            tokens_used: None,
            model_id: None,
            metadata: HashMap::new(),
        }
    }

    fn generate_id() -> String {
        let counter = MESSAGE_COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("msg_{}", counter)
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self::new(MessageRole::User, content)
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self::new(MessageRole::Assistant, content)
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self::new(MessageRole::System, content)
    }

    pub fn with_tokens(mut self, tokens: u32) -> Self {
        self.tokens_used = Some(tokens);
        self
    }

    pub fn with_model(mut self, model_id: impl Into<String>) -> Self {
        self.model_id = Some(model_id.into());
        self
    }

    pub fn add_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    pub fn is_user(&self) -> bool {
        self.role == MessageRole::User
    }

    pub fn is_assistant(&self) -> bool {
        self.role == MessageRole::Assistant
    }
}

/// A chat thread containing multiple messages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatThread {
    pub id: String,
    pub messages: Vec<ChatMessage>,
    pub title: String,
    pub created_at: u64,
    pub updated_at: u64,
    pub model_id: Option<String>,
    pub is_archived: bool,
    pub metadata: HashMap<String, String>,
}

impl Default for ChatThread {
    fn default() -> Self {
        Self::new()
    }
}

impl ChatThread {
    pub fn new() -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Self {
            id: Self::generate_id(),
            messages: Vec::new(),
            title: String::new(),
            created_at: timestamp,
            updated_at: timestamp,
            model_id: None,
            is_archived: false,
            metadata: HashMap::new(),
        }
    }

    fn generate_id() -> String {
        let counter = THREAD_COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("thread_{}", counter)
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn with_model(mut self, model_id: impl Into<String>) -> Self {
        self.model_id = Some(model_id.into());
        self
    }

    pub fn maybe_with_model(mut self, model_id: Option<String>) -> Self {
        self.model_id = model_id;
        self
    }

    pub fn add_message(&mut self, message: ChatMessage) -> &ChatMessage {
        self.touch();
        if self.title.is_empty() && message.is_user() {
            let title = message.content.chars().take(50).collect::<String>();
            self.title = if message.content.len() > 50 {
                format!("{}...", title)
            } else {
                title
            };
        }
        self.messages.push(message);
        self.messages.last().unwrap()
    }

    pub fn add_user_message(&mut self, content: impl Into<String>) -> &ChatMessage {
        self.add_message(ChatMessage::user(content))
    }

    pub fn add_assistant_message(&mut self, content: impl Into<String>) -> &ChatMessage {
        self.add_message(ChatMessage::assistant(content))
    }

    pub fn remove_message(&mut self, message_id: &str) -> Option<ChatMessage> {
        if let Some(pos) = self.messages.iter().position(|m| m.id == message_id) {
            self.touch();
            Some(self.messages.remove(pos))
        } else {
            None
        }
    }

    pub fn clear_messages(&mut self) {
        self.messages.clear();
        self.touch();
    }

    pub fn archive(&mut self) {
        self.is_archived = true;
        self.touch();
    }

    pub fn unarchive(&mut self) {
        self.is_archived = false;
        self.touch();
    }

    fn touch(&mut self) {
        self.updated_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
    }

    pub fn message_count(&self) -> usize {
        self.messages.len()
    }

    pub fn total_tokens(&self) -> u32 {
        self.messages.iter().filter_map(|m| m.tokens_used).sum()
    }

    pub fn last_message(&self) -> Option<&ChatMessage> {
        self.messages.last()
    }

    pub fn get_message(&self, id: &str) -> Option<&ChatMessage> {
        self.messages.iter().find(|m| m.id == id)
    }

    pub fn get_message_mut(&mut self, id: &str) -> Option<&mut ChatMessage> {
        self.messages.iter_mut().find(|m| m.id == id)
    }
}

/// Global chat state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatState {
    pub threads: HashMap<String, ChatThread>,
    pub active_thread_id: Option<String>,
    pub default_model_id: Option<String>,
}

impl Default for ChatState {
    fn default() -> Self {
        Self::new()
    }
}

impl ChatState {
    pub fn new() -> Self {
        Self {
            threads: HashMap::new(),
            active_thread_id: None,
            default_model_id: None,
        }
    }

    pub fn create_thread(&mut self) -> &ChatThread {
        let thread = ChatThread::new().maybe_with_model(self.default_model_id.clone());
        let id = thread.id.clone();
        self.threads.insert(id.clone(), thread);
        self.active_thread_id = Some(id.clone());
        self.threads.get(&id).unwrap()
    }

    pub fn create_thread_with_title(&mut self, title: impl Into<String>) -> &ChatThread {
        let thread = ChatThread::new()
            .with_title(title)
            .maybe_with_model(self.default_model_id.clone());
        let id = thread.id.clone();
        self.threads.insert(id.clone(), thread);
        self.active_thread_id = Some(id.clone());
        self.threads.get(&id).unwrap()
    }

    pub fn get_thread(&self, id: &str) -> Option<&ChatThread> {
        self.threads.get(id)
    }

    pub fn get_thread_mut(&mut self, id: &str) -> Option<&mut ChatThread> {
        self.threads.get_mut(id)
    }

    pub fn get_active_thread(&self) -> Option<&ChatThread> {
        self.active_thread_id
            .as_ref()
            .and_then(|id| self.threads.get(id))
    }

    pub fn get_active_thread_mut(&mut self) -> Option<&mut ChatThread> {
        self.active_thread_id
            .as_ref()
            .and_then(|id| self.threads.get_mut(id))
    }

    pub fn set_active_thread(&mut self, id: impl Into<String>) -> bool {
        let id = id.into();
        if self.threads.contains_key(&id) {
            self.active_thread_id = Some(id);
            true
        } else {
            false
        }
    }

    pub fn delete_thread(&mut self, id: &str) -> Option<ChatThread> {
        let thread = self.threads.remove(id);
        if self.active_thread_id.as_deref() == Some(id) {
            self.active_thread_id = self.threads.keys().next().cloned();
        }
        thread
    }

    pub fn send_message(&mut self, content: impl Into<String>) -> Option<&ChatMessage> {
        if let Some(thread) = self.get_active_thread_mut() {
            Some(thread.add_user_message(content))
        } else {
            None
        }
    }

    pub fn add_assistant_response(&mut self, content: impl Into<String>) -> Option<&ChatMessage> {
        if let Some(thread) = self.get_active_thread_mut() {
            Some(thread.add_assistant_message(content))
        } else {
            None
        }
    }

    pub fn set_default_model(&mut self, model_id: impl Into<String>) {
        self.default_model_id = Some(model_id.into());
    }

    pub fn all_threads(&self) -> Vec<&ChatThread> {
        self.threads.values().collect()
    }

    pub fn active_threads(&self) -> Vec<&ChatThread> {
        self.threads.values().filter(|t| !t.is_archived).collect()
    }

    pub fn archived_threads(&self) -> Vec<&ChatThread> {
        self.threads.values().filter(|t| t.is_archived).collect()
    }

    pub fn thread_count(&self) -> usize {
        self.threads.len()
    }

    pub fn search_threads(&self, query: &str) -> Vec<&ChatThread> {
        let query_lower = query.to_lowercase();
        self.threads
            .values()
            .filter(|t| {
                t.title.to_lowercase().contains(&query_lower)
                    || t.messages
                        .iter()
                        .any(|m| m.content.to_lowercase().contains(&query_lower))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_creation() {
        let msg = ChatMessage::user("Hello, world!");
        assert_eq!(msg.role, MessageRole::User);
        assert_eq!(msg.content, "Hello, world!");
        assert!(msg.is_user());
        assert!(!msg.is_assistant());
    }

    #[test]
    fn test_message_roles() {
        let user = ChatMessage::user("User message");
        let assistant = ChatMessage::assistant("Assistant response");
        let system = ChatMessage::system("System prompt");

        assert!(user.is_user());
        assert!(assistant.is_assistant());
        assert_eq!(system.role, MessageRole::System);
    }

    #[test]
    fn test_message_with_metadata() {
        let msg = ChatMessage::user("Test")
            .with_tokens(100)
            .with_model("gpt-4")
            .add_metadata("source", "file");

        assert_eq!(msg.tokens_used, Some(100));
        assert_eq!(msg.model_id, Some("gpt-4".to_string()));
        assert_eq!(msg.metadata.get("source"), Some(&"file".to_string()));
    }

    #[test]
    fn test_thread_creation() {
        let thread = ChatThread::new();
        assert!(thread.messages.is_empty());
        assert!(thread.title.is_empty());
        assert!(!thread.is_archived);
    }

    #[test]
    fn test_thread_with_title() {
        let thread = ChatThread::new().with_title("My Conversation");
        assert_eq!(thread.title, "My Conversation");
    }

    #[test]
    fn test_thread_add_message() {
        let mut thread = ChatThread::new();
        thread.add_user_message("Hello");

        assert_eq!(thread.message_count(), 1);
        assert!(!thread.title.is_empty());
    }

    #[test]
    fn test_thread_title_from_first_message() {
        let mut thread = ChatThread::new();
        thread
            .add_user_message("This is a very long message that should be truncated for the title");

        assert!(thread.title.len() <= 53);
        assert!(thread.title.ends_with("..."));
    }

    #[test]
    fn test_thread_token_count() {
        let mut thread = ChatThread::new();
        thread.add_message(ChatMessage::user("Hello").with_tokens(10));
        thread.add_message(ChatMessage::assistant("Hi").with_tokens(20));

        assert_eq!(thread.total_tokens(), 30);
    }

    #[test]
    fn test_thread_archive() {
        let mut thread = ChatThread::new();
        thread.archive();
        assert!(thread.is_archived);

        thread.unarchive();
        assert!(!thread.is_archived);
    }

    #[test]
    fn test_chat_state_create_thread() {
        let mut state = ChatState::new();
        state.create_thread();

        let active_id = state.active_thread_id.clone();
        assert!(active_id.is_some());
        assert!(state.threads.contains_key(active_id.as_ref().unwrap()));
    }

    #[test]
    fn test_chat_state_send_message() {
        let mut state = ChatState::new();
        state.create_thread();

        let msg = state.send_message("Hello");
        assert!(msg.is_some());
        assert_eq!(msg.unwrap().content, "Hello");
    }

    #[test]
    fn test_chat_state_delete_thread() {
        let mut state = ChatState::new();
        state.create_thread();
        let thread_id = state.active_thread_id.clone();

        let deleted = state.delete_thread(thread_id.as_ref().unwrap());
        assert!(deleted.is_some());
        assert_eq!(state.thread_count(), 0);
    }

    #[test]
    fn test_chat_state_set_active() {
        let mut state = ChatState::new();
        state.create_thread();
        let first_id = state.active_thread_id.clone();
        state.create_thread();

        assert!(state.set_active_thread(first_id.unwrap()));
    }

    #[test]
    fn test_chat_state_archived_threads() {
        let mut state = ChatState::new();
        state.create_thread();
        state.create_thread_with_title("Archived");

        let last_id = state.threads.keys().last().unwrap().clone();
        if let Some(thread) = state.get_thread_mut(&last_id) {
            thread.archive();
        }

        assert_eq!(state.archived_threads().len(), 1);
        assert_eq!(state.active_threads().len(), 1);
    }

    #[test]
    fn test_chat_state_search() {
        let mut state = ChatState::new();
        state.create_thread_with_title("Python Help");
        state
            .get_active_thread_mut()
            .unwrap()
            .add_user_message("How do I use Python?");

        state.create_thread_with_title("JavaScript Tips");
        state
            .get_active_thread_mut()
            .unwrap()
            .add_user_message("JavaScript is great");

        let results = state.search_threads("python");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Python Help");
    }
}
