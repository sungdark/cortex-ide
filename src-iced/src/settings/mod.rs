use serde::{Deserialize, Serialize};

/// Application settings persisted across sessions
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Settings {
    /// Whether the AI PRO banner has been dismissed
    #[serde(default)]
    pub ai_banner_dismissed: bool,
}

mod persistence;
pub use persistence::*;
