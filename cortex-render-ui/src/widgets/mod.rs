pub mod chat;
pub mod debug;
pub mod editor;
pub mod extensions;
pub mod git;
pub mod header;
pub mod sidebar;

pub use chat::{
    ChatInput, ChatMessage, ChatPanel, ChatRole, InlineTerminal, MessageBubble, VibeSidebar,
};
pub use debug::{
    Breakpoint, BreakpointsState, CallStackFrame, CallStackState, DebugPanel, DebugPanelMessage,
    VariablesState, WatchExpression, WatchState,
};
pub use editor::{
    gutter::{FoldRegion, FoldState, Gutter, GutterMessage, GutterState},
    minimap::{Minimap, MinimapMessage, MinimapState},
    panel::{
        EditorPanel, EditorPanelMessage, EditorPanelState, EditorTab, CLOSE_BUTTON_SIZE,
        TAB_HEIGHT, TAB_PADDING,
    },
    tabs::{Tab, TabBar, TabBarMessage, TabBarState},
};
pub use extensions::{
    ExtensionCard, ExtensionInfo, ExtensionStatus, ExtensionsPanel, ExtensionsPanelMessage,
    MarketplaceState,
};
pub use git::{CommitState, GitFile, GitFileStatus, GitPanel, GitPanelMessage, GitStatusState};
pub use header::{
    Header, ToggleState, HEADER_GAP, HEADER_HEIGHT, TOGGLE_WIDTH, WINDOW_BUTTON_SIZE,
};
pub use sidebar::{SidebarContainer, SidebarIcon, SidebarItem};
