//! cortex-editor crate - Custom code editor widget with xi-rope and tree-sitter

pub mod buffer;
pub mod diff_indicator;
pub mod editor_buffer;
pub mod folding;
pub mod gutter;
pub mod highlight;
pub mod history;
pub mod minimap;
pub mod multi_cursor;
pub mod render;
pub mod search;
pub mod syntax;
pub mod viewport;

pub use buffer::RopeBuffer;
pub use diff_indicator::{DiffIndicator, LineChange};
pub use editor_buffer::{Cursor, EditorBuffer};
pub use folding::{FoldRegion, FoldingState};
pub use gutter::{GutterConfig, GutterLine, GutterMarker, LineNumbers};
pub use highlight::{Color, HighlightTheme, TokenType};
pub use history::{EditAction, EditType, UndoStack};
pub use minimap::{Minimap, MinimapConfig};
pub use render::LineRenderer;
pub use search::{Match, SearchOptions};
pub use syntax::{Language, SyntaxEngine};
pub use viewport::Viewport;
