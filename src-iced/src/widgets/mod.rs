pub mod a11y;
pub mod ai;
pub mod debug;
pub mod editor;
pub mod extensions;
pub mod git;
pub mod lsp;
pub mod panel;
pub mod settings;
pub mod sidebar;
pub mod terminal;
pub mod workspace;

pub use a11y::{
    FocusManager, FocusPriority, FocusRing, FocusRingMessage, FocusRingStyle, FocusState,
    KeyBindingConfig, KeyboardNav, KeyboardNavMessage, KeyboardNavState, NavigationAction,
};
pub use ai::{
    ChatMessage, ChatPanel, ChatPanelMessage, ChatPanelState, ChatRole, CodeBlock,
    CodeBlockRenderer, CodeLanguage, Conversation, MessageList, MessageSegment, MessageSegmentType,
};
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
pub use git::{
    CommitMessage, CommitPanel, CommitState, DiffFile, DiffHunk, DiffLine, DiffLineType,
    DiffMessage, DiffState, DiffViewer, GitFile, GitFileStatus, GitStatusMessage, GitStatusPanel,
    GitStatusState,
};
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
pub use sidebar::Sidebar;
pub use terminal::{
    Key, KeyModifiers, ScrollMessage, ScrollState, ScrollbackBuffer, TerminalCell, TerminalColor,
    TerminalGrid, TerminalGridMessage, TerminalGridState, TerminalInput, TerminalInputMessage,
    TerminalInputState, TerminalLine, TerminalMode, TerminalScroll,
};
pub use workspace::{
    fuzzy_filter_items, ContextMenu, ContextMenuAction, ContextMenuMessage, ContextMenuState,
    FileIcon, FileNode, FileTree, FileTreeMessage, FileTreeState, QuickOpen, QuickOpenItem,
    QuickOpenMessage, QuickOpenState, SplitConstraints, SplitDirection, SplitPaneState, Tab,
    TabBar, TabBarMessage, TabBarState,
};
