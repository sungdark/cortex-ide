//! Layout primitives for Cortex IDE panels.
//!
//! This module provides layout widgets that match Figma design specs exactly.
//! Each widget encapsulates its dimensions, styling, and internal structure.

mod content_area;
mod main_panel;

pub use content_area::ContentArea;
pub use main_panel::MainPanel;
