pub mod chat;
pub mod debug;
pub mod dropdown;
pub mod editor;
pub mod extensions;
pub mod git;
pub mod git_full;
pub mod header;
pub mod modal;
pub mod model_selector;
pub mod sidebar;
pub mod source_control;

pub use chat::{
    ChatInput, ChatMessage, ChatPanel, ChatRole, InlineTerminal, MessageBubble, VibeSidebar,
};
pub use debug::{
    Breakpoint, BreakpointsState, CallStackFrame, CallStackState, DebugPanel, DebugPanelMessage,
    VariablesState, WatchExpression, WatchState,
};
pub use dropdown::{DROPDOWN_ITEM_HEIGHT, Dropdown, DropdownItem, DropdownMessage};
pub use editor::{
    gutter::{FoldRegion, FoldState, Gutter, GutterMessage, GutterState},
    minimap::{Minimap, MinimapMessage, MinimapState},
    panel::{
        CLOSE_BUTTON_SIZE, EditorPanel, EditorPanelMessage, EditorPanelState, EditorTab,
        TAB_HEIGHT, TAB_PADDING,
    },
    tabs::{Tab, TabBar, TabBarMessage, TabBarState},
};
pub use extensions::{
    ExtensionCard, ExtensionInfo, ExtensionStatus, ExtensionsPanel, ExtensionsPanelMessage,
    MarketplaceState,
};
pub use git::{CommitState, GitFile, GitFileStatus, GitPanel, GitPanelMessage, GitStatusState};
pub use git_full::{
    BranchSelector, CommitAuthor, CommitInfo, DiffFile, DiffHunk, DiffLine, DiffLineType,
    DiffMessage, DiffState, DiffViewer, GitFullPanel, GitPanelMessage as GitFullPanelMessage,
    GitPanelView, GitStatusState as GitFullStatusState, GitToolbar, HistoryMessage, HistoryState,
    HistoryTimeline, HistoryViewMode,
};
pub use header::{
    HEADER_GAP, HEADER_HEIGHT, Header, TOGGLE_WIDTH, ToggleState, WINDOW_BUTTON_SIZE,
};
pub use modal::{ActionStyle, Modal, ModalAction, ModalMessage};
pub use model_selector::{ModelCategory, ModelId, ModelInfo, ModelSelector, ReasoningLevel};
pub use sidebar::{SidebarContainer, SidebarIcon, SidebarItem};
pub use source_control::{EmptyState, SourceControlMessage, SourceControlPanel};
