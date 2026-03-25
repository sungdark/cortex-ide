pub mod input;
pub mod message;
pub mod panel;
pub mod sidebar;
pub mod terminal;

pub use input::ChatInput;
pub use message::{ChatMessage, ChatRole, MessageBubble};
pub use panel::ChatPanel;
pub use sidebar::VibeSidebar;
pub use terminal::InlineTerminal;
