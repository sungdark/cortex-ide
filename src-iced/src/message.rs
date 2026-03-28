//! # Message Routing Architecture
//!
//! All UI events in Cortex IDE flow through the central message bus implemented
//! by [`AppMessage`]. Each domain (sidebar, editor, terminal, etc.) has its own
//! strongly-typed message enum that gets wrapped by the top-level `AppMessage`.
//!
//! ## Message Flow
//!
//! ```text
//! User Action → Widget::on_press(AppMessage::Domain(DomainAction::...))
//!            → App::update(AppMessage)
//!            → App::handle_domain_message(DomainAction)
//!            → State mutation + Task generation
//! ```
//!
//! ## Design Principles
//!
//! 1. **Strongly typed**: No `Any` or dynamic dispatch - all messages are known at compile time
//! 2. **Domain isolation**: Each panel/feature has its own message namespace
//! 3. **Unidirectional flow**: Messages flow from UI → App → State (Elm architecture)
//! 4. **No circular loops**: Messages cannot trigger other messages directly

use crate::app::Tab;
use crate::widgets::a11y::{FocusRingMessage, KeyboardNavMessage};
use crate::widgets::clone_dialog::CloneDialogMessage;
use crate::widgets::start_screen::StartScreenMessage;
use crate::widgets::workspace::FileExplorerMessage;
use iced::window;

// =============================================================================
// Top-Level Message Enum
// =============================================================================

/// The central message bus for all UI events in Cortex IDE.
///
/// Every user interaction, system event, or async result is represented as a
/// variant of this enum. The `App::update()` method routes each message to its
/// domain-specific handler.
#[derive(Debug, Clone)]
pub enum AppMessage {
    // --- Existing Core Domains ---
    /// File operations: open, close, save, etc.
    File(FileMessage),
    /// Editor operations: cursor movement, text editing, folding
    Editor(EditorMessage),
    /// Terminal operations: input, resize, scroll
    Terminal(TerminalMessage),
    /// Git version control operations
    Git(GitMessage),
    /// System/app-level events: tab switching, theme toggle, workspace
    System(SystemMessage),

    // --- New Panel Domains ---
    /// Sidebar navigation: file tree, search, outline, etc.
    Sidebar(SidebarAction),
    /// Header/titlebar actions: window controls, navigation history
    Header(HeaderAction),
    /// Footer status bar actions: line info, encoding, diagnostics
    Footer(FooterAction),
    /// Debugger panel: breakpoints, step, continue, variables
    Debug(DebugAction),
    /// Extension management: install, enable, disable, configure
    Extensions(ExtensionsAction),
    /// AI Chat panel: messages, commands, thread management
    Chat(ChatAction),
    /// Accessibility: focus management, keyboard navigation
    Accessibility(AccessibilityMessage),
    /// Start screen: welcome page actions when no workspace is open
    StartScreen(StartScreenMessage),
    /// Clone dialog: repository cloning operations
    CloneDialog(CloneDialogMessage),
    /// File explorer panel: header actions, tree navigation
    FileExplorer(FileExplorerMessage),
    /// Request a screenshot capture for the given window
    CaptureScreenshot(window::Id),
    /// Window screenshot captured
    ScreenshotCaptured(window::Screenshot),
    /// Window event from subscription
    WindowEvent(window::Id, window::Event),
    /// Periodic timer to request screenshot capture (for headless environments)
    RequestScreenshot,
    /// Set initial window size to 75% of monitor
    SetInitialSize(window::Id),
    /// Monitor size received, resize window to 75%
    ResizeToMonitorSize {
        window_id: window::Id,
        width: f32,
        height: f32,
    },
}

// =============================================================================
// File Domain
// =============================================================================

/// File system operations affecting the editor state.
#[derive(Debug, Clone)]
pub enum FileMessage {
    /// Open a file in a new editor tab
    Open(String),
    /// Close a specific file tab
    Close(String),
    /// Save a specific file to disk
    Save(String),
    /// Save all open modified files
    SaveAll,
    /// Rename a file (old_path, new_path)
    Rename { old_path: String, new_path: String },
    /// Delete a file from disk and close its tab
    Delete(String),
    /// Create a new untitled file
    NewFile,
    /// Open a file at a specific line number
    OpenAtLine { path: String, line: usize },
}

// =============================================================================
// Editor Domain
// =============================================================================

/// Text editor operations and cursor movements.
#[derive(Debug, Clone)]
pub enum EditorMessage {
    /// Move cursor to position
    CursorMove { line: usize, column: usize },
    /// Insert text at current cursor position
    InsertText { text: String },
    /// Delete text in range
    DeleteText { start: usize, end: usize },
    /// Toggle code folding at line
    FoldToggle { line: usize },
    /// Select text range
    Select {
        start_line: usize,
        start_col: usize,
        end_line: usize,
        end_col: usize,
    },
    /// Undo last edit
    Undo,
    /// Redo last undone edit
    Redo,
    /// Find text in current file
    Find { query: String, case_sensitive: bool },
    /// Find and replace in current file
    Replace { query: String, replacement: String },
    /// Format the current file
    Format,
    /// Go to definition at cursor
    GoToDefinition,
    /// Show hover documentation at position
    Hover { line: usize, column: usize },
}

// =============================================================================
// Terminal Domain
// =============================================================================

/// Terminal emulator operations.
#[derive(Debug, Clone)]
pub enum TerminalMessage {
    /// Send input to the PTY
    Input(String),
    /// Resize terminal dimensions
    Resize { width: usize, height: usize },
    /// Scroll terminal buffer
    Scroll { lines: isize },
    /// Create a new terminal tab
    NewTab,
    /// Close a terminal tab by ID
    CloseTab { id: usize },
    /// Switch to a specific terminal tab
    SwitchTab { id: usize },
    /// Clear terminal buffer
    Clear,
    /// Copy selection to clipboard
    Copy,
    /// Paste from clipboard
    Paste(String),
}

// =============================================================================
// Git Domain
// =============================================================================

/// Git version control operations.
#[derive(Debug, Clone)]
pub enum GitMessage {
    /// Commit staged changes with message
    Commit { message: String },
    /// Stage a file for commit
    Stage { path: String },
    /// Unstage a file
    Unstage { path: String },
    /// Pull from remote
    Pull,
    /// Push to remote
    Push,
    /// Create a new branch
    CreateBranch { name: String },
    /// Switch to a branch
    Checkout { branch: String },
    /// Discard changes to a file
    Discard { path: String },
    /// Open diff view for a file
    Diff { path: String },
    /// Refresh git status
    Refresh,
    /// Stash current changes
    Stash { message: Option<String> },
    /// Pop the latest stash
    StashPop,
    /// Clone a repository from URL to target path
    Clone { url: String, target: String },
    /// Clone operation completed
    CloneCompleted { path: String },
    /// Clone operation failed
    CloneFailed { error: String },
}

// =============================================================================
// System Domain
// =============================================================================

/// Application-level system events.
#[derive(Debug, Clone)]
pub enum SystemMessage {
    /// Switch to a different tab view
    SwitchTab(Tab),
    /// Toggle light/dark theme
    ToggleTheme,
    /// Open a workspace folder
    OpenWorkspace(String),
    /// Close current workspace
    CloseWorkspace,
    /// Application shutdown request
    Shutdown,
    /// Window resize event
    Resize { width: u32, height: u32 },
    /// Focus changed to a different window/panel
    FocusChanged { panel: String },
    /// Keyboard shortcut triggered
    Shortcut { action: String },
    /// Show native folder picker dialog
    ShowOpenFolderDialog,
    /// Show native file picker dialog
    ShowOpenFileDialog,
    /// Folder was selected from dialog
    FolderSelected(Option<String>),
    /// File was selected from dialog
    FileSelected(Option<String>),
    /// File tree was loaded from disk
    FileTreeLoaded(Option<crate::widgets::workspace::FileNode>),
    /// File content was loaded from disk
    FileContentLoaded { path: String, content: String },
}

// =============================================================================
// Sidebar Domain
// =============================================================================

/// Sidebar navigation actions for the file tree and panels.
#[derive(Debug, Clone)]
pub enum SidebarAction {
    /// Navigate to Home panel
    Home,
    /// Expand a folder in file tree
    FolderExpand { path: String },
    /// Collapse a folder in file tree
    FolderCollapse { path: String },
    /// Select a file in the tree (doesn't open it)
    FileSelect { path: String },
    /// Toggle sidebar visibility
    Toggle,
    /// Set active sidebar section
    SetSection { section: SidebarSection },
    /// Search files in tree
    Search { query: String },
    /// Refresh file tree from disk
    RefreshTree,
    /// Create new folder
    NewFolder { parent_path: String },
    /// Context menu action on tree item
    ContextMenu { path: String, action: ContextAction },
}

/// Sidebar section tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarSection {
    /// File explorer tree
    Explorer,
    /// Search across files
    Search,
    /// Git source control
    SourceControl,
    /// Project outline/symbols
    Outline,
    /// AI assistant panel
    AI,
    /// Test explorer
    Tests,
}

/// Context menu actions for sidebar items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextAction {
    /// Rename the selected item
    Rename,
    /// Delete the selected item
    Delete,
    /// Copy path to clipboard
    CopyPath,
    /// Reveal in system file manager
    RevealInFileManager,
    /// Open in terminal
    OpenInTerminal,
    /// Move to trash
    MoveToTrash,
}

// =============================================================================
// Header Domain
// =============================================================================

/// Header/titlebar actions and navigation history.
#[derive(Debug, Clone)]
pub enum HeaderAction {
    /// Navigate backward in history
    NavigateBack,
    /// Navigate forward in history
    NavigateForward,
    /// Minimize window
    Minimize,
    /// Maximize/restore window
    Maximize,
    /// Close window
    Close,
    /// Drag window by titlebar
    DragWindow,
    /// Open quick file picker (Cmd+P style)
    QuickOpen,
    /// Open command palette
    CommandPalette,
    /// Toggle full-screen mode
    ToggleFullscreen,
    /// Show/hide the menu bar
    ToggleMenuBar,
    /// Recent files menu
    RecentFiles,
}

// =============================================================================
// Footer Domain
// =============================================================================

/// Footer/status bar actions and notifications.
#[derive(Debug, Clone)]
pub enum FooterAction {
    /// Show line/column info tooltip
    LineInfo,
    /// Change file encoding
    SetEncoding { encoding: String },
    /// Change line ending mode
    SetLineEnding { mode: LineEnding },
    /// Change file language/mode
    SetLanguage { language: String },
    /// Show diagnostics panel
    ShowDiagnostics,
    /// Scroll to next diagnostic
    NextDiagnostic,
    /// Scroll to previous diagnostic
    PrevDiagnostic,
    /// Show notification popup
    Notification {
        message: String,
        level: NotificationLevel,
    },
    /// Dismiss a notification
    DismissNotification { id: usize },
    /// Toggle git status indicator
    ToggleGitStatus,
}

/// Line ending modes for files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    /// Unix-style LF
    LF,
    /// Windows-style CRLF
    CRLF,
}

/// Notification severity levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationLevel {
    /// Informational message
    Info,
    /// Warning message
    Warning,
    /// Error message
    Error,
    /// Success message
    Success,
}

// =============================================================================
// Debug Domain
// =============================================================================

/// Debugger panel operations for DAP integration.
#[derive(Debug, Clone)]
pub enum DebugAction {
    /// Start debugging session
    Start,
    /// Stop debugging session
    Stop,
    /// Continue execution
    Continue,
    /// Step over current line
    StepOver,
    /// Step into function
    StepInto,
    /// Step out of function
    StepOut,
    /// Toggle breakpoint at line
    ToggleBreakpoint { path: String, line: usize },
    /// Add conditional breakpoint
    AddConditionalBreakpoint {
        path: String,
        line: usize,
        condition: String,
    },
    /// Add logpoint
    AddLogpoint {
        path: String,
        line: usize,
        message: String,
    },
    /// Clear all breakpoints
    ClearAllBreakpoints,
    /// Expand variable in watch panel
    ExpandVariable { name: String },
    /// Add watch expression
    AddWatch { expression: String },
    /// Remove watch expression
    RemoveWatch { expression: String },
    /// Select call stack frame
    SelectFrame { frame_index: usize },
    /// Set current thread
    SetThread { thread_id: usize },
    /// Restart debug session
    Restart,
}

// =============================================================================
// Extensions Domain
// =============================================================================

/// Extension management and marketplace actions.
#[derive(Debug, Clone)]
pub enum ExtensionsAction {
    /// Open extension marketplace
    OpenMarketplace,
    /// Search for extensions
    Search { query: String },
    /// Install an extension
    Install { id: String },
    /// Uninstall an extension
    Uninstall { id: String },
    /// Enable a disabled extension
    Enable { id: String },
    /// Disable an installed extension
    Disable { id: String },
    /// Update an extension
    Update { id: String },
    /// Update all extensions
    UpdateAll,
    /// Open extension settings
    OpenSettings { id: String },
    /// Show extension details
    ShowDetails { id: String },
    /// Reload window to apply extension changes
    Reload,
}

// =============================================================================
// Chat Domain
// =============================================================================

/// AI Chat panel operations for agent interaction.
#[derive(Debug, Clone)]
pub enum ChatAction {
    /// Send a message to the AI
    Send { content: String },
    /// Clear the current conversation
    Clear,
    /// Create a new chat thread
    NewThread,
    /// Switch to a different thread
    SwitchThread { thread_id: String },
    /// Delete a thread
    DeleteThread { thread_id: String },
    /// Cancel an in-progress response
    Cancel,
    /// Regenerate the last response
    Regenerate,
    /// Copy a message to clipboard
    Copy { message_id: String },
    /// Execute a slash command
    SlashCommand { command: String, args: String },
    /// Insert code block at cursor
    InsertCode { code: String },
    /// Toggle between chat modes
    SetMode { mode: ChatMode },
    /// Add file context to chat
    AddContext { path: String },
    /// Remove file context from chat
    RemoveContext { path: String },
}

/// Chat interaction modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatMode {
    /// Standard Q&A chat mode
    Chat,
    /// Agent mode for multi-step operations
    Agent,
    /// Code review mode
    Review,
    /// Inline edit mode
    InlineEdit,
}

// =============================================================================
// Accessibility Domain
// =============================================================================

/// Accessibility operations for focus management and keyboard navigation.
#[derive(Debug, Clone)]
pub enum AccessibilityMessage {
    Focus(FocusRingMessage),
    KeyboardNav(KeyboardNavMessage),
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_message_file_variants() {
        let msg = AppMessage::File(FileMessage::Open("test.rs".into()));
        assert!(matches!(msg, AppMessage::File(_)));

        let msg = AppMessage::File(FileMessage::SaveAll);
        assert!(matches!(msg, AppMessage::File(FileMessage::SaveAll)));
    }

    #[test]
    fn test_app_message_editor_variants() {
        let msg = AppMessage::Editor(EditorMessage::CursorMove {
            line: 10,
            column: 5,
        });
        assert!(matches!(msg, AppMessage::Editor(_)));

        let msg = AppMessage::Editor(EditorMessage::Undo);
        assert!(matches!(msg, AppMessage::Editor(EditorMessage::Undo)));
    }

    #[test]
    fn test_app_message_terminal_variants() {
        let msg = AppMessage::Terminal(TerminalMessage::Input("ls -la".into()));
        assert!(matches!(msg, AppMessage::Terminal(_)));

        let msg = AppMessage::Terminal(TerminalMessage::NewTab);
        assert!(matches!(msg, AppMessage::Terminal(TerminalMessage::NewTab)));
    }

    #[test]
    fn test_app_message_git_variants() {
        let msg = AppMessage::Git(GitMessage::Commit {
            message: "Initial commit".into(),
        });
        assert!(matches!(msg, AppMessage::Git(_)));

        let msg = AppMessage::Git(GitMessage::CreateBranch {
            name: "feature/test".into(),
        });
        assert!(matches!(
            msg,
            AppMessage::Git(GitMessage::CreateBranch { .. })
        ));
    }

    #[test]
    fn test_app_message_system_variants() {
        let msg = AppMessage::System(SystemMessage::SwitchTab(Tab::Editor));
        assert!(matches!(msg, AppMessage::System(_)));

        let msg = AppMessage::System(SystemMessage::ToggleTheme);
        assert!(matches!(
            msg,
            AppMessage::System(SystemMessage::ToggleTheme)
        ));
    }

    #[test]
    fn test_sidebar_action_variants() {
        let msg = AppMessage::Sidebar(SidebarAction::Home);
        assert!(matches!(msg, AppMessage::Sidebar(SidebarAction::Home)));

        let msg = AppMessage::Sidebar(SidebarAction::FolderExpand {
            path: "/src".into(),
        });
        assert!(matches!(
            msg,
            AppMessage::Sidebar(SidebarAction::FolderExpand { .. })
        ));

        let msg = AppMessage::Sidebar(SidebarAction::SetSection {
            section: SidebarSection::Explorer,
        });
        assert!(matches!(
            msg,
            AppMessage::Sidebar(SidebarAction::SetSection { .. })
        ));
    }

    #[test]
    fn test_header_action_variants() {
        let msg = AppMessage::Header(HeaderAction::NavigateBack);
        assert!(matches!(
            msg,
            AppMessage::Header(HeaderAction::NavigateBack)
        ));

        let msg = AppMessage::Header(HeaderAction::CommandPalette);
        assert!(matches!(
            msg,
            AppMessage::Header(HeaderAction::CommandPalette)
        ));
    }

    #[test]
    fn test_footer_action_variants() {
        let msg = AppMessage::Footer(FooterAction::SetEncoding {
            encoding: "UTF-8".into(),
        });
        assert!(matches!(
            msg,
            AppMessage::Footer(FooterAction::SetEncoding { .. })
        ));

        let msg = AppMessage::Footer(FooterAction::Notification {
            message: "Saved".into(),
            level: NotificationLevel::Success,
        });
        assert!(matches!(
            msg,
            AppMessage::Footer(FooterAction::Notification { .. })
        ));
    }

    #[test]
    fn test_debug_action_variants() {
        let msg = AppMessage::Debug(DebugAction::Start);
        assert!(matches!(msg, AppMessage::Debug(DebugAction::Start)));

        let msg = AppMessage::Debug(DebugAction::ToggleBreakpoint {
            path: "main.rs".into(),
            line: 42,
        });
        assert!(matches!(
            msg,
            AppMessage::Debug(DebugAction::ToggleBreakpoint { .. })
        ));
    }

    #[test]
    fn test_extensions_action_variants() {
        let msg = AppMessage::Extensions(ExtensionsAction::Install {
            id: "rust-analyzer".into(),
        });
        assert!(matches!(
            msg,
            AppMessage::Extensions(ExtensionsAction::Install { .. })
        ));

        let msg = AppMessage::Extensions(ExtensionsAction::UpdateAll);
        assert!(matches!(
            msg,
            AppMessage::Extensions(ExtensionsAction::UpdateAll)
        ));
    }

    #[test]
    fn test_chat_action_variants() {
        let msg = AppMessage::Chat(ChatAction::Send {
            content: "Hello".into(),
        });
        assert!(matches!(msg, AppMessage::Chat(ChatAction::Send { .. })));

        let msg = AppMessage::Chat(ChatAction::SetMode {
            mode: ChatMode::Agent,
        });
        assert!(matches!(msg, AppMessage::Chat(ChatAction::SetMode { .. })));

        let msg = AppMessage::Chat(ChatAction::SlashCommand {
            command: "file".into(),
            args: "main.rs".into(),
        });
        assert!(matches!(
            msg,
            AppMessage::Chat(ChatAction::SlashCommand { .. })
        ));
    }

    #[test]
    fn test_sidebar_section_variants() {
        assert_eq!(SidebarSection::Explorer, SidebarSection::Explorer);
        assert_ne!(SidebarSection::Explorer, SidebarSection::Search);
    }

    #[test]
    fn test_line_ending_variants() {
        assert_eq!(LineEnding::LF, LineEnding::LF);
        assert_ne!(LineEnding::LF, LineEnding::CRLF);
    }

    #[test]
    fn test_notification_level_variants() {
        assert_eq!(NotificationLevel::Info, NotificationLevel::Info);
        assert_ne!(NotificationLevel::Info, NotificationLevel::Error);
    }

    #[test]
    fn test_chat_mode_variants() {
        assert_eq!(ChatMode::Chat, ChatMode::Chat);
        assert_ne!(ChatMode::Chat, ChatMode::Agent);
    }
}
