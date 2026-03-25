//! AI module
//!
//! Provides AI chat functionality including:
//! - Chat messages and threads
//! - Streaming response handling
//! - Code block extraction
//! - Prompt templates

pub mod chat;
pub mod code_block;
pub mod prompts;
pub mod streaming;

pub use chat::{ChatMessage, ChatState, ChatThread, MessageRole};
pub use code_block::{CodeBlock, CodeBlockMetadata, CodeBlockParser};
pub use prompts::{PromptCategory, PromptLibrary, PromptTemplate};
pub use streaming::{StreamDelta, StreamState, StreamStatus};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_exports() {
        let _msg = ChatMessage::default();
        let _thread = ChatThread::default();
        let _state = ChatState::default();
        let _role = MessageRole::User;
        
        let _block = CodeBlock::default();
        let _meta = CodeBlockMetadata::default();
        
        let _delta = StreamDelta::default();
        let _stream = StreamState::default();
        let _status = StreamStatus::Idle;
        
        let _tmpl = PromptTemplate::default();
        let _cat = PromptCategory::default();
        let _lib = PromptLibrary::default();
    }
}
