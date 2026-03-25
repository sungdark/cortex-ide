//! AI Streaming module
//!
//! Provides streaming response handling for AI chat.

use serde::{Deserialize, Serialize};

/// Status of a stream
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StreamStatus {
    Idle,
    Streaming,
    Done,
    Error,
    Cancelled,
}

impl Default for StreamStatus {
    fn default() -> Self {
        Self::Idle
    }
}

/// A single streaming delta
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamDelta {
    pub delta_text: String,
    pub is_done: bool,
    pub is_error: bool,
    pub error_message: Option<String>,
}

impl Default for StreamDelta {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamDelta {
    pub fn new() -> Self {
        Self {
            delta_text: String::new(),
            is_done: false,
            is_error: false,
            error_message: None,
        }
    }

    pub fn text(content: impl Into<String>) -> Self {
        Self {
            delta_text: content.into(),
            is_done: false,
            is_error: false,
            error_message: None,
        }
    }

    pub fn done() -> Self {
        Self {
            delta_text: String::new(),
            is_done: true,
            is_error: false,
            error_message: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            delta_text: String::new(),
            is_done: true,
            is_error: true,
            error_message: Some(message.into()),
        }
    }

    pub fn has_content(&self) -> bool {
        !self.delta_text.is_empty()
    }
}

use std::sync::atomic::{AtomicU64, Ordering};

static STREAM_COUNTER: AtomicU64 = AtomicU64::new(0);

/// State for a streaming response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamState {
    pub stream_id: String,
    pub buffer: String,
    pub status: StreamStatus,
    pub error: Option<String>,
    pub total_tokens: u32,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub model_id: Option<String>,
    pub thread_id: Option<String>,
    pub message_id: Option<String>,
}

impl StreamState {
    pub fn new() -> Self {
        Self {
            stream_id: Self::generate_id(),
            buffer: String::new(),
            status: StreamStatus::Idle,
            error: None,
            total_tokens: 0,
            prompt_tokens: 0,
            completion_tokens: 0,
            model_id: None,
            thread_id: None,
            message_id: None,
        }
    }

    fn generate_id() -> String {
        let counter = STREAM_COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("stream_{}", counter)
    }

    pub fn with_model(mut self, model_id: impl Into<String>) -> Self {
        self.model_id = Some(model_id.into());
        self
    }

    pub fn with_thread(mut self, thread_id: impl Into<String>) -> Self {
        self.thread_id = Some(thread_id.into());
        self
    }

    pub fn with_message(mut self, message_id: impl Into<String>) -> Self {
        self.message_id = Some(message_id.into());
        self
    }

    pub fn start(&mut self) {
        self.status = StreamStatus::Streaming;
        self.buffer.clear();
        self.error = None;
    }

    pub fn append(&mut self, delta: &StreamDelta) {
        if self.status != StreamStatus::Streaming {
            self.start();
        }
        
        if delta.is_error {
            self.status = StreamStatus::Error;
            self.error = delta.error_message.clone();
        } else if delta.is_done {
            self.status = StreamStatus::Done;
        } else {
            self.buffer.push_str(&delta.delta_text);
        }
    }

    pub fn append_text(&mut self, text: impl Into<String>) {
        if self.status != StreamStatus::Streaming {
            self.start();
        }
        self.buffer.push_str(&text.into());
    }

    pub fn complete(&mut self) {
        self.status = StreamStatus::Done;
    }

    pub fn cancel(&mut self) {
        self.status = StreamStatus::Cancelled;
    }

    pub fn set_error(&mut self, error: impl Into<String>) {
        self.status = StreamStatus::Error;
        self.error = Some(error.into());
    }

    pub fn set_tokens(&mut self, prompt: u32, completion: u32) {
        self.prompt_tokens = prompt;
        self.completion_tokens = completion;
        self.total_tokens = prompt + completion;
    }

    pub fn is_streaming(&self) -> bool {
        self.status == StreamStatus::Streaming
    }

    pub fn is_done(&self) -> bool {
        matches!(self.status, StreamStatus::Done | StreamStatus::Cancelled)
    }

    pub fn is_error(&self) -> bool {
        self.status == StreamStatus::Error
    }

    pub fn is_cancelled(&self) -> bool {
        self.status == StreamStatus::Cancelled
    }

    pub fn is_idle(&self) -> bool {
        self.status == StreamStatus::Idle
    }

    pub fn is_active(&self) -> bool {
        matches!(self.status, StreamStatus::Streaming | StreamStatus::Idle)
    }

    pub fn reset(&mut self) {
        self.stream_id = Self::generate_id();
        self.buffer.clear();
        self.status = StreamStatus::Idle;
        self.error = None;
        self.total_tokens = 0;
        self.prompt_tokens = 0;
        self.completion_tokens = 0;
    }

    pub fn get_content(&self) -> &str {
        &self.buffer
    }

    pub fn take_content(&mut self) -> String {
        std::mem::take(&mut self.buffer)
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }
}

impl Default for StreamState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stream_delta_text() {
        let delta = StreamDelta::text("Hello");
        assert_eq!(delta.delta_text, "Hello");
        assert!(!delta.is_done);
        assert!(!delta.is_error);
        assert!(delta.has_content());
    }

    #[test]
    fn test_stream_delta_done() {
        let delta = StreamDelta::done();
        assert!(delta.delta_text.is_empty());
        assert!(delta.is_done);
        assert!(!delta.is_error);
        assert!(!delta.has_content());
    }

    #[test]
    fn test_stream_delta_error() {
        let delta = StreamDelta::error("Connection failed");
        assert!(delta.is_done);
        assert!(delta.is_error);
        assert_eq!(delta.error_message, Some("Connection failed".to_string()));
    }

    #[test]
    fn test_stream_state_creation() {
        let state = StreamState::new();
        assert!(state.is_idle());
        assert!(state.buffer.is_empty());
        assert!(state.model_id.is_none());
    }

    #[test]
    fn test_stream_state_with_model() {
        let state = StreamState::new().with_model("gpt-4");
        assert_eq!(state.model_id, Some("gpt-4".to_string()));
    }

    #[test]
    fn test_stream_state_start() {
        let mut state = StreamState::new();
        state.start();

        assert!(state.is_streaming());
        assert!(state.buffer.is_empty());
    }

    #[test]
    fn test_stream_state_append() {
        let mut state = StreamState::new();
        state.append(&StreamDelta::text("Hello"));
        state.append(&StreamDelta::text(" World"));

        assert!(state.is_streaming());
        assert_eq!(state.buffer, "Hello World");
    }

    #[test]
    fn test_stream_state_append_done() {
        let mut state = StreamState::new();
        state.append(&StreamDelta::text("Hello"));
        state.append(&StreamDelta::done());

        assert!(state.is_done());
        assert_eq!(state.buffer, "Hello");
    }

    #[test]
    fn test_stream_state_append_error() {
        let mut state = StreamState::new();
        state.append(&StreamDelta::text("Hello"));
        state.append(&StreamDelta::error("Rate limited"));

        assert!(state.is_error());
        assert_eq!(state.error, Some("Rate limited".to_string()));
    }

    #[test]
    fn test_stream_state_text_method() {
        let mut state = StreamState::new();
        state.append_text("Hello");
        state.append_text(" World");

        assert_eq!(state.get_content(), "Hello World");
    }

    #[test]
    fn test_stream_state_complete() {
        let mut state = StreamState::new();
        state.start();
        state.append_text("Response");
        state.complete();

        assert!(state.is_done());
    }

    #[test]
    fn test_stream_state_cancel() {
        let mut state = StreamState::new();
        state.start();
        state.cancel();

        assert!(state.is_cancelled());
        assert!(state.is_done());
    }

    #[test]
    fn test_stream_state_set_tokens() {
        let mut state = StreamState::new();
        state.set_tokens(100, 50);

        assert_eq!(state.prompt_tokens, 100);
        assert_eq!(state.completion_tokens, 50);
        assert_eq!(state.total_tokens, 150);
    }

    #[test]
    fn test_stream_state_reset() {
        let mut state = StreamState::new();
        state.start();
        state.append_text("Content");
        state.set_tokens(100, 50);

        let old_id = state.stream_id.clone();
        state.reset();

        assert!(state.is_idle());
        assert!(state.buffer.is_empty());
        assert!(state.error.is_none());
        assert_eq!(state.total_tokens, 0);
        assert_ne!(state.stream_id, old_id);
    }

    #[test]
    fn test_stream_state_take_content() {
        let mut state = StreamState::new();
        state.append_text("Content");

        let content = state.take_content();
        assert_eq!(content, "Content");
        assert!(state.buffer.is_empty());
    }

    #[test]
    fn test_stream_state_len() {
        let mut state = StreamState::new();
        assert!(state.is_empty());

        state.append_text("Hello");
        assert_eq!(state.len(), 5);
        assert!(!state.is_empty());
    }
}
