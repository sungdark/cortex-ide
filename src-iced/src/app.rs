use std::thread;

use crate::api::{ServerState, start_server, new_shared_flag, SharedFlag};
use std::sync::atomic::Ordering;
use crate::dialog::{pick_file, pick_folder};
use crate::message::{
    AccessibilityMessage, AppMessage, ChatAction, DebugAction, EditorMessage, ExtensionsAction,
    FileMessage, FooterAction, GitMessage, HeaderAction, SidebarAction, SidebarSection,
    SystemMessage, TerminalMessage,
};
use crate::screenshot::{Screenshot, SharedScreenshot, new_shared_screenshot};
use crate::theme::CortexTheme;
use crate::widgets::a11y::{FocusRingMessage, FocusState, KeyboardNavMessage};
use crate::widgets::clone_dialog::{CloneDialog, CloneDialogMessage, CloneStatus};
use crate::widgets::debug::{
    BreakpointInfo, BreakpointManager, DapCallStackState, DapVariablesState, WatchPanelState,
};
use crate::widgets::git::GitStatusState;
use crate::widgets::shared::button::{ButtonStyle, ButtonStyleFn};
use crate::widgets::sidebar::SidebarItemKind;
use crate::widgets::start_screen::{
    StartHeaderMessage, StartScreen, StartScreenMessage, StartWorkspaceMessage,
};
use crate::widgets::workspace::{FileExplorerMessage, FileExplorerPanel, FileNode, FileTreeState, SharedFileTreeState, new_shared_file_tree_state};
use cortex_app::design::tokens;
use cortex_editor::EditorBuffer;
use iced::widget::{button, column, container, row, svg, text};
use iced::{Alignment, Color, Element, Length, Subscription, Task, Theme, window};

pub struct CortexApp {
    mock_workspace_loaded: SharedFlag,
    theme: CortexTheme,
    workspace: Option<String>,
    file_tree: SharedFileTreeState,
    file_explorer_panel: FileExplorerPanel,
    active_tab: Tab,
    editor_states: Vec<EditorState>,
    debug_state: DebugState,
    git_state: GitStatusState,
    focus_state: FocusState,
    active_sidebar_section: SidebarSection,
    start_screen: StartScreen,
    clone_dialog: Option<CloneDialog>,
    screenshot: SharedScreenshot,
    main_window_id: Option<window::Id>,
    _api_server_handle: thread::JoinHandle<()>,
}

#[derive(Debug, Default)]
pub struct DebugState {
    pub breakpoints: BreakpointManager,
    pub call_stack: DapCallStackState,
    pub variables: DapVariablesState,
    pub watches: WatchPanelState,
    pub is_running: bool,
    pub current_thread_id: Option<u64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Editor,
    Terminal,
    Git,
    Debug,
    Extensions,
}

pub struct EditorState {
    pub path: String,
    pub language: String,
    pub modified: bool,
    /// The text buffer for this editor tab.
    pub buffer: EditorBuffer,
}

impl EditorState {
    /// Creates a new EditorState with an empty buffer.
    pub fn new(path: String, language: String) -> Self {
        Self {
            path,
            language,
            modified: false,
            buffer: EditorBuffer::new(),
        }
    }

    /// Creates an EditorState with pre-loaded text content.
    pub fn with_content(path: String, language: String, content: &str) -> Self {
        Self {
            path,
            language,
            modified: false,
            buffer: EditorBuffer::from_text(content),
        }
    }
}

impl Default for CortexApp {
    fn default() -> Self {
        let screenshot = new_shared_screenshot();
        let mock_workspace_loaded = new_shared_flag();
        let file_tree = new_shared_file_tree_state();
        let file_explorer_panel = FileExplorerPanel::new()
            .with_shared_tree(file_tree.clone());
        let api_state = ServerState::new(screenshot.clone())
            .with_file_tree(file_tree.clone())
            .with_mock_flag(mock_workspace_loaded.clone());
        let _api_server_handle = start_server(api_state, crate::api::API_PORT);

        Self {
            mock_workspace_loaded,
            theme: CortexTheme::default(),
            workspace: None,
            file_tree,
            file_explorer_panel,
            active_tab: Tab::default(),
            editor_states: Vec::new(),
            debug_state: DebugState::default(),
            git_state: GitStatusState::default(),
            focus_state: FocusState::default(),
            active_sidebar_section: SidebarSection::Explorer,
            start_screen: StartScreen::new(),
            clone_dialog: None,
            screenshot,
            main_window_id: None,
            _api_server_handle,
        }
    }
}

impl CortexApp {
    pub fn theme(&self) -> Theme {
        self.theme.to_iced_theme()
    }

    pub fn subscription(&self) -> Subscription<AppMessage> {
        let window_events = window::events().map(|(id, event)| {
            if matches!(event, window::Event::Opened { .. }) {
                AppMessage::CaptureScreenshot(id)
            } else {
                AppMessage::WindowEvent(id, event)
            }
        });

        let timer = iced::time::every(std::time::Duration::from_secs(2))
            .map(|_| AppMessage::RequestScreenshot);

        Subscription::batch([window_events, timer])
    }

    pub fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match message {
            // Core domains (existing)
            AppMessage::File(msg) => self.handle_file_message(msg),
            AppMessage::Editor(msg) => self.handle_editor_message(msg),
            AppMessage::Terminal(msg) => self.handle_terminal_message(msg),
            AppMessage::Git(msg) => self.handle_git_message(msg),
            AppMessage::System(msg) => self.handle_system_message(msg),

            // Panel domains (new)
            AppMessage::Sidebar(msg) => self.handle_sidebar_message(msg),
            AppMessage::Header(msg) => self.handle_header_message(msg),
            AppMessage::Footer(msg) => self.handle_footer_message(msg),
            AppMessage::Debug(msg) => self.handle_debug_message(msg),
            AppMessage::Extensions(msg) => self.handle_extensions_message(msg),
            AppMessage::Chat(msg) => self.handle_chat_message(msg),

            // Accessibility
            AppMessage::Accessibility(msg) => self.handle_accessibility_message(msg),

            // Clone dialog
            AppMessage::CloneDialog(msg) => self.handle_clone_dialog_message(msg),
            // File explorer panel
            AppMessage::FileExplorer(msg) => self.handle_file_explorer_message(msg),

            // Start screen - always update state first, then handle app-level side effects
            AppMessage::StartScreen(msg) => {
                let task = self
                    .start_screen
                    .update(msg.clone())
                    .map(AppMessage::StartScreen);

                match msg {
                    StartScreenMessage::Header(h) => match h {
                        StartHeaderMessage::MinimizeClicked => {
                            if let Some(id) = self.main_window_id {
                                window::minimize(id, true)
                            } else {
                                task
                            }
                        }
                        StartHeaderMessage::MaximizeClicked => {
                            if let Some(id) = self.main_window_id {
                                window::toggle_maximize(id)
                            } else {
                                task
                            }
                        }
                        StartHeaderMessage::CloseClicked => {
                            if let Some(id) = self.main_window_id {
                                window::close(id)
                            } else {
                                task
                            }
                        }
                        StartHeaderMessage::DragWindow => {
                            if let Some(id) = self.main_window_id {
                                window::drag(id)
                            } else {
                                task
                            }
                        }
                        _ => task,
                    },
                    StartScreenMessage::Workspace(w) => match w {
                        StartWorkspaceMessage::CardClicked(index) => match index {
                            0 => {
                                Task::done(AppMessage::System(SystemMessage::ShowOpenFolderDialog))
                            }
                            1 => Task::done(AppMessage::System(SystemMessage::ShowOpenFileDialog)),
                            2 => {
                                self.clone_dialog = Some(CloneDialog::new());
                                Task::none()
                            }
                            _ => task,
                        },
                        _ => task,
                    },
                    _ => task,
                }
            }

            // Screenshot handling
            AppMessage::CaptureScreenshot(window_id) => {
                self.main_window_id = Some(window_id);
                window::screenshot(window_id).map(AppMessage::ScreenshotCaptured)
            }
            AppMessage::RequestScreenshot => {
                if let Some(window_id) = self.main_window_id {
                    window::screenshot(window_id).map(AppMessage::ScreenshotCaptured)
                } else {
                    Task::none()
                }
            }
            AppMessage::ScreenshotCaptured(screenshot) => {
                let _pixel_count = screenshot.rgba.len() / 4;
                let captured = Screenshot::new(
                    screenshot.size.width,
                    screenshot.size.height,
                    screenshot.rgba.to_vec(),
                );
                *self.screenshot.lock().unwrap() = Some(captured);
                Task::none()
            }
            AppMessage::WindowEvent(id, event) => {
                if matches!(event, window::Event::Opened { .. }) {
                    self.main_window_id = Some(id);
                    window::monitor_size(id).map(move |size_opt| {
                        if let Some(size) = size_opt {
                            AppMessage::ResizeToMonitorSize {
                                window_id: id,
                                width: size.width,
                                height: size.height,
                            }
                        } else {
                            AppMessage::SetInitialSize(id)
                        }
                    })
                } else {
                    Task::none()
                }
            }
            AppMessage::SetInitialSize(window_id) => {
                let default_size = iced::Size::new(1440.0, 900.0);
                window::resize(window_id, default_size)
            }
            AppMessage::ResizeToMonitorSize {
                window_id,
                width,
                height,
            } => {
                let target_width = width * 0.75;
                let target_height = height * 0.75;
                window::resize(window_id, iced::Size::new(target_width, target_height))
            }
        }
    }

    fn handle_file_message(&mut self, msg: FileMessage) -> Task<AppMessage> {
        match msg {
            FileMessage::Open(path) => {
                let language = detect_language(&path);
                self.editor_states
                    .push(EditorState::new(path.clone(), language));
                self.active_tab = Tab::Editor;

                let path_clone = path.clone();
                return Task::future(async move {
                    let result = tokio::fs::read_to_string(&path_clone).await;
                    match result {
                        Ok(content) => AppMessage::System(SystemMessage::FileContentLoaded {
                            path: path_clone,
                            content,
                        }),
                        Err(_) => AppMessage::System(SystemMessage::FileContentLoaded {
                            path: path_clone,
                            content: String::new(),
                        }),
                    }
                });
            }
            FileMessage::Close(path) => {
                self.editor_states.retain(|e| e.path != path);
            }
            FileMessage::Save(path) => {
                if let Some(editor) = self.editor_states.iter_mut().find(|e| e.path == path) {
                    editor.modified = false;
                }
            }
            FileMessage::SaveAll => {
                for editor in &mut self.editor_states {
                    editor.modified = false;
                }
            }
            FileMessage::Rename { old_path, new_path } => {
                if let Some(editor) = self.editor_states.iter_mut().find(|e| e.path == old_path) {
                    editor.path = new_path;
                }
            }
            FileMessage::Delete(path) => {
                self.editor_states.retain(|e| e.path != path);
            }
            FileMessage::NewFile => {
                let mut state = EditorState::new(String::new(), "Plain Text".to_string());
                state.modified = true;
                self.editor_states.push(state);
                self.active_tab = Tab::Editor;
            }
            FileMessage::OpenAtLine { path, line } => {
                if !self.editor_states.iter().any(|e| e.path == path) {
                    let language = detect_language(&path);
                    self.editor_states
                        .push(EditorState::new(path.clone(), language));
                }
                if let Some(editor) = self.editor_states.iter_mut().find(|e| e.path == path) {
                    editor.buffer.set_cursor_position(line, 0);
                }
                self.active_tab = Tab::Editor;
            }
        }
        Task::none()
    }

    fn handle_editor_message(&mut self, msg: EditorMessage) -> Task<AppMessage> {
        let active_editor = match self
            .editor_states
            .iter_mut()
            .find(|_e| self.active_tab == Tab::Editor)
        {
            Some(editor) => editor,
            None => return Task::none(),
        };

        match msg {
            EditorMessage::CursorMove { line, column } => {
                active_editor.buffer.set_cursor_position(line, column);
            }
            EditorMessage::InsertText { text } => {
                active_editor.buffer.insert_text(&text);
                active_editor.modified = true;
            }
            EditorMessage::DeleteText { start: _, end: _ } => {
                active_editor.buffer.backspace();
                active_editor.modified = true;
            }
            EditorMessage::FoldToggle { line: _ } => {}
            EditorMessage::Select {
                start_line,
                start_col,
                end_line: _,
                end_col: _,
            } => {
                active_editor
                    .buffer
                    .set_cursor_position(start_line, start_col);
                active_editor.buffer.set_selection_anchor();
            }
            EditorMessage::Undo => if active_editor.buffer.undo() {},
            EditorMessage::Redo => if active_editor.buffer.redo() {},
            EditorMessage::Find {
                query: _,
                case_sensitive: _,
            } => {}
            EditorMessage::Replace {
                query: _,
                replacement: _,
            } => {}
            EditorMessage::Format => {}
            EditorMessage::GoToDefinition => {}
            EditorMessage::Hover { line: _, column: _ } => {}
        }
        Task::none()
    }

    fn handle_terminal_message(&mut self, _msg: TerminalMessage) -> Task<AppMessage> {
        Task::none()
    }

    fn handle_git_message(&mut self, msg: GitMessage) -> Task<AppMessage> {
        match msg {
            GitMessage::Commit { message: _ } => {
                self.git_state.staged.clear();
            }
            GitMessage::Stage { path } => {
                self.git_state.stage_file(&path);
            }
            GitMessage::Unstage { path } => {
                self.git_state.unstage_file(&path);
            }
            GitMessage::Pull => {}
            GitMessage::Push => {}
            GitMessage::CreateBranch { name } => {
                self.git_state.branch = name;
            }
            GitMessage::Checkout { branch } => {
                self.git_state.branch = branch;
            }
            GitMessage::Discard { path } => {
                self.git_state.unstaged.retain(|f| f.path != path);
                self.git_state.untracked.retain(|f| f.path != path);
            }
            GitMessage::Diff { path: _ } => {}
            GitMessage::Refresh => {}
            GitMessage::Stash { message: _ } => {
                self.git_state.staged.clear();
                self.git_state.unstaged.clear();
                self.git_state.untracked.clear();
            }
            GitMessage::StashPop => {}
            GitMessage::Clone { .. } => {}
            GitMessage::CloneCompleted { path } => {
                self.clone_dialog = None;
                self.workspace = Some(path);
                self.update_file_explorer_panel();
            }
            GitMessage::CloneFailed { error } => {
                if let Some(dialog) = &mut self.clone_dialog {
                    dialog.status = CloneStatus::Error(error);
                }
            }
        }
        Task::none()
    }

    fn handle_system_message(&mut self, msg: SystemMessage) -> Task<AppMessage> {
        match msg {
            SystemMessage::SwitchTab(tab) => {
                self.active_tab = tab;
            }
            SystemMessage::ToggleTheme => {
                self.theme.toggle();
            }
            SystemMessage::OpenWorkspace(path) => {
                self.workspace = Some(path.clone());
                self.update_file_explorer_panel();
                return self.scan_workspace(&path);
            }
            SystemMessage::CloseWorkspace => {
                self.workspace = None;
                self.editor_states.clear();
                *self.file_tree.lock().unwrap() = FileTreeState::new();
            }
            SystemMessage::ShowOpenFolderDialog => {
                return Task::future(async {
                    let result = tokio::task::spawn_blocking(|| pick_folder()).await;
                    match result {
                        Ok(Some(path)) => AppMessage::System(SystemMessage::FolderSelected(Some(
                            path.to_string_lossy().to_string(),
                        ))),
                        _ => AppMessage::System(SystemMessage::FolderSelected(None)),
                    }
                });
            }
            SystemMessage::ShowOpenFileDialog => {
                return Task::future(async {
                    let result = tokio::task::spawn_blocking(|| pick_file()).await;
                    match result {
                        Ok(Some(path)) => AppMessage::System(SystemMessage::FileSelected(Some(
                            path.to_string_lossy().to_string(),
                        ))),
                        _ => AppMessage::System(SystemMessage::FileSelected(None)),
                    }
                });
            }
            SystemMessage::FolderSelected(Some(path)) => {
                self.workspace = Some(path.clone());
                self.update_file_explorer_panel();
                return self.scan_workspace(&path);
            }
            SystemMessage::FolderSelected(None) => {}
            SystemMessage::FileSelected(Some(path)) => {
                let _ = self.handle_file_message(FileMessage::Open(path));
            }
            SystemMessage::FileSelected(None) => {}
            SystemMessage::FileTreeLoaded(root) => {
                if let Some(node) = root {
                    *self.file_tree.lock().unwrap() = FileTreeState::new().with_root(node);
                }
            }
            SystemMessage::FileContentLoaded { path, content } => {
                if let Some(editor) = self.editor_states.iter_mut().find(|e| e.path == path) {
                    editor.buffer = EditorBuffer::from_text(&content);
                }
            }
            SystemMessage::Shutdown
            | SystemMessage::Resize { .. }
            | SystemMessage::FocusChanged { .. }
            | SystemMessage::Shortcut { .. } => {}
        }
        Task::none()
    }

    fn handle_sidebar_message(&mut self, msg: SidebarAction) -> Task<AppMessage> {
        match msg {
            SidebarAction::SetSection { section } => {
                self.active_sidebar_section = section;
            }
            SidebarAction::Home => {
                self.active_sidebar_section = SidebarSection::Explorer;
            }
            SidebarAction::FolderExpand { .. } => {}
            SidebarAction::FolderCollapse { .. } => {}
            SidebarAction::FileSelect { .. } => {}
            SidebarAction::Toggle => {}
            SidebarAction::Search { .. } => {}
            SidebarAction::RefreshTree => {}
            SidebarAction::NewFolder { .. } => {}
            SidebarAction::ContextMenu { .. } => {}
        }
        Task::none()
    }

    fn handle_header_message(&mut self, msg: HeaderAction) -> Task<AppMessage> {
        match msg {
            HeaderAction::NavigateBack => Task::none(),
            HeaderAction::NavigateForward => Task::none(),
            HeaderAction::Minimize => {
                if let Some(id) = self.main_window_id {
                    window::minimize(id, true)
                } else {
                    Task::none()
                }
            }
            HeaderAction::Maximize => {
                if let Some(id) = self.main_window_id {
                    window::toggle_maximize(id)
                } else {
                    Task::none()
                }
            }
            HeaderAction::Close => {
                if let Some(id) = self.main_window_id {
                    window::close(id)
                } else {
                    Task::none()
                }
            }
            HeaderAction::DragWindow => {
                if let Some(id) = self.main_window_id {
                    window::drag(id)
                } else {
                    Task::none()
                }
            }
            HeaderAction::QuickOpen => Task::none(),
            HeaderAction::CommandPalette => Task::none(),
            HeaderAction::ToggleFullscreen => Task::none(),
            HeaderAction::ToggleMenuBar => Task::none(),
            HeaderAction::RecentFiles => Task::none(),
        }
    }

    fn handle_footer_message(&mut self, msg: FooterAction) -> Task<AppMessage> {
        match msg {
            FooterAction::LineInfo => {}
            FooterAction::SetEncoding { .. } => {}
            FooterAction::SetLineEnding { .. } => {}
            FooterAction::SetLanguage { .. } => {}
            FooterAction::ShowDiagnostics => {}
            FooterAction::NextDiagnostic => {}
            FooterAction::PrevDiagnostic => {}
            FooterAction::Notification { .. } => {}
            FooterAction::DismissNotification { .. } => {}
            FooterAction::ToggleGitStatus => {}
        }
        Task::none()
    }

    fn handle_debug_message(&mut self, msg: DebugAction) -> Task<AppMessage> {
        match msg {
            DebugAction::Start => {
                self.debug_state.is_running = true;
            }
            DebugAction::Stop => {
                self.debug_state.is_running = false;
                self.debug_state.call_stack.clear();
                self.debug_state.variables.clear();
            }
            DebugAction::Continue => {
                self.debug_state.is_running = true;
            }
            DebugAction::StepOver | DebugAction::StepInto | DebugAction::StepOut => {}
            DebugAction::ToggleBreakpoint { path, line } => {
                let existing = self.debug_state.breakpoints.all().find(|bp| {
                    bp.path.as_deref() == Some(path.as_str()) && bp.line == Some(line as u32)
                });

                if let Some(bp) = existing {
                    self.debug_state.breakpoints.remove(bp.id);
                } else {
                    self.debug_state.breakpoints.add_source(path, line as u32);
                }
            }
            DebugAction::AddConditionalBreakpoint {
                path,
                line,
                condition,
            } => {
                let bp = BreakpointInfo::new_source(0, path, line as u32).with_condition(condition);
                self.debug_state.breakpoints.add(bp);
            }
            DebugAction::AddLogpoint {
                path,
                line,
                message,
            } => {
                let bp = BreakpointInfo::new_source(0, path, line as u32)
                    .with_condition(format!("log: {}", message));
                self.debug_state.breakpoints.add(bp);
            }
            DebugAction::ClearAllBreakpoints => {
                let ids: Vec<u64> = self.debug_state.breakpoints.all().map(|bp| bp.id).collect();
                for id in ids {
                    self.debug_state.breakpoints.remove(id);
                }
            }
            DebugAction::ExpandVariable { name } => {
                self.debug_state.variables.toggle_expand(&name);
            }
            DebugAction::AddWatch { expression } => {
                self.debug_state.watches.add(expression);
            }
            DebugAction::RemoveWatch { expression } => {
                let watch_id = self
                    .debug_state
                    .watches
                    .all()
                    .find(|w| w.expression == expression)
                    .map(|w| w.id);
                if let Some(id) = watch_id {
                    self.debug_state.watches.remove(id);
                }
            }
            DebugAction::SelectFrame { frame_index } => {
                let frame_id = self
                    .debug_state
                    .call_stack
                    .frames()
                    .get(frame_index)
                    .map(|f| f.id);
                if let Some(id) = frame_id {
                    self.debug_state.call_stack.select(id);
                }
            }
            DebugAction::SetThread { thread_id } => {
                self.debug_state.current_thread_id = Some(thread_id as u64);
            }
            DebugAction::Restart => {
                self.debug_state.call_stack.clear();
                self.debug_state.variables.clear();
            }
        }
        Task::none()
    }

    fn handle_extensions_message(&mut self, msg: ExtensionsAction) -> Task<AppMessage> {
        match msg {
            ExtensionsAction::OpenMarketplace => {}
            ExtensionsAction::Search { .. } => {}
            ExtensionsAction::Install { .. } => {}
            ExtensionsAction::Uninstall { .. } => {}
            ExtensionsAction::Enable { .. } => {}
            ExtensionsAction::Disable { .. } => {}
            ExtensionsAction::Update { .. } => {}
            ExtensionsAction::UpdateAll => {}
            ExtensionsAction::OpenSettings { .. } => {}
            ExtensionsAction::ShowDetails { .. } => {}
            ExtensionsAction::Reload => {}
        }
        Task::none()
    }

    fn handle_chat_message(&mut self, msg: ChatAction) -> Task<AppMessage> {
        match msg {
            ChatAction::Send { .. } => {}
            ChatAction::Clear => {}
            ChatAction::NewThread => {}
            ChatAction::SwitchThread { .. } => {}
            ChatAction::DeleteThread { .. } => {}
            ChatAction::Cancel => {}
            ChatAction::Regenerate => {}
            ChatAction::Copy { .. } => {}
            ChatAction::SlashCommand { .. } => {}
            ChatAction::InsertCode { .. } => {}
            ChatAction::SetMode { .. } => {}
            ChatAction::AddContext { .. } => {}
            ChatAction::RemoveContext { .. } => {}
        }
        Task::none()
    }

    fn handle_accessibility_message(&mut self, msg: AccessibilityMessage) -> Task<AppMessage> {
        match msg {
            AccessibilityMessage::Focus(focus_msg) => match focus_msg {
                FocusRingMessage::Focus(id) => self.focus_state.set_focus(&id),
                FocusRingMessage::ClearFocus => self.focus_state.clear_focus(),
                FocusRingMessage::FocusNext => {
                    self.focus_state.focus_next();
                }
                FocusRingMessage::FocusPrevious => {
                    self.focus_state.focus_previous();
                }
                FocusRingMessage::FocusFirst => {
                    self.focus_state.focus_first();
                }
                FocusRingMessage::FocusLast => {
                    self.focus_state.focus_last();
                }
                FocusRingMessage::ToggleHighContrast => self.focus_state.toggle_high_contrast(),
                FocusRingMessage::SetHighContrast(enabled) => {
                    self.focus_state.set_high_contrast(enabled)
                }
                FocusRingMessage::RegisterWidget(id) => self.focus_state.register_widget(&id),
                FocusRingMessage::UnregisterWidget(id) => self.focus_state.unregister_widget(&id),
            },
            AccessibilityMessage::KeyboardNav(nav_msg) => match nav_msg {
                KeyboardNavMessage::Action(_) => {}
                KeyboardNavMessage::KeyPressed(_, _, _, _) => {}
                KeyboardNavMessage::SetContext(_) => {}
                KeyboardNavMessage::Enable => {}
                KeyboardNavMessage::Disable => {}
                KeyboardNavMessage::Toggle => {}
                KeyboardNavMessage::SetStickyKeys(_) => {}
                KeyboardNavMessage::AddBinding(_) => {}
                KeyboardNavMessage::RemoveBinding(_) => {}
            },
        }
        Task::none()
    }

    fn handle_clone_dialog_message(&mut self, msg: CloneDialogMessage) -> Task<AppMessage> {
        match msg {
            CloneDialogMessage::UrlChanged(url) => {
                if let Some(dialog) = &mut self.clone_dialog {
                    let _ = dialog.update(CloneDialogMessage::UrlChanged(url));
                }
                Task::none()
            }
            CloneDialogMessage::BrowseClicked => Task::future(async {
                use crate::dialog::pick_clone_target;
                let result = tokio::task::spawn_blocking(|| pick_clone_target()).await;
                match result {
                    Ok(Some(path)) => AppMessage::CloneDialog(CloneDialogMessage::TargetSelected(
                        Some(path.to_string_lossy().to_string()),
                    )),
                    _ => AppMessage::CloneDialog(CloneDialogMessage::TargetSelected(None)),
                }
            }),
            CloneDialogMessage::TargetSelected(path) => {
                if let Some(dialog) = &mut self.clone_dialog {
                    let _ = dialog.update(CloneDialogMessage::TargetSelected(path));
                }
                Task::none()
            }
            CloneDialogMessage::CloneClicked => {
                if let Some(dialog) = &self.clone_dialog {
                    let url = dialog.url.clone();
                    let target = dialog.target_path.clone().unwrap_or_else(|| {
                        let repo_name = url
                            .trim_end_matches(".git")
                            .rsplit('/')
                            .next()
                            .unwrap_or("repo");
                        format!("./{}", repo_name)
                    });

                    if let Some(dialog) = &mut self.clone_dialog {
                        dialog.status = CloneStatus::Cloning;
                    }

                    let url_for_task = url.clone();
                    let target_for_task = target.clone();

                    return Task::future(async move {
                        let result = tokio::task::spawn_blocking(move || {
                            std::process::Command::new("git")
                                .args(["clone", &url_for_task, &target_for_task])
                                .output()
                        })
                        .await;

                        match result {
                            Ok(Ok(output)) if output.status.success() => {
                                AppMessage::Git(GitMessage::CloneCompleted { path: target })
                            }
                            Ok(Ok(output)) => {
                                let err = String::from_utf8_lossy(&output.stderr).to_string();
                                AppMessage::Git(GitMessage::CloneFailed { error: err })
                            }
                            Ok(Err(e)) => AppMessage::Git(GitMessage::CloneFailed {
                                error: e.to_string(),
                            }),
                            Err(e) => AppMessage::Git(GitMessage::CloneFailed {
                                error: e.to_string(),
                            }),
                        }
                    });
                }
                Task::none()
            }
            CloneDialogMessage::CancelClicked => {
                self.clone_dialog = None;
                Task::none()
            }
            CloneDialogMessage::UrlFocused | CloneDialogMessage::UrlBlurred => {
                if let Some(dialog) = &mut self.clone_dialog {
                    let _ = dialog.update(msg);
                }
                Task::none()
            }
        }
    }

    fn handle_file_explorer_message(&mut self, msg: FileExplorerMessage) -> Task<AppMessage> {
        use crate::widgets::workspace::filetree::FileTreeMessage;
        match msg {
            FileExplorerMessage::HeaderButtonClicked(btn) => {
                match btn {
                    crate::widgets::workspace::HeaderButton::NewFile => {
                        // TODO: Create new file in current directory
                    }
                    crate::widgets::workspace::HeaderButton::NewFolder => {
                        // TODO: Create new folder in current directory
                    }
                    crate::widgets::workspace::HeaderButton::Collapse => {
                        if let Ok(mut tree) = self.file_tree.lock() {
                            tree.collapse_all();
                        }
                    }
                    crate::widgets::workspace::HeaderButton::Expand => {
                        if let Ok(mut tree) = self.file_tree.lock() {
                            tree.expand_all();
                        }
                    }
                    crate::widgets::workspace::HeaderButton::Refresh => {
                        if let Some(path) = self.workspace.clone() {
                            return self.scan_workspace(&path);
                        }
                    }
                }
                Task::none()
            }
            FileExplorerMessage::TreeMessage(tree_msg) => {
                match tree_msg {
                    FileTreeMessage::SelectFile(path) => {
                        if let Ok(mut tree) = self.file_tree.lock() {
                            tree.select(&path);
                        }
                    }
                    FileTreeMessage::ToggleExpand(path) => {
                        if let Ok(mut tree) = self.file_tree.lock() {
                            tree.toggle_expand(&path);
                        }
                    }
                    FileTreeMessage::DoubleClick(path) => {
                        return Task::done(AppMessage::File(FileMessage::Open(path)));
                    }
                    FileTreeMessage::Refresh => {
                        if let Some(path) = self.workspace.clone() {
                            return self.scan_workspace(&path);
                        }
                    }
                }
                Task::none()
            }
            FileExplorerMessage::CollapseAll => {
                if let Ok(mut tree) = self.file_tree.lock() {
                    tree.collapse_all();
                }
                Task::none()
            }
            FileExplorerMessage::ExpandAll => {
                if let Ok(mut tree) = self.file_tree.lock() {
                    tree.expand_all();
                }
                Task::none()
            }
            FileExplorerMessage::Refresh => {
                if let Some(path) = self.workspace.clone() {
                    return self.scan_workspace(&path);
                }
                Task::none()
            }
            FileExplorerMessage::ProjectSelected(path) => {
                self.workspace = Some(path.clone());
                self.update_file_explorer_panel();
                return self.scan_workspace(&path);
            }
        }
    }


    /// Update the file explorer panel with current workspace info
    fn update_file_explorer_panel(&mut self) {
        if let Some(path) = &self.workspace {
            let name = path.rsplit('/').next().unwrap_or("Project");
            self.file_explorer_panel.project_name = name.to_string();
            self.file_explorer_panel.project_path = path.clone();
        }
    }

    fn scan_workspace(&self, path: &str) -> Task<AppMessage> {
        let path = path.to_string();
        Task::future(async move {
            let result = scan_directory_async(&path).await;
            AppMessage::System(SystemMessage::FileTreeLoaded(result))
        })
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        if self.workspace.is_none() && !self.mock_workspace_loaded.load(Ordering::SeqCst) {
            let start_screen = self.start_screen.view().map(AppMessage::StartScreen);

            if let Some(dialog) = &self.clone_dialog {
                return column![start_screen, dialog.view().map(AppMessage::CloneDialog)]
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into();
            }

            return start_screen;
        }

        let toks = tokens::tokens();
        let bg_hex = toks.colors.background;

        let titlebar = self
            .start_screen
            .header
            .view()
            .map(|m| AppMessage::StartScreen(StartScreenMessage::Header(m)));
        let sidebar = self.view_workspace_sidebar(&toks);
        let main_content = self.view_main_content(&toks);
        let statusbar = self
            .start_screen
            .footer
            .view()
            .map(|m| AppMessage::StartScreen(StartScreenMessage::Footer(m)));

        let body = row![sidebar, main_content].spacing(0).height(Length::Fill);

        container(
            column![titlebar, body, statusbar]
                .spacing(0)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme: &Theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(parse_color_static(bg_hex))),
            ..Default::default()
        })
        .into()
    }

    fn view_titlebar(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        let title = text("Cortex IDE").size(14);

        let tabs = row![
            self.tab_button("Editor", Tab::Editor, toks),
            self.tab_button("Terminal", Tab::Terminal, toks),
            self.tab_button("Git", Tab::Git, toks),
            self.tab_button("Debug", Tab::Debug, toks),
            self.tab_button("Extensions", Tab::Extensions, toks),
        ]
        .spacing(4);

        container(row![title, tabs].spacing(16).align_y(Alignment::Center))
            .padding([0, 16])
            .height(Length::Fixed(toks.dimensions.titlebar))
            .width(Length::Fill)
            .into()
    }

    fn tab_button(
        &self,
        label: &'static str,
        tab: Tab,
        toks: &tokens::Tokens,
    ) -> Element<'static, AppMessage> {
        let is_active = self.active_tab == tab;
        let btn = button(text(label).size(12))
            .on_press_maybe(if is_active {
                None
            } else {
                Some(AppMessage::System(SystemMessage::SwitchTab(tab)))
            })
            .style(|_theme: &Theme, status: button::Status| {
                ButtonStyleFn::appearance(ButtonStyle::Ghost, status)
            });

        let radius = toks.radius.xs;
        let accent_hex = toks.colors.accent;

        container(btn)
            .padding([4, 12])
            .style(move |_theme: &Theme| {
                let accent = parse_color_static(accent_hex);
                iced::widget::container::Style {
                    background: if is_active {
                        Some(iced::Background::Color(accent.scale_alpha(0.15)))
                    } else {
                        None
                    },
                    border: iced::Border {
                        radius: radius.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }
            })
            .into()
    }

    fn view_sidebar(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        use crate::widgets::sidebar::SidebarContainer;

        let activity_bar = SidebarContainer::new()
            .push(self.sidebar_item(SidebarItemKind::Home, SidebarSection::Explorer))
            .push(self.sidebar_item(SidebarItemKind::Folder, SidebarSection::Explorer))
            .push(self.sidebar_item(SidebarItemKind::Search, SidebarSection::Search))
            .push(self.sidebar_item(SidebarItemKind::Git, SidebarSection::SourceControl))
            .push(self.sidebar_item(SidebarItemKind::Play, SidebarSection::Tests))
            .push(self.sidebar_item(SidebarItemKind::Plugins, SidebarSection::AI))
            .view();

        let file_tree_view = self.view_file_tree(toks);
        let bg_hex = toks.colors.background;

        container(column![activity_bar, file_tree_view].spacing(0))
            .width(Length::Fixed(tokens::TOTAL_SIDEBAR_WIDTH))
            .height(Length::Fill)
            .style(move |_theme: &Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(parse_color_static(bg_hex))),
                ..Default::default()
            })
            .into()
    }

    fn view_workspace_sidebar(&self, _toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        use crate::theme::tokens::SPACE_8;

        let activity_bar = self
            .start_screen
            .sidebar
            .view()
            .map(|m| AppMessage::StartScreen(StartScreenMessage::Sidebar(m)));

        // Use the stored FileExplorerPanel
        let file_explorer_view = self.file_explorer_panel.view()
            .map(|m| AppMessage::FileExplorer(m));

        container(row![activity_bar, file_explorer_view].spacing(SPACE_8))
            .width(Length::Fixed(tokens::TOTAL_SIDEBAR_WIDTH))
            .height(Length::Fill)
            .into()
    }

    fn view_file_tree(&self, _toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        use crate::theme::ThemeColors;
        use crate::theme::tokens::{SPACE_4, SPACE_8, RADIUS_4};
        use crate::widgets::shared::FileIcon;
        use crate::widgets::shared::icon_registry::IconRegistry;
        use iced::widget::scrollable;
        use iced::widget::button as iced_button;

        let colors = ThemeColors::from_theme(self.theme.clone());
        
        let (root_clone, selected_path) = {
            let file_tree = self.file_tree.lock().unwrap();
            (file_tree.root.clone(), file_tree.selected_path.clone())
        };

        let content = if let Some(root) = root_clone {
            let mut tree = column![].spacing(0);
            let children: Vec<_> = root.children.into_iter().collect();
            for child in children {
                let is_selected = selected_path.as_deref() == Some(&child.path);
                let is_expanded = false;
                
                // Chevron button for directories with #1C1C1D background and 4px radius
                let chevron: Element<'_, AppMessage> = if child.is_dir {
                    let chevron_name = if is_expanded {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    };
                    
                    let icon_color = if is_selected {
                        colors.accent
                    } else {
                        colors.text_muted
                    };
                    
                    let chevron_handle = IconRegistry::themed_ui_icon(chevron_name, icon_color)
                        .unwrap_or_else(|| {
                            IconRegistry::get_ui_icon_handle(chevron_name)
                                .expect("chevron icon must exist")
                                .clone()
                        });
                    
                    let text_color = if is_selected {
                        colors.accent
                    } else {
                        colors.text
                    };
                    
                    iced_button(
                        svg(chevron_handle)
                            .width(Length::Fixed(16.0))
                            .height(Length::Fixed(16.0)),
                    )
                    .padding(0)
                    .style(move |_theme: &Theme, _status: iced_button::Status| {
                        iced_button::Style {
                            background: Some(iced::Background::Color(
                                Color::from_rgb8(28, 28, 29)
                            )),
                            text_color,
                            border: iced::Border {
                                radius: RADIUS_4.into(),
                                width: 0.0,
                                color: Color::TRANSPARENT,
                            },
                            ..Default::default()
                        }
                    })
                    .into()
                } else {
                    container(text(""))
                        .width(Length::Fixed(16.0))
                        .height(Length::Fixed(16.0))
                        .into()
                };
                
                // Get appropriate icon handle with themed coloring for folders
                // Folders: #8C8D8F default, accent color when selected
                // Files: Use standard icon handle
                let icon_handle = if child.is_dir {
                    let folder_color = if is_selected {
                        colors.accent
                    } else {
                        Color::from_rgb8(0x8C, 0x8D, 0x8F) // #8C8D8F
                    };
                    IconRegistry::themed_folder_outline(folder_color)
                } else {
                    let file_icon = FileIcon::from_filename(&child.name);
                    IconRegistry::get_file_icon_handle(file_icon).clone()
                };
                
                // Use correct colors: #E9E9EA default, #B1FF22 (accent) selected
                let text_color = if is_selected {
                    colors.accent
                } else {
                    colors.text
                };
                
                // Status indicator dot (4x4px green, #B2FF22)
                let status_dot = container(text(""))
                    .width(Length::Fixed(4.0))
                    .height(Length::Fixed(4.0))
                    .style(move |_theme: &Theme| {
                        container::Style {
                            background: Some(iced::Background::Color(
                                Color::from_rgb8(0xB2, 0xFF, 0x22) // #B2FF22 green
                            )),
                            border: iced::Border {
                                radius: 2.0.into(),
                                width: 0.0,
                                color: Color::TRANSPARENT,
                            },
                            ..Default::default()
                        }
                    });

                tree = tree.push(
                    container(
                        row![
                            chevron,
                            svg(icon_handle)
                                .width(Length::Fixed(16.0))
                                .height(Length::Fixed(16.0)),
                            text(child.name).size(13).color(text_color),
                            container(text("")).width(Length::Fill), // Spacer
                            status_dot,
                        ]
                        .spacing(SPACE_4)
                        .align_y(Alignment::Center),
                    )
                    .padding([4, SPACE_8 as u16]),
                );
            }
            tree
        } else {
            column![text("Loading...").color(colors.text_muted)]
        };

        container(scrollable(content))
            .padding(SPACE_4 as u16)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn sidebar_item(
        &self,
        kind: SidebarItemKind,
        section: SidebarSection,
    ) -> Element<'static, AppMessage> {
        use crate::widgets::sidebar::{SidebarItem, SidebarItemState};

        let is_selected = self.active_sidebar_section == section;
        SidebarItem::new(kind)
            .state(if is_selected {
                SidebarItemState::Selected
            } else {
                SidebarItemState::Default
            })
            .on_press(AppMessage::Sidebar(SidebarAction::SetSection { section }))
            .view()
    }

    fn view_main_content(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        let content = match self.active_tab {
            Tab::Editor => self.view_editor_panel(toks),
            Tab::Terminal => self.view_terminal_panel(toks),
            Tab::Git => self.view_git_panel(toks),
            Tab::Debug => self.view_debug_panel(toks),
            Tab::Extensions => self.view_extensions_panel(toks),
        };

        container(content)
            .padding(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_editor_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        if self.editor_states.is_empty() {
            return container(
                column![
                    text("No files open").size(16),
                    text("Open a file to start editing").size(12),
                ]
                .spacing(8)
                .align_x(Alignment::Center),
            )
            .center(Length::Fill)
            .into();
        }

        let mut tabs_col = column![].spacing(2);
        for editor in &self.editor_states {
            let label = if editor.modified {
                format!("* {}", editor.path)
            } else {
                editor.path.clone()
            };
            tabs_col = tabs_col.push(text(label).size(12));
        }

        let active_editor = self.editor_states.last();
        let content_info = active_editor
            .map(|e| {
                let cursor = e.buffer.cursor();
                let line_count = e.buffer.line_count();
                let preview: String = e.buffer.text().chars().take(100).collect();
                format!(
                    "Lines: {} | Cursor: {}:{}\nPreview: {}",
                    line_count,
                    cursor.line,
                    cursor.column,
                    if preview.is_empty() {
                        "(empty)"
                    } else {
                        &preview
                    }
                )
            })
            .unwrap_or_else(|| "No active buffer".to_string());

        container(
            column![
                tabs_col,
                text("Editor content:").size(14),
                text(content_info).size(12),
            ]
            .spacing(8),
        )
        .padding(toks.spacing.three)
        .into()
    }

    fn view_terminal_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        container(
            column![
                text("Terminal").size(14),
                text("PTY output would render here").size(12),
            ]
            .spacing(8),
        )
        .padding(toks.spacing.three)
        .into()
    }

    fn view_git_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        container(column![text("Git").size(14), text("Source control panel").size(12),].spacing(8))
            .padding(toks.spacing.three)
            .into()
    }

    fn view_debug_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        container(column![text("Debug").size(14), text("Debugger panel").size(12),].spacing(8))
            .padding(toks.spacing.three)
            .into()
    }

    fn view_extensions_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        container(
            column![
                text("Extensions").size(14),
                text("Extension marketplace").size(12),
            ]
            .spacing(8),
        )
        .padding(toks.spacing.three)
        .into()
    }

    fn view_statusbar(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        let workspace_text = self
            .workspace
            .as_ref()
            .map(|p| p.as_str())
            .unwrap_or("No workspace");

        let bg_hex = toks.colors.background_secondary;
        let status_text = format!(
            "{} | Tabs: {} | Theme: {}",
            workspace_text,
            self.editor_states.len(),
            self.theme.name()
        );

        container(text(status_text).size(11))
            .padding([0, 8])
            .height(Length::Fixed(toks.dimensions.statusbar))
            .width(Length::Fill)
            .style(move |_theme: &Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(parse_color_static(bg_hex))),
                border: iced::Border {
                    radius: iced::border::Radius::default(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }
}

async fn scan_directory_async(path: &str) -> Option<FileNode> {
    use std::path::Path;

    let root_path = Path::new(path);
    let root_name = root_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("root")
        .to_string();

    let mut root = FileNode::dir(root_name, path);

    match scan_directory_recursive(root_path, &mut root).await {
        Ok(()) => Some(root),
        Err(e) => {
            tracing::warn!("Failed to scan directory {}: {}", path, e);
            Some(root)
        }
    }
}

fn scan_directory_recursive<'a>(
    base_path: &'a std::path::Path,
    node: &'a mut FileNode,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = std::io::Result<()>> + Send + 'a>> {
    use tokio::fs;

    Box::pin(async move {
        let mut entries = fs::read_dir(base_path).await?;
        let mut children = Vec::new();

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?")
                .to_string();

            let path_str = path.to_string_lossy().to_string();

            let metadata = entry.metadata().await?;

            if metadata.is_dir() {
                let mut child = FileNode::dir(name.clone(), path_str.clone());
                scan_directory_recursive(&path, &mut child).await?;
                children.push(child);
            } else {
                children.push(FileNode::file(name, path_str));
            }
        }

        children.sort_by(|a, b| match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });

        node.children = children;
        Ok(())
    })
}

fn detect_language(path: &str) -> String {
    let ext = path.rsplit('.').next().unwrap_or("");
    match ext {
        "rs" => "Rust",
        "ts" => "TypeScript",
        "tsx" => "TypeScript React",
        "js" => "JavaScript",
        "jsx" => "JavaScript React",
        "py" => "Python",
        "go" => "Go",
        "java" => "Java",
        "c" => "C",
        "cpp" => "C++",
        "h" => "C Header",
        "hpp" => "C++ Header",
        "json" => "JSON",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "md" => "Markdown",
        "css" => "CSS",
        "scss" => "SCSS",
        "html" => "HTML",
        "sql" => "SQL",
        _ => "Plain Text",
    }
    .to_string()
}

fn parse_color_static(hex: &str) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    Color::from_rgb8(r, g, b)
}

trait ColorExt {
    fn scale_alpha(self, factor: f32) -> Self;
}

impl ColorExt for Color {
    fn scale_alpha(self, factor: f32) -> Self {
        Self {
            a: (self.a * factor).min(1.0),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::{FileMessage, SystemMessage};

    #[test]
    fn test_cortex_app_default() {
        let app = CortexApp::default();
        assert!(app.workspace.is_none());
        assert!(app.editor_states.is_empty());
        assert!(matches!(app.active_tab, Tab::Editor));
    }

    #[test]
    fn test_detect_language() {
        assert_eq!(detect_language("main.rs"), "Rust");
        assert_eq!(detect_language("app.tsx"), "TypeScript React");
        assert_eq!(detect_language("index.js"), "JavaScript");
        assert_eq!(detect_language("script.py"), "Python");
        assert_eq!(detect_language("Cargo.toml"), "TOML");
        assert_eq!(detect_language("README.md"), "Markdown");
    }

    #[test]
    fn test_file_message_handling() {
        let mut app = CortexApp::default();
        let _ = app.update(AppMessage::File(FileMessage::Open("test.rs".into())));
        assert_eq!(app.editor_states.len(), 1);
        assert_eq!(app.editor_states[0].path, "test.rs");
        assert!(!app.editor_states[0].modified);

        let _ = app.update(AppMessage::File(FileMessage::Close("test.rs".into())));
        assert!(app.editor_states.is_empty());
    }

    #[test]
    fn test_switch_tab() {
        let mut app = CortexApp::default();
        let _ = app.update(AppMessage::System(SystemMessage::SwitchTab(Tab::Git)));
        assert!(matches!(app.active_tab, Tab::Git));

        let _ = app.update(AppMessage::System(SystemMessage::SwitchTab(Tab::Terminal)));
        assert!(matches!(app.active_tab, Tab::Terminal));
    }

    #[test]
    fn test_toggle_theme() {
        let mut app = CortexApp::default();
        let initial_is_dark = app.theme.is_dark();
        let _ = app.update(AppMessage::System(SystemMessage::ToggleTheme));
        assert_ne!(app.theme.is_dark(), initial_is_dark);
    }

    #[test]
    fn test_open_workspace() {
        let mut app = CortexApp::default();
        let _ = app.update(AppMessage::System(SystemMessage::OpenWorkspace(
            "/home/user/project".into(),
        )));
        assert_eq!(app.workspace, Some("/home/user/project".to_string()));
    }

    #[test]
    fn test_close_workspace() {
        let mut app = CortexApp::default();
        app.workspace = Some("/test/workspace".into());
        let mut state = EditorState::new("test.rs".into(), "Rust".into());
        state.modified = true;
        app.editor_states.push(state);
        let _ = app.update(AppMessage::System(SystemMessage::CloseWorkspace));
        assert!(app.workspace.is_none());
        assert!(app.editor_states.is_empty());
    }

    #[test]
    fn test_parse_color_static() {
        let color = parse_color_static("#B2FF22");
        assert!((color.r * 255.0 - 178.0).abs() < 1.0);
        assert!((color.g * 255.0 - 255.0).abs() < 1.0);
        assert!((color.b * 255.0 - 34.0).abs() < 1.0);
    }

    #[test]
    fn test_editor_state_has_buffer() {
        let state = EditorState::new("test.rs".into(), "Rust".into());
        assert_eq!(state.buffer.text(), "");
        assert_eq!(state.buffer.cursor().line, 0);
        assert_eq!(state.buffer.cursor().column, 0);
    }

    #[test]
    fn test_editor_state_with_content() {
        let state = EditorState::with_content("test.rs".into(), "Rust".into(), "fn main() {}");
        assert_eq!(state.buffer.text(), "fn main() {}");
        assert_eq!(state.buffer.line_count(), 1);
    }

    #[test]
    fn test_editor_buffer_operations() {
        let mut state = EditorState::new("test.rs".into(), "Rust".into());
        state.buffer.insert_text("Hello");
        assert_eq!(state.buffer.text(), "Hello");
        state.buffer.insert_text(" World");
        assert_eq!(state.buffer.text(), "Hello World");
    }

    #[test]
    fn test_editor_buffer_cursor_movement() {
        let mut state = EditorState::with_content("test.rs".into(), "Rust".into(), "Hello\nWorld");
        assert_eq!(state.buffer.cursor().line, 0);
        assert_eq!(state.buffer.cursor().column, 0);

        state.buffer.set_cursor_position(1, 2);
        assert_eq!(state.buffer.cursor().line, 1);
        assert_eq!(state.buffer.cursor().column, 2);
    }

    #[test]
    fn default_sidebar_section_is_explorer() {
        let app = CortexApp::default();
        assert_eq!(app.active_sidebar_section, SidebarSection::Explorer);
    }

    #[test]
    fn set_section_updates_state() {
        let mut app = CortexApp::default();
        let _ = app.update(AppMessage::Sidebar(SidebarAction::SetSection {
            section: SidebarSection::SourceControl,
        }));
        assert_eq!(app.active_sidebar_section, SidebarSection::SourceControl);
    }

    #[test]
    fn home_resets_to_explorer() {
        let mut app = CortexApp::default();
        app.active_sidebar_section = SidebarSection::Search;
        let _ = app.update(AppMessage::Sidebar(SidebarAction::Home));
        assert_eq!(app.active_sidebar_section, SidebarSection::Explorer);
    }

    #[test]
    fn sidebar_section_equality() {
        assert_ne!(SidebarSection::Explorer, SidebarSection::Search);
        assert_ne!(SidebarSection::SourceControl, SidebarSection::AI);
        assert_ne!(SidebarSection::Outline, SidebarSection::Tests);
        assert_eq!(SidebarSection::Explorer, SidebarSection::Explorer);
    }

    #[test]
    fn set_section_to_all_variants() {
        let mut app = CortexApp::default();

        let _ = app.update(AppMessage::Sidebar(SidebarAction::SetSection {
            section: SidebarSection::Search,
        }));
        assert_eq!(app.active_sidebar_section, SidebarSection::Search);

        let _ = app.update(AppMessage::Sidebar(SidebarAction::SetSection {
            section: SidebarSection::Outline,
        }));
        assert_eq!(app.active_sidebar_section, SidebarSection::Outline);

        let _ = app.update(AppMessage::Sidebar(SidebarAction::SetSection {
            section: SidebarSection::AI,
        }));
        assert_eq!(app.active_sidebar_section, SidebarSection::AI);

        let _ = app.update(AppMessage::Sidebar(SidebarAction::SetSection {
            section: SidebarSection::Tests,
        }));
        assert_eq!(app.active_sidebar_section, SidebarSection::Tests);
    }

    #[test]
    fn home_works_from_all_sections() {
        for section in [
            SidebarSection::Explorer,
            SidebarSection::Search,
            SidebarSection::SourceControl,
            SidebarSection::Outline,
            SidebarSection::AI,
            SidebarSection::Tests,
        ] {
            let mut app = CortexApp::default();
            app.active_sidebar_section = section;
            let _ = app.update(AppMessage::Sidebar(SidebarAction::Home));
            assert_eq!(app.active_sidebar_section, SidebarSection::Explorer);
        }
    }
}
