pub mod a11y;
pub mod ai;
pub mod clone_dialog;
pub mod debug;
pub mod editor;
pub mod extensions;
pub mod footer;
pub mod git;
pub mod header;
pub mod lsp;
pub mod panel;
pub mod settings;
pub mod shared;
pub mod sidebar;
pub mod start_screen;
pub mod tabs;
pub mod terminal;
pub mod toggle;
pub mod welcome;
pub mod workspace;

pub use a11y::{
    FocusManager, FocusPriority, FocusRing, FocusRingMessage, FocusRingStyle, FocusState,
    KeyBindingConfig, KeyboardNav, KeyboardNavMessage, KeyboardNavState, NavigationAction,
};
pub use ai::{
    ChatMessage, ChatPanel, ChatPanelMessage, ChatPanelState, ChatRole, CodeBlock,
    CodeBlockRenderer, CodeLanguage, Conversation, MessageList, MessageSegment, MessageSegmentType,
};
pub use clone_dialog::{CloneDialog, CloneDialogMessage, CloneStatus};
pub use debug::{
    Breakpoint, BreakpointType, Breakpoints, BreakpointsMessage, BreakpointsState, CallStack,
    CallStackMessage, CallStackState, Scope, SourceLocation, StackFrame, Variable, Variables,
    VariablesMessage, VariablesState, Watch, WatchExpression, WatchMessage, WatchState,
};
pub use editor::{
    CursorState, Editor, EditorMessage, EditorRenderer, FindReplace, FindReplaceMessage,
    FindReplaceState, FoldRegion, FoldState, Gutter, GutterMessage, GutterState, Minimap,
    MinimapMessage, MinimapState, Selection,
};
pub use extensions::{
    ExtensionCard, ExtensionCardStyle, ExtensionInfo, ExtensionStatus, Marketplace,
    MarketplaceMessage, MarketplaceState,
};
pub use footer::{Footer, FooterMessage, FooterVariant, dimensions};
pub use git::{
    CommitMessage, CommitPanel, CommitState, DiffFile, DiffHunk, DiffLine, DiffLineType,
    DiffMessage, DiffState, DiffViewer, GitFile, GitFileStatus, GitStatusMessage, GitStatusPanel,
    GitStatusState,
};
pub use header::{HEADER_GAP, Header, LOGO_CONTAINER_SIZE, LOGO_RADIUS};
pub use lsp::{
    Completion, CompletionItem, CompletionKind, CompletionMessage, CompletionState, Diagnostic,
    DiagnosticSeverity, Diagnostics, DiagnosticsMessage, DiagnosticsState, Hover, HoverContent,
    HoverMessage, HoverState, MarkedString, ParameterInfo, Signature, SignatureInfo,
    SignatureMessage, SignatureState,
};
pub use panel::Panel;
pub use settings::{
    KeyBinding, KeyBindings, KeyBindingsMessage, KeyBindingsState, Setting, SettingValue,
    SettingsMessage, SettingsPanel, SettingsPanelState, ThemeDefinition, ThemePreviewColors,
    ThemeSelector, ThemeSelectorMessage, ThemeSelectorState,
};
pub use shared::{EmptyState, EmptyStateAction, EmptyStateBuilder, FileIcon};
pub use sidebar::Sidebar;
pub use sidebar::SidebarContainer;
pub use start_screen::{
    ActionCard, SCREEN_HEIGHT, SCREEN_RADIUS, SCREEN_WIDTH, StartFooter, StartFooterMessage,
    StartHeader, StartHeaderMessage, StartScreen, StartScreenMessage, StartSidebar,
    StartSidebarMessage, StartWorkspace, StartWorkspaceMessage,
};
pub use tabs::{
    TabBar as EditorTabBar, TabBarMessage as EditorTabBarMessage, TabBarState as EditorTabBarState,
    TabItem,
};
pub use terminal::{
    Key, KeyModifiers, ScrollMessage, ScrollState, ScrollbackBuffer, TerminalCell, TerminalColor,
    TerminalGrid, TerminalGridMessage, TerminalGridState, TerminalInput, TerminalInputMessage,
    TerminalInputState, TerminalLine, TerminalMode, TerminalScroll,
};
pub use toggle::{ToggleHoverState, ToggleState, VibeIdeToggle};
pub use welcome::{
    BODY_SIZE, HEADING_SIZE, MAX_RECENT_PROJECTS, MOCK_RECENT_PROJECTS, PROJECT_SIZE, QuickAction,
    RecentProject, WelcomeScreen,
};
pub use workspace::{
    ContextMenu, ContextMenuAction, ContextMenuMessage, ContextMenuState, FileNode, FileTree,
    FileTreeMessage, FileTreeState, QuickOpen, QuickOpenItem, QuickOpenMessage, QuickOpenState,
    SplitConstraints, SplitDirection, SplitPaneState, Tab, TabBar, TabBarMessage, TabBarState,
    fuzzy_filter_items,
};
