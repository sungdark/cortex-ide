//! Editor UI widgets - pixel-perfect components from Figma specs.
//!
//! This module provides:
//! - `panel`: Main editor panel with tabs and content area
//! - `tabs`: Tab bar with scrolling and close buttons
//! - `gutter`: Line numbers with fold indicators and breakpoints
//! - `minimap`: Code overview minimap

pub mod gutter;
pub mod minimap;
pub mod panel;
pub mod tabs;

pub use gutter::{FoldRegion, FoldState, Gutter, GutterMessage, GutterState};
pub use minimap::{Minimap, MinimapMessage, MinimapState};
pub use panel::{CLOSE_BUTTON_SIZE, EditorPanel, EditorPanelMessage, EditorPanelState, EditorTab};
pub use tabs::{Tab, TabBar, TabBarMessage, TabBarState};
